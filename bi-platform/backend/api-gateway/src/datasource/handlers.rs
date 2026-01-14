//! 数据源 API handlers
//!
//! 实现数据源 CRUD 操作，连接 datasource-service 仓库层

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};
use std::time::Instant;

use crate::AppState;
use insightflow_datasource_service::{
    connectors::ConnectorFactory,
    models::DataSourceStatus,
    repositories::{DataSourceFilter, DataSourceRepository, Pagination},
};

/// 数据源列表查询参数
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListDataSourcesQuery {
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub source_type: Option<String>,
    pub status: Option<String>,
    pub search: Option<String>,
}

/// 数据源响应
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DataSourceResponse {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub source_type: String,
    pub connection_config: serde_json::Value,
    pub status: String,
    pub last_sync_at: Option<String>,
    pub created_at: String,
    pub created_by: String,
}

/// 分页响应
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaginatedResponse<T> {
    pub items: Vec<T>,
    pub total: u64,
    pub page: u32,
    pub page_size: u32,
    pub total_pages: u32,
}

/// 创建数据源请求
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateDataSourceRequest {
    pub name: String,
    pub description: Option<String>,
    pub source_type: String,
    pub connection_config: serde_json::Value,
}

/// 更新数据源请求
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDataSourceRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub connection_config: Option<serde_json::Value>,
}

/// 连接测试响应
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TestConnectionResponse {
    pub success: bool,
    pub message: String,
    pub latency_ms: Option<u64>,
    pub server_version: Option<String>,
}

/// 同步响应
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncResponse {
    pub status: String,
    pub tables_synced: i32,
    pub columns_synced: i32,
    pub duration_ms: u64,
}

/// 预览数据查询参数
#[derive(Debug, Deserialize)]
pub struct PreviewDataQuery {
    pub table: Option<String>,
    pub limit: Option<u32>,
}

/// 获取数据源列表
pub async fn list_datasources(
    State(state): State<AppState>,
    Query(query): Query<ListDataSourcesQuery>,
) -> impl IntoResponse {
    let page = query.page.unwrap_or(1);
    let page_size = query.page_size.unwrap_or(20);

    // TODO: 从请求上下文获取租户 ID
    let tenant_id = "default_tenant";

    let filter = DataSourceFilter {
        source_type: query.source_type,
        status: query.status.and_then(|s| match s.as_str() {
            "pending" => Some(DataSourceStatus::Pending),
            "connected" => Some(DataSourceStatus::Connected),
            "error" => Some(DataSourceStatus::Error),
            "disconnected" => Some(DataSourceStatus::Disconnected),
            _ => None,
        }),
        search: query.search,
    };

    let pagination = Pagination { page, page_size };

    match DataSourceRepository::list(&*state.db, tenant_id, &filter, &pagination).await {
        Ok(result) => {
            let items: Vec<DataSourceResponse> = result
                .data
                .into_iter()
                .map(|ds| {
                    // 将 SeaORM 的 Json 类型转换为 serde_json::Value
                    let config: serde_json::Value = ds.connection_config.into();
                    DataSourceResponse {
                        id: ds.id,
                        name: ds.name,
                        description: ds.description,
                        source_type: ds.source_type,
                        connection_config: config,
                        status: format!("{:?}", ds.status).to_lowercase(),
                        last_sync_at: ds.last_sync_at.map(|t| t.to_rfc3339()),
                        created_at: ds.created_at.to_rfc3339(),
                        created_by: ds.created_by,
                    }
                })
                .collect();

            Json(PaginatedResponse {
                items,
                total: result.total,
                page: result.page,
                page_size: result.page_size,
                total_pages: result.total_pages,
            })
            .into_response()
        }
        Err(e) => {
            tracing::error!("Failed to list datasources: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": format!("查询失败: {}", e) })),
            )
                .into_response()
        }
    }
}

/// 创建数据源
pub async fn create_datasource(
    State(state): State<AppState>,
    Json(req): Json<CreateDataSourceRequest>,
) -> impl IntoResponse {
    // 简单验证
    if req.name.is_empty() || req.name.len() > 255 {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "名称长度应在1-255之间" })),
        )
            .into_response();
    }

    // TODO: 从请求上下文获取租户 ID 和用户 ID
    let tenant_id = "default_tenant";
    let created_by = "current_user";

    match DataSourceRepository::create(
        &*state.db,
        tenant_id,
        &req.name,
        req.description.as_deref(),
        &req.source_type,
        req.connection_config.clone(),
        created_by,
    )
    .await
    {
        Ok(ds) => {
            let config: serde_json::Value = ds.connection_config.into();
            Json(DataSourceResponse {
                id: ds.id,
                name: ds.name,
                description: ds.description,
                source_type: ds.source_type,
                connection_config: config,
                status: format!("{:?}", ds.status).to_lowercase(),
                last_sync_at: ds.last_sync_at.map(|t| t.to_rfc3339()),
                created_at: ds.created_at.to_rfc3339(),
                created_by: ds.created_by,
            })
            .into_response()
        }
        Err(e) => {
            tracing::error!("Failed to create datasource: {:?}", e);
            let error_msg = match e {
                insightflow_datasource_service::repositories::RepositoryError::NameAlreadyExists => {
                    "数据源名称已存在"
                }
                _ => "创建失败",
            };
            (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": error_msg })),
            )
                .into_response()
        }
    }
}

/// 获取数据源详情
pub async fn get_datasource(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    // TODO: 从请求上下文获取租户 ID
    let tenant_id = "default_tenant";

    match DataSourceRepository::find_by_id(&*state.db, &id, tenant_id).await {
        Ok(Some(ds)) => {
            let config: serde_json::Value = ds.connection_config.into();
            Json(DataSourceResponse {
                id: ds.id,
                name: ds.name,
                description: ds.description,
                source_type: ds.source_type,
                connection_config: config,
                status: format!("{:?}", ds.status).to_lowercase(),
                last_sync_at: ds.last_sync_at.map(|t| t.to_rfc3339()),
                created_at: ds.created_at.to_rfc3339(),
                created_by: ds.created_by,
            })
            .into_response()
        }
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "数据源不存在" })),
        )
            .into_response(),
        Err(e) => {
            tracing::error!("Failed to get datasource: {:?}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": "查询失败" })),
            )
                .into_response()
        }
    }
}

/// 更新数据源
pub async fn update_datasource(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateDataSourceRequest>,
) -> impl IntoResponse {
    // 简单验证
    if let Some(ref name) = req.name {
        if name.is_empty() || name.len() > 255 {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "error": "名称长度应在1-255之间" })),
            )
                .into_response();
        }
    }

    // TODO: 从请求上下文获取租户 ID
    let tenant_id = "default_tenant";

    // 处理 description 参数：Option<String> -> Option<Option<&str>>
    let description_param = req.description.as_ref().map(|d| Some(d.as_str()));

    match DataSourceRepository::update(
        &*state.db,
        &id,
        tenant_id,
        req.name.as_deref(),
        description_param,
        req.connection_config,
    )
    .await
    {
        Ok(ds) => {
            let config: serde_json::Value = ds.connection_config.into();
            Json(DataSourceResponse {
                id: ds.id,
                name: ds.name,
                description: ds.description,
                source_type: ds.source_type,
                connection_config: config,
                status: format!("{:?}", ds.status).to_lowercase(),
                last_sync_at: ds.last_sync_at.map(|t| t.to_rfc3339()),
                created_at: ds.created_at.to_rfc3339(),
                created_by: ds.created_by,
            })
            .into_response()
        }
        Err(e) => {
            tracing::error!("Failed to update datasource: {:?}", e);
            let (status, msg) = match e {
                insightflow_datasource_service::repositories::RepositoryError::NotFound => {
                    (StatusCode::NOT_FOUND, "数据源不存在")
                }
                insightflow_datasource_service::repositories::RepositoryError::NameAlreadyExists => {
                    (StatusCode::BAD_REQUEST, "数据源名称已存在")
                }
                _ => (StatusCode::INTERNAL_SERVER_ERROR, "更新失败"),
            };
            (status, Json(serde_json::json!({ "error": msg }))).into_response()
        }
    }
}

/// 删除数据源
pub async fn delete_datasource(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    // TODO: 从请求上下文获取租户 ID
    let tenant_id = "default_tenant";

    match DataSourceRepository::delete(&*state.db, &id, tenant_id).await {
        Ok(()) => Json(serde_json::json!({
            "message": "数据源已删除",
            "id": id
        }))
        .into_response(),
        Err(e) => {
            tracing::error!("Failed to delete datasource: {:?}", e);
            let (status, msg) = match e {
                insightflow_datasource_service::repositories::RepositoryError::NotFound => {
                    (StatusCode::NOT_FOUND, "数据源不存在")
                }
                _ => (StatusCode::INTERNAL_SERVER_ERROR, "删除失败"),
            };
            (status, Json(serde_json::json!({ "error": msg }))).into_response()
        }
    }
}

/// 测试新连接请求
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TestNewConnectionRequest {
    pub source_type: String,
    pub connection_config: serde_json::Value,
}

/// 测试新数据源连接（创建前）
pub async fn test_new_connection(
    Json(req): Json<TestNewConnectionRequest>,
) -> impl IntoResponse {
    let factory = ConnectorFactory::new();
    let start = Instant::now();

    // 创建连接器
    let connector = match factory.create(&req.source_type, &req.connection_config) {
        Ok(c) => c,
        Err(e) => {
            return Json(TestConnectionResponse {
                success: false,
                message: format!("创建连接器失败: {}", e),
                latency_ms: Some(start.elapsed().as_millis() as u64),
                server_version: None,
            })
            .into_response();
        }
    };

    // 测试连接
    match connector.test_connection().await {
        Ok(info) => {
            let latency = start.elapsed().as_millis() as u64;
            Json(TestConnectionResponse {
                success: true,
                message: "连接成功".to_string(),
                latency_ms: Some(latency),
                server_version: info.server_version,
            })
            .into_response()
        }
        Err(e) => {
            let latency = start.elapsed().as_millis() as u64;
            Json(TestConnectionResponse {
                success: false,
                message: format!("连接失败: {}", e),
                latency_ms: Some(latency),
                server_version: None,
            })
            .into_response()
        }
    }
}

/// 测试已存在数据源的连接
pub async fn test_connection(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    // TODO: 从请求上下文获取租户 ID
    let tenant_id = "default_tenant";

    // 获取数据源配置
    let ds = match DataSourceRepository::find_by_id(&*state.db, &id, tenant_id).await {
        Ok(Some(ds)) => ds,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({ "error": "数据源不存在" })),
            )
                .into_response();
        }
        Err(e) => {
            tracing::error!("Failed to get datasource: {:?}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": "查询失败" })),
            )
                .into_response();
        }
    };

    let factory = ConnectorFactory::new();
    let start = Instant::now();

    // 将 SeaORM Json 转换为 serde_json::Value
    let config: serde_json::Value = ds.connection_config.into();

    // 创建连接器
    let connector = match factory.create(&ds.source_type, &config) {
        Ok(c) => c,
        Err(e) => {
            // 更新状态为错误
            let _ =
                DataSourceRepository::update_status(&*state.db, &id, DataSourceStatus::Error, Some(&e.to_string()))
                    .await;

            return Json(TestConnectionResponse {
                success: false,
                message: format!("创建连接器失败: {}", e),
                latency_ms: Some(start.elapsed().as_millis() as u64),
                server_version: None,
            })
            .into_response();
        }
    };

    // 测试连接
    match connector.test_connection().await {
        Ok(info) => {
            let latency = start.elapsed().as_millis() as u64;
            // 更新状态为已连接
            let _ = DataSourceRepository::update_status(&*state.db, &id, DataSourceStatus::Connected, None).await;

            Json(TestConnectionResponse {
                success: true,
                message: "连接成功".to_string(),
                latency_ms: Some(latency),
                server_version: info.server_version,
            })
            .into_response()
        }
        Err(e) => {
            let latency = start.elapsed().as_millis() as u64;
            // 更新状态为错误
            let _ =
                DataSourceRepository::update_status(&*state.db, &id, DataSourceStatus::Error, Some(&e.to_string()))
                    .await;

            Json(TestConnectionResponse {
                success: false,
                message: format!("连接失败: {}", e),
                latency_ms: Some(latency),
                server_version: None,
            })
            .into_response()
        }
    }
}

/// 同步数据源元数据
pub async fn sync_metadata(
    State(_state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    // TODO: 实现真正的元数据同步
    // 1. 获取数据源配置
    // 2. 连接数据源
    // 3. 提取 schema、表、列信息
    // 4. 更新元数据存储

    Json(SyncResponse {
        status: "completed".to_string(),
        tables_synced: 0,
        columns_synced: 0,
        duration_ms: 0,
    })
}

/// 获取数据源 Schema（包含表和列信息）
/// 返回格式需要匹配前端 DataSourceSchema 类型
pub async fn get_schema(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    // TODO: 从请求上下文获取租户 ID
    let tenant_id = "default_tenant";

    // 1. 获取数据源配置
    let ds = match DataSourceRepository::find_by_id(&*state.db, &id, tenant_id).await {
        Ok(Some(ds)) => ds,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({ "error": "数据源不存在" })),
            )
                .into_response();
        }
        Err(e) => {
            tracing::error!("Failed to get datasource: {:?}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": "查询数据源失败" })),
            )
                .into_response();
        }
    };

    // 2. 创建连接器
    let factory = ConnectorFactory::new();
    let config: serde_json::Value = ds.connection_config.into();

    let connector = match factory.create(&ds.source_type, &config) {
        Ok(c) => c,
        Err(e) => {
            tracing::error!("Failed to create connector: {:?}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": format!("创建连接器失败: {}", e) })),
            )
                .into_response();
        }
    };

    // 3. 获取默认 schema（根据数据源类型不同）
    let default_schema = match ds.source_type.as_str() {
        "postgresql" | "postgres" => "public",
        "mysql" => {
            // MySQL 使用 database 名称作为 schema
            config.get("database").and_then(|d| d.as_str()).unwrap_or("mysql")
        }
        "sqlserver" | "mssql" => "dbo",
        "oracle" => config.get("username").and_then(|u| u.as_str()).unwrap_or("SYSTEM"),
        // 文件类型数据源使用 "default" schema
        "file" | "csv" | "tsv" | "parquet" | "excel" | "json" => "default",
        _ => "public",
    };

    // 4. 获取表列表
    let tables = match connector.get_tables(default_schema).await {
        Ok(tables) => tables,
        Err(e) => {
            tracing::error!("Failed to get tables: {:?}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": format!("获取表列表失败: {}", e) })),
            )
                .into_response();
        }
    };

    // 5. 获取每个表的列信息
    let mut result_tables = Vec::new();
    for table in tables {
        let columns = match connector.get_columns(&table.schema, &table.name).await {
            Ok(cols) => cols
                .into_iter()
                .map(|col| {
                    serde_json::json!({
                        "name": col.name,
                        "dataType": col.data_type,
                        "nullable": col.nullable,
                        "isPrimaryKey": col.is_primary_key,
                        "isForeignKey": col.is_foreign_key,
                        "defaultValue": col.default_value,
                        "comment": col.comment
                    })
                })
                .collect::<Vec<_>>(),
            Err(e) => {
                tracing::warn!("Failed to get columns for table {}.{}: {:?}", table.schema, table.name, e);
                vec![] // 获取列失败时返回空数组，继续处理其他表
            }
        };

        result_tables.push(serde_json::json!({
            "name": table.name,
            "schema": table.schema,
            "type": table.table_type,
            "rowCount": table.row_count,
            "columns": columns
        }));
    }

    Json(serde_json::json!({ "tables": result_tables })).into_response()
}

/// 预览数据
pub async fn preview_data(
    State(_state): State<AppState>,
    Path(id): Path<String>,
    Query(params): Query<PreviewDataQuery>,
) -> impl IntoResponse {
    let table = params.table.unwrap_or_default();
    let limit = params.limit.unwrap_or(100);

    // TODO: 从数据库获取数据源配置，然后执行预览查询
    Json(serde_json::json!({
        "dataSourceId": id,
        "table": table,
        "columns": [],
        "rows": [],
        "rowCount": 0,
        "limit": limit
    }))
}

/// 获取表列表
pub async fn list_tables(
    State(_state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    // TODO: 从数据库获取数据源配置，然后查询表列表
    let _id = id; // 标记为使用
    Json::<Vec<String>>(vec![])
}

/// 获取表的列信息
pub async fn list_columns(
    State(_state): State<AppState>,
    Path((id, table)): Path<(String, String)>,
) -> impl IntoResponse {
    // TODO: 从数据库获取数据源配置，然后查询列信息
    let _id = id;
    let _table = table;
    Json::<Vec<serde_json::Value>>(vec![])
}

/// 健康检查
pub async fn health_check(
    State(_state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    // TODO: 从数据库获取数据源配置，然后执行健康检查
    let _id = id;
    Json(serde_json::json!({
        "healthy": true,
        "latencyMs": 25,
        "message": "数据源健康"
    }))
}
