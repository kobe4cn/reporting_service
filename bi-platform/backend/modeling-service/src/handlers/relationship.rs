//! 关系管理处理器
//!
//! 处理表之间关系的添加、更新和删除操作。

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
// 关系管理处理器
// ============================================================================

/// 获取关系列表
///
/// GET /datasets/:id/relationships
pub async fn list_relationships(
    State(state): State<AppState>,
    Extension(user): Extension<UserContext>,
    Path(dataset_id): Path<String>,
) -> ApiResult<Vec<RelationshipResponse>> {
    let ctx = ServiceContext::from(&user);
    let result = state
        .dataset_service
        .list_relationships(&ctx, &dataset_id)
        .await
        .map_err(ApiError::from)?;

    Ok(Json(result))
}

/// 添加关系
///
/// POST /datasets/:id/relationships
pub async fn add_relationship(
    State(state): State<AppState>,
    Extension(user): Extension<UserContext>,
    Path(dataset_id): Path<String>,
    Json(req): Json<AddRelationshipRequest>,
) -> Result<(StatusCode, Json<RelationshipResponse>), ApiError> {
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
        .add_relationship(&ctx, &dataset_id, req)
        .await
        .map_err(ApiError::from)?;

    Ok((StatusCode::CREATED, Json(result)))
}

/// 更新关系
///
/// PUT /datasets/:id/relationships/:relationship_id
pub async fn update_relationship(
    State(state): State<AppState>,
    Extension(user): Extension<UserContext>,
    Path((dataset_id, relationship_id)): Path<(String, String)>,
    Json(req): Json<UpdateRelationshipRequest>,
) -> ApiResult<RelationshipResponse> {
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
        .update_relationship(&ctx, &dataset_id, &relationship_id, req)
        .await
        .map_err(ApiError::from)?;

    Ok(Json(result))
}

/// 删除关系
///
/// DELETE /datasets/:id/relationships/:relationship_id
pub async fn remove_relationship(
    State(state): State<AppState>,
    Extension(user): Extension<UserContext>,
    Path((dataset_id, relationship_id)): Path<(String, String)>,
) -> Result<StatusCode, ApiError> {
    let ctx = ServiceContext::from(&user);
    state
        .dataset_service
        .remove_relationship(&ctx, &dataset_id, &relationship_id)
        .await
        .map_err(ApiError::from)?;

    Ok(StatusCode::NO_CONTENT)
}

/// 切换关系激活状态
///
/// PUT /datasets/:id/relationships/:relationship_id/toggle
pub async fn toggle_relationship(
    State(state): State<AppState>,
    Extension(user): Extension<UserContext>,
    Path((dataset_id, relationship_id)): Path<(String, String)>,
    Json(req): Json<ToggleRelationshipRequest>,
) -> ApiResult<RelationshipResponse> {
    let ctx = ServiceContext::from(&user);
    let update_req = UpdateRelationshipRequest {
        name: None,
        relationship_type: None,
        join_type: None,
        active: Some(req.active),
    };

    let result = state
        .dataset_service
        .update_relationship(&ctx, &dataset_id, &relationship_id, update_req)
        .await
        .map_err(ApiError::from)?;

    Ok(Json(result))
}

/// 切换关系请求
#[derive(Debug, serde::Deserialize)]
pub struct ToggleRelationshipRequest {
    pub active: bool,
}

/// 设置关系的 Join 类型
///
/// PUT /datasets/:id/relationships/:relationship_id/join-type
pub async fn set_join_type(
    State(state): State<AppState>,
    Extension(user): Extension<UserContext>,
    Path((dataset_id, relationship_id)): Path<(String, String)>,
    Json(req): Json<SetJoinTypeRequest>,
) -> ApiResult<RelationshipResponse> {
    let ctx = ServiceContext::from(&user);
    let update_req = UpdateRelationshipRequest {
        name: None,
        relationship_type: None,
        join_type: Some(req.join_type),
        active: None,
    };

    let result = state
        .dataset_service
        .update_relationship(&ctx, &dataset_id, &relationship_id, update_req)
        .await
        .map_err(ApiError::from)?;

    Ok(Json(result))
}

/// 设置 Join 类型请求
#[derive(Debug, serde::Deserialize)]
pub struct SetJoinTypeRequest {
    pub join_type: JoinType,
}
