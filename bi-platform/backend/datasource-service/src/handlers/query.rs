//! 查询执行处理器

use axum::{
    extract::Path,
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use validator::Validate;

/// 执行查询请求
#[derive(Debug, Deserialize, Validate)]
pub struct ExecuteQueryRequest {
    #[validate(length(min = 1, max = 100000, message = "SQL 长度应在1-100000之间"))]
    pub sql: String,
    #[validate(range(min = 1, max = 10000, message = "限制应在1-10000之间"))]
    pub limit: Option<u32>,
    pub timeout_seconds: Option<u32>,
    pub parameters: Option<Vec<serde_json::Value>>,
}

/// 查询结果响应
#[derive(Debug, Serialize)]
pub struct QueryResultResponse {
    pub columns: Vec<ColumnInfo>,
    pub rows: Vec<Vec<serde_json::Value>>,
    pub row_count: u64,
    pub execution_time_ms: u64,
    pub truncated: bool,
}

/// 列信息
#[derive(Debug, Serialize)]
pub struct ColumnInfo {
    pub name: String,
    pub data_type: String,
}

/// 验证查询请求
#[derive(Debug, Deserialize, Validate)]
pub struct ValidateQueryRequest {
    #[validate(length(min = 1, max = 100000, message = "SQL 长度应在1-100000之间"))]
    pub sql: String,
}

/// 验证查询响应
#[derive(Debug, Serialize)]
pub struct ValidateQueryResponse {
    pub valid: bool,
    pub error_message: Option<String>,
    pub error_position: Option<u32>,
    pub estimated_rows: Option<u64>,
    pub columns: Option<Vec<ColumnInfo>>,
}

/// 执行查询
pub async fn execute_query(
    Path(id): Path<String>,
    Json(req): Json<ExecuteQueryRequest>,
) -> Result<Json<QueryResultResponse>, (StatusCode, String)> {
    // 验证请求
    if let Err(e) = req.validate() {
        return Err((StatusCode::BAD_REQUEST, e.to_string()));
    }

    // 安全检查: 只允许 SELECT 语句
    let sql_upper = req.sql.trim().to_uppercase();
    if !sql_upper.starts_with("SELECT") && !sql_upper.starts_with("WITH") {
        return Err((
            StatusCode::BAD_REQUEST,
            "只允许执行 SELECT 查询".to_string(),
        ));
    }

    // 检查危险关键字
    let dangerous_keywords = ["DROP", "DELETE", "UPDATE", "INSERT", "ALTER", "TRUNCATE", "GRANT", "REVOKE"];
    for keyword in dangerous_keywords {
        if sql_upper.contains(keyword) {
            return Err((
                StatusCode::BAD_REQUEST,
                format!("查询中不允许使用 {} 关键字", keyword),
            ));
        }
    }

    // TODO: 实现查询执行逻辑
    // 1. 获取数据源连接
    // 2. 添加 LIMIT 如果没有
    // 3. 执行查询
    // 4. 转换结果

    let limit = req.limit.unwrap_or(1000);
    let start_time = std::time::Instant::now();

    // 模拟查询执行
    let columns = vec![
        ColumnInfo {
            name: "id".to_string(),
            data_type: "uuid".to_string(),
        },
        ColumnInfo {
            name: "name".to_string(),
            data_type: "varchar".to_string(),
        },
        ColumnInfo {
            name: "amount".to_string(),
            data_type: "numeric".to_string(),
        },
        ColumnInfo {
            name: "created_at".to_string(),
            data_type: "timestamp".to_string(),
        },
    ];

    let rows = vec![
        vec![
            serde_json::json!("550e8400-e29b-41d4-a716-446655440001"),
            serde_json::json!("Order #1"),
            serde_json::json!(150.50),
            serde_json::json!("2024-01-15T10:30:00Z"),
        ],
        vec![
            serde_json::json!("550e8400-e29b-41d4-a716-446655440002"),
            serde_json::json!("Order #2"),
            serde_json::json!(299.99),
            serde_json::json!("2024-01-14T09:00:00Z"),
        ],
    ];

    let execution_time_ms = start_time.elapsed().as_millis() as u64;

    Ok(Json(QueryResultResponse {
        columns,
        rows,
        row_count: 2,
        execution_time_ms,
        truncated: false,
    }))
}

/// 验证查询
pub async fn validate_query(
    Path(id): Path<String>,
    Json(req): Json<ValidateQueryRequest>,
) -> Result<Json<ValidateQueryResponse>, (StatusCode, String)> {
    // 验证请求
    if let Err(e) = req.validate() {
        return Err((StatusCode::BAD_REQUEST, e.to_string()));
    }

    // TODO: 实现查询验证逻辑
    // 1. 获取数据源连接
    // 2. 使用 EXPLAIN 或 PREPARE 验证 SQL
    // 3. 返回验证结果

    let sql_upper = req.sql.trim().to_uppercase();

    // 基本语法检查
    if !sql_upper.starts_with("SELECT") && !sql_upper.starts_with("WITH") {
        return Ok(Json(ValidateQueryResponse {
            valid: false,
            error_message: Some("只允许 SELECT 查询".to_string()),
            error_position: Some(0),
            estimated_rows: None,
            columns: None,
        }));
    }

    // 模拟成功验证
    Ok(Json(ValidateQueryResponse {
        valid: true,
        error_message: None,
        error_position: None,
        estimated_rows: Some(1500),
        columns: Some(vec![
            ColumnInfo {
                name: "id".to_string(),
                data_type: "uuid".to_string(),
            },
            ColumnInfo {
                name: "name".to_string(),
                data_type: "varchar".to_string(),
            },
        ]),
    }))
}
