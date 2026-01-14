//! 分析服务 HTTP 处理器
//!
//! 提供 RESTful API 端点用于统计分析、预测、异常检测等功能

use crate::models::*;
use crate::repositories::{Repositories, TaskSearchQuery};
use crate::services::{AnalyticsError, AnalyticsService, DataQualityReport, QuickStatsResult, TrendAnalysisResult};
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// 应用状态
pub struct AppState {
    pub service: Arc<AnalyticsService>,
}

/// 创建路由
pub fn create_router(state: Arc<AppState>) -> Router {
    Router::new()
        // 任务管理
        .route("/tasks", post(create_task))
        .route("/tasks", get(list_tasks))
        .route("/tasks/search", post(search_tasks))
        .route("/tasks/{id} ", get(get_task))
        .route("/tasks/{id}", delete(delete_task))
        .route("/tasks/{id}/execute", post(execute_task))
        .route("/tasks/{id}/cancel", post(cancel_task))
        .route("/tasks/statistics", get(get_task_statistics))
        // 同步分析
        .route("/analyze/stats", post(compute_stats))
        .route("/analyze/quick-stats", post(quick_stats))
        .route("/analyze/correlation", post(compute_correlation))
        .route("/analyze/regression", post(compute_regression))
        .route("/analyze/hypothesis-test", post(hypothesis_test))
        .route("/analyze/forecast", post(compute_forecast))
        .route("/analyze/anomaly", post(detect_anomalies))
        .route("/analyze/clustering", post(compute_clustering))
        .route("/analyze/trend", post(analyze_trend))
        .route("/analyze/data-quality", post(assess_data_quality))
        // 健康检查
        .route("/health", get(health_check))
        .with_state(state)
}

// ==================== 错误响应 ====================

#[derive(Debug, Serialize)]
struct ErrorResponse {
    error: String,
    code: String,
}

impl IntoResponse for AnalyticsError {
    fn into_response(self) -> axum::response::Response {
        let (status, code) = match &self {
            AnalyticsError::TaskNotFound(_) => (StatusCode::NOT_FOUND, "TASK_NOT_FOUND"),
            AnalyticsError::TaskAlreadyExists(_) => (StatusCode::CONFLICT, "TASK_EXISTS"),
            AnalyticsError::InvalidRequest(_) => (StatusCode::BAD_REQUEST, "INVALID_REQUEST"),
            AnalyticsError::StatisticsError(_) => (StatusCode::BAD_REQUEST, "STATISTICS_ERROR"),
            AnalyticsError::ForecastError(_) => (StatusCode::BAD_REQUEST, "FORECAST_ERROR"),
            AnalyticsError::AnomalyError(_) => (StatusCode::BAD_REQUEST, "ANOMALY_ERROR"),
            AnalyticsError::RepositoryError(_) => {
                (StatusCode::INTERNAL_SERVER_ERROR, "REPOSITORY_ERROR")
            }
            AnalyticsError::SerializationError(_) => {
                (StatusCode::INTERNAL_SERVER_ERROR, "SERIALIZATION_ERROR")
            }
        };

        let body = Json(ErrorResponse {
            error: self.to_string(),
            code: code.to_string(),
        });

        (status, body).into_response()
    }
}

// ==================== 请求/响应模型 ====================

#[derive(Debug, Deserialize)]
struct CreateTaskRequest {
    tenant_id: String,
    name: String,
    task_type: AnalysisTaskType,
    config: serde_json::Value,
    created_by: String,
}

#[derive(Debug, Deserialize)]
struct ListTasksQuery {
    tenant_id: String,
    limit: Option<usize>,
    offset: Option<usize>,
}

#[derive(Debug, Deserialize)]
struct TaskStatisticsQuery {
    tenant_id: String,
}

#[derive(Debug, Deserialize)]
struct StatsRequest {
    data: Vec<f64>,
}

#[derive(Debug, Deserialize)]
struct CorrelationRequest {
    data: Vec<Vec<f64>>,
    variables: Option<Vec<String>>,
    method: Option<CorrelationMethod>,
}

#[derive(Debug, Deserialize)]
struct RegressionRequest {
    x: Vec<Vec<f64>>,
    y: Vec<f64>,
}

#[derive(Debug, Deserialize)]
struct HypothesisTestRequest {
    test_type: HypothesisTestType,
    sample1: Vec<f64>,
    sample2: Option<Vec<f64>>,
    confidence_level: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct TrendRequest {
    series: TimeSeries,
}

#[derive(Debug, Deserialize)]
struct DataQualityRequest {
    data: Vec<f64>,
}

#[derive(Debug, Serialize)]
struct ApiResponse<T> {
    success: bool,
    data: T,
}

impl<T: Serialize> ApiResponse<T> {
    fn new(data: T) -> Self {
        Self {
            success: true,
            data,
        }
    }
}

#[derive(Debug, Serialize)]
struct HealthResponse {
    status: String,
    service: String,
    version: String,
}

// ==================== 任务管理处理器 ====================

/// 创建分析任务
async fn create_task(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreateTaskRequest>,
) -> Result<Json<ApiResponse<AnalysisTask>>, AnalyticsError> {
    let task = state
        .service
        .create_task(
            &req.tenant_id,
            &req.name,
            req.task_type,
            req.config,
            &req.created_by,
        )
        .await?;

    Ok(Json(ApiResponse::new(task)))
}

/// 列出任务
async fn list_tasks(
    State(state): State<Arc<AppState>>,
    Query(query): Query<ListTasksQuery>,
) -> Result<Json<ApiResponse<Vec<AnalysisTask>>>, AnalyticsError> {
    let tasks = state
        .service
        .list_tasks(&query.tenant_id, query.limit, query.offset)
        .await?;

    Ok(Json(ApiResponse::new(tasks)))
}

/// 搜索任务
async fn search_tasks(
    State(state): State<Arc<AppState>>,
    Json(query): Json<TaskSearchQuery>,
) -> Result<Json<ApiResponse<Vec<AnalysisTask>>>, AnalyticsError> {
    let tasks = state.service.search_tasks(query).await?;

    Ok(Json(ApiResponse::new(tasks)))
}

/// 获取任务
async fn get_task(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<AnalysisTask>>, AnalyticsError> {
    let task = state.service.get_task(&id).await?;

    Ok(Json(ApiResponse::new(task)))
}

/// 删除任务
async fn delete_task(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<()>>, AnalyticsError> {
    state.service.delete_task(&id).await?;

    Ok(Json(ApiResponse::new(())))
}

/// 执行任务
async fn execute_task(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<AnalysisTask>>, AnalyticsError> {
    let task = state.service.execute_task(&id).await?;

    Ok(Json(ApiResponse::new(task)))
}

/// 取消任务
async fn cancel_task(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<AnalysisTask>>, AnalyticsError> {
    let task = state.service.cancel_task(&id).await?;

    Ok(Json(ApiResponse::new(task)))
}

/// 获取任务统计
async fn get_task_statistics(
    State(state): State<Arc<AppState>>,
    Query(query): Query<TaskStatisticsQuery>,
) -> Result<Json<ApiResponse<crate::repositories::TaskStatistics>>, AnalyticsError> {
    let stats = state.service.get_task_statistics(&query.tenant_id).await?;

    Ok(Json(ApiResponse::new(stats)))
}

// ==================== 同步分析处理器 ====================

/// 计算描述性统计
async fn compute_stats(
    State(state): State<Arc<AppState>>,
    Json(req): Json<StatsRequest>,
) -> Result<Json<ApiResponse<DescriptiveStats>>, AnalyticsError> {
    let result = state.service.compute_descriptive_stats(&req.data)?;

    Ok(Json(ApiResponse::new(result)))
}

/// 快速统计
async fn quick_stats(
    State(state): State<Arc<AppState>>,
    Json(req): Json<StatsRequest>,
) -> Result<Json<ApiResponse<QuickStatsResult>>, AnalyticsError> {
    let result = state.service.quick_stats(&req.data)?;

    Ok(Json(ApiResponse::new(result)))
}

/// 计算相关性
async fn compute_correlation(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CorrelationRequest>,
) -> Result<Json<ApiResponse<CorrelationResult>>, AnalyticsError> {
    let variables = req
        .variables
        .unwrap_or_else(|| (0..req.data.len()).map(|i| format!("var_{}", i)).collect());
    let method = req.method.unwrap_or(CorrelationMethod::Pearson);

    let result = state
        .service
        .compute_correlation(&req.data, variables, method)?;

    Ok(Json(ApiResponse::new(result)))
}

/// 计算回归
async fn compute_regression(
    State(state): State<Arc<AppState>>,
    Json(req): Json<RegressionRequest>,
) -> Result<Json<ApiResponse<RegressionResult>>, AnalyticsError> {
    let result = state.service.compute_regression(&req.x, &req.y)?;

    Ok(Json(ApiResponse::new(result)))
}

/// 假设检验
async fn hypothesis_test(
    State(state): State<Arc<AppState>>,
    Json(req): Json<HypothesisTestRequest>,
) -> Result<Json<ApiResponse<HypothesisTestResult>>, AnalyticsError> {
    let confidence_level = req.confidence_level.unwrap_or(0.95);
    let result = state.service.compute_hypothesis_test(
        req.test_type,
        &req.sample1,
        req.sample2.as_deref(),
        confidence_level,
    )?;

    Ok(Json(ApiResponse::new(result)))
}

/// 计算预测
async fn compute_forecast(
    State(state): State<Arc<AppState>>,
    Json(req): Json<ForecastRequest>,
) -> Result<Json<ApiResponse<ForecastResult>>, AnalyticsError> {
    let result = state.service.compute_forecast(&req)?;

    Ok(Json(ApiResponse::new(result)))
}

/// 检测异常
async fn detect_anomalies(
    State(state): State<Arc<AppState>>,
    Json(req): Json<AnomalyDetectionRequest>,
) -> Result<Json<ApiResponse<AnomalyDetectionResult>>, AnalyticsError> {
    let result = state.service.detect_anomalies(&req)?;

    Ok(Json(ApiResponse::new(result)))
}

/// 聚类分析
async fn compute_clustering(
    State(state): State<Arc<AppState>>,
    Json(req): Json<ClusteringRequest>,
) -> Result<Json<ApiResponse<ClusteringResult>>, AnalyticsError> {
    let result = state.service.compute_clustering(&req)?;

    Ok(Json(ApiResponse::new(result)))
}

/// 趋势分析
async fn analyze_trend(
    State(state): State<Arc<AppState>>,
    Json(req): Json<TrendRequest>,
) -> Result<Json<ApiResponse<TrendAnalysisResult>>, AnalyticsError> {
    let result = state.service.analyze_trend(&req.series)?;

    Ok(Json(ApiResponse::new(result)))
}

/// 数据质量评估
async fn assess_data_quality(
    State(state): State<Arc<AppState>>,
    Json(req): Json<DataQualityRequest>,
) -> Result<Json<ApiResponse<DataQualityReport>>, AnalyticsError> {
    let result = state.service.assess_data_quality(&req.data);

    Ok(Json(ApiResponse::new(result)))
}

/// 健康检查
async fn health_check() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "healthy".to_string(),
        service: "analytics-service".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}

/// 创建应用状态
pub fn create_app_state() -> Arc<AppState> {
    let repositories = Repositories::new();
    let service = Arc::new(AnalyticsService::new(&repositories));
    Arc::new(AppState { service })
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    fn create_test_app() -> Router {
        let state = create_app_state();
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

    #[tokio::test]
    async fn test_quick_stats() {
        let app = create_test_app();

        let body = serde_json::json!({
            "data": [1.0, 2.0, 3.0, 4.0, 5.0]
        });

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/analyze/quick-stats")
                    .header("Content-Type", "application/json")
                    .body(Body::from(serde_json::to_string(&body).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_compute_stats() {
        let app = create_test_app();

        let body = serde_json::json!({
            "data": [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0]
        });

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/analyze/stats")
                    .header("Content-Type", "application/json")
                    .body(Body::from(serde_json::to_string(&body).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_data_quality() {
        let app = create_test_app();

        let body = serde_json::json!({
            "data": [1.0, 2.0, 3.0, 4.0, 5.0]
        });

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/analyze/data-quality")
                    .header("Content-Type", "application/json")
                    .body(Body::from(serde_json::to_string(&body).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }
}
