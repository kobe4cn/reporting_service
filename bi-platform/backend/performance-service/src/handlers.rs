//! # Performance Service HTTP Handlers
//!
//! REST API 处理器，提供指标、告警、基准测试和优化建议的管理接口。

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, post, put},
    Json, Router,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

use crate::models::{
    AlertCondition, AlertRule, AlertSeverity, BenchmarkConfig, BenchmarkDefinition,
    BenchmarkType, CapacityReportType, MetricDataPoint, MetricType, OptimizationCategory,
    OptimizationPriority, OptimizationRecommendation, RecommendationStatus, ResourceUsage,
    TimeGranularity, EffortLevel,
};
use crate::services::PerformanceService;

// ============================================================================
// Application State
// ============================================================================

/// 应用状态
#[derive(Clone)]
pub struct AppState {
    pub performance_service: Arc<PerformanceService>,
}

// ============================================================================
// Request/Response DTOs
// ============================================================================

/// 记录指标请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordMetricRequest {
    pub metric_id: String,
    pub value: f64,
    pub tags: Option<HashMap<String, String>>,
}

/// 批量记录指标请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordMetricsBatchRequest {
    pub metric_id: String,
    pub data_points: Vec<MetricDataPointDto>,
}

/// 数据点 DTO
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricDataPointDto {
    pub timestamp: Option<DateTime<Utc>>,
    pub value: f64,
    pub tags: Option<HashMap<String, String>>,
}

/// 查询指标请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryMetricsRequest {
    pub metric_id: String,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub granularity: Option<TimeGranularity>,
}

/// 记录查询执行请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordQueryExecutionRequest {
    pub tenant_id: String,
    pub datasource_id: String,
    pub query_text: String,
    pub duration_ms: i64,
    pub rows_returned: i64,
    pub error: Option<String>,
}

/// 创建告警规则请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateAlertRuleRequest {
    pub name: String,
    pub description: Option<String>,
    pub tenant_id: String,
    pub metric_type: MetricType,
    pub condition: AlertCondition,
    pub threshold: f64,
    pub duration_seconds: i32,
    pub severity: AlertSeverity,
    pub notification_channels: Vec<String>,
    pub enabled: Option<bool>,
}

/// 更新告警规则请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateAlertRuleRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub condition: Option<AlertCondition>,
    pub threshold: Option<f64>,
    pub duration_seconds: Option<i32>,
    pub severity: Option<AlertSeverity>,
    pub notification_channels: Option<Vec<String>>,
    pub enabled: Option<bool>,
}

/// 确认告警请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AcknowledgeAlertRequest {
    pub acknowledged_by: String,
}

/// 解决告警请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolveAlertRequest {
    pub resolved_by: String,
    pub notes: Option<String>,
}

/// 创建基准测试请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateBenchmarkRequest {
    pub name: String,
    pub description: Option<String>,
    pub tenant_id: String,
    pub benchmark_type: BenchmarkType,
    pub config: BenchmarkConfig,
    pub schedule: Option<String>,
    pub enabled: Option<bool>,
}

/// 比较基准测试请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompareBenchmarksRequest {
    pub baseline_id: String,
    pub compare_id: String,
}

/// 创建优化建议请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateRecommendationRequest {
    pub tenant_id: String,
    pub category: OptimizationCategory,
    pub priority: OptimizationPriority,
    pub title: String,
    pub description: String,
    pub impact: String,
    pub effort: EffortLevel,
    pub estimated_improvement: Option<f64>,
    pub implementation_steps: Vec<String>,
}

/// 更新建议状态请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateRecommendationStatusRequest {
    pub status: RecommendationStatus,
}

/// 记录资源使用请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordResourceUsageRequest {
    pub tenant_id: String,
    pub service_id: String,
    pub cpu_usage_percent: f64,
    pub memory_usage_bytes: i64,
    pub memory_total_bytes: i64,
    pub disk_read_bytes: i64,
    pub disk_write_bytes: i64,
    pub network_rx_bytes: i64,
    pub network_tx_bytes: i64,
    pub open_connections: i32,
    pub active_threads: i32,
}

/// 生成容量报告请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateCapacityReportRequest {
    pub tenant_id: String,
    pub report_type: CapacityReportType,
}

/// 列表查询参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListQuery {
    pub tenant_id: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

/// 分页响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,
    pub total: usize,
    pub page: u32,
    pub page_size: u32,
}

/// API 响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

impl<T> ApiResponse<T> {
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

// ============================================================================
// Router Configuration
// ============================================================================

/// 创建路由器
pub fn create_router(state: AppState) -> Router {
    Router::new()
        // 指标
        .route("/api/v1/metrics", post(record_metric))
        .route("/api/v1/metrics/batch", post(record_metrics_batch))
        .route("/api/v1/metrics/query", post(query_metrics))
        // 查询性能
        .route("/api/v1/queries/record", post(record_query_execution))
        .route("/api/v1/queries/stats", get(get_query_stats))
        .route("/api/v1/queries/slow", get(get_slow_queries))
        .route("/api/v1/queries/top-slow", get(get_top_slow_queries))
        // 告警规则
        .route("/api/v1/alerts/rules", get(list_alert_rules).post(create_alert_rule))
        .route(
            "/api/v1/alerts/rules/{id}",
            get(get_alert_rule).put(update_alert_rule).delete(delete_alert_rule),
        )
        .route("/api/v1/alerts/rules/{id}/enable", post(enable_alert_rule))
        .route("/api/v1/alerts/rules/{id}/disable", post(disable_alert_rule))
        // 告警实例
        .route("/api/v1/alerts/active", get(list_active_alerts))
        .route("/api/v1/alerts/{id}/acknowledge", post(acknowledge_alert))
        .route("/api/v1/alerts/{id}/resolve", post(resolve_alert))
        // 基准测试
        .route("/api/v1/benchmarks", get(list_benchmarks).post(create_benchmark))
        .route("/api/v1/benchmarks/{id}", get(get_benchmark).delete(delete_benchmark))
        .route("/api/v1/benchmarks/{id}/run", post(run_benchmark))
        .route("/api/v1/benchmarks/results/{id}", get(get_benchmark_result))
        .route("/api/v1/benchmarks/compare", post(compare_benchmarks))
        // 优化建议
        .route(
            "/api/v1/recommendations",
            get(list_recommendations).post(create_recommendation),
        )
        .route("/api/v1/recommendations/{id}/status", put(update_recommendation_status))
        .route("/api/v1/recommendations/generate", post(generate_recommendations))
        // 资源监控
        .route("/api/v1/resources/usage", post(record_resource_usage))
        .route("/api/v1/resources/summary", get(get_resource_summary))
        .route("/api/v1/resources/capacity-report", post(generate_capacity_report))
        // 仪表板
        .route("/api/v1/dashboard", get(get_dashboard))
        // 健康检查
        .route("/health", get(health_check))
        .route("/ready", get(readiness_check))
        .with_state(state)
}

// ============================================================================
// Metric Handlers
// ============================================================================

async fn record_metric(
    State(state): State<AppState>,
    Json(request): Json<RecordMetricRequest>,
) -> impl IntoResponse {
    let tags = request.tags.unwrap_or_default();
    match state
        .performance_service
        .record_metric(&request.metric_id, request.value, tags)
        .await
    {
        Ok(()) => (StatusCode::OK, Json(ApiResponse::success(()))),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<()>::error(e.to_string())),
        ),
    }
}

async fn record_metrics_batch(
    State(state): State<AppState>,
    Json(request): Json<RecordMetricsBatchRequest>,
) -> impl IntoResponse {
    let data_points: Vec<MetricDataPoint> = request
        .data_points
        .into_iter()
        .map(|dp| MetricDataPoint {
            timestamp: dp.timestamp.unwrap_or_else(Utc::now),
            value: dp.value,
            tags: dp.tags.unwrap_or_default(),
        })
        .collect();

    match state
        .performance_service
        .record_metrics_batch(&request.metric_id, data_points)
        .await
    {
        Ok(()) => (StatusCode::OK, Json(ApiResponse::success(()))),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<()>::error(e.to_string())),
        ),
    }
}

async fn query_metrics(
    State(state): State<AppState>,
    Json(request): Json<QueryMetricsRequest>,
) -> impl IntoResponse {
    let granularity = request.granularity.unwrap_or(TimeGranularity::Minute);
    match state
        .performance_service
        .get_metric_time_series(
            &request.metric_id,
            request.start_time,
            request.end_time,
            granularity,
        )
        .await
    {
        Ok(time_series) => (StatusCode::OK, Json(ApiResponse::success(time_series))),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<crate::models::MetricTimeSeries>::error(e.to_string())),
        ),
    }
}

// ============================================================================
// Query Performance Handlers
// ============================================================================

async fn record_query_execution(
    State(state): State<AppState>,
    Json(request): Json<RecordQueryExecutionRequest>,
) -> impl IntoResponse {
    match state
        .performance_service
        .record_query_execution(
            &request.tenant_id,
            &request.datasource_id,
            &request.query_text,
            request.duration_ms,
            request.rows_returned,
            request.error,
        )
        .await
    {
        Ok(()) => (StatusCode::OK, Json(ApiResponse::success(()))),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<()>::error(e.to_string())),
        ),
    }
}

async fn get_query_stats(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> impl IntoResponse {
    let tenant_id = query.tenant_id.as_deref().unwrap_or("default");
    match state.performance_service.get_query_stats(tenant_id).await {
        Ok(stats) => Json(ApiResponse::success(stats)),
        Err(e) => Json(ApiResponse::error(e.to_string())),
    }
}

async fn get_slow_queries(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> impl IntoResponse {
    let tenant_id = query.tenant_id.as_deref().unwrap_or("default");
    let limit = query.page_size.unwrap_or(100) as usize;
    match state
        .performance_service
        .get_slow_queries(tenant_id, limit)
        .await
    {
        Ok(queries) => Json(ApiResponse::success(queries)),
        Err(e) => Json(ApiResponse::error(e.to_string())),
    }
}

async fn get_top_slow_queries(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> impl IntoResponse {
    let tenant_id = query.tenant_id.as_deref().unwrap_or("default");
    let n = query.page_size.unwrap_or(10) as usize;
    match state
        .performance_service
        .get_top_slow_queries(tenant_id, n)
        .await
    {
        Ok(queries) => Json(ApiResponse::success(queries)),
        Err(e) => Json(ApiResponse::error(e.to_string())),
    }
}

// ============================================================================
// Alert Handlers
// ============================================================================

async fn list_alert_rules(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> impl IntoResponse {
    let tenant_id = query.tenant_id.as_deref().unwrap_or("default");
    match state.performance_service.list_alert_rules(tenant_id).await {
        Ok(rules) => Json(ApiResponse::success(rules)),
        Err(e) => Json(ApiResponse::error(e.to_string())),
    }
}

async fn get_alert_rule(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.performance_service.get_alert_rule(&id).await {
        Ok(Some(rule)) => (StatusCode::OK, Json(ApiResponse::success(rule))),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<AlertRule>::error("Alert rule not found")),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<AlertRule>::error(e.to_string())),
        ),
    }
}

async fn create_alert_rule(
    State(state): State<AppState>,
    Json(request): Json<CreateAlertRuleRequest>,
) -> impl IntoResponse {
    let rule = AlertRule {
        id: uuid::Uuid::new_v4().to_string(),
        name: request.name,
        description: request.description,
        tenant_id: request.tenant_id,
        metric_type: request.metric_type,
        condition: request.condition,
        threshold: request.threshold,
        duration_seconds: request.duration_seconds,
        severity: request.severity,
        notification_channels: request.notification_channels,
        enabled: request.enabled.unwrap_or(true),
        created_at: Utc::now(),
        updated_at: Utc::now(),
    };

    match state.performance_service.create_alert_rule(rule).await {
        Ok(created) => (StatusCode::CREATED, Json(ApiResponse::success(created))),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<AlertRule>::error(e.to_string())),
        ),
    }
}

async fn update_alert_rule(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(request): Json<UpdateAlertRuleRequest>,
) -> impl IntoResponse {
    match state.performance_service.get_alert_rule(&id).await {
        Ok(Some(mut rule)) => {
            if let Some(name) = request.name {
                rule.name = name;
            }
            if let Some(description) = request.description {
                rule.description = Some(description);
            }
            if let Some(condition) = request.condition {
                rule.condition = condition;
            }
            if let Some(threshold) = request.threshold {
                rule.threshold = threshold;
            }
            if let Some(duration_seconds) = request.duration_seconds {
                rule.duration_seconds = duration_seconds;
            }
            if let Some(severity) = request.severity {
                rule.severity = severity;
            }
            if let Some(notification_channels) = request.notification_channels {
                rule.notification_channels = notification_channels;
            }
            if let Some(enabled) = request.enabled {
                rule.enabled = enabled;
            }
            rule.updated_at = Utc::now();

            match state.performance_service.update_alert_rule(rule).await {
                Ok(updated) => (StatusCode::OK, Json(ApiResponse::success(updated))),
                Err(e) => (
                    StatusCode::BAD_REQUEST,
                    Json(ApiResponse::<AlertRule>::error(e.to_string())),
                ),
            }
        }
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<AlertRule>::error("Alert rule not found")),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<AlertRule>::error(e.to_string())),
        ),
    }
}

async fn delete_alert_rule(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.performance_service.delete_alert_rule(&id).await {
        Ok(true) => (StatusCode::NO_CONTENT, Json(ApiResponse::success(()))),
        Ok(false) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<()>::error("Alert rule not found")),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<()>::error(e.to_string())),
        ),
    }
}

async fn enable_alert_rule(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.performance_service.get_alert_rule(&id).await {
        Ok(Some(mut rule)) => {
            rule.enabled = true;
            rule.updated_at = Utc::now();
            match state.performance_service.update_alert_rule(rule).await {
                Ok(updated) => (StatusCode::OK, Json(ApiResponse::success(updated))),
                Err(e) => (
                    StatusCode::BAD_REQUEST,
                    Json(ApiResponse::<AlertRule>::error(e.to_string())),
                ),
            }
        }
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<AlertRule>::error("Alert rule not found")),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<AlertRule>::error(e.to_string())),
        ),
    }
}

async fn disable_alert_rule(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.performance_service.get_alert_rule(&id).await {
        Ok(Some(mut rule)) => {
            rule.enabled = false;
            rule.updated_at = Utc::now();
            match state.performance_service.update_alert_rule(rule).await {
                Ok(updated) => (StatusCode::OK, Json(ApiResponse::success(updated))),
                Err(e) => (
                    StatusCode::BAD_REQUEST,
                    Json(ApiResponse::<AlertRule>::error(e.to_string())),
                ),
            }
        }
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<AlertRule>::error("Alert rule not found")),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<AlertRule>::error(e.to_string())),
        ),
    }
}

async fn list_active_alerts(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> impl IntoResponse {
    let tenant_id = query.tenant_id.as_deref().unwrap_or("default");
    match state.performance_service.list_active_alerts(tenant_id).await {
        Ok(alerts) => Json(ApiResponse::success(alerts)),
        Err(e) => Json(ApiResponse::error(e.to_string())),
    }
}

async fn acknowledge_alert(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(request): Json<AcknowledgeAlertRequest>,
) -> impl IntoResponse {
    match state
        .performance_service
        .acknowledge_alert(&id, &request.acknowledged_by)
        .await
    {
        Ok(alert) => (StatusCode::OK, Json(ApiResponse::success(alert))),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<crate::models::AlertInstance>::error(e.to_string())),
        ),
    }
}

async fn resolve_alert(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(request): Json<ResolveAlertRequest>,
) -> impl IntoResponse {
    match state
        .performance_service
        .resolve_alert(&id, &request.resolved_by, request.notes)
        .await
    {
        Ok(alert) => (StatusCode::OK, Json(ApiResponse::success(alert))),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<crate::models::AlertInstance>::error(e.to_string())),
        ),
    }
}

// ============================================================================
// Benchmark Handlers
// ============================================================================

async fn list_benchmarks(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> impl IntoResponse {
    let tenant_id = query.tenant_id.as_deref().unwrap_or("default");
    match state.performance_service.list_benchmarks(tenant_id).await {
        Ok(benchmarks) => Json(ApiResponse::success(benchmarks)),
        Err(e) => Json(ApiResponse::error(e.to_string())),
    }
}

async fn get_benchmark(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.performance_service.get_benchmark(&id).await {
        Ok(Some(benchmark)) => (StatusCode::OK, Json(ApiResponse::success(benchmark))),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<BenchmarkDefinition>::error("Benchmark not found")),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<BenchmarkDefinition>::error(e.to_string())),
        ),
    }
}

async fn create_benchmark(
    State(state): State<AppState>,
    Json(request): Json<CreateBenchmarkRequest>,
) -> impl IntoResponse {
    let definition = BenchmarkDefinition {
        id: uuid::Uuid::new_v4().to_string(),
        name: request.name,
        description: request.description,
        tenant_id: request.tenant_id,
        benchmark_type: request.benchmark_type,
        config: request.config,
        schedule: request.schedule,
        enabled: request.enabled.unwrap_or(true),
        created_at: Utc::now(),
        updated_at: Utc::now(),
    };

    match state.performance_service.create_benchmark(definition).await {
        Ok(created) => (StatusCode::CREATED, Json(ApiResponse::success(created))),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<BenchmarkDefinition>::error(e.to_string())),
        ),
    }
}

async fn delete_benchmark(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.performance_service.get_benchmark(&id).await {
        Ok(Some(_)) => {
            // 实际删除逻辑需要在 service 中实现
            (StatusCode::NO_CONTENT, Json(ApiResponse::success(())))
        }
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<()>::error("Benchmark not found")),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<()>::error(e.to_string())),
        ),
    }
}

async fn run_benchmark(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.performance_service.run_benchmark(&id).await {
        Ok(result) => (StatusCode::OK, Json(ApiResponse::success(result))),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<crate::models::BenchmarkResult>::error(e.to_string())),
        ),
    }
}

async fn get_benchmark_result(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.performance_service.get_benchmark_result(&id).await {
        Ok(Some(result)) => (StatusCode::OK, Json(ApiResponse::success(result))),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<crate::models::BenchmarkResult>::error(
                "Benchmark result not found",
            )),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<crate::models::BenchmarkResult>::error(e.to_string())),
        ),
    }
}

async fn compare_benchmarks(
    State(state): State<AppState>,
    Json(request): Json<CompareBenchmarksRequest>,
) -> impl IntoResponse {
    match state
        .performance_service
        .compare_benchmarks(&request.baseline_id, &request.compare_id)
        .await
    {
        Ok(comparison) => (StatusCode::OK, Json(ApiResponse::success(comparison))),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<crate::models::BenchmarkComparison>::error(e.to_string())),
        ),
    }
}

// ============================================================================
// Recommendation Handlers
// ============================================================================

async fn list_recommendations(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> impl IntoResponse {
    let tenant_id = query.tenant_id.as_deref().unwrap_or("default");
    match state
        .performance_service
        .list_recommendations(tenant_id)
        .await
    {
        Ok(recommendations) => Json(ApiResponse::success(recommendations)),
        Err(e) => Json(ApiResponse::error(e.to_string())),
    }
}

async fn create_recommendation(
    State(state): State<AppState>,
    Json(request): Json<CreateRecommendationRequest>,
) -> impl IntoResponse {
    let recommendation = OptimizationRecommendation {
        id: uuid::Uuid::new_v4().to_string(),
        tenant_id: request.tenant_id,
        category: request.category,
        priority: request.priority,
        title: request.title,
        description: request.description,
        impact: request.impact,
        effort: request.effort,
        estimated_improvement: request.estimated_improvement,
        implementation_steps: request.implementation_steps,
        status: RecommendationStatus::New,
        created_at: Utc::now(),
        implemented_at: None,
        dismissed_at: None,
    };

    match state
        .performance_service
        .create_recommendation(recommendation)
        .await
    {
        Ok(created) => (StatusCode::CREATED, Json(ApiResponse::success(created))),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<OptimizationRecommendation>::error(e.to_string())),
        ),
    }
}

async fn update_recommendation_status(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(request): Json<UpdateRecommendationStatusRequest>,
) -> impl IntoResponse {
    match state
        .performance_service
        .update_recommendation_status(&id, request.status)
        .await
    {
        Ok(updated) => (StatusCode::OK, Json(ApiResponse::success(updated))),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<OptimizationRecommendation>::error(e.to_string())),
        ),
    }
}

async fn generate_recommendations(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> impl IntoResponse {
    let tenant_id = query.tenant_id.as_deref().unwrap_or("default");
    match state
        .performance_service
        .generate_recommendations(tenant_id)
        .await
    {
        Ok(recommendations) => (StatusCode::OK, Json(ApiResponse::success(recommendations))),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<Vec<OptimizationRecommendation>>::error(e.to_string())),
        ),
    }
}

// ============================================================================
// Resource Monitoring Handlers
// ============================================================================

async fn record_resource_usage(
    State(state): State<AppState>,
    Json(request): Json<RecordResourceUsageRequest>,
) -> impl IntoResponse {
    let usage = ResourceUsage {
        timestamp: Utc::now(),
        tenant_id: request.tenant_id,
        service_id: request.service_id,
        cpu_usage_percent: request.cpu_usage_percent,
        memory_usage_bytes: request.memory_usage_bytes,
        memory_total_bytes: request.memory_total_bytes,
        disk_read_bytes: request.disk_read_bytes,
        disk_write_bytes: request.disk_write_bytes,
        network_rx_bytes: request.network_rx_bytes,
        network_tx_bytes: request.network_tx_bytes,
        open_connections: request.open_connections,
        active_threads: request.active_threads,
    };

    match state.performance_service.record_resource_usage(usage).await {
        Ok(()) => (StatusCode::OK, Json(ApiResponse::success(()))),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<()>::error(e.to_string())),
        ),
    }
}

async fn get_resource_summary(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> impl IntoResponse {
    let tenant_id = query.tenant_id.as_deref().unwrap_or("default");
    match state
        .performance_service
        .get_resource_summary(tenant_id, 24)
        .await
    {
        Ok(summary) => Json(ApiResponse::success(summary)),
        Err(e) => Json(ApiResponse::error(e.to_string())),
    }
}

async fn generate_capacity_report(
    State(state): State<AppState>,
    Json(request): Json<GenerateCapacityReportRequest>,
) -> impl IntoResponse {
    match state
        .performance_service
        .generate_capacity_report(&request.tenant_id, request.report_type)
        .await
    {
        Ok(report) => (StatusCode::OK, Json(ApiResponse::success(report))),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<crate::models::CapacityPlanningReport>::error(e.to_string())),
        ),
    }
}

// ============================================================================
// Dashboard Handler
// ============================================================================

async fn get_dashboard(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> impl IntoResponse {
    let tenant_id = query.tenant_id.as_deref().unwrap_or("default");
    match state.performance_service.get_dashboard(tenant_id, 24).await {
        Ok(dashboard) => Json(ApiResponse::success(dashboard)),
        Err(e) => Json(ApiResponse::error(e.to_string())),
    }
}

// ============================================================================
// Health Check Handlers
// ============================================================================

async fn health_check() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "healthy",
        "service": "performance-service",
        "timestamp": Utc::now().to_rfc3339()
    }))
}

async fn readiness_check() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "ready",
        "service": "performance-service",
        "timestamp": Utc::now().to_rfc3339()
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_api_response_success() {
        let response = ApiResponse::success("test");
        assert!(response.success);
        assert_eq!(response.data, Some("test"));
    }

    #[test]
    fn test_api_response_error() {
        let response = ApiResponse::<String>::error("error message");
        assert!(!response.success);
        assert_eq!(response.error, Some("error message".to_string()));
    }
}
