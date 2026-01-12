//! 字段管理处理器
//!
//! 处理字段的配置、添加、更新和删除操作。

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
// 字段管理处理器
// ============================================================================

/// 获取数据集的所有字段
///
/// GET /datasets/:id/fields
pub async fn list_fields(
    State(state): State<AppState>,
    Extension(user): Extension<UserContext>,
    Path(dataset_id): Path<String>,
) -> ApiResult<Vec<FieldResponse>> {
    let ctx = ServiceContext::from(&user);
    let result = state
        .dataset_service
        .list_fields(&ctx, &dataset_id)
        .await
        .map_err(ApiError::from)?;

    Ok(Json(result))
}

/// 添加字段到数据集
///
/// POST /datasets/:id/fields
pub async fn add_field(
    State(state): State<AppState>,
    Extension(user): Extension<UserContext>,
    Path(dataset_id): Path<String>,
    Json(req): Json<AddFieldRequest>,
) -> Result<(StatusCode, Json<FieldResponse>), ApiError> {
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
        .add_field(&ctx, &dataset_id, req)
        .await
        .map_err(ApiError::from)?;

    Ok((StatusCode::CREATED, Json(result)))
}

/// 更新字段配置
///
/// PUT /datasets/:id/fields/:field_id
pub async fn update_field(
    State(state): State<AppState>,
    Extension(user): Extension<UserContext>,
    Path((dataset_id, field_id)): Path<(String, String)>,
    Json(req): Json<UpdateFieldRequest>,
) -> ApiResult<FieldResponse> {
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
        .update_field(&ctx, &dataset_id, &field_id, req)
        .await
        .map_err(ApiError::from)?;

    Ok(Json(result))
}

/// 删除字段
///
/// DELETE /datasets/:id/fields/:field_id
pub async fn remove_field(
    State(state): State<AppState>,
    Extension(user): Extension<UserContext>,
    Path((dataset_id, field_id)): Path<(String, String)>,
) -> Result<StatusCode, ApiError> {
    let ctx = ServiceContext::from(&user);
    state
        .dataset_service
        .remove_field(&ctx, &dataset_id, &field_id)
        .await
        .map_err(ApiError::from)?;

    Ok(StatusCode::NO_CONTENT)
}

/// 批量更新字段配置
///
/// PUT /datasets/:id/fields/batch
pub async fn batch_update_fields(
    State(state): State<AppState>,
    Extension(user): Extension<UserContext>,
    Path(dataset_id): Path<String>,
    Json(updates): Json<Vec<BatchFieldUpdate>>,
) -> ApiResult<Vec<FieldResponse>> {
    let ctx = ServiceContext::from(&user);
    let mut results = Vec::new();

    // 逐个更新字段
    for update in updates {
        if let Err(e) = update.req.validate() {
            return Err(ApiError {
                code: "VALIDATION_ERROR".to_string(),
                message: format!("字段 {} 验证失败: {}", update.field_id, e),
                details: None,
            });
        }

        let result = state
            .dataset_service
            .update_field(&ctx, &dataset_id, &update.field_id, update.req)
            .await
            .map_err(ApiError::from)?;

        results.push(result);
    }

    Ok(Json(results))
}

/// 批量字段更新项
#[derive(Debug, serde::Deserialize)]
pub struct BatchFieldUpdate {
    pub field_id: String,
    pub req: UpdateFieldRequest,
}

/// 设置字段可见性
///
/// PUT /datasets/:id/fields/:field_id/visibility
pub async fn set_field_visibility(
    State(state): State<AppState>,
    Extension(user): Extension<UserContext>,
    Path((dataset_id, field_id)): Path<(String, String)>,
    Json(req): Json<SetVisibilityRequest>,
) -> ApiResult<FieldResponse> {
    let ctx = ServiceContext::from(&user);
    let update_req = UpdateFieldRequest {
        display_name: None,
        field_type: None,
        aggregation: None,
        format: None,
        hidden: Some(!req.visible),
        description: None,
    };

    let result = state
        .dataset_service
        .update_field(&ctx, &dataset_id, &field_id, update_req)
        .await
        .map_err(ApiError::from)?;

    Ok(Json(result))
}

/// 设置可见性请求
#[derive(Debug, serde::Deserialize)]
pub struct SetVisibilityRequest {
    pub visible: bool,
}

/// 设置字段聚合方式
///
/// PUT /datasets/:id/fields/:field_id/aggregation
pub async fn set_field_aggregation(
    State(state): State<AppState>,
    Extension(user): Extension<UserContext>,
    Path((dataset_id, field_id)): Path<(String, String)>,
    Json(req): Json<SetAggregationRequest>,
) -> ApiResult<FieldResponse> {
    let ctx = ServiceContext::from(&user);
    let update_req = UpdateFieldRequest {
        display_name: None,
        field_type: None,
        aggregation: Some(req.aggregation),
        format: None,
        hidden: None,
        description: None,
    };

    let result = state
        .dataset_service
        .update_field(&ctx, &dataset_id, &field_id, update_req)
        .await
        .map_err(ApiError::from)?;

    Ok(Json(result))
}

/// 设置聚合请求
#[derive(Debug, serde::Deserialize)]
pub struct SetAggregationRequest {
    pub aggregation: AggregationType,
}

/// 设置字段格式
///
/// PUT /datasets/:id/fields/:field_id/format
pub async fn set_field_format(
    State(state): State<AppState>,
    Extension(user): Extension<UserContext>,
    Path((dataset_id, field_id)): Path<(String, String)>,
    Json(format): Json<FieldFormat>,
) -> ApiResult<FieldResponse> {
    let ctx = ServiceContext::from(&user);
    let update_req = UpdateFieldRequest {
        display_name: None,
        field_type: None,
        aggregation: None,
        format: Some(format),
        hidden: None,
        description: None,
    };

    let result = state
        .dataset_service
        .update_field(&ctx, &dataset_id, &field_id, update_req)
        .await
        .map_err(ApiError::from)?;

    Ok(Json(result))
}
