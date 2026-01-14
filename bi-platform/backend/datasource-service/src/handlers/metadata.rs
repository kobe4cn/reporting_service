//! 元数据查询处理器

use axum::{
    extract::{Path, Query},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};

/// Schema 响应（用于 schemas 列表）
#[derive(Debug, Serialize)]
pub struct SchemaResponse {
    pub name: String,
    pub table_count: u32,
}

/// 完整数据源 Schema 响应（包含表和列）
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DataSourceSchemaResponse {
    pub tables: Vec<TableSchemaResponse>,
}

/// 表 Schema 响应（包含列）
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TableSchemaResponse {
    pub name: String,
    pub schema: Option<String>,
    #[serde(rename = "type")]
    pub table_type: String,
    pub columns: Vec<ColumnSchemaResponse>,
    pub row_count: Option<u64>,
}

/// 列 Schema 响应
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ColumnSchemaResponse {
    pub name: String,
    pub data_type: String,
    pub nullable: bool,
    pub is_primary_key: bool,
    pub is_foreign_key: bool,
    pub default_value: Option<String>,
    pub comment: Option<String>,
}

/// 表响应
#[derive(Debug, Serialize)]
pub struct TableResponse {
    pub schema: String,
    pub name: String,
    pub table_type: String,
    pub row_count: Option<u64>,
    pub column_count: u32,
    pub comment: Option<String>,
}

/// 列响应
#[derive(Debug, Serialize)]
pub struct ColumnResponse {
    pub name: String,
    pub data_type: String,
    pub nullable: bool,
    pub is_primary_key: bool,
    pub is_foreign_key: bool,
    pub default_value: Option<String>,
    pub comment: Option<String>,
}

/// 数据预览请求
#[derive(Debug, Deserialize)]
pub struct PreviewQuery {
    pub schema: Option<String>,
    pub limit: Option<u32>,
}

/// 数据预览响应
#[derive(Debug, Serialize)]
pub struct PreviewResponse {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<serde_json::Value>>,
    pub total_rows: u64,
}

/// 获取 Schema 列表
pub async fn list_schemas(
    Path(id): Path<String>,
) -> Result<Json<Vec<SchemaResponse>>, (StatusCode, String)> {
    // TODO: 从元数据存储获取 schema 列表
    // 或直接查询数据源

    Ok(Json(vec![
        SchemaResponse {
            name: "public".to_string(),
            table_count: 25,
        },
        SchemaResponse {
            name: "analytics".to_string(),
            table_count: 12,
        },
        SchemaResponse {
            name: "staging".to_string(),
            table_count: 8,
        },
    ]))
}

/// 获取表列表
pub async fn list_tables(
    Path(id): Path<String>,
    Query(query): Query<PreviewQuery>,
) -> Result<Json<Vec<TableResponse>>, (StatusCode, String)> {
    let schema = query.schema.unwrap_or_else(|| "public".to_string());

    // TODO: 从元数据存储获取表列表

    Ok(Json(vec![
        TableResponse {
            schema: schema.clone(),
            name: "users".to_string(),
            table_type: "table".to_string(),
            row_count: Some(15000),
            column_count: 12,
            comment: Some("User accounts".to_string()),
        },
        TableResponse {
            schema: schema.clone(),
            name: "orders".to_string(),
            table_type: "table".to_string(),
            row_count: Some(250000),
            column_count: 18,
            comment: Some("Order records".to_string()),
        },
        TableResponse {
            schema: schema.clone(),
            name: "products".to_string(),
            table_type: "table".to_string(),
            row_count: Some(5000),
            column_count: 15,
            comment: Some("Product catalog".to_string()),
        },
        TableResponse {
            schema,
            name: "sales_summary".to_string(),
            table_type: "view".to_string(),
            row_count: None,
            column_count: 8,
            comment: Some("Sales summary view".to_string()),
        },
    ]))
}

/// 获取列信息
pub async fn get_columns(
    Path((id, table)): Path<(String, String)>,
    Query(query): Query<PreviewQuery>,
) -> Result<Json<Vec<ColumnResponse>>, (StatusCode, String)> {
    // TODO: 从元数据存储获取列信息

    Ok(Json(vec![
        ColumnResponse {
            name: "id".to_string(),
            data_type: "uuid".to_string(),
            nullable: false,
            is_primary_key: true,
            is_foreign_key: false,
            default_value: Some("uuid_generate_v4()".to_string()),
            comment: Some("Primary key".to_string()),
        },
        ColumnResponse {
            name: "name".to_string(),
            data_type: "varchar(255)".to_string(),
            nullable: false,
            is_primary_key: false,
            is_foreign_key: false,
            default_value: None,
            comment: None,
        },
        ColumnResponse {
            name: "email".to_string(),
            data_type: "varchar(255)".to_string(),
            nullable: false,
            is_primary_key: false,
            is_foreign_key: false,
            default_value: None,
            comment: Some("Unique email address".to_string()),
        },
        ColumnResponse {
            name: "created_at".to_string(),
            data_type: "timestamp with time zone".to_string(),
            nullable: false,
            is_primary_key: false,
            is_foreign_key: false,
            default_value: Some("CURRENT_TIMESTAMP".to_string()),
            comment: None,
        },
    ]))
}

/// 预览表数据
pub async fn preview_data(
    Path((id, table)): Path<(String, String)>,
    Query(query): Query<PreviewQuery>,
) -> Result<Json<PreviewResponse>, (StatusCode, String)> {
    let limit = query.limit.unwrap_or(100);

    // TODO: 执行 SELECT * FROM table LIMIT n 查询
    // 需要确保查询安全，限制行数和超时

    Ok(Json(PreviewResponse {
        columns: vec![
            "id".to_string(),
            "name".to_string(),
            "email".to_string(),
            "created_at".to_string(),
        ],
        rows: vec![
            vec![
                serde_json::json!("550e8400-e29b-41d4-a716-446655440001"),
                serde_json::json!("John Doe"),
                serde_json::json!("john@example.com"),
                serde_json::json!("2024-01-15T10:30:00Z"),
            ],
            vec![
                serde_json::json!("550e8400-e29b-41d4-a716-446655440002"),
                serde_json::json!("Jane Smith"),
                serde_json::json!("jane@example.com"),
                serde_json::json!("2024-01-14T09:00:00Z"),
            ],
        ],
        total_rows: 15000,
    }))
}

/// 获取完整的数据源 Schema（包含表和列信息）
/// 返回前端 DataSourceSchema 格式，用于数据集创建
pub async fn get_schema(
    Path(id): Path<String>,
) -> Result<Json<DataSourceSchemaResponse>, (StatusCode, String)> {
    // TODO: 从元数据存储获取完整 schema，或直接查询数据源
    // 这里返回 mock 数据，实际实现需要根据数据源类型调用对应的 connector

    let tables = vec![
        TableSchemaResponse {
            name: "users".to_string(),
            schema: Some("public".to_string()),
            table_type: "table".to_string(),
            row_count: Some(15000),
            columns: vec![
                ColumnSchemaResponse {
                    name: "id".to_string(),
                    data_type: "uuid".to_string(),
                    nullable: false,
                    is_primary_key: true,
                    is_foreign_key: false,
                    default_value: Some("uuid_generate_v4()".to_string()),
                    comment: Some("Primary key".to_string()),
                },
                ColumnSchemaResponse {
                    name: "name".to_string(),
                    data_type: "varchar(255)".to_string(),
                    nullable: false,
                    is_primary_key: false,
                    is_foreign_key: false,
                    default_value: None,
                    comment: None,
                },
                ColumnSchemaResponse {
                    name: "email".to_string(),
                    data_type: "varchar(255)".to_string(),
                    nullable: false,
                    is_primary_key: false,
                    is_foreign_key: false,
                    default_value: None,
                    comment: Some("Unique email address".to_string()),
                },
                ColumnSchemaResponse {
                    name: "created_at".to_string(),
                    data_type: "timestamp with time zone".to_string(),
                    nullable: false,
                    is_primary_key: false,
                    is_foreign_key: false,
                    default_value: Some("CURRENT_TIMESTAMP".to_string()),
                    comment: None,
                },
            ],
        },
        TableSchemaResponse {
            name: "orders".to_string(),
            schema: Some("public".to_string()),
            table_type: "table".to_string(),
            row_count: Some(250000),
            columns: vec![
                ColumnSchemaResponse {
                    name: "id".to_string(),
                    data_type: "uuid".to_string(),
                    nullable: false,
                    is_primary_key: true,
                    is_foreign_key: false,
                    default_value: Some("uuid_generate_v4()".to_string()),
                    comment: Some("Order ID".to_string()),
                },
                ColumnSchemaResponse {
                    name: "user_id".to_string(),
                    data_type: "uuid".to_string(),
                    nullable: false,
                    is_primary_key: false,
                    is_foreign_key: true,
                    default_value: None,
                    comment: Some("Foreign key to users".to_string()),
                },
                ColumnSchemaResponse {
                    name: "total_amount".to_string(),
                    data_type: "decimal(10,2)".to_string(),
                    nullable: false,
                    is_primary_key: false,
                    is_foreign_key: false,
                    default_value: None,
                    comment: Some("Order total".to_string()),
                },
                ColumnSchemaResponse {
                    name: "status".to_string(),
                    data_type: "varchar(50)".to_string(),
                    nullable: false,
                    is_primary_key: false,
                    is_foreign_key: false,
                    default_value: Some("'pending'".to_string()),
                    comment: Some("Order status".to_string()),
                },
                ColumnSchemaResponse {
                    name: "created_at".to_string(),
                    data_type: "timestamp with time zone".to_string(),
                    nullable: false,
                    is_primary_key: false,
                    is_foreign_key: false,
                    default_value: Some("CURRENT_TIMESTAMP".to_string()),
                    comment: None,
                },
            ],
        },
        TableSchemaResponse {
            name: "products".to_string(),
            schema: Some("public".to_string()),
            table_type: "table".to_string(),
            row_count: Some(5000),
            columns: vec![
                ColumnSchemaResponse {
                    name: "id".to_string(),
                    data_type: "uuid".to_string(),
                    nullable: false,
                    is_primary_key: true,
                    is_foreign_key: false,
                    default_value: Some("uuid_generate_v4()".to_string()),
                    comment: Some("Product ID".to_string()),
                },
                ColumnSchemaResponse {
                    name: "name".to_string(),
                    data_type: "varchar(255)".to_string(),
                    nullable: false,
                    is_primary_key: false,
                    is_foreign_key: false,
                    default_value: None,
                    comment: Some("Product name".to_string()),
                },
                ColumnSchemaResponse {
                    name: "price".to_string(),
                    data_type: "decimal(10,2)".to_string(),
                    nullable: false,
                    is_primary_key: false,
                    is_foreign_key: false,
                    default_value: None,
                    comment: Some("Product price".to_string()),
                },
                ColumnSchemaResponse {
                    name: "category".to_string(),
                    data_type: "varchar(100)".to_string(),
                    nullable: true,
                    is_primary_key: false,
                    is_foreign_key: false,
                    default_value: None,
                    comment: Some("Product category".to_string()),
                },
            ],
        },
        TableSchemaResponse {
            name: "sales_summary".to_string(),
            schema: Some("public".to_string()),
            table_type: "view".to_string(),
            row_count: None,
            columns: vec![
                ColumnSchemaResponse {
                    name: "date".to_string(),
                    data_type: "date".to_string(),
                    nullable: false,
                    is_primary_key: false,
                    is_foreign_key: false,
                    default_value: None,
                    comment: Some("Date".to_string()),
                },
                ColumnSchemaResponse {
                    name: "total_sales".to_string(),
                    data_type: "decimal(12,2)".to_string(),
                    nullable: true,
                    is_primary_key: false,
                    is_foreign_key: false,
                    default_value: None,
                    comment: Some("Daily total sales".to_string()),
                },
                ColumnSchemaResponse {
                    name: "order_count".to_string(),
                    data_type: "bigint".to_string(),
                    nullable: true,
                    is_primary_key: false,
                    is_foreign_key: false,
                    default_value: None,
                    comment: Some("Number of orders".to_string()),
                },
            ],
        },
    ];

    Ok(Json(DataSourceSchemaResponse { tables }))
}
