//! 数据集 HTTP 处理器
//!
//! 实现数据集的 CRUD 操作，直接与数据库交互。

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use chrono::Utc;
use sea_orm::{
    entity::prelude::*, ActiveValue, Condition, EntityTrait, Order, PaginatorTrait, QueryFilter,
    QueryOrder, QuerySelect,
};
use serde::{Deserialize, Serialize};
use tracing::{error, info, warn};
use uuid::Uuid;

use crate::AppState;
use insightflow_datasource_service::{
    connectors::ConnectorFactory,
    repositories::DataSourceRepository,
};

// ============================================================================
// Entity 定义
// ============================================================================

pub mod dataset_entity {
    use sea_orm::entity::prelude::*;
    use serde::{Deserialize, Serialize};

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "datasets", schema_name = "modeling")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: Uuid,
        pub tenant_id: Uuid,
        #[sea_orm(nullable)]
        pub datasource_id: Option<String>,
        pub name: String,
        pub slug: String,
        #[sea_orm(nullable)]
        pub description: Option<String>,
        #[sea_orm(column_type = "JsonBinary", nullable)]
        pub connection_config: Option<serde_json::Value>,
        #[sea_orm(nullable)]
        pub table_name: Option<String>,
        #[sea_orm(column_type = "JsonBinary")]
        pub fields: serde_json::Value,
        #[sea_orm(column_type = "JsonBinary")]
        pub relationships: serde_json::Value,
        #[sea_orm(column_type = "JsonBinary")]
        pub metrics: serde_json::Value,
        pub status: String,
        #[sea_orm(nullable)]
        pub owner_id: Option<Uuid>,
        #[sea_orm(nullable)]
        pub row_count_estimate: Option<i32>,
        #[sea_orm(nullable)]
        pub last_synced_at: Option<DateTimeUtc>,
        pub created_at: DateTimeUtc,
        pub updated_at: DateTimeUtc,
        #[sea_orm(nullable)]
        pub created_by: Option<Uuid>,
        #[sea_orm(nullable)]
        pub updated_by: Option<Uuid>,
        // 发布相关字段
        #[sea_orm(default_value = false)]
        pub is_published: bool,
        #[sea_orm(nullable)]
        pub published_at: Option<DateTimeUtc>,
        #[sea_orm(nullable)]
        pub published_by: Option<Uuid>,
        #[sea_orm(default_value = 1)]
        pub current_version: i32,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

use dataset_entity::Entity as DatasetEntity;

// 数据集版本实体
pub mod dataset_version_entity {
    use sea_orm::entity::prelude::*;
    use serde::{Deserialize, Serialize};

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "dataset_versions", schema_name = "modeling")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: Uuid,
        pub dataset_id: Uuid,
        pub version: i32,
        #[sea_orm(column_type = "JsonBinary")]
        pub schema_snapshot: serde_json::Value,
        #[sea_orm(nullable)]
        pub change_summary: Option<String>,
        #[sea_orm(nullable)]
        pub created_by: Option<Uuid>,
        pub created_at: DateTimeUtc,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

use dataset_version_entity::Entity as DatasetVersionEntity;

// ============================================================================
// 请求/响应类型
// ============================================================================

/// 创建数据集请求
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateDatasetRequest {
    pub name: String,
    pub description: Option<String>,
    pub datasource_id: String,
    pub tables: Vec<CreateTableConfig>,
}

/// 表配置
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTableConfig {
    pub source_table: String,
    pub alias: Option<String>,
    pub fields: Option<Vec<CreateFieldConfig>>,
}

/// 字段配置
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateFieldConfig {
    pub source_column: String,
    pub display_name: Option<String>,
    pub field_type: Option<String>,
    pub hidden: Option<bool>,
}

/// 数据集列表查询参数
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListDatasetsQuery {
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub datasource_id: Option<String>,
    pub status: Option<String>,
    pub search: Option<String>,
}

/// Schema 配置更新请求
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSchemaConfig {
    pub tables: Option<Vec<serde_json::Value>>,
    pub relationships: Option<Vec<serde_json::Value>>,
    pub calculated_fields: Option<Vec<serde_json::Value>>,
    pub hierarchies: Option<Vec<serde_json::Value>>,
}

/// 更新数据集请求
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDatasetRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub status: Option<String>,
    pub schema_config: Option<UpdateSchemaConfig>,
}

/// 数据集响应
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DatasetResponse {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub datasource_id: Option<String>,
    pub schema_config: SchemaConfig,
    pub status: String,
    pub tags: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
    pub created_by: Option<String>,
    pub updated_by: Option<String>,
    // 发布状态
    pub is_published: bool,
    pub published_at: Option<String>,
    pub published_by: Option<String>,
    pub current_version: i32,
}

/// Schema 配置
#[derive(Debug, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SchemaConfig {
    pub tables: Vec<TableConfigResponse>,
    pub relationships: Vec<serde_json::Value>,
    pub calculated_fields: Vec<serde_json::Value>,
    pub hierarchies: Vec<serde_json::Value>,
}

/// 表配置响应
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TableConfigResponse {
    pub id: String,
    pub name: String,
    pub source_table: String,
    pub alias: String,
    pub fields: Vec<FieldConfigResponse>,
}

/// 字段配置响应
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FieldConfigResponse {
    pub id: String,
    pub name: String,
    pub source_column: String,
    pub display_name: String,
    pub data_type: String,
    pub field_type: String,
    pub hidden: bool,
    pub sort_order: usize,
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

/// 数据集列表项
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DatasetListItem {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub datasource_id: Option<String>,
    pub status: String,
    pub field_count: usize,
    pub created_at: String,
    pub updated_at: String,
}

// ============================================================================
// 工具函数
// ============================================================================

/// 从请求头获取租户 ID
fn get_tenant_id(headers: &axum::http::HeaderMap) -> Option<Uuid> {
    headers
        .get("x-tenant-id")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| Uuid::parse_str(s).ok())
}

/// 从请求头获取用户 ID
fn get_user_id(headers: &axum::http::HeaderMap) -> Option<Uuid> {
    headers
        .get("x-user-id")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| Uuid::parse_str(s).ok())
}

/// 生成 slug
fn generate_slug(name: &str) -> String {
    let slug = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '_' })
        .collect::<String>();
    format!("{}_{}", slug, &Uuid::new_v4().to_string()[..8])
}

/// 将数据库模型转换为响应
fn model_to_response(model: &dataset_entity::Model) -> DatasetResponse {
    let relationships: Vec<serde_json::Value> =
        serde_json::from_value(model.relationships.clone()).unwrap_or_default();

    // 优先从 connection_config 读取完整的多表配置
    let tables: Vec<TableConfigResponse> = if let Some(ref config) = model.connection_config {
        if let Some(tables_json) = config.get("tables") {
            // 新格式：从 connection_config.tables 读取完整表配置
            if let Ok(stored_tables) = serde_json::from_value::<Vec<serde_json::Value>>(tables_json.clone()) {
                stored_tables
                    .iter()
                    .map(|t| {
                        let table_id = t.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
                        let table_name = t.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
                        let source_table = t.get("sourceTable").or_else(|| t.get("source_table"))
                            .and_then(|v| v.as_str()).unwrap_or(&table_name).to_string();
                        let alias = t.get("alias").and_then(|v| v.as_str()).unwrap_or(&table_name).to_string();

                        let fields: Vec<FieldConfigResponse> = t.get("fields")
                            .and_then(|f| f.as_array())
                            .map(|arr| {
                                arr.iter().enumerate().map(|(idx, f)| {
                                    let name = f.get("name").or_else(|| f.get("sourceColumn"))
                                        .and_then(|v| v.as_str()).unwrap_or("unknown").to_string();
                                    let source_column = f.get("sourceColumn").or_else(|| f.get("source_column"))
                                        .and_then(|v| v.as_str()).unwrap_or(&name).to_string();
                                    let display_name = f.get("displayName").or_else(|| f.get("display_name"))
                                        .and_then(|v| v.as_str()).unwrap_or(&name).to_string();
                                    let data_type = f.get("dataType").or_else(|| f.get("data_type"))
                                        .and_then(|v| v.as_str()).unwrap_or("string").to_string();
                                    let field_type = f.get("fieldType").or_else(|| f.get("field_type"))
                                        .and_then(|v| v.as_str()).unwrap_or("dimension").to_string();
                                    let hidden = f.get("hidden").and_then(|v| v.as_bool()).unwrap_or(false);

                                    FieldConfigResponse {
                                        id: f.get("id").and_then(|v| v.as_str())
                                            .map(|s| s.to_string())
                                            .unwrap_or_else(|| format!("field-{}-{}", table_id, idx)),
                                        name: name.clone(),
                                        source_column,
                                        display_name,
                                        data_type,
                                        field_type,
                                        hidden,
                                        sort_order: idx,
                                    }
                                }).collect()
                            })
                            .unwrap_or_default();

                        TableConfigResponse {
                            id: if table_id.is_empty() { format!("table-{}", uuid::Uuid::new_v4().to_string()[..8].to_string()) } else { table_id },
                            name: table_name.clone(),
                            source_table,
                            alias,
                            fields,
                        }
                    })
                    .collect()
            } else {
                vec![]
            }
        } else {
            vec![]
        }
    } else {
        // 兼容旧格式：从 fields + table_name 构建单表配置
        let fields: Vec<serde_json::Value> =
            serde_json::from_value(model.fields.clone()).unwrap_or_default();

        if let Some(table_name) = &model.table_name {
            vec![TableConfigResponse {
                id: format!("table-{}", &model.id.to_string()[..8]),
                name: table_name.clone(),
                source_table: table_name.clone(),
                alias: table_name.clone(),
                fields: fields
                    .iter()
                    .enumerate()
                    .map(|(idx, f)| {
                        let name = f.get("name").and_then(|v| v.as_str()).unwrap_or("unknown");
                        let display_name = f.get("display_name").or_else(|| f.get("displayName"))
                            .and_then(|v| v.as_str()).unwrap_or(name);
                        let data_type = f.get("data_type").or_else(|| f.get("dataType"))
                            .and_then(|v| v.as_str()).unwrap_or("string");
                        let field_type = if f.get("is_measure").or_else(|| f.get("isMeasure"))
                            .and_then(|v| v.as_bool()).unwrap_or(false) { "measure" } else { "dimension" };
                        let hidden = f.get("hidden").and_then(|v| v.as_bool()).unwrap_or(false);

                        FieldConfigResponse {
                            id: f.get("id").and_then(|v| v.as_str())
                                .map(|s| s.to_string())
                                .unwrap_or_else(|| format!("field-{}", idx)),
                            name: name.to_string(),
                            source_column: name.to_string(),
                            display_name: display_name.to_string(),
                            data_type: data_type.to_string(),
                            field_type: field_type.to_string(),
                            hidden,
                            sort_order: idx,
                        }
                    })
                    .collect(),
            }]
        } else {
            vec![]
        }
    };

    // 从 metrics 字段读取计算字段（复用此字段存储 calculatedFields）
    let calculated_fields: Vec<serde_json::Value> =
        serde_json::from_value(model.metrics.clone()).unwrap_or_default();

    DatasetResponse {
        id: model.id.to_string(),
        name: model.name.clone(),
        description: model.description.clone(),
        datasource_id: model.datasource_id.clone(),
        schema_config: SchemaConfig {
            tables,
            relationships,
            calculated_fields,
            hierarchies: vec![],
        },
        status: model.status.clone(),
        tags: vec![],
        created_at: model.created_at.to_rfc3339(),
        updated_at: model.updated_at.to_rfc3339(),
        created_by: model.created_by.map(|u| u.to_string()),
        updated_by: model.updated_by.map(|u| u.to_string()),
        is_published: model.is_published,
        published_at: model.published_at.map(|dt| dt.to_rfc3339()),
        published_by: model.published_by.map(|u| u.to_string()),
        current_version: model.current_version,
    }
}

// ============================================================================
// HTTP 处理器
// ============================================================================

/// 获取数据集列表
///
/// GET /api/v1/datasets
pub async fn list_datasets(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    Query(query): Query<ListDatasetsQuery>,
) -> impl IntoResponse {
    let tenant_id = match get_tenant_id(&headers) {
        Some(id) => id,
        None => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Missing tenant ID"
                })),
            )
                .into_response();
        }
    };

    let page = query.page.unwrap_or(1).max(1);
    let page_size = query.page_size.unwrap_or(20).min(100);
    let offset = ((page - 1) * page_size) as u64;

    // 构建查询条件
    let mut condition = Condition::all().add(dataset_entity::Column::TenantId.eq(tenant_id));

    if let Some(ref datasource_id) = query.datasource_id {
        condition = condition.add(dataset_entity::Column::DatasourceId.eq(datasource_id.clone()));
    }

    if let Some(ref status) = query.status {
        condition = condition.add(dataset_entity::Column::Status.eq(status.clone()));
    }

    if let Some(ref search) = query.search {
        let search_pattern = format!("%{}%", search);
        condition = condition.add(dataset_entity::Column::Name.like(&search_pattern));
    }

    // 查询总数
    let total = match DatasetEntity::find()
        .filter(condition.clone())
        .count(&*state.db)
        .await
    {
        Ok(count) => count,
        Err(e) => {
            error!(error = %e, "Failed to count datasets");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "error": "Database error"
                })),
            )
                .into_response();
        }
    };

    // 查询数据
    let datasets = match DatasetEntity::find()
        .filter(condition)
        .order_by(dataset_entity::Column::UpdatedAt, Order::Desc)
        .offset(offset)
        .limit(page_size as u64)
        .all(&*state.db)
        .await
    {
        Ok(items) => items,
        Err(e) => {
            error!(error = %e, "Failed to list datasets");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "error": "Database error"
                })),
            )
                .into_response();
        }
    };

    // 转换为列表项
    let items: Vec<DatasetListItem> = datasets
        .iter()
        .map(|m| {
            let fields: Vec<serde_json::Value> =
                serde_json::from_value(m.fields.clone()).unwrap_or_default();
            DatasetListItem {
                id: m.id.to_string(),
                name: m.name.clone(),
                description: m.description.clone(),
                datasource_id: m.datasource_id.clone(),
                status: m.status.clone(),
                field_count: fields.len(),
                created_at: m.created_at.to_rfc3339(),
                updated_at: m.updated_at.to_rfc3339(),
            }
        })
        .collect();

    let total_pages = ((total as f64) / (page_size as f64)).ceil() as u32;

    Json(PaginatedResponse {
        items,
        total,
        page,
        page_size,
        total_pages,
    })
    .into_response()
}

/// 创建数据集
///
/// POST /api/v1/datasets
pub async fn create_dataset(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    Json(req): Json<CreateDatasetRequest>,
) -> impl IntoResponse {
    let tenant_id = match get_tenant_id(&headers) {
        Some(id) => id,
        None => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Missing tenant ID"
                })),
            )
                .into_response();
        }
    };

    let user_id = get_user_id(&headers);

    // 验证名称
    if req.name.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "error": "Dataset name is required"
            })),
        )
            .into_response();
    }

    // 构建完整的多表配置（保存到 connection_config）
    let tables_config: Vec<serde_json::Value> = req.tables.iter().map(|table| {
        let table_id = format!("table-{}", &Uuid::new_v4().to_string()[..8]);
        let fields: Vec<serde_json::Value> = table.fields.as_ref()
            .map(|fields| {
                fields.iter().enumerate().map(|(idx, field)| {
                    serde_json::json!({
                        "id": format!("field-{}-{}", &table_id[6..], idx),
                        "name": field.source_column,
                        "sourceColumn": field.source_column,
                        "displayName": field.display_name.clone().unwrap_or_else(|| field.source_column.clone()),
                        "dataType": "string",
                        "fieldType": field.field_type.clone().unwrap_or_else(|| "dimension".to_string()),
                        "hidden": field.hidden.unwrap_or(false),
                        "sortOrder": idx
                    })
                }).collect()
            })
            .unwrap_or_default();

        serde_json::json!({
            "id": table_id,
            "name": table.alias.clone().unwrap_or_else(|| table.source_table.clone()),
            "sourceTable": table.source_table,
            "alias": table.alias.clone().unwrap_or_else(|| table.source_table.clone()),
            "fields": fields
        })
    }).collect();

    // connection_config 存储完整的表配置
    let connection_config = serde_json::json!({
        "tables": tables_config
    });

    // 兼容旧格式：也保存到 fields 和 table_name（用于旧代码兼容）
    let mut all_fields: Vec<serde_json::Value> = vec![];
    let table_name = req.tables.first().map(|t| t.source_table.clone());

    for table in &req.tables {
        if let Some(fields) = &table.fields {
            for (idx, field) in fields.iter().enumerate() {
                all_fields.push(serde_json::json!({
                    "id": format!("field-{}", Uuid::new_v4().to_string()[..8].to_string()),
                    "name": field.source_column,
                    "slug": field.source_column.to_lowercase().replace(" ", "_"),
                    "display_name": field.display_name.clone().unwrap_or_else(|| field.source_column.clone()),
                    "data_type": "string",
                    "is_dimension": field.field_type.as_ref().map(|t| t == "dimension").unwrap_or(true),
                    "is_measure": field.field_type.as_ref().map(|t| t == "measure").unwrap_or(false),
                    "hidden": field.hidden.unwrap_or(false),
                    "sort_order": idx
                }));
            }
        }
    }

    let now = Utc::now();
    let dataset_id = Uuid::new_v4();
    let slug = generate_slug(&req.name);

    // 创建数据集记录
    let active_model = dataset_entity::ActiveModel {
        id: ActiveValue::Set(dataset_id),
        tenant_id: ActiveValue::Set(tenant_id),
        datasource_id: ActiveValue::Set(Some(req.datasource_id.clone())),
        name: ActiveValue::Set(req.name.clone()),
        slug: ActiveValue::Set(slug),
        description: ActiveValue::Set(req.description.clone()),
        connection_config: ActiveValue::Set(Some(connection_config)),
        table_name: ActiveValue::Set(table_name),
        fields: ActiveValue::Set(serde_json::to_value(&all_fields).unwrap_or_default()),
        relationships: ActiveValue::Set(serde_json::json!([])),
        metrics: ActiveValue::Set(serde_json::json!([])),
        status: ActiveValue::Set("active".to_string()),
        owner_id: ActiveValue::Set(user_id),
        row_count_estimate: ActiveValue::Set(None),
        last_synced_at: ActiveValue::Set(None),
        created_at: ActiveValue::Set(now),
        updated_at: ActiveValue::Set(now),
        created_by: ActiveValue::Set(user_id),
        updated_by: ActiveValue::Set(user_id),
        is_published: ActiveValue::Set(false),
        published_at: ActiveValue::Set(None),
        published_by: ActiveValue::Set(None),
        current_version: ActiveValue::Set(1),
    };

    // 插入数据库
    match DatasetEntity::insert(active_model).exec(&*state.db).await {
        Ok(_) => {
            info!(dataset_id = %dataset_id, name = %req.name, "Dataset created");

            // 查询刚创建的数据集以返回完整信息
            match DatasetEntity::find_by_id(dataset_id).one(&*state.db).await {
                Ok(Some(model)) => {
                    let response = model_to_response(&model);
                    (StatusCode::CREATED, Json(response)).into_response()
                }
                Ok(None) => (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(serde_json::json!({
                        "error": "Dataset created but not found"
                    })),
                )
                    .into_response(),
                Err(e) => {
                    error!(error = %e, "Failed to fetch created dataset");
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(serde_json::json!({
                            "error": "Database error"
                        })),
                    )
                        .into_response()
                }
            }
        }
        Err(e) => {
            error!(error = %e, "Failed to create dataset");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "error": format!("Failed to create dataset: {}", e)
                })),
            )
                .into_response()
        }
    }
}

/// 获取数据集详情
///
/// GET /api/v1/datasets/:id
pub async fn get_dataset(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let tenant_id = match get_tenant_id(&headers) {
        Some(id) => id,
        None => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Missing tenant ID"
                })),
            )
                .into_response();
        }
    };

    let dataset_id = match Uuid::parse_str(&id) {
        Ok(id) => id,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Invalid dataset ID"
                })),
            )
                .into_response();
        }
    };

    match DatasetEntity::find()
        .filter(dataset_entity::Column::Id.eq(dataset_id))
        .filter(dataset_entity::Column::TenantId.eq(tenant_id))
        .one(&*state.db)
        .await
    {
        Ok(Some(model)) => Json(model_to_response(&model)).into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({
                "error": "Dataset not found"
            })),
        )
            .into_response(),
        Err(e) => {
            error!(error = %e, "Failed to get dataset");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "error": "Database error"
                })),
            )
                .into_response()
        }
    }
}

/// 更新数据集
///
/// PUT /api/v1/datasets/:id
pub async fn update_dataset(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    Path(id): Path<String>,
    Json(req): Json<UpdateDatasetRequest>,
) -> impl IntoResponse {
    let tenant_id = match get_tenant_id(&headers) {
        Some(id) => id,
        None => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Missing tenant ID"
                })),
            )
                .into_response();
        }
    };

    let user_id = get_user_id(&headers);

    let dataset_id = match Uuid::parse_str(&id) {
        Ok(id) => id,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Invalid dataset ID"
                })),
            )
                .into_response();
        }
    };

    // 查找现有数据集
    let existing = match DatasetEntity::find()
        .filter(dataset_entity::Column::Id.eq(dataset_id))
        .filter(dataset_entity::Column::TenantId.eq(tenant_id))
        .one(&*state.db)
        .await
    {
        Ok(Some(model)) => model,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({
                    "error": "Dataset not found"
                })),
            )
                .into_response();
        }
        Err(e) => {
            error!(error = %e, "Failed to find dataset");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "error": "Database error"
                })),
            )
                .into_response();
        }
    };

    // 构建更新模型
    let mut active_model: dataset_entity::ActiveModel = existing.clone().into();
    active_model.updated_at = ActiveValue::Set(Utc::now());
    active_model.updated_by = ActiveValue::Set(user_id);

    if let Some(name) = req.name {
        active_model.name = ActiveValue::Set(name);
    }
    if let Some(description) = req.description {
        active_model.description = ActiveValue::Set(Some(description));
    }
    if let Some(status) = req.status {
        active_model.status = ActiveValue::Set(status);
    }

    // 处理 schemaConfig 更新（包括 tables, relationships 等）
    if let Some(ref schema_config) = req.schema_config {
        // 更新 relationships
        if let Some(ref relationships) = schema_config.relationships {
            active_model.relationships = ActiveValue::Set(serde_json::to_value(relationships).unwrap_or_default());
            info!(dataset_id = %id, relationship_count = relationships.len(), "Updating relationships");
        }

        // 更新 tables（保存到 connection_config）
        if let Some(ref tables) = schema_config.tables {
            // 读取现有的 connection_config 或创建新的
            let mut connection_config = existing.connection_config
                .clone()
                .unwrap_or_else(|| serde_json::json!({}));

            // 更新 tables 字段
            if let Some(obj) = connection_config.as_object_mut() {
                obj.insert("tables".to_string(), serde_json::to_value(tables).unwrap_or_default());
            }

            active_model.connection_config = ActiveValue::Set(Some(connection_config));
            info!(dataset_id = %id, table_count = tables.len(), "Updating tables in connection_config");
        }

        // 更新 calculated_fields（保存到 metrics 字段，复用现有字段）
        if let Some(ref calculated_fields) = schema_config.calculated_fields {
            active_model.metrics = ActiveValue::Set(serde_json::to_value(calculated_fields).unwrap_or_default());
        }
    }

    // 执行更新
    match active_model.update(&*state.db).await {
        Ok(model) => {
            info!(dataset_id = %id, "Dataset updated");
            Json(model_to_response(&model)).into_response()
        }
        Err(e) => {
            error!(error = %e, "Failed to update dataset");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "error": "Database error"
                })),
            )
                .into_response()
        }
    }
}

// ============================================================================
// 计算字段相关请求/响应类型
// ============================================================================

/// 验证计算字段表达式请求
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidateExpressionRequest {
    pub expression: String,
}

/// 验证计算字段表达式响应
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidateExpressionResponse {
    pub valid: bool,
    pub errors: Vec<String>,
    pub inferred_type: Option<String>,
    pub referenced_fields: Vec<String>,
}

/// 预览计算字段请求
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewCalculatedFieldRequest {
    pub expression: String,
    pub limit: Option<u32>,
    /// 分组字段列表，用于 GROUP BY 子句
    #[serde(default)]
    pub group_by: Vec<String>,
    /// 排序配置，用于 ORDER BY 子句
    #[serde(default)]
    pub order_by: Vec<OrderByField>,
}

/// 排序字段配置
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderByField {
    /// 排序字段名，可以是分组字段或 "calculated_result" 表示计算结果
    pub field: String,
    /// 排序方向：asc 或 desc
    #[serde(default = "default_order_direction")]
    pub direction: String,
}

fn default_order_direction() -> String {
    "desc".to_string()
}

/// 预览计算字段响应
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewCalculatedFieldResponse {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<serde_json::Value>>,
    pub total: u32,
}

// ============================================================================
// 计算字段表达式解析
// ============================================================================

/// 支持的聚合函数
const AGGREGATE_FUNCTIONS: &[&str] = &[
    "SUM", "AVG", "COUNT", "MIN", "MAX", "STDEV", "VAR", "MEDIAN",
    "COUNTD", "FIRST", "LAST",
];

/// 支持的数学函数
const MATH_FUNCTIONS: &[&str] = &[
    "ABS", "CEIL", "CEILING", "FLOOR", "ROUND", "SQRT", "POWER", "POW",
    "LOG", "LOG10", "LN", "EXP", "MOD", "SIGN", "TRUNCATE", "TRUNC",
];

/// 支持的字符串函数
const STRING_FUNCTIONS: &[&str] = &[
    "CONCAT", "UPPER", "LOWER", "TRIM", "LTRIM", "RTRIM", "LENGTH", "LEN",
    "LEFT", "RIGHT", "SUBSTRING", "SUBSTR", "REPLACE", "SPLIT",
];

/// 支持的日期函数
const DATE_FUNCTIONS: &[&str] = &[
    "YEAR", "MONTH", "DAY", "HOUR", "MINUTE", "SECOND", "WEEK",
    "QUARTER", "DAYOFWEEK", "DAYOFYEAR", "DATEDIFF", "DATEADD",
    "NOW", "TODAY", "DATE", "DATETIME",
];

/// 支持的条件函数
const CONDITION_FUNCTIONS: &[&str] = &[
    "IF", "IIF", "CASE", "WHEN", "COALESCE", "NULLIF", "ISNULL", "IFNULL",
    "NVL", "ZN",
];

/// 从表达式中提取引用的字段名
fn extract_field_references(expression: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut chars = expression.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '[' {
            // 收集方括号内的字段名
            let mut field_name = String::new();
            while let Some(&inner) = chars.peek() {
                if inner == ']' {
                    chars.next(); // 消费 ']'
                    break;
                }
                field_name.push(chars.next().unwrap());
            }
            if !field_name.is_empty() && !fields.contains(&field_name) {
                fields.push(field_name);
            }
        }
    }

    fields
}

/// 验证表达式语法并推断返回类型
fn validate_expression_syntax(
    expression: &str,
    available_fields: &[String],
) -> ValidateExpressionResponse {
    let mut errors = Vec::new();
    let referenced_fields = extract_field_references(expression);

    // 检查是否有未定义的字段引用
    for field in &referenced_fields {
        if !available_fields.contains(field) {
            errors.push(format!("未找到字段: [{}]", field));
        }
    }

    // 检查括号匹配
    let mut paren_count = 0;
    let mut bracket_count = 0;
    for c in expression.chars() {
        match c {
            '(' => paren_count += 1,
            ')' => {
                paren_count -= 1;
                if paren_count < 0 {
                    errors.push("括号不匹配: 多余的 ')'".to_string());
                }
            }
            '[' => bracket_count += 1,
            ']' => {
                bracket_count -= 1;
                if bracket_count < 0 {
                    errors.push("方括号不匹配: 多余的 ']'".to_string());
                }
            }
            _ => {}
        }
    }
    if paren_count != 0 {
        errors.push("括号不匹配".to_string());
    }
    if bracket_count != 0 {
        errors.push("方括号不匹配".to_string());
    }

    // 推断返回类型
    let inferred_type = infer_expression_type(expression);

    ValidateExpressionResponse {
        valid: errors.is_empty(),
        errors,
        inferred_type: Some(inferred_type),
        referenced_fields,
    }
}

/// 推断表达式的返回类型
fn infer_expression_type(expression: &str) -> String {
    let upper = expression.to_uppercase();

    // 检查聚合函数 -> 通常返回数值
    for func in AGGREGATE_FUNCTIONS {
        if upper.contains(&format!("{}(", func)) {
            return "decimal".to_string();
        }
    }

    // 检查日期函数
    for func in DATE_FUNCTIONS {
        if upper.contains(&format!("{}(", func)) {
            // 某些日期函数返回数值（YEAR, MONTH 等）
            if ["YEAR", "MONTH", "DAY", "HOUR", "MINUTE", "SECOND", "WEEK", "QUARTER", "DAYOFWEEK", "DAYOFYEAR"]
                .contains(&func) {
                return "integer".to_string();
            }
            // 其他日期函数返回日期
            return "datetime".to_string();
        }
    }

    // 检查字符串函数
    for func in STRING_FUNCTIONS {
        if upper.contains(&format!("{}(", func)) {
            if func == &"LENGTH" || func == &"LEN" {
                return "integer".to_string();
            }
            return "string".to_string();
        }
    }

    // 检查数学运算符
    if expression.contains('/') || expression.contains('*') {
        return "decimal".to_string();
    }
    if expression.contains('+') || expression.contains('-') {
        // 可能是字符串连接或数值计算，默认假设数值
        return "decimal".to_string();
    }

    // 默认类型
    "decimal".to_string()
}

// ============================================================================
// 计算字段处理器
// ============================================================================

/// 验证计算字段表达式
///
/// POST /api/v1/datasets/:id/calculated-fields/validate
pub async fn validate_calculated_field_expression(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    Path(id): Path<String>,
    Json(req): Json<ValidateExpressionRequest>,
) -> impl IntoResponse {
    let tenant_id = match get_tenant_id(&headers) {
        Some(id) => id,
        None => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Missing tenant ID"
                })),
            )
                .into_response();
        }
    };

    let dataset_id = match Uuid::parse_str(&id) {
        Ok(id) => id,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Invalid dataset ID"
                })),
            )
                .into_response();
        }
    };

    // 获取数据集以验证字段引用
    let dataset = match DatasetEntity::find()
        .filter(dataset_entity::Column::Id.eq(dataset_id))
        .filter(dataset_entity::Column::TenantId.eq(tenant_id))
        .one(&*state.db)
        .await
    {
        Ok(Some(model)) => model,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({
                    "error": "Dataset not found"
                })),
            )
                .into_response();
        }
        Err(e) => {
            error!(error = %e, "Failed to get dataset");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "error": "Database error"
                })),
            )
                .into_response();
        }
    };

    // 从数据集中提取所有可用字段名
    let mut available_fields: Vec<String> = Vec::new();

    // 从 connection_config.tables 提取字段
    if let Some(ref config) = dataset.connection_config {
        if let Some(tables) = config.get("tables").and_then(|t| t.as_array()) {
            for table in tables {
                if let Some(fields) = table.get("fields").and_then(|f| f.as_array()) {
                    for field in fields {
                        if let Some(name) = field.get("name").and_then(|n| n.as_str()) {
                            available_fields.push(name.to_string());
                        }
                        // 也支持通过 displayName 引用
                        if let Some(display_name) = field.get("displayName").and_then(|n| n.as_str()) {
                            if !available_fields.contains(&display_name.to_string()) {
                                available_fields.push(display_name.to_string());
                            }
                        }
                    }
                }
            }
        }
    }

    // 验证表达式
    let result = validate_expression_syntax(&req.expression, &available_fields);

    info!(
        dataset_id = %id,
        expression = %req.expression,
        valid = result.valid,
        "Validated calculated field expression"
    );

    Json(result).into_response()
}

/// 预览计算字段数据
///
/// POST /api/v1/datasets/:id/calculated-fields/preview
///
/// 执行真实的数据库查询来预览计算字段的结果。
/// 会从数据集关联的数据源中查询引用字段的数据，并计算表达式结果。
pub async fn preview_calculated_field(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    Path(id): Path<String>,
    Json(req): Json<PreviewCalculatedFieldRequest>,
) -> impl IntoResponse {
    let tenant_id = match get_tenant_id(&headers) {
        Some(id) => id,
        None => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Missing tenant ID"
                })),
            )
                .into_response();
        }
    };

    let dataset_id = match Uuid::parse_str(&id) {
        Ok(id) => id,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Invalid dataset ID"
                })),
            )
                .into_response();
        }
    };

    // 获取数据集
    let dataset = match DatasetEntity::find()
        .filter(dataset_entity::Column::Id.eq(dataset_id))
        .filter(dataset_entity::Column::TenantId.eq(tenant_id))
        .one(&*state.db)
        .await
    {
        Ok(Some(model)) => model,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({
                    "error": "Dataset not found"
                })),
            )
                .into_response();
        }
        Err(e) => {
            error!(error = %e, "Failed to get dataset");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "error": "Database error"
                })),
            )
                .into_response();
        }
    };

    // 提取表达式中引用的字段
    let referenced_fields = extract_field_references(&req.expression);
    let limit = req.limit.unwrap_or(10).min(100);

    // 获取数据源 ID
    let datasource_id = match &dataset.datasource_id {
        Some(ds_id) => ds_id.clone(),
        None => {
            warn!(dataset_id = %id, "Dataset has no associated datasource");
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "数据集未关联数据源，无法执行查询"
                })),
            )
                .into_response();
        }
    };

    // 获取数据源配置
    let datasource = match DataSourceRepository::find_by_id(&*state.db, &datasource_id, "default_tenant").await {
        Ok(Some(ds)) => ds,
        Ok(None) => {
            error!(datasource_id = %datasource_id, "Datasource not found");
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({
                    "error": "关联的数据源不存在"
                })),
            )
                .into_response();
        }
        Err(e) => {
            error!(error = %e, "Failed to get datasource");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "error": "获取数据源失败"
                })),
            )
                .into_response();
        }
    };

    // 创建连接器
    let factory = ConnectorFactory::new();
    let config: serde_json::Value = datasource.connection_config.into();

    let connector = match factory.create(&datasource.source_type, &config) {
        Ok(c) => c,
        Err(e) => {
            error!(error = %e, "Failed to create connector");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "error": format!("创建数据源连接器失败: {}", e)
                })),
            )
                .into_response();
        }
    };

    // 根据引用的字段找到正确的表
    // 数据集可能包含多个表，需要找到包含引用字段的表
    let table_name = if referenced_fields.is_empty() {
        // 没有引用字段时，使用主表
        get_dataset_main_table(&dataset)
    } else {
        // 根据引用的字段找到对应的表
        find_table_for_fields(&dataset, &referenced_fields)
            .unwrap_or_else(|| get_dataset_main_table(&dataset))
    };

    if table_name.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "error": "数据集未配置表名，或无法找到包含引用字段的表"
            })),
        )
            .into_response();
    }

    info!(
        dataset_id = %id,
        referenced_fields = ?referenced_fields,
        resolved_table = %table_name,
        "Resolved table for calculated field preview"
    );

    // 将表达式转换为 SQL 表达式
    let sql_expression = convert_expression_to_sql(&req.expression);

    // 检测表达式是否包含聚合函数
    let has_aggregate = contains_aggregate_function(&req.expression);

    // 处理 GROUP BY 字段
    let group_by_fields: Vec<String> = req.group_by.iter()
        .map(|f| quote_identifier(f))
        .collect();
    let has_group_by = !group_by_fields.is_empty();

    // 处理 ORDER BY 子句
    let order_by_clause = if req.order_by.is_empty() {
        String::new()
    } else {
        let order_parts: Vec<String> = req.order_by.iter()
            .map(|o| {
                let field = if o.field == "calculated_result" {
                    "calculated_result".to_string()
                } else {
                    quote_identifier(&o.field)
                };
                let direction = if o.direction.to_lowercase() == "asc" { "ASC" } else { "DESC" };
                format!("{} {}", field, direction)
            })
            .collect();
        format!(" ORDER BY {}", order_parts.join(", "))
    };

    // 构建 SQL 查询
    let (select_fields, sql) = if has_aggregate && has_group_by {
        // 聚合查询 + GROUP BY：选择分组字段和聚合结果
        let select_fields = format!(
            "{}, ({}) AS calculated_result",
            group_by_fields.join(", "),
            sql_expression
        );
        let sql = format!(
            "SELECT {} FROM {} GROUP BY {}{} LIMIT {}",
            select_fields,
            quote_identifier(&table_name),
            group_by_fields.join(", "),
            order_by_clause,
            limit
        );
        (select_fields, sql)
    } else if has_aggregate {
        // 聚合查询（无 GROUP BY）：只返回聚合结果
        let select_fields = format!("({}) AS calculated_result", sql_expression);
        let sql = format!(
            "SELECT {} FROM {}",
            select_fields,
            quote_identifier(&table_name)
        );
        (select_fields, sql)
    } else if referenced_fields.is_empty() {
        // 没有引用字段的非聚合表达式
        let select_fields = format!("({}) AS calculated_result", sql_expression);
        let sql = format!(
            "SELECT {} FROM {}{} LIMIT {}",
            select_fields,
            quote_identifier(&table_name),
            order_by_clause,
            limit
        );
        (select_fields, sql)
    } else {
        // 普通表达式：选择引用字段和计算结果
        let select_fields = format!(
            "{}, ({}) AS calculated_result",
            referenced_fields.iter()
                .map(|f| quote_identifier(f))
                .collect::<Vec<_>>()
                .join(", "),
            sql_expression
        );
        let sql = format!(
            "SELECT {} FROM {}{} LIMIT {}",
            select_fields,
            quote_identifier(&table_name),
            order_by_clause,
            limit
        );
        (select_fields, sql)
    };

    info!(
        dataset_id = %id,
        datasource_id = %datasource_id,
        sql = %sql,
        "Executing calculated field preview query"
    );

    // 执行查询
    match connector.execute_query(&sql, &[]).await {
        Ok(result) => {
            // 转换列名
            let columns: Vec<String> = result.columns.iter().map(|c| c.name.clone()).collect();

            info!(
                dataset_id = %id,
                expression = %req.expression,
                row_count = result.rows.len(),
                "Executed calculated field preview query"
            );

            Json(PreviewCalculatedFieldResponse {
                columns,
                rows: result.rows,
                total: result.row_count as u32,
            }).into_response()
        }
        Err(e) => {
            error!(error = %e, sql = %sql, "Query execution failed");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "error": format!("查询执行失败: {}", e),
                    "sql": sql
                })),
            )
                .into_response()
        }
    }
}

/// 获取数据集的主表名称
fn get_dataset_main_table(dataset: &dataset_entity::Model) -> String {
    // 首先尝试从 table_name 字段获取
    if let Some(ref table_name) = dataset.table_name {
        if !table_name.is_empty() {
            return table_name.clone();
        }
    }

    // 从 connection_config.tables 获取第一个表
    if let Some(ref config) = dataset.connection_config {
        if let Some(tables) = config.get("tables").and_then(|t| t.as_array()) {
            if let Some(first_table) = tables.first() {
                if let Some(source_table) = first_table.get("sourceTable").and_then(|t| t.as_str()) {
                    return source_table.to_string();
                }
                if let Some(name) = first_table.get("name").and_then(|n| n.as_str()) {
                    return name.to_string();
                }
            }
        }
    }

    String::new()
}

/// 根据引用的字段找到包含这些字段的表
///
/// 遍历数据集配置中的所有表，找到第一个包含所有引用字段的表。
/// 如果没有找到包含所有字段的表，则返回包含最多匹配字段的表。
fn find_table_for_fields(dataset: &dataset_entity::Model, referenced_fields: &[String]) -> Option<String> {
    if referenced_fields.is_empty() {
        return None;
    }

    let config = dataset.connection_config.as_ref()?;
    let tables = config.get("tables")?.as_array()?;

    let mut best_match: Option<(String, usize)> = None;

    for table in tables {
        let fields = match table.get("fields").and_then(|f| f.as_array()) {
            Some(f) => f,
            None => continue,
        };

        // 获取表名（优先使用 sourceTable，否则使用 name）
        let table_name = table
            .get("sourceTable")
            .and_then(|t| t.as_str())
            .or_else(|| table.get("name").and_then(|n| n.as_str()));

        let table_name = match table_name {
            Some(name) => name.to_string(),
            None => continue,
        };

        // 收集表中的所有字段名
        let table_fields: std::collections::HashSet<String> = fields
            .iter()
            .filter_map(|f| {
                // 优先使用 sourceColumn，否则使用 name
                f.get("sourceColumn")
                    .and_then(|c| c.as_str())
                    .or_else(|| f.get("name").and_then(|n| n.as_str()))
                    .map(|s| s.to_string())
            })
            .collect();

        // 计算匹配的字段数量
        let match_count = referenced_fields
            .iter()
            .filter(|rf| table_fields.contains(*rf))
            .count();

        // 如果所有引用字段都在这个表中，直接返回
        if match_count == referenced_fields.len() {
            return Some(table_name);
        }

        // 记录最佳匹配
        if match_count > 0 {
            if let Some((_, best_count)) = &best_match {
                if match_count > *best_count {
                    best_match = Some((table_name, match_count));
                }
            } else {
                best_match = Some((table_name, match_count));
            }
        }
    }

    // 返回最佳匹配的表（即使不是完全匹配）
    best_match.map(|(name, _)| name)
}

/// 将计算字段表达式转换为 SQL 表达式
///
/// 支持的转换：
/// - 字段引用: [field_name] -> "field_name"
/// - 基本算术运算: +, -, *, /
/// - 聚合函数: SUM(), AVG(), COUNT(), MIN(), MAX()
/// - 条件表达式: IF(condition, then, else) -> CASE WHEN condition THEN then ELSE else END
fn convert_expression_to_sql(expression: &str) -> String {
    let mut sql = expression.to_string();

    // 将 [field_name] 替换为带引号的标识符
    let field_regex = regex::Regex::new(r"\[([^\]]+)\]").unwrap();
    sql = field_regex.replace_all(&sql, |caps: &regex::Captures| {
        format!("\"{}\"", &caps[1])
    }).to_string();

    // 处理 IF(condition, aggregate(...), else) 模式
    // 将其转换为 aggregate(CASE WHEN condition THEN ... ELSE else END)
    // 这样可以避免在 CASE WHEN 外部引用非聚合列的问题
    sql = rewrite_if_with_aggregate(&sql);

    // 将剩余的 IF(condition, then, else) 转换为 CASE WHEN ... THEN ... ELSE ... END
    let if_regex = regex::Regex::new(r"(?i)IF\s*\(\s*([^,]+)\s*,\s*([^,]+)\s*,\s*([^)]+)\s*\)").unwrap();
    sql = if_regex.replace_all(&sql, |caps: &regex::Captures| {
        format!("CASE WHEN {} THEN {} ELSE {} END", &caps[1], &caps[2], &caps[3])
    }).to_string();

    // 将 CONCAT 转换为 || 运算符（用于 PostgreSQL）
    let concat_regex = regex::Regex::new(r"(?i)CONCAT\s*\(\s*([^,]+)\s*,\s*([^)]+)\s*\)").unwrap();
    sql = concat_regex.replace_all(&sql, |caps: &regex::Captures| {
        format!("({} || {})", &caps[1].trim(), &caps[2].trim())
    }).to_string();

    sql
}

/// 重写 IF(condition, aggregate(...), else) 为 aggregate(CASE WHEN condition THEN ... END)
///
/// 例如：
/// - `IF([ITEM_NUM]>0, SUM([UNIT_PRICE] * [ITEM_NUM]), 0)`
///   变为 `SUM(CASE WHEN "ITEM_NUM">0 THEN "UNIT_PRICE" * "ITEM_NUM" ELSE 0 END)`
///
/// 这是因为在 SQL 中，聚合函数外部不能引用非聚合列，除非使用 GROUP BY。
fn rewrite_if_with_aggregate(expression: &str) -> String {
    // 匹配 IF(condition, aggregate_func(inner_expr), else_value) 模式
    // 支持的聚合函数：SUM, AVG, COUNT, MIN, MAX
    let if_agg_regex = regex::Regex::new(
        r"(?i)IF\s*\(\s*([^,]+)\s*,\s*(SUM|AVG|COUNT|MIN|MAX)\s*\(([^)]+)\)\s*,\s*([^)]+)\s*\)"
    ).unwrap();

    if_agg_regex.replace_all(expression, |caps: &regex::Captures| {
        let condition = &caps[1];
        let agg_func = &caps[2].to_uppercase();
        let inner_expr = &caps[3];
        let else_value = &caps[4].trim();

        // 将聚合函数放到外部，条件放到内部
        format!(
            "{}(CASE WHEN {} THEN {} ELSE {} END)",
            agg_func, condition, inner_expr, else_value
        )
    }).to_string()
}

/// 为 SQL 标识符添加引号（防止保留字冲突）
fn quote_identifier(name: &str) -> String {
    format!("\"{}\"", name)
}

/// 检测表达式是否包含聚合函数
///
/// 支持检测的聚合函数：SUM, AVG, COUNT, MIN, MAX, STDDEV, VARIANCE
fn contains_aggregate_function(expression: &str) -> bool {
    let aggregate_regex = regex::Regex::new(
        r"(?i)\b(SUM|AVG|COUNT|MIN|MAX|STDDEV|VARIANCE|STDEV)\s*\("
    ).unwrap();
    aggregate_regex.is_match(expression)
}

/// 删除数据集
///
/// DELETE /api/v1/datasets/:id
pub async fn delete_dataset(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let tenant_id = match get_tenant_id(&headers) {
        Some(id) => id,
        None => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Missing tenant ID"
                })),
            )
                .into_response();
        }
    };

    let dataset_id = match Uuid::parse_str(&id) {
        Ok(id) => id,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Invalid dataset ID"
                })),
            )
                .into_response();
        }
    };

    // 检查数据集是否存在
    let existing = match DatasetEntity::find()
        .filter(dataset_entity::Column::Id.eq(dataset_id))
        .filter(dataset_entity::Column::TenantId.eq(tenant_id))
        .one(&*state.db)
        .await
    {
        Ok(Some(model)) => model,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({
                    "error": "Dataset not found"
                })),
            )
                .into_response();
        }
        Err(e) => {
            error!(error = %e, "Failed to find dataset");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "error": "Database error"
                })),
            )
                .into_response();
        }
    };

    // 删除数据集
    match DatasetEntity::delete_by_id(dataset_id)
        .exec(&*state.db)
        .await
    {
        Ok(_) => {
            info!(dataset_id = %id, name = %existing.name, "Dataset deleted");
            (
                StatusCode::OK,
                Json(serde_json::json!({
                    "message": "Dataset deleted successfully",
                    "id": id
                })),
            )
                .into_response()
        }
        Err(e) => {
            error!(error = %e, "Failed to delete dataset");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "error": "Database error"
                })),
            )
                .into_response()
        }
    }
}

// ============================================================================
// 发布相关请求/响应类型
// ============================================================================

/// 发布数据集请求
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublishDatasetRequest {
    /// 版本变更摘要
    pub change_summary: Option<String>,
}

/// 发布验证错误
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PublishValidationError {
    pub field: String,
    pub message: String,
}

/// 发布验证结果
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PublishValidationResult {
    pub valid: bool,
    pub errors: Vec<PublishValidationError>,
}

/// 数据集版本响应
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DatasetVersionResponse {
    pub id: String,
    pub dataset_id: String,
    pub version: i32,
    pub schema_snapshot: serde_json::Value,
    pub change_summary: Option<String>,
    pub created_by: Option<String>,
    pub created_at: String,
}

/// 版本列表响应
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DatasetVersionListResponse {
    pub items: Vec<DatasetVersionResponse>,
    pub total: u64,
}

// ============================================================================
// 发布验证逻辑
// ============================================================================

/// 验证数据集是否可以发布
///
/// 验证规则：
/// 1. 名称非空
/// 2. 至少配置一个表
/// 3. 每个表至少配置一个字段
/// 4. 关联的数据源存在
/// 5. 计算字段表达式有效
fn validate_dataset_for_publish(dataset: &dataset_entity::Model) -> PublishValidationResult {
    let mut errors = Vec::new();

    // 1. 验证名称非空
    if dataset.name.trim().is_empty() {
        errors.push(PublishValidationError {
            field: "name".to_string(),
            message: "数据集名称不能为空".to_string(),
        });
    }

    // 2. 验证数据源
    if dataset.datasource_id.is_none() {
        errors.push(PublishValidationError {
            field: "datasource_id".to_string(),
            message: "数据集未关联数据源".to_string(),
        });
    }

    // 3. 验证表配置
    if let Some(ref config) = dataset.connection_config {
        if let Some(tables) = config.get("tables").and_then(|t| t.as_array()) {
            if tables.is_empty() {
                errors.push(PublishValidationError {
                    field: "tables".to_string(),
                    message: "数据集至少需要配置一个表".to_string(),
                });
            } else {
                // 4. 验证每个表至少有一个字段
                for table in tables {
                    let table_name = table
                        .get("name")
                        .or_else(|| table.get("sourceTable"))
                        .and_then(|n| n.as_str())
                        .unwrap_or("未知表");

                    let fields = table.get("fields").and_then(|f| f.as_array());
                    if fields.map(|f| f.is_empty()).unwrap_or(true) {
                        errors.push(PublishValidationError {
                            field: format!("tables.{}.fields", table_name),
                            message: format!("表 '{}' 至少需要配置一个字段", table_name),
                        });
                    }
                }
            }
        } else {
            errors.push(PublishValidationError {
                field: "tables".to_string(),
                message: "数据集至少需要配置一个表".to_string(),
            });
        }
    } else {
        errors.push(PublishValidationError {
            field: "connection_config".to_string(),
            message: "数据集配置缺失".to_string(),
        });
    }

    // 5. 验证计算字段表达式（如果有）
    let calculated_fields: Vec<serde_json::Value> =
        serde_json::from_value(dataset.metrics.clone()).unwrap_or_default();

    for calc_field in &calculated_fields {
        let field_name = calc_field
            .get("name")
            .and_then(|n| n.as_str())
            .unwrap_or("未知字段");

        let expression = calc_field.get("expression").and_then(|e| e.as_str());
        if let Some(expr) = expression {
            if expr.trim().is_empty() {
                errors.push(PublishValidationError {
                    field: format!("calculatedFields.{}", field_name),
                    message: format!("计算字段 '{}' 的表达式不能为空", field_name),
                });
            }
            // 检查括号匹配
            let mut paren_count = 0;
            for c in expr.chars() {
                match c {
                    '(' => paren_count += 1,
                    ')' => paren_count -= 1,
                    _ => {}
                }
                if paren_count < 0 {
                    errors.push(PublishValidationError {
                        field: format!("calculatedFields.{}", field_name),
                        message: format!("计算字段 '{}' 的表达式括号不匹配", field_name),
                    });
                    break;
                }
            }
            if paren_count != 0 {
                errors.push(PublishValidationError {
                    field: format!("calculatedFields.{}", field_name),
                    message: format!("计算字段 '{}' 的表达式括号不匹配", field_name),
                });
            }
        }
    }

    PublishValidationResult {
        valid: errors.is_empty(),
        errors,
    }
}

/// 创建版本快照
///
/// 保存当前数据集配置的完整快照，用于版本历史和回滚
fn create_schema_snapshot(dataset: &dataset_entity::Model) -> serde_json::Value {
    serde_json::json!({
        "tables": dataset.connection_config
            .as_ref()
            .and_then(|c| c.get("tables"))
            .cloned()
            .unwrap_or_else(|| serde_json::json!([])),
        "relationships": dataset.relationships,
        "calculatedFields": dataset.metrics,
        "fields": dataset.fields,
        "tableName": dataset.table_name,
    })
}

// ============================================================================
// 发布处理器
// ============================================================================

/// 发布数据集
///
/// POST /api/v1/datasets/:id/publish
///
/// 发布流程：
/// 1. 验证数据集配置
/// 2. 创建版本快照
/// 3. 更新发布状态
/// 4. 返回更新后的数据集
pub async fn publish_dataset(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    Path(id): Path<String>,
    Json(req): Json<PublishDatasetRequest>,
) -> impl IntoResponse {
    let tenant_id = match get_tenant_id(&headers) {
        Some(id) => id,
        None => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Missing tenant ID"
                })),
            )
                .into_response();
        }
    };

    let user_id = get_user_id(&headers);

    let dataset_id = match Uuid::parse_str(&id) {
        Ok(id) => id,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Invalid dataset ID"
                })),
            )
                .into_response();
        }
    };

    // 获取数据集
    let dataset = match DatasetEntity::find()
        .filter(dataset_entity::Column::Id.eq(dataset_id))
        .filter(dataset_entity::Column::TenantId.eq(tenant_id))
        .one(&*state.db)
        .await
    {
        Ok(Some(model)) => model,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({
                    "error": "Dataset not found"
                })),
            )
                .into_response();
        }
        Err(e) => {
            error!(error = %e, "Failed to get dataset");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "error": "Database error"
                })),
            )
                .into_response();
        }
    };

    // 验证数据集配置
    let validation = validate_dataset_for_publish(&dataset);
    if !validation.valid {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "error": "数据集验证失败",
                "validation": validation
            })),
        )
            .into_response();
    }

    let now = Utc::now();
    let new_version = dataset.current_version + 1;

    // 创建版本快照
    let schema_snapshot = create_schema_snapshot(&dataset);
    let version_id = Uuid::new_v4();
    let version_model = dataset_version_entity::ActiveModel {
        id: ActiveValue::Set(version_id),
        dataset_id: ActiveValue::Set(dataset_id),
        version: ActiveValue::Set(new_version),
        schema_snapshot: ActiveValue::Set(schema_snapshot),
        change_summary: ActiveValue::Set(req.change_summary),
        created_by: ActiveValue::Set(user_id),
        created_at: ActiveValue::Set(now),
    };

    // 插入版本记录
    if let Err(e) = DatasetVersionEntity::insert(version_model)
        .exec(&*state.db)
        .await
    {
        error!(error = %e, "Failed to create dataset version");
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({
                "error": "创建版本记录失败"
            })),
        )
            .into_response();
    }

    // 更新数据集发布状态
    let mut active_model: dataset_entity::ActiveModel = dataset.into();
    active_model.is_published = ActiveValue::Set(true);
    active_model.published_at = ActiveValue::Set(Some(now));
    active_model.published_by = ActiveValue::Set(user_id);
    active_model.current_version = ActiveValue::Set(new_version);
    active_model.updated_at = ActiveValue::Set(now);
    active_model.updated_by = ActiveValue::Set(user_id);

    match active_model.update(&*state.db).await {
        Ok(updated) => {
            info!(
                dataset_id = %id,
                version = new_version,
                "Dataset published successfully"
            );
            Json(model_to_response(&updated)).into_response()
        }
        Err(e) => {
            error!(error = %e, "Failed to update dataset publish status");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "error": "更新发布状态失败"
                })),
            )
                .into_response()
        }
    }
}

/// 取消发布数据集
///
/// POST /api/v1/datasets/:id/unpublish
pub async fn unpublish_dataset(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let tenant_id = match get_tenant_id(&headers) {
        Some(id) => id,
        None => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Missing tenant ID"
                })),
            )
                .into_response();
        }
    };

    let user_id = get_user_id(&headers);

    let dataset_id = match Uuid::parse_str(&id) {
        Ok(id) => id,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Invalid dataset ID"
                })),
            )
                .into_response();
        }
    };

    // 获取数据集
    let dataset = match DatasetEntity::find()
        .filter(dataset_entity::Column::Id.eq(dataset_id))
        .filter(dataset_entity::Column::TenantId.eq(tenant_id))
        .one(&*state.db)
        .await
    {
        Ok(Some(model)) => model,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({
                    "error": "Dataset not found"
                })),
            )
                .into_response();
        }
        Err(e) => {
            error!(error = %e, "Failed to get dataset");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "error": "Database error"
                })),
            )
                .into_response();
        }
    };

    // 检查是否已发布
    if !dataset.is_published {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "error": "数据集未发布"
            })),
        )
            .into_response();
    }

    let now = Utc::now();

    // 更新发布状态
    let mut active_model: dataset_entity::ActiveModel = dataset.into();
    active_model.is_published = ActiveValue::Set(false);
    active_model.updated_at = ActiveValue::Set(now);
    active_model.updated_by = ActiveValue::Set(user_id);

    match active_model.update(&*state.db).await {
        Ok(updated) => {
            info!(dataset_id = %id, "Dataset unpublished successfully");
            Json(model_to_response(&updated)).into_response()
        }
        Err(e) => {
            error!(error = %e, "Failed to unpublish dataset");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "error": "取消发布失败"
                })),
            )
                .into_response()
        }
    }
}

/// 验证数据集发布前检查
///
/// POST /api/v1/datasets/:id/validate-publish
///
/// 用于在发布前预先检查配置是否有效
pub async fn validate_publish(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let tenant_id = match get_tenant_id(&headers) {
        Some(id) => id,
        None => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Missing tenant ID"
                })),
            )
                .into_response();
        }
    };

    let dataset_id = match Uuid::parse_str(&id) {
        Ok(id) => id,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Invalid dataset ID"
                })),
            )
                .into_response();
        }
    };

    // 获取数据集
    let dataset = match DatasetEntity::find()
        .filter(dataset_entity::Column::Id.eq(dataset_id))
        .filter(dataset_entity::Column::TenantId.eq(tenant_id))
        .one(&*state.db)
        .await
    {
        Ok(Some(model)) => model,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({
                    "error": "Dataset not found"
                })),
            )
                .into_response();
        }
        Err(e) => {
            error!(error = %e, "Failed to get dataset");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "error": "Database error"
                })),
            )
                .into_response();
        }
    };

    let validation = validate_dataset_for_publish(&dataset);
    Json(validation).into_response()
}

// ============================================================================
// 版本管理处理器
// ============================================================================

/// 获取数据集版本列表
///
/// GET /api/v1/datasets/:id/versions
pub async fn list_dataset_versions(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let tenant_id = match get_tenant_id(&headers) {
        Some(id) => id,
        None => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Missing tenant ID"
                })),
            )
                .into_response();
        }
    };

    let dataset_id = match Uuid::parse_str(&id) {
        Ok(id) => id,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Invalid dataset ID"
                })),
            )
                .into_response();
        }
    };

    // 验证数据集所有权
    match DatasetEntity::find()
        .filter(dataset_entity::Column::Id.eq(dataset_id))
        .filter(dataset_entity::Column::TenantId.eq(tenant_id))
        .one(&*state.db)
        .await
    {
        Ok(Some(_)) => {}
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({
                    "error": "Dataset not found"
                })),
            )
                .into_response();
        }
        Err(e) => {
            error!(error = %e, "Failed to verify dataset ownership");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "error": "Database error"
                })),
            )
                .into_response();
        }
    };

    // 查询版本列表
    let versions = match DatasetVersionEntity::find()
        .filter(dataset_version_entity::Column::DatasetId.eq(dataset_id))
        .order_by(dataset_version_entity::Column::Version, Order::Desc)
        .all(&*state.db)
        .await
    {
        Ok(items) => items,
        Err(e) => {
            error!(error = %e, "Failed to list dataset versions");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "error": "Database error"
                })),
            )
                .into_response();
        }
    };

    let items: Vec<DatasetVersionResponse> = versions
        .iter()
        .map(|v| DatasetVersionResponse {
            id: v.id.to_string(),
            dataset_id: v.dataset_id.to_string(),
            version: v.version,
            schema_snapshot: v.schema_snapshot.clone(),
            change_summary: v.change_summary.clone(),
            created_by: v.created_by.map(|u| u.to_string()),
            created_at: v.created_at.to_rfc3339(),
        })
        .collect();

    let total = items.len() as u64;

    Json(DatasetVersionListResponse { items, total }).into_response()
}

/// 获取特定版本详情
///
/// GET /api/v1/datasets/:id/versions/:version
pub async fn get_dataset_version(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    Path((id, version)): Path<(String, i32)>,
) -> impl IntoResponse {
    let tenant_id = match get_tenant_id(&headers) {
        Some(id) => id,
        None => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Missing tenant ID"
                })),
            )
                .into_response();
        }
    };

    let dataset_id = match Uuid::parse_str(&id) {
        Ok(id) => id,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Invalid dataset ID"
                })),
            )
                .into_response();
        }
    };

    // 验证数据集所有权
    match DatasetEntity::find()
        .filter(dataset_entity::Column::Id.eq(dataset_id))
        .filter(dataset_entity::Column::TenantId.eq(tenant_id))
        .one(&*state.db)
        .await
    {
        Ok(Some(_)) => {}
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({
                    "error": "Dataset not found"
                })),
            )
                .into_response();
        }
        Err(e) => {
            error!(error = %e, "Failed to verify dataset ownership");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "error": "Database error"
                })),
            )
                .into_response();
        }
    };

    // 查询特定版本
    let version_model = match DatasetVersionEntity::find()
        .filter(dataset_version_entity::Column::DatasetId.eq(dataset_id))
        .filter(dataset_version_entity::Column::Version.eq(version))
        .one(&*state.db)
        .await
    {
        Ok(Some(v)) => v,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({
                    "error": "Version not found"
                })),
            )
                .into_response();
        }
        Err(e) => {
            error!(error = %e, "Failed to get dataset version");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "error": "Database error"
                })),
            )
                .into_response();
        }
    };

    Json(DatasetVersionResponse {
        id: version_model.id.to_string(),
        dataset_id: version_model.dataset_id.to_string(),
        version: version_model.version,
        schema_snapshot: version_model.schema_snapshot,
        change_summary: version_model.change_summary,
        created_by: version_model.created_by.map(|u| u.to_string()),
        created_at: version_model.created_at.to_rfc3339(),
    })
    .into_response()
}

/// 恢复到指定版本
///
/// POST /api/v1/datasets/:id/versions/:version/restore
///
/// 将数据集配置恢复到指定版本的快照
pub async fn restore_dataset_version(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    Path((id, version)): Path<(String, i32)>,
) -> impl IntoResponse {
    let tenant_id = match get_tenant_id(&headers) {
        Some(id) => id,
        None => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Missing tenant ID"
                })),
            )
                .into_response();
        }
    };

    let user_id = get_user_id(&headers);

    let dataset_id = match Uuid::parse_str(&id) {
        Ok(id) => id,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "error": "Invalid dataset ID"
                })),
            )
                .into_response();
        }
    };

    // 获取数据集
    let dataset = match DatasetEntity::find()
        .filter(dataset_entity::Column::Id.eq(dataset_id))
        .filter(dataset_entity::Column::TenantId.eq(tenant_id))
        .one(&*state.db)
        .await
    {
        Ok(Some(model)) => model,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({
                    "error": "Dataset not found"
                })),
            )
                .into_response();
        }
        Err(e) => {
            error!(error = %e, "Failed to get dataset");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "error": "Database error"
                })),
            )
                .into_response();
        }
    };

    // 查询要恢复的版本
    let version_model = match DatasetVersionEntity::find()
        .filter(dataset_version_entity::Column::DatasetId.eq(dataset_id))
        .filter(dataset_version_entity::Column::Version.eq(version))
        .one(&*state.db)
        .await
    {
        Ok(Some(v)) => v,
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({
                    "error": "Version not found"
                })),
            )
                .into_response();
        }
        Err(e) => {
            error!(error = %e, "Failed to get dataset version");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "error": "Database error"
                })),
            )
                .into_response();
        }
    };

    let now = Utc::now();
    let snapshot = &version_model.schema_snapshot;

    // 从快照恢复配置
    let mut active_model: dataset_entity::ActiveModel = dataset.into();

    // 恢复 connection_config.tables
    if let Some(tables) = snapshot.get("tables") {
        let mut connection_config = active_model.connection_config
            .clone()
            .take()
            .unwrap_or_else(|| Some(serde_json::json!({})))
            .unwrap_or_else(|| serde_json::json!({}));

        if let Some(obj) = connection_config.as_object_mut() {
            obj.insert("tables".to_string(), tables.clone());
        }
        active_model.connection_config = ActiveValue::Set(Some(connection_config));
    }

    // 恢复 relationships
    if let Some(relationships) = snapshot.get("relationships") {
        active_model.relationships = ActiveValue::Set(relationships.clone());
    }

    // 恢复 calculatedFields (metrics)
    if let Some(calculated_fields) = snapshot.get("calculatedFields") {
        active_model.metrics = ActiveValue::Set(calculated_fields.clone());
    }

    // 恢复 fields
    if let Some(fields) = snapshot.get("fields") {
        active_model.fields = ActiveValue::Set(fields.clone());
    }

    // 恢复 table_name
    if let Some(table_name) = snapshot.get("tableName").and_then(|t| t.as_str()) {
        active_model.table_name = ActiveValue::Set(Some(table_name.to_string()));
    }

    active_model.updated_at = ActiveValue::Set(now);
    active_model.updated_by = ActiveValue::Set(user_id);

    match active_model.update(&*state.db).await {
        Ok(updated) => {
            info!(
                dataset_id = %id,
                restored_version = version,
                "Dataset restored to version"
            );
            Json(serde_json::json!({
                "message": format!("已恢复到版本 {}", version),
                "dataset": model_to_response(&updated)
            }))
            .into_response()
        }
        Err(e) => {
            error!(error = %e, "Failed to restore dataset version");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({
                    "error": "恢复版本失败"
                })),
            )
                .into_response()
        }
    }
}
