//! 查询历史处理器

use axum::{
    extract::{Path, Query},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};

/// 查询历史列表参数
#[derive(Debug, Deserialize)]
pub struct ListHistoryQuery {
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub dataset_id: Option<String>,
    pub status: Option<String>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

/// 查询历史项
#[derive(Debug, Serialize)]
pub struct QueryHistoryItem {
    pub id: String,
    pub dataset_id: String,
    pub dataset_name: String,
    pub status: String,
    pub row_count: u64,
    pub execution_time_ms: u64,
    pub created_at: String,
    pub created_by: String,
}

/// 查询历史详情
#[derive(Debug, Serialize)]
pub struct QueryHistoryDetail {
    pub id: String,
    pub dataset_id: String,
    pub dataset_name: String,
    pub status: String,
    pub fields: Vec<String>,
    pub filters: Vec<serde_json::Value>,
    pub sort: Vec<serde_json::Value>,
    pub generated_sql: String,
    pub row_count: u64,
    pub execution_time_ms: u64,
    pub from_cache: bool,
    pub error: Option<String>,
    pub created_at: String,
    pub created_by: String,
}

/// 分页响应
#[derive(Debug, Serialize)]
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,
    pub total: u64,
    pub page: u32,
    pub page_size: u32,
}

/// 获取查询历史列表
pub async fn list_query_history(
    Query(query): Query<ListHistoryQuery>,
) -> Result<Json<PaginatedResponse<QueryHistoryItem>>, (StatusCode, String)> {
    let page = query.page.unwrap_or(1);
    let page_size = query.page_size.unwrap_or(20);

    // TODO: 从数据库查询历史记录

    Ok(Json(PaginatedResponse {
        data: vec![
            QueryHistoryItem {
                id: "q_001".to_string(),
                dataset_id: "ds_001".to_string(),
                dataset_name: "Sales Analytics".to_string(),
                status: "completed".to_string(),
                row_count: 1500,
                execution_time_ms: 850,
                created_at: "2024-01-15T10:30:00Z".to_string(),
                created_by: "user_001".to_string(),
            },
            QueryHistoryItem {
                id: "q_002".to_string(),
                dataset_id: "ds_001".to_string(),
                dataset_name: "Sales Analytics".to_string(),
                status: "completed".to_string(),
                row_count: 25000,
                execution_time_ms: 2500,
                created_at: "2024-01-15T09:00:00Z".to_string(),
                created_by: "user_001".to_string(),
            },
            QueryHistoryItem {
                id: "q_003".to_string(),
                dataset_id: "ds_002".to_string(),
                dataset_name: "Marketing Metrics".to_string(),
                status: "failed".to_string(),
                row_count: 0,
                execution_time_ms: 5000,
                created_at: "2024-01-14T18:00:00Z".to_string(),
                created_by: "user_002".to_string(),
            },
        ],
        total: 3,
        page,
        page_size,
    }))
}

/// 获取查询详情
pub async fn get_query_detail(
    Path(id): Path<String>,
) -> Result<Json<QueryHistoryDetail>, (StatusCode, String)> {
    // TODO: 从数据库获取详情

    Ok(Json(QueryHistoryDetail {
        id,
        dataset_id: "ds_001".to_string(),
        dataset_name: "Sales Analytics".to_string(),
        status: "completed".to_string(),
        fields: vec![
            "order_month".to_string(),
            "total_revenue".to_string(),
            "order_count".to_string(),
        ],
        filters: vec![
            serde_json::json!({
                "field_id": "status",
                "operator": "eq",
                "value": "completed"
            }),
        ],
        sort: vec![
            serde_json::json!({
                "field_id": "order_month",
                "direction": "desc"
            }),
        ],
        generated_sql: "SELECT date_trunc('month', created_at) as order_month, SUM(total) as total_revenue, COUNT(*) as order_count FROM orders WHERE status = 'completed' GROUP BY 1 ORDER BY 1 DESC".to_string(),
        row_count: 1500,
        execution_time_ms: 850,
        from_cache: false,
        error: None,
        created_at: "2024-01-15T10:30:00Z".to_string(),
        created_by: "user_001".to_string(),
    }))
}
