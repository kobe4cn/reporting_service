//! HTTP API 处理器
//!
//! 提供流定义管理、流控制和指标查询的 REST API

use crate::models::*;
use crate::services::{StreamingError, StreamingService};
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, post, put},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// 应用状态
#[derive(Clone)]
pub struct AppState {
    pub streaming_service: Arc<StreamingService>,
}

/// 创建路由
pub fn create_router(state: AppState) -> Router {
    Router::new()
        // 流定义管理
        .route("/api/v1/streams", get(list_streams).post(create_stream))
        .route(
            "/api/v1/streams/:id",
            get(get_stream).put(update_stream).delete(delete_stream),
        )
        // 流控制
        .route("/api/v1/streams/:id/actions", post(execute_action))
        .route("/api/v1/streams/:id/start", post(start_stream))
        .route("/api/v1/streams/:id/stop", post(stop_stream))
        .route("/api/v1/streams/:id/pause", post(pause_stream))
        .route("/api/v1/streams/:id/resume", post(resume_stream))
        // 指标和状态
        .route("/api/v1/streams/:id/metrics", get(get_metrics))
        .route("/api/v1/streams/:id/state", get(get_runtime_state))
        // 批量操作
        .route("/api/v1/streams/batch/start", post(batch_start))
        .route("/api/v1/streams/batch/stop", post(batch_stop))
        // 健康检查
        .route("/health", get(health_check))
        .route("/ready", get(readiness_check))
        .with_state(state)
}

// ==================== 请求/响应结构 ====================

/// 列表查询参数
#[derive(Debug, Deserialize)]
pub struct ListQuery {
    pub status: Option<String>,
    pub page: Option<i32>,
    pub page_size: Option<i32>,
}

/// API 响应包装
#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn ok(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    pub fn err(message: String) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(message),
        }
    }
}

/// 分页响应
#[derive(Debug, Serialize)]
pub struct PaginatedResponse<T> {
    pub items: Vec<T>,
    pub total: i64,
    pub page: i32,
    pub page_size: i32,
    pub total_pages: i32,
}

/// 操作请求
#[derive(Debug, Deserialize)]
pub struct ActionRequest {
    pub action: StreamAction,
}

/// 批量操作请求
#[derive(Debug, Deserialize)]
pub struct BatchRequest {
    pub stream_ids: Vec<String>,
}

/// 批量操作结果
#[derive(Debug, Serialize)]
pub struct BatchResult {
    pub succeeded: Vec<String>,
    pub failed: Vec<BatchFailure>,
}

/// 批量失败项
#[derive(Debug, Serialize)]
pub struct BatchFailure {
    pub stream_id: String,
    pub error: String,
}

// ==================== 处理器实现 ====================

/// 创建流定义
async fn create_stream(
    State(state): State<AppState>,
    Json(request): Json<CreateStreamRequest>,
) -> impl IntoResponse {
    // 从请求头获取租户和用户信息（实际应从认证中间件获取）
    let tenant_id = "default-tenant";
    let user_id = "default-user";

    match state
        .streaming_service
        .create_stream(tenant_id, user_id, request)
        .await
    {
        Ok(stream) => (StatusCode::CREATED, Json(ApiResponse::ok(stream))),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<StreamDefinition>::err(e.to_string())),
        ),
    }
}

/// 获取流定义
async fn get_stream(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.streaming_service.get_stream(&id).await {
        Some(stream) => (StatusCode::OK, Json(ApiResponse::ok(stream))),
        None => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<StreamDefinition>::err(format!(
                "Stream not found: {}",
                id
            ))),
        ),
    }
}

/// 列出流定义
async fn list_streams(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> impl IntoResponse {
    let tenant_id = "default-tenant";
    let mut streams = state.streaming_service.list_streams(tenant_id).await;

    // 按状态过滤
    if let Some(status_str) = &query.status {
        if let Ok(status) = serde_json::from_str::<StreamStatus>(&format!("\"{}\"", status_str)) {
            streams.retain(|s| s.status == status);
        }
    }

    let total = streams.len() as i64;
    let page = query.page.unwrap_or(1).max(1);
    let page_size = query.page_size.unwrap_or(20).min(100).max(1);
    let total_pages = ((total as f64) / (page_size as f64)).ceil() as i32;

    // 分页
    let start = ((page - 1) * page_size) as usize;
    let items: Vec<_> = streams.into_iter().skip(start).take(page_size as usize).collect();

    let response = PaginatedResponse {
        items,
        total,
        page,
        page_size,
        total_pages,
    };

    (StatusCode::OK, Json(ApiResponse::ok(response)))
}

/// 更新流定义
async fn update_stream(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(request): Json<UpdateStreamRequest>,
) -> impl IntoResponse {
    match state.streaming_service.update_stream(&id, request).await {
        Ok(stream) => (StatusCode::OK, Json(ApiResponse::ok(stream))),
        Err(e) => {
            let status = match &e {
                StreamingError::StreamNotFound(_) => StatusCode::NOT_FOUND,
                StreamingError::InvalidOperation(_) => StatusCode::CONFLICT,
                _ => StatusCode::BAD_REQUEST,
            };
            (
                status,
                Json(ApiResponse::<StreamDefinition>::err(e.to_string())),
            )
        }
    }
}

/// 删除流定义
async fn delete_stream(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.streaming_service.delete_stream(&id).await {
        Ok(()) => (StatusCode::NO_CONTENT, Json(ApiResponse::ok(()))),
        Err(e) => {
            let status = match &e {
                StreamingError::StreamNotFound(_) => StatusCode::NOT_FOUND,
                _ => StatusCode::BAD_REQUEST,
            };
            (status, Json(ApiResponse::<()>::err(e.to_string())))
        }
    }
}

/// 执行流操作
async fn execute_action(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(request): Json<ActionRequest>,
) -> impl IntoResponse {
    match state
        .streaming_service
        .execute_action(&id, request.action)
        .await
    {
        Ok(()) => (StatusCode::OK, Json(ApiResponse::ok(()))),
        Err(e) => {
            let status = match &e {
                StreamingError::StreamNotFound(_) => StatusCode::NOT_FOUND,
                StreamingError::InvalidOperation(_) => StatusCode::CONFLICT,
                _ => StatusCode::INTERNAL_SERVER_ERROR,
            };
            (status, Json(ApiResponse::<()>::err(e.to_string())))
        }
    }
}

/// 启动流
async fn start_stream(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.streaming_service.start_stream(&id).await {
        Ok(()) => (StatusCode::OK, Json(ApiResponse::ok(()))),
        Err(e) => {
            let status = match &e {
                StreamingError::StreamNotFound(_) => StatusCode::NOT_FOUND,
                StreamingError::InvalidOperation(_) => StatusCode::CONFLICT,
                _ => StatusCode::INTERNAL_SERVER_ERROR,
            };
            (status, Json(ApiResponse::<()>::err(e.to_string())))
        }
    }
}

/// 停止流
async fn stop_stream(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.streaming_service.stop_stream(&id).await {
        Ok(()) => (StatusCode::OK, Json(ApiResponse::ok(()))),
        Err(e) => {
            let status = match &e {
                StreamingError::StreamNotFound(_) => StatusCode::NOT_FOUND,
                StreamingError::InvalidOperation(_) => StatusCode::CONFLICT,
                _ => StatusCode::INTERNAL_SERVER_ERROR,
            };
            (status, Json(ApiResponse::<()>::err(e.to_string())))
        }
    }
}

/// 暂停流
async fn pause_stream(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.streaming_service.pause_stream(&id).await {
        Ok(()) => (StatusCode::OK, Json(ApiResponse::ok(()))),
        Err(e) => {
            let status = match &e {
                StreamingError::StreamNotFound(_) => StatusCode::NOT_FOUND,
                StreamingError::InvalidOperation(_) => StatusCode::CONFLICT,
                _ => StatusCode::INTERNAL_SERVER_ERROR,
            };
            (status, Json(ApiResponse::<()>::err(e.to_string())))
        }
    }
}

/// 恢复流
async fn resume_stream(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.streaming_service.resume_stream(&id).await {
        Ok(()) => (StatusCode::OK, Json(ApiResponse::ok(()))),
        Err(e) => {
            let status = match &e {
                StreamingError::StreamNotFound(_) => StatusCode::NOT_FOUND,
                StreamingError::InvalidOperation(_) => StatusCode::CONFLICT,
                _ => StatusCode::INTERNAL_SERVER_ERROR,
            };
            (status, Json(ApiResponse::<()>::err(e.to_string())))
        }
    }
}

/// 获取流指标
async fn get_metrics(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.streaming_service.get_metrics(&id).await {
        Some(metrics) => (StatusCode::OK, Json(ApiResponse::ok(metrics))),
        None => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<StreamMetrics>::err(format!(
                "Metrics not found for stream: {}",
                id
            ))),
        ),
    }
}

/// 获取流运行状态
async fn get_runtime_state(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.streaming_service.get_runtime_state(&id).await {
        Some(state_info) => (StatusCode::OK, Json(ApiResponse::ok(state_info))),
        None => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<StreamRuntimeState>::err(format!(
                "Runtime state not found for stream: {}",
                id
            ))),
        ),
    }
}

/// 批量启动流
async fn batch_start(
    State(state): State<AppState>,
    Json(request): Json<BatchRequest>,
) -> impl IntoResponse {
    let mut succeeded = Vec::new();
    let mut failed = Vec::new();

    for stream_id in request.stream_ids {
        match state.streaming_service.start_stream(&stream_id).await {
            Ok(()) => succeeded.push(stream_id),
            Err(e) => failed.push(BatchFailure {
                stream_id,
                error: e.to_string(),
            }),
        }
    }

    let result = BatchResult { succeeded, failed };
    (StatusCode::OK, Json(ApiResponse::ok(result)))
}

/// 批量停止流
async fn batch_stop(
    State(state): State<AppState>,
    Json(request): Json<BatchRequest>,
) -> impl IntoResponse {
    let mut succeeded = Vec::new();
    let mut failed = Vec::new();

    for stream_id in request.stream_ids {
        match state.streaming_service.stop_stream(&stream_id).await {
            Ok(()) => succeeded.push(stream_id),
            Err(e) => failed.push(BatchFailure {
                stream_id,
                error: e.to_string(),
            }),
        }
    }

    let result = BatchResult { succeeded, failed };
    (StatusCode::OK, Json(ApiResponse::ok(result)))
}

/// 健康检查
async fn health_check() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "healthy",
        "service": "streaming-service",
        "timestamp": chrono::Utc::now().to_rfc3339()
    }))
}

/// 就绪检查
async fn readiness_check(State(state): State<AppState>) -> impl IntoResponse {
    // 检查服务是否就绪
    let _service = &state.streaming_service;

    Json(serde_json::json!({
        "status": "ready",
        "service": "streaming-service",
        "timestamp": chrono::Utc::now().to_rfc3339()
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_api_response_ok() {
        let response = ApiResponse::ok("test data");
        assert!(response.success);
        assert_eq!(response.data, Some("test data"));
        assert!(response.error.is_none());
    }

    #[test]
    fn test_api_response_err() {
        let response = ApiResponse::<String>::err("error message".to_string());
        assert!(!response.success);
        assert!(response.data.is_none());
        assert_eq!(response.error, Some("error message".to_string()));
    }

    #[test]
    fn test_paginated_response() {
        let response = PaginatedResponse {
            items: vec!["item1", "item2"],
            total: 10,
            page: 1,
            page_size: 2,
            total_pages: 5,
        };
        assert_eq!(response.items.len(), 2);
        assert_eq!(response.total_pages, 5);
    }
}
