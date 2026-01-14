//! NLQ 服务 HTTP API 处理器

use crate::glossary_handlers::*;
use crate::models::*;
use crate::services::{NlqError, NlqService};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, post, put},
};
use insightflow_common::error::AppError;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// 应用状态
pub struct AppState {
    pub service: NlqService,
    pub glossary_service: crate::glossary::GlossaryService,
}

/// API 响应包装
#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    pub fn error(message: impl Into<String>) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(message.into()),
        }
    }
}

impl NlqError {
    fn status_code(&self) -> StatusCode {
        match self {
            NlqError::LlmError(_) => StatusCode::SERVICE_UNAVAILABLE,
            NlqError::ParseError(_) => StatusCode::INTERNAL_SERVER_ERROR,
            NlqError::DatasetNotFound(_) => StatusCode::NOT_FOUND,
            NlqError::SessionNotFound(_) => StatusCode::NOT_FOUND,
            NlqError::InvalidRequest(_) => StatusCode::BAD_REQUEST,
            NlqError::Timeout => StatusCode::GATEWAY_TIMEOUT,
        }
    }
}

/// AppError 的包装类型，用于实现 IntoResponse
pub struct ApiAppError(pub AppError);

impl From<AppError> for ApiAppError {
    fn from(err: AppError) -> Self {
        ApiAppError(err)
    }
}

impl IntoResponse for ApiAppError {
    fn into_response(self) -> axum::response::Response {
        let status = match self.0.http_status() {
            400 => StatusCode::BAD_REQUEST,
            401 => StatusCode::UNAUTHORIZED,
            403 => StatusCode::FORBIDDEN,
            404 => StatusCode::NOT_FOUND,
            408 => StatusCode::REQUEST_TIMEOUT,
            409 => StatusCode::CONFLICT,
            413 => StatusCode::PAYLOAD_TOO_LARGE,
            429 => StatusCode::TOO_MANY_REQUESTS,
            502 => StatusCode::BAD_GATEWAY,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        };

        let body = serde_json::json!({
            "success": false,
            "error": self.0.to_string(),
            "code": self.0.error_code(),
        });

        (status, Json(body)).into_response()
    }
}

/// 创建路由
pub fn create_router(state: Arc<AppState>) -> Router {
    Router::new()
        // NLQ 查询相关路由
        .route("/query", post(process_query))
        .route("/sessions", post(create_session))
        .route("/sessions/{id}", get(get_session))
        .route("/sessions/{id}/feedback", post(submit_feedback))
        .route("/contexts", post(register_context))
        // 术语库相关路由
        .route("/glossary/terms", post(create_term))
        .route("/glossary/terms", get(list_terms))
        .route("/glossary/terms/{id}", get(get_term))
        .route("/glossary/terms/{id}", put(update_term))
        .route("/glossary/terms/{id}", delete(delete_term))
        .route("/glossary/terms/import", post(bulk_import_terms))
        .route("/glossary/terms/export", get(export_terms))
        .route("/glossary/terms/search", post(search_terms))
        .route("/glossary/stats", get(get_glossary_stats))
        // 健康检查
        .route("/health", get(health_check))
        .with_state(state)
}

/// 处理 NLQ 查询
async fn process_query(
    State(state): State<Arc<AppState>>,
    Json(request): Json<NlqRequest>,
) -> impl IntoResponse {
    match state.service.process_query(request).await {
        Ok(response) => (StatusCode::OK, Json(ApiResponse::success(response))),
        Err(e) => (
            e.status_code(),
            Json(ApiResponse::<NlqResponse>::error(e.to_string())),
        ),
    }
}

/// 创建会话请求
#[derive(Debug, Deserialize)]
pub struct CreateSessionRequest {
    pub tenant_id: String,
    pub user_id: String,
    pub dataset_id: Option<String>,
}

/// 创建会话
async fn create_session(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreateSessionRequest>,
) -> impl IntoResponse {
    let session = state
        .service
        .create_session(&req.tenant_id, &req.user_id, req.dataset_id.as_deref())
        .await;
    (StatusCode::CREATED, Json(ApiResponse::success(session)))
}

/// 获取会话
async fn get_session(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.get_session(&id).await {
        Some(session) => (StatusCode::OK, Json(ApiResponse::success(session))),
        None => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<NlqSession>::error("Session not found")),
        ),
    }
}

/// 提交反馈请求
#[derive(Debug, Deserialize)]
pub struct SubmitFeedbackRequest {
    pub exchange_index: usize,
    pub rating: i32,
    pub correct_sql: Option<String>,
    pub comment: Option<String>,
}

/// 提交反馈
async fn submit_feedback(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(req): Json<SubmitFeedbackRequest>,
) -> impl IntoResponse {
    let feedback = UserFeedback {
        rating: req.rating,
        correct_sql: req.correct_sql,
        comment: req.comment,
        timestamp: chrono::Utc::now(),
    };

    match state
        .service
        .submit_feedback(&id, req.exchange_index, feedback)
        .await
    {
        Ok(()) => (StatusCode::OK, Json(ApiResponse::success(()))),
        Err(e) => (
            e.status_code(),
            Json(ApiResponse::<()>::error(e.to_string())),
        ),
    }
}

/// 注册数据模型上下文
async fn register_context(
    State(state): State<Arc<AppState>>,
    Json(context): Json<DataModelContext>,
) -> impl IntoResponse {
    state.service.register_model_context(context).await;
    (StatusCode::CREATED, Json(ApiResponse::success(())))
}

/// 健康检查响应
#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub service: String,
    pub version: String,
}

/// 健康检查
async fn health_check() -> impl IntoResponse {
    Json(HealthResponse {
        status: "healthy".to_string(),
        service: "nlq-service".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    fn create_test_app() -> Router {
        let service = NlqService::new(&LlmConfig::default());
        let glossary_service = crate::glossary::GlossaryService::new();
        let state = Arc::new(AppState {
            service,
            glossary_service,
        });
        create_router(state)
    }

    #[tokio::test]
    async fn test_health_check() {
        let app = create_test_app();

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }
}
