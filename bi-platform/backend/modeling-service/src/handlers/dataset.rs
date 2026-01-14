//! 数据集管理处理器
//!
//! 处理数据集 CRUD、发布、版本管理和数据预览相关的 HTTP 请求。

use axum::{
    extract::{Extension, Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use validator::Validate;

use crate::models::*;
use crate::services::{DatasetService, DatasetServiceError, ServiceContext};

// ============================================================================
// 共享状态
// ============================================================================

/// 应用状态（包含服务实例）
#[derive(Clone)]
pub struct AppState {
    pub dataset_service: Arc<DatasetService>,
}

/// 用户上下文（从认证中间件提取）
#[derive(Clone, Debug)]
pub struct UserContext {
    pub tenant_id: String,
    pub user_id: String,
    pub workspace_id: Option<String>,
}

impl From<&UserContext> for ServiceContext {
    fn from(ctx: &UserContext) -> Self {
        let mut sc = ServiceContext::new(&ctx.tenant_id, &ctx.user_id);
        if let Some(ref ws) = ctx.workspace_id {
            sc = sc.with_workspace(ws);
        }
        sc
    }
}

// ============================================================================
// 查询参数
// ============================================================================

/// 数据集列表查询参数
#[derive(Debug, Deserialize)]
pub struct ListDatasetsQuery {
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub workspace_id: Option<String>,
    pub datasource_id: Option<String>,
    pub status: Option<String>,
    pub search: Option<String>,
}

/// 预览数据查询参数
#[derive(Debug, Deserialize)]
pub struct PreviewDataQuery {
    pub limit: Option<u32>,
}

// ============================================================================
// 错误响应
// ============================================================================

/// API 错误响应
#[derive(Debug, Serialize)]
pub struct ApiError {
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        let status = match self.code.as_str() {
            "NOT_FOUND" => StatusCode::NOT_FOUND,
            "VALIDATION_ERROR" => StatusCode::BAD_REQUEST,
            "CONFLICT" => StatusCode::CONFLICT,
            "FORBIDDEN" => StatusCode::FORBIDDEN,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        };

        (status, Json(self)).into_response()
    }
}

impl From<DatasetServiceError> for ApiError {
    fn from(err: DatasetServiceError) -> Self {
        match err {
            DatasetServiceError::NotFound(id) => Self {
                code: "NOT_FOUND".to_string(),
                message: format!("数据集不存在: {}", id),
                details: None,
            },
            DatasetServiceError::NameAlreadyExists(name) => Self {
                code: "CONFLICT".to_string(),
                message: format!("数据集名称已存在: {}", name),
                details: None,
            },
            DatasetServiceError::InvalidConfig(msg) => Self {
                code: "VALIDATION_ERROR".to_string(),
                message: msg,
                details: None,
            },
            DatasetServiceError::ExpressionError(msg) => Self {
                code: "VALIDATION_ERROR".to_string(),
                message: format!("表达式错误: {}", msg),
                details: None,
            },
            DatasetServiceError::CircularDependency => Self {
                code: "VALIDATION_ERROR".to_string(),
                message: "存在循环依赖".to_string(),
                details: None,
            },
            DatasetServiceError::TableNotFound(id) => Self {
                code: "NOT_FOUND".to_string(),
                message: format!("表不存在: {}", id),
                details: None,
            },
            DatasetServiceError::FieldNotFound(id) => Self {
                code: "NOT_FOUND".to_string(),
                message: format!("字段不存在: {}", id),
                details: None,
            },
            DatasetServiceError::RelationshipNotFound(id) => Self {
                code: "NOT_FOUND".to_string(),
                message: format!("关系不存在: {}", id),
                details: None,
            },
            DatasetServiceError::CalculatedFieldNotFound(id) => Self {
                code: "NOT_FOUND".to_string(),
                message: format!("计算字段不存在: {}", id),
                details: None,
            },
            DatasetServiceError::VersionNotFound(v) => Self {
                code: "NOT_FOUND".to_string(),
                message: format!("版本不存在: {}", v),
                details: None,
            },
            DatasetServiceError::CannotDelete(reason) => Self {
                code: "CONFLICT".to_string(),
                message: format!("无法删除: {}", reason),
                details: None,
            },
            DatasetServiceError::ValidationFailed(msg) => Self {
                code: "VALIDATION_ERROR".to_string(),
                message: msg,
                details: None,
            },
            _ => Self {
                code: "INTERNAL_ERROR".to_string(),
                message: "内部服务错误".to_string(),
                details: None,
            },
        }
    }
}

type ApiResult<T> = Result<Json<T>, ApiError>;

// ============================================================================
// 数据集 CRUD 处理器
// ============================================================================

/// 获取数据集列表
///
/// GET /datasets
pub async fn list_datasets(
    State(state): State<AppState>,
    Extension(user): Extension<UserContext>,
    Query(query): Query<ListDatasetsQuery>,
) -> ApiResult<PaginatedResponse<DatasetListItem>> {
    let ctx = ServiceContext::from(&user);
    let page = query.page.unwrap_or(1);
    let page_size = query.page_size.unwrap_or(20).min(100);

    let result = state
        .dataset_service
        .list_datasets(
            &ctx,
            query.workspace_id.as_deref(),
            query.datasource_id.as_deref(),
            query.status.as_deref(),
            query.search.as_deref(),
            page,
            page_size,
        )
        .await
        .map_err(ApiError::from)?;

    Ok(Json(result))
}

/// 创建数据集
///
/// POST /datasets
pub async fn create_dataset(
    State(state): State<AppState>,
    Extension(user): Extension<UserContext>,
    Json(req): Json<CreateDatasetRequest>,
) -> Result<(StatusCode, Json<DatasetDetailResponse>), ApiError> {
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
        .create_dataset(&ctx, req)
        .await
        .map_err(ApiError::from)?;

    Ok((StatusCode::CREATED, Json(result)))
}

/// 获取数据集详情
///
/// GET /datasets/:id
pub async fn get_dataset(
    State(state): State<AppState>,
    Extension(user): Extension<UserContext>,
    Path(id): Path<String>,
) -> ApiResult<DatasetDetailResponse> {
    let ctx = ServiceContext::from(&user);
    let result = state
        .dataset_service
        .get_dataset(&ctx, &id)
        .await
        .map_err(ApiError::from)?;

    Ok(Json(result))
}

/// 更新数据集
///
/// PUT /datasets/:id
pub async fn update_dataset(
    State(state): State<AppState>,
    Extension(user): Extension<UserContext>,
    Path(id): Path<String>,
    Json(req): Json<UpdateDatasetRequest>,
) -> ApiResult<DatasetDetailResponse> {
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
        .update_dataset(&ctx, &id, req)
        .await
        .map_err(ApiError::from)?;

    Ok(Json(result))
}

/// 删除数据集
///
/// DELETE /datasets/:id
pub async fn delete_dataset(
    State(state): State<AppState>,
    Extension(user): Extension<UserContext>,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let ctx = ServiceContext::from(&user);
    state
        .dataset_service
        .delete_dataset(&ctx, &id)
        .await
        .map_err(ApiError::from)?;

    Ok(StatusCode::NO_CONTENT)
}

// ============================================================================
// 发布和版本管理处理器
// ============================================================================

/// 发布数据集
///
/// POST /datasets/:id/publish
pub async fn publish_dataset(
    State(state): State<AppState>,
    Extension(user): Extension<UserContext>,
    Path(id): Path<String>,
    Json(req): Json<Option<PublishDatasetRequest>>,
) -> ApiResult<DatasetDetailResponse> {
    let ctx = ServiceContext::from(&user);
    let change_summary = req.and_then(|r| r.change_summary);

    let result = state
        .dataset_service
        .publish_dataset(&ctx, &id, change_summary.as_deref())
        .await
        .map_err(ApiError::from)?;

    Ok(Json(result))
}

/// 获取版本列表
///
/// GET /datasets/:id/versions
pub async fn list_versions(
    State(state): State<AppState>,
    Extension(user): Extension<UserContext>,
    Path(id): Path<String>,
) -> ApiResult<Vec<VersionResponse>> {
    let ctx = ServiceContext::from(&user);
    let result = state
        .dataset_service
        .list_versions(&ctx, &id)
        .await
        .map_err(ApiError::from)?;

    Ok(Json(result))
}

/// 获取特定版本
///
/// GET /datasets/:id/versions/:version
pub async fn get_version(
    State(state): State<AppState>,
    Extension(user): Extension<UserContext>,
    Path((id, version)): Path<(String, i32)>,
) -> ApiResult<DatasetDetailResponse> {
    let ctx = ServiceContext::from(&user);
    let result = state
        .dataset_service
        .get_version(&ctx, &id, version)
        .await
        .map_err(ApiError::from)?;

    Ok(Json(result))
}

// ============================================================================
// 数据预览和验证处理器
// ============================================================================

/// 预览数据
///
/// GET /datasets/:id/preview
pub async fn preview_data(
    State(state): State<AppState>,
    Extension(user): Extension<UserContext>,
    Path(id): Path<String>,
    Query(query): Query<PreviewDataQuery>,
) -> ApiResult<PreviewDataResponse> {
    let ctx = ServiceContext::from(&user);
    let _limit = query.limit.unwrap_or(100).min(1000);

    // 获取数据集以验证其存在
    let dataset = state
        .dataset_service
        .get_dataset(&ctx, &id)
        .await
        .map_err(ApiError::from)?;

    // 构建预览响应
    // 实际实现中，这里应该调用查询服务执行 SQL 并返回数据
    // 这里返回模拟数据
    let columns: Vec<ColumnInfo> = dataset
        .tables
        .first()
        .map(|t| {
            t.fields
                .iter()
                .take(10)
                .map(|f| ColumnInfo {
                    name: f.name.clone(),
                    display_name: f.display_name.clone(),
                    data_type: f.data_type.clone(),
                })
                .collect()
        })
        .unwrap_or_default();

    Ok(Json(PreviewDataResponse {
        columns,
        rows: vec![],
        total_rows: 0,
        truncated: false,
    }))
}

/// 验证数据模型
///
/// POST /datasets/:id/validate
pub async fn validate_model(
    State(state): State<AppState>,
    Extension(user): Extension<UserContext>,
    Path(id): Path<String>,
) -> ApiResult<ModelValidationResult> {
    let ctx = ServiceContext::from(&user);
    let result = state
        .dataset_service
        .validate_model(&ctx, &id)
        .await
        .map_err(ApiError::from)?;

    Ok(Json(result))
}

// ============================================================================
// 画布状态处理器
// ============================================================================

/// 获取画布状态
///
/// GET /datasets/:id/canvas
pub async fn get_canvas_state(
    State(state): State<AppState>,
    Extension(user): Extension<UserContext>,
    Path(id): Path<String>,
) -> ApiResult<Option<CanvasState>> {
    let ctx = ServiceContext::from(&user);
    let result = state
        .dataset_service
        .get_canvas_state(&ctx, &id)
        .await
        .map_err(ApiError::from)?;

    Ok(Json(result))
}

/// 保存画布状态
///
/// PUT /datasets/:id/canvas
pub async fn save_canvas_state(
    State(state): State<AppState>,
    Extension(user): Extension<UserContext>,
    Path(id): Path<String>,
    Json(req): Json<SaveCanvasStateRequest>,
) -> Result<StatusCode, ApiError> {
    let ctx = ServiceContext::from(&user);
    state
        .dataset_service
        .save_canvas_state(&ctx, &id, &req.canvas_state)
        .await
        .map_err(ApiError::from)?;

    Ok(StatusCode::NO_CONTENT)
}

// ============================================================================
// 计算字段处理器
// ============================================================================

/// 列出计算字段
///
/// GET /datasets/:id/calculated-fields
pub async fn list_calculated_fields(
    State(state): State<AppState>,
    Extension(user): Extension<UserContext>,
    Path(id): Path<String>,
) -> ApiResult<Vec<CalculatedFieldResponse>> {
    let ctx = ServiceContext::from(&user);
    let result = state
        .dataset_service
        .list_calculated_fields(&ctx, &id)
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
    Path(id): Path<String>,
    Json(req): Json<AddCalculatedFieldRequest>,
) -> Result<(StatusCode, Json<CalculatedFieldResponse>), ApiError> {
    let ctx = ServiceContext::from(&user);
    let result = state
        .dataset_service
        .add_calculated_field(&ctx, &id, req)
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
    Path((id, field_id)): Path<(String, String)>,
    Json(req): Json<UpdateCalculatedFieldRequest>,
) -> ApiResult<CalculatedFieldResponse> {
    let ctx = ServiceContext::from(&user);
    let result = state
        .dataset_service
        .update_calculated_field(&ctx, &id, &field_id, req)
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
    Path((id, field_id)): Path<(String, String)>,
) -> Result<StatusCode, ApiError> {
    let ctx = ServiceContext::from(&user);
    state
        .dataset_service
        .remove_calculated_field(&ctx, &id, &field_id)
        .await
        .map_err(ApiError::from)?;

    Ok(StatusCode::NO_CONTENT)
}

/// 验证表达式
///
/// POST /datasets/:id/calculated-fields/validate
pub async fn validate_expression(
    State(state): State<AppState>,
    Extension(user): Extension<UserContext>,
    Path(id): Path<String>,
    Json(req): Json<ValidateExpressionRequest>,
) -> ApiResult<ValidateExpressionResponse> {
    let ctx = ServiceContext::from(&user);
    let result = state
        .dataset_service
        .validate_expression(&ctx, &id, &req.expression)
        .await
        .map_err(ApiError::from)?;

    Ok(Json(result))
}
