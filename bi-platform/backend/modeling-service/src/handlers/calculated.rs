//! 计算字段管理处理器
//!
//! 处理计算字段的创建、更新、删除和表达式验证。

use axum::{
    extract::{Extension, Path, State},
    http::StatusCode,
    Json,
};
use validator::Validate;

use crate::handlers::dataset::{ApiError, AppState, UserContext};
use crate::models::*;
use crate::services::ServiceContext;

type ApiResult<T> = Result<Json<T>, ApiError>;

// ============================================================================
// 计算字段管理处理器
// ============================================================================

/// 获取计算字段列表
///
/// GET /datasets/:id/calculated-fields
pub async fn list_calculated_fields(
    State(state): State<AppState>,
    Extension(user): Extension<UserContext>,
    Path(dataset_id): Path<String>,
) -> ApiResult<Vec<CalculatedFieldResponse>> {
    let ctx = ServiceContext::from(&user);
    let result = state
        .dataset_service
        .list_calculated_fields(&ctx, &dataset_id)
        .await
        .map_err(ApiError::from)?;

    Ok(Json(result))
}

/// 添加计算字段
///
/// POST /datasets/:id/calculated-fields
pub async fn add_calculated_field(
    State(state): State<AppState>,
    Extension(user): Extension<UserContext>,
    Path(dataset_id): Path<String>,
    Json(req): Json<AddCalculatedFieldRequest>,
) -> Result<(StatusCode, Json<CalculatedFieldResponse>), ApiError> {
    // 参数验证
    if let Err(e) = req.validate() {
        return Err(ApiError {
            code: "VALIDATION_ERROR".to_string(),
            message: e.to_string(),
            details: None,
        });
    }

    let ctx = ServiceContext::from(&user);
    let result = state
        .dataset_service
        .add_calculated_field(&ctx, &dataset_id, req)
        .await
        .map_err(ApiError::from)?;

    Ok((StatusCode::CREATED, Json(result)))
}

/// 更新计算字段
///
/// PUT /datasets/:id/calculated-fields/:field_id
pub async fn update_calculated_field(
    State(state): State<AppState>,
    Extension(user): Extension<UserContext>,
    Path((dataset_id, field_id)): Path<(String, String)>,
    Json(req): Json<UpdateCalculatedFieldRequest>,
) -> ApiResult<CalculatedFieldResponse> {
    // 参数验证
    if let Err(e) = req.validate() {
        return Err(ApiError {
            code: "VALIDATION_ERROR".to_string(),
            message: e.to_string(),
            details: None,
        });
    }

    let ctx = ServiceContext::from(&user);
    let result = state
        .dataset_service
        .update_calculated_field(&ctx, &dataset_id, &field_id, req)
        .await
        .map_err(ApiError::from)?;

    Ok(Json(result))
}

/// 删除计算字段
///
/// DELETE /datasets/:id/calculated-fields/:field_id
pub async fn remove_calculated_field(
    State(state): State<AppState>,
    Extension(user): Extension<UserContext>,
    Path((dataset_id, field_id)): Path<(String, String)>,
) -> Result<StatusCode, ApiError> {
    let ctx = ServiceContext::from(&user);
    state
        .dataset_service
        .remove_calculated_field(&ctx, &dataset_id, &field_id)
        .await
        .map_err(ApiError::from)?;

    Ok(StatusCode::NO_CONTENT)
}

/// 验证表达式
///
/// POST /datasets/:id/validate-expression
pub async fn validate_expression(
    State(state): State<AppState>,
    Extension(user): Extension<UserContext>,
    Path(dataset_id): Path<String>,
    Json(req): Json<ValidateExpressionRequest>,
) -> ApiResult<ValidateExpressionResponse> {
    // 参数验证
    if let Err(e) = req.validate() {
        return Err(ApiError {
            code: "VALIDATION_ERROR".to_string(),
            message: e.to_string(),
            details: None,
        });
    }

    let ctx = ServiceContext::from(&user);
    let result = state
        .dataset_service
        .validate_expression(&ctx, &dataset_id, &req.expression)
        .await
        .map_err(ApiError::from)?;

    Ok(Json(result))
}

/// 获取可用的函数列表
///
/// GET /datasets/:id/available-functions
pub async fn list_available_functions(
    Extension(_user): Extension<UserContext>,
    Path(_dataset_id): Path<String>,
) -> ApiResult<Vec<FunctionInfo>> {
    // 返回可用于计算字段表达式的函数列表
    let functions = vec![
        // 聚合函数
        FunctionInfo {
            name: "SUM".to_string(),
            category: FunctionCategory::Aggregation,
            description: "计算数值列的总和".to_string(),
            syntax: "SUM(field)".to_string(),
            examples: vec!["SUM(sales_amount)".to_string()],
        },
        FunctionInfo {
            name: "AVG".to_string(),
            category: FunctionCategory::Aggregation,
            description: "计算数值列的平均值".to_string(),
            syntax: "AVG(field)".to_string(),
            examples: vec!["AVG(order_value)".to_string()],
        },
        FunctionInfo {
            name: "COUNT".to_string(),
            category: FunctionCategory::Aggregation,
            description: "计算行数".to_string(),
            syntax: "COUNT(field) 或 COUNT(*)".to_string(),
            examples: vec!["COUNT(*)".to_string(), "COUNT(customer_id)".to_string()],
        },
        FunctionInfo {
            name: "COUNT_DISTINCT".to_string(),
            category: FunctionCategory::Aggregation,
            description: "计算不重复值的数量".to_string(),
            syntax: "COUNT_DISTINCT(field)".to_string(),
            examples: vec!["COUNT_DISTINCT(customer_id)".to_string()],
        },
        FunctionInfo {
            name: "MIN".to_string(),
            category: FunctionCategory::Aggregation,
            description: "获取最小值".to_string(),
            syntax: "MIN(field)".to_string(),
            examples: vec!["MIN(price)".to_string()],
        },
        FunctionInfo {
            name: "MAX".to_string(),
            category: FunctionCategory::Aggregation,
            description: "获取最大值".to_string(),
            syntax: "MAX(field)".to_string(),
            examples: vec!["MAX(price)".to_string()],
        },
        // 数学函数
        FunctionInfo {
            name: "ROUND".to_string(),
            category: FunctionCategory::Math,
            description: "四舍五入到指定小数位".to_string(),
            syntax: "ROUND(value, decimals)".to_string(),
            examples: vec!["ROUND(price, 2)".to_string()],
        },
        FunctionInfo {
            name: "FLOOR".to_string(),
            category: FunctionCategory::Math,
            description: "向下取整".to_string(),
            syntax: "FLOOR(value)".to_string(),
            examples: vec!["FLOOR(rating)".to_string()],
        },
        FunctionInfo {
            name: "CEIL".to_string(),
            category: FunctionCategory::Math,
            description: "向上取整".to_string(),
            syntax: "CEIL(value)".to_string(),
            examples: vec!["CEIL(shipping_days)".to_string()],
        },
        FunctionInfo {
            name: "ABS".to_string(),
            category: FunctionCategory::Math,
            description: "获取绝对值".to_string(),
            syntax: "ABS(value)".to_string(),
            examples: vec!["ABS(profit_loss)".to_string()],
        },
        // 字符串函数
        FunctionInfo {
            name: "CONCAT".to_string(),
            category: FunctionCategory::String,
            description: "连接字符串".to_string(),
            syntax: "CONCAT(str1, str2, ...)".to_string(),
            examples: vec!["CONCAT(first_name, ' ', last_name)".to_string()],
        },
        FunctionInfo {
            name: "UPPER".to_string(),
            category: FunctionCategory::String,
            description: "转换为大写".to_string(),
            syntax: "UPPER(str)".to_string(),
            examples: vec!["UPPER(status)".to_string()],
        },
        FunctionInfo {
            name: "LOWER".to_string(),
            category: FunctionCategory::String,
            description: "转换为小写".to_string(),
            syntax: "LOWER(str)".to_string(),
            examples: vec!["LOWER(category)".to_string()],
        },
        FunctionInfo {
            name: "SUBSTRING".to_string(),
            category: FunctionCategory::String,
            description: "提取子字符串".to_string(),
            syntax: "SUBSTRING(str, start, length)".to_string(),
            examples: vec!["SUBSTRING(product_code, 1, 3)".to_string()],
        },
        // 日期函数
        FunctionInfo {
            name: "YEAR".to_string(),
            category: FunctionCategory::Date,
            description: "提取年份".to_string(),
            syntax: "YEAR(date)".to_string(),
            examples: vec!["YEAR(order_date)".to_string()],
        },
        FunctionInfo {
            name: "MONTH".to_string(),
            category: FunctionCategory::Date,
            description: "提取月份".to_string(),
            syntax: "MONTH(date)".to_string(),
            examples: vec!["MONTH(created_at)".to_string()],
        },
        FunctionInfo {
            name: "DAY".to_string(),
            category: FunctionCategory::Date,
            description: "提取日".to_string(),
            syntax: "DAY(date)".to_string(),
            examples: vec!["DAY(birth_date)".to_string()],
        },
        FunctionInfo {
            name: "DATEDIFF".to_string(),
            category: FunctionCategory::Date,
            description: "计算日期差".to_string(),
            syntax: "DATEDIFF(unit, date1, date2)".to_string(),
            examples: vec!["DATEDIFF('day', order_date, ship_date)".to_string()],
        },
        // 逻辑函数
        FunctionInfo {
            name: "IF".to_string(),
            category: FunctionCategory::Logic,
            description: "条件判断".to_string(),
            syntax: "IF(condition, then_value, else_value)".to_string(),
            examples: vec!["IF(status = 'active', 1, 0)".to_string()],
        },
        FunctionInfo {
            name: "CASE".to_string(),
            category: FunctionCategory::Logic,
            description: "多条件判断".to_string(),
            syntax: "CASE WHEN condition1 THEN value1 WHEN condition2 THEN value2 ELSE default END".to_string(),
            examples: vec!["CASE WHEN score >= 90 THEN 'A' WHEN score >= 80 THEN 'B' ELSE 'C' END".to_string()],
        },
        FunctionInfo {
            name: "COALESCE".to_string(),
            category: FunctionCategory::Logic,
            description: "返回第一个非空值".to_string(),
            syntax: "COALESCE(value1, value2, ...)".to_string(),
            examples: vec!["COALESCE(shipping_address, billing_address)".to_string()],
        },
        FunctionInfo {
            name: "NULLIF".to_string(),
            category: FunctionCategory::Logic,
            description: "如果两值相等则返回 NULL".to_string(),
            syntax: "NULLIF(value1, value2)".to_string(),
            examples: vec!["NULLIF(value, 0)".to_string()],
        },
    ];

    Ok(Json(functions))
}

/// 函数信息
#[derive(Debug, serde::Serialize)]
pub struct FunctionInfo {
    pub name: String,
    pub category: FunctionCategory,
    pub description: String,
    pub syntax: String,
    pub examples: Vec<String>,
}

/// 函数类别
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FunctionCategory {
    Aggregation,
    Math,
    String,
    Date,
    Logic,
}
