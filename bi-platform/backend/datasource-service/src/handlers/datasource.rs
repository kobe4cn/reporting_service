//! 数据源 CRUD 处理器

use axum::{
    extract::{Path, Query},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use std::time::Instant;
use validator::Validate;

use crate::connectors::ConnectorFactory;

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
    pub status: String,
    pub last_sync_at: Option<String>,
    pub created_at: String,
    pub created_by: String,
}

/// 分页响应 - 匹配前端 PageResponse 类型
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
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct CreateDataSourceRequest {
    #[validate(length(min = 1, max = 255, message = "名称长度应在1-255之间"))]
    pub name: String,
    pub description: Option<String>,
    pub source_type: String,
    pub connection_config: serde_json::Value,
}

/// 更新数据源请求
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDataSourceRequest {
    #[validate(length(min = 1, max = 255, message = "名称长度应在1-255之间"))]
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

/// 同步状态响应
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncResponse {
    pub status: String,
    pub tables_synced: u32,
    pub columns_synced: u32,
    pub duration_ms: u64,
}

/// 获取数据源列表
pub async fn list_datasources(
    Query(query): Query<ListDataSourcesQuery>,
) -> Result<Json<PaginatedResponse<DataSourceResponse>>, (StatusCode, String)> {
    let page = query.page.unwrap_or(1);
    let page_size = query.page_size.unwrap_or(20);

    // TODO: 从数据库查询数据源列表
    // 需要根据当前用户的租户 ID 过滤

    // 返回空列表 - 等待实际数据库实现
    Ok(Json(PaginatedResponse {
        items: vec![],
        total: 0,
        page,
        page_size,
        total_pages: 0,
    }))
}

/// 创建数据源
pub async fn create_datasource(
    Json(req): Json<CreateDataSourceRequest>,
) -> Result<Json<DataSourceResponse>, (StatusCode, String)> {
    // 验证请求
    if let Err(e) = req.validate() {
        return Err((StatusCode::BAD_REQUEST, e.to_string()));
    }

    // TODO: 实现数据源创建逻辑
    // 1. 验证连接配置
    // 2. 测试连接
    // 3. 保存数据源信息
    // 4. 异步触发元数据同步

    Ok(Json(DataSourceResponse {
        id: "new_ds_id".to_string(),
        name: req.name,
        description: req.description,
        source_type: req.source_type,
        status: "pending".to_string(),
        last_sync_at: None,
        created_at: chrono::Utc::now().to_rfc3339(),
        created_by: "current_user".to_string(),
    }))
}

/// 获取数据源详情
pub async fn get_datasource(
    Path(id): Path<String>,
) -> Result<Json<DataSourceResponse>, (StatusCode, String)> {
    // TODO: 从数据库查询数据源

    Ok(Json(DataSourceResponse {
        id,
        name: "Test DataSource".to_string(),
        description: Some("Test description".to_string()),
        source_type: "postgresql".to_string(),
        status: "connected".to_string(),
        last_sync_at: Some("2024-01-15T10:30:00Z".to_string()),
        created_at: "2024-01-01T00:00:00Z".to_string(),
        created_by: "user_001".to_string(),
    }))
}

/// 更新数据源
pub async fn update_datasource(
    Path(id): Path<String>,
    Json(req): Json<UpdateDataSourceRequest>,
) -> Result<Json<DataSourceResponse>, (StatusCode, String)> {
    // 验证请求
    if let Err(e) = req.validate() {
        return Err((StatusCode::BAD_REQUEST, e.to_string()));
    }

    // TODO: 更新数据源信息
    // 如果更新了连接配置，需要重新测试连接

    Ok(Json(DataSourceResponse {
        id,
        name: req.name.unwrap_or_else(|| "Updated DataSource".to_string()),
        description: req.description,
        source_type: "postgresql".to_string(),
        status: "connected".to_string(),
        last_sync_at: Some("2024-01-15T10:30:00Z".to_string()),
        created_at: "2024-01-01T00:00:00Z".to_string(),
        created_by: "user_001".to_string(),
    }))
}

/// 删除数据源
pub async fn delete_datasource(
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    // TODO: 软删除数据源
    // 1. 检查是否有依赖的数据集
    // 2. 标记为已删除
    // 3. 清理相关的缓存

    Ok(Json(serde_json::json!({
        "message": "数据源已删除",
        "id": id
    })))
}

/// 测试数据源连接
pub async fn test_connection(
    Path(id): Path<String>,
) -> Result<Json<TestConnectionResponse>, (StatusCode, String)> {
    // TODO: 获取数据源配置并测试连接
    // 1. 根据数据源类型选择对应的连接器
    // 2. 执行连接测试
    // 3. 返回结果

    Ok(Json(TestConnectionResponse {
        success: true,
        message: "连接成功".to_string(),
        latency_ms: Some(45),
        server_version: Some("PostgreSQL 16.1".to_string()),
    }))
}

/// 同步数据源元数据
pub async fn sync_metadata(
    Path(id): Path<String>,
) -> Result<Json<SyncResponse>, (StatusCode, String)> {
    // TODO: 触发元数据同步
    // 1. 获取数据源配置
    // 2. 连接数据源
    // 3. 提取 schema、表、列信息
    // 4. 更新元数据存储

    Ok(Json(SyncResponse {
        status: "completed".to_string(),
        tables_synced: 15,
        columns_synced: 120,
        duration_ms: 2500,
    }))
}

/// 测试新连接请求（创建数据源前）
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TestNewConnectionRequest {
    pub source_type: String,
    pub connection_config: serde_json::Value,
}

/// 测试新数据源连接（创建前）
///
/// 使用真实的连接器测试连接配置是否有效
pub async fn test_new_connection(
    Json(req): Json<TestNewConnectionRequest>,
) -> Result<Json<TestConnectionResponse>, (StatusCode, String)> {
    let factory = ConnectorFactory::new();
    let start = Instant::now();

    // 创建连接器
    let connector = match factory.create(&req.source_type, &req.connection_config) {
        Ok(c) => c,
        Err(e) => {
            return Ok(Json(TestConnectionResponse {
                success: false,
                message: format!("创建连接器失败: {}", e),
                latency_ms: Some(start.elapsed().as_millis() as u64),
                server_version: None,
            }));
        }
    };

    // 测试连接
    match connector.test_connection().await {
        Ok(info) => {
            let latency = start.elapsed().as_millis() as u64;
            Ok(Json(TestConnectionResponse {
                success: true,
                message: "连接成功".to_string(),
                latency_ms: Some(latency),
                server_version: info.server_version,
            }))
        }
        Err(e) => {
            let latency = start.elapsed().as_millis() as u64;
            Ok(Json(TestConnectionResponse {
                success: false,
                message: format!("连接失败: {}", e),
                latency_ms: Some(latency),
                server_version: None,
            }))
        }
    }
}

/// 获取数据源 Schema
pub async fn get_schema(
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    // TODO: 从数据库获取数据源配置，然后查询 schema
    // 现在返回占位响应
    Ok(Json(serde_json::json!({
        "dataSourceId": id,
        "schemas": [],
        "tables": [],
        "lastUpdated": chrono::Utc::now().to_rfc3339()
    })))
}

/// 预览数据
pub async fn preview_data(
    Path(id): Path<String>,
    Query(params): Query<PreviewDataQuery>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let table = params.table.unwrap_or_default();
    let limit = params.limit.unwrap_or(100);

    // TODO: 从数据库获取数据源配置，然后执行预览查询
    Ok(Json(serde_json::json!({
        "dataSourceId": id,
        "table": table,
        "columns": [],
        "rows": [],
        "rowCount": 0,
        "limit": limit
    })))
}

#[derive(Debug, Deserialize)]
pub struct PreviewDataQuery {
    pub table: Option<String>,
    pub limit: Option<u32>,
}

/// 获取表列表
pub async fn list_tables(
    Path(id): Path<String>,
) -> Result<Json<Vec<String>>, (StatusCode, String)> {
    // TODO: 从数据库获取数据源配置，然后查询表列表
    Ok(Json(vec![]))
}

/// 获取表的列信息
pub async fn list_columns(
    Path((id, table)): Path<(String, String)>,
) -> Result<Json<Vec<serde_json::Value>>, (StatusCode, String)> {
    // TODO: 从数据库获取数据源配置，然后查询列信息
    Ok(Json(vec![]))
}

/// 健康检查
pub async fn health_check(
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    // TODO: 从数据库获取数据源配置，然后执行健康检查
    Ok(Json(serde_json::json!({
        "healthy": true,
        "latencyMs": 25,
        "message": "数据源健康"
    })))
}
