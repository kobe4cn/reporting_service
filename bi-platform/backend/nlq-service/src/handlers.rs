//! NLQ 服务 HTTP API 处理器

use crate::models::*;
use crate::services::{NlqError, NlqService};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// 应用状态
pub struct AppState {
    pub service: NlqService,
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

/// 创建路由
pub fn create_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/query", post(process_query))
        .route("/sessions", post(create_session))
        .route("/sessions/{id}", get(get_session))
        .route("/sessions/{id}/feedback", post(submit_feedback))
        .route("/contexts", post(register_context))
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
        Err(e) => (e.status_code(), Json(ApiResponse::<NlqResponse>::error(e.to_string()))),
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
        Err(e) => (e.status_code(), Json(ApiResponse::<()>::error(e.to_string()))),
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
        let state = Arc::new(AppState { service });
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
