//! API 路由定义
//!
//! 将前端请求路由到后端微服务，支持认证、限流和代理转发。

use axum::{
    body::Body,
    extract::State,
    http::{Request, Uri},
    response::IntoResponse,
    routing::{delete, get, post, put},
    Router,
};
use tracing::{error, info};

use crate::AppState;

/// 认证路由 - 不需要认证的公开端点
pub fn auth_routes() -> Router<AppState> {
    Router::new()
        .route("/login", post(proxy_auth))
        .route("/logout", post(proxy_auth))
        .route("/refresh", post(proxy_auth))
        .route("/register", post(proxy_auth))
        .route("/forgot-password", post(proxy_auth))
        .route("/reset-password", post(proxy_auth))
}

/// 租户路由
pub fn tenant_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(proxy_tenant))
        .route("/", post(proxy_tenant))
        .route("/:id", get(proxy_tenant))
        .route("/:id", put(proxy_tenant))
        .route("/:id", delete(proxy_tenant))
        .route("/:id/users", get(proxy_tenant))
        .route("/:id/settings", get(proxy_tenant))
        .route("/:id/settings", put(proxy_tenant))
}

/// 数据源路由
pub fn datasource_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(proxy_datasource))
        .route("/", post(proxy_datasource))
        .route("/:id", get(proxy_datasource))
        .route("/:id", put(proxy_datasource))
        .route("/:id", delete(proxy_datasource))
        .route("/:id/test", post(proxy_datasource))
        .route("/:id/sync", post(proxy_datasource))
        .route("/:id/schema", get(proxy_datasource))
        .route("/:id/preview", get(proxy_datasource))
}

/// 数据集路由
pub fn dataset_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(proxy_modeling))
        .route("/", post(proxy_modeling))
        .route("/:id", get(proxy_modeling))
        .route("/:id", put(proxy_modeling))
        .route("/:id", delete(proxy_modeling))
        .route("/:id/query", post(proxy_modeling))
        .route("/:id/schema", get(proxy_modeling))
        .route("/:id/fields", get(proxy_modeling))
        .route("/:id/fields", post(proxy_modeling))
        .route("/:id/fields/:field_id", put(proxy_modeling))
        .route("/:id/fields/:field_id", delete(proxy_modeling))
        .route("/:id/relationships", get(proxy_modeling))
        .route("/:id/relationships", post(proxy_modeling))
        .route("/:id/relationships/:rel_id", put(proxy_modeling))
        .route("/:id/relationships/:rel_id", delete(proxy_modeling))
        .route("/:id/calculated-fields", get(proxy_modeling))
        .route("/:id/calculated-fields", post(proxy_modeling))
        .route("/:id/calculated-fields/:field_id", put(proxy_modeling))
        .route("/:id/calculated-fields/:field_id", delete(proxy_modeling))
        .route("/:id/calculated-fields/validate", post(proxy_modeling))
        .route("/:id/publish", post(proxy_modeling))
        .route("/:id/versions", get(proxy_modeling))
        .route("/:id/versions/:version", get(proxy_modeling))
        .route("/:id/preview", get(proxy_modeling))
        .route("/:id/validate", post(proxy_modeling))
}

/// 仪表板路由
pub fn dashboard_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(proxy_visualization))
        .route("/", post(proxy_visualization))
        .route("/:id", get(proxy_visualization))
        .route("/:id", put(proxy_visualization))
        .route("/:id", delete(proxy_visualization))
        .route("/:id/duplicate", post(proxy_visualization))
        .route("/:id/export", get(proxy_visualization))
        .route("/:id/publish", post(proxy_visualization))
        .route("/:id/widgets", get(proxy_visualization))
        .route("/:id/widgets", post(proxy_visualization))
        .route("/:id/widgets/:widget_id", get(proxy_visualization))
        .route("/:id/widgets/:widget_id", put(proxy_visualization))
        .route("/:id/widgets/:widget_id", delete(proxy_visualization))
        .route("/:id/filters", get(proxy_visualization))
        .route("/:id/filters", post(proxy_visualization))
}

/// 报表路由
pub fn report_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(proxy_report))
        .route("/", post(proxy_report))
        .route("/:id", get(proxy_report))
        .route("/:id", put(proxy_report))
        .route("/:id", delete(proxy_report))
        .route("/:id/export", post(proxy_report))
        .route("/:id/schedule", get(proxy_report))
        .route("/:id/schedule", post(proxy_report))
        .route("/:id/schedule", put(proxy_report))
        .route("/:id/schedule", delete(proxy_report))
        .route("/:id/run", post(proxy_report))
        .route("/:id/history", get(proxy_report))
}

/// NLQ 路由
pub fn nlq_routes() -> Router<AppState> {
    Router::new()
        .route("/query", post(proxy_nlq))
        .route("/clarify", post(proxy_nlq))
        .route("/conversations", get(proxy_nlq))
        .route("/conversations", post(proxy_nlq))
        .route("/conversations/:id", get(proxy_nlq))
        .route("/conversations/:id/messages", get(proxy_nlq))
        .route("/feedback", post(proxy_nlq))
        .route("/suggestions", get(proxy_nlq))
}

/// 智能洞察路由
pub fn insights_routes() -> Router<AppState> {
    Router::new()
        .route("/anomalies", post(proxy_analytics))
        .route("/trends", post(proxy_analytics))
        .route("/drivers", post(proxy_analytics))
        .route("/forecast", post(proxy_analytics))
        .route("/correlations", post(proxy_analytics))
}

/// 流数据路由
pub fn stream_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(proxy_streaming))
        .route("/", post(proxy_streaming))
        .route("/:id", get(proxy_streaming))
        .route("/:id", put(proxy_streaming))
        .route("/:id", delete(proxy_streaming))
        .route("/:id/start", post(proxy_streaming))
        .route("/:id/stop", post(proxy_streaming))
        .route("/:id/metrics", get(proxy_streaming))
        .route("/:id/checkpoints", get(proxy_streaming))
}

/// 物化视图路由
pub fn mv_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(proxy_performance))
        .route("/", post(proxy_performance))
        .route("/:id", get(proxy_performance))
        .route("/:id", put(proxy_performance))
        .route("/:id", delete(proxy_performance))
        .route("/:id/refresh", post(proxy_performance))
        .route("/:id/status", get(proxy_performance))
        .route("/suggestions", get(proxy_performance))
        .route("/suggestions", post(proxy_performance))
}

/// 数据质量路由
pub fn quality_routes() -> Router<AppState> {
    Router::new()
        .route("/rules", get(proxy_quality))
        .route("/rules", post(proxy_quality))
        .route("/rules/:id", get(proxy_quality))
        .route("/rules/:id", put(proxy_quality))
        .route("/rules/:id", delete(proxy_quality))
        .route("/rules/:id/run", post(proxy_quality))
        .route("/profile/:dataset_id", get(proxy_quality))
        .route("/profile/:dataset_id", post(proxy_quality))
        .route("/reports/:dataset_id", get(proxy_quality))
        .route("/reports/:dataset_id/latest", get(proxy_quality))
        .route("/cleanse", post(proxy_quality))
        .route("/alerts", get(proxy_quality))
        .route("/alerts/:id", put(proxy_quality))
}

/// 缓存管理路由
pub fn cache_routes() -> Router<AppState> {
    Router::new()
        .route("/stats", get(proxy_cache))
        .route("/stats/:key_pattern", get(proxy_cache))
        .route("/invalidate", post(proxy_cache))
        .route("/invalidate/:key", delete(proxy_cache))
        .route("/warm", post(proxy_cache))
        .route("/config", get(proxy_cache))
        .route("/config", put(proxy_cache))
}

/// 数据治理路由
pub fn governance_routes() -> Router<AppState> {
    Router::new()
        // 血缘追踪
        .route("/lineage/:asset_id", get(proxy_governance))
        .route("/lineage/:asset_id/upstream", get(proxy_governance))
        .route("/lineage/:asset_id/downstream", get(proxy_governance))
        .route("/lineage", post(proxy_governance))
        // 数据目录
        .route("/catalog", get(proxy_governance))
        .route("/catalog/search", post(proxy_governance))
        .route("/catalog/:id", get(proxy_governance))
        .route("/catalog", post(proxy_governance))
        .route("/catalog/:id", put(proxy_governance))
        .route("/catalog/:id", delete(proxy_governance))
        // 标签管理
        .route("/tags", get(proxy_governance))
        .route("/tags/:id", get(proxy_governance))
        .route("/tags", post(proxy_governance))
        .route("/tags/:id", put(proxy_governance))
        .route("/tags/:id", delete(proxy_governance))
        .route("/tags/:id/assets", get(proxy_governance))
        // 敏感数据
        .route("/sensitive-data/scan", post(proxy_governance))
        .route("/sensitive-data/classify", post(proxy_governance))
        .route("/sensitive-data/rules", get(proxy_governance))
        .route("/sensitive-data/rules", post(proxy_governance))
        // 数据脱敏
        .route("/masking/rules", get(proxy_governance))
        .route("/masking/rules", post(proxy_governance))
        .route("/masking/rules/:id", get(proxy_governance))
        .route("/masking/rules/:id", put(proxy_governance))
        .route("/masking/rules/:id", delete(proxy_governance))
        .route("/masking/preview", post(proxy_governance))
        // 审计日志
        .route("/audit/logs", get(proxy_governance))
        .route("/audit/logs/:id", get(proxy_governance))
        .route("/audit/export", post(proxy_governance))
        // 合规
        .route("/compliance/reports", get(proxy_governance))
        .route("/compliance/reports/:id", get(proxy_governance))
        .route("/compliance/policies", get(proxy_governance))
        .route("/compliance/policies", post(proxy_governance))
        .route("/compliance/policies/:id", put(proxy_governance))
        .route("/compliance/check", post(proxy_governance))
}

/// 协作路由
pub fn collaboration_routes() -> Router<AppState> {
    Router::new()
        // 评论
        .route("/comments", get(proxy_collaboration))
        .route("/comments", post(proxy_collaboration))
        .route("/comments/:id", get(proxy_collaboration))
        .route("/comments/:id", put(proxy_collaboration))
        .route("/comments/:id", delete(proxy_collaboration))
        .route("/comments/:id/replies", get(proxy_collaboration))
        .route("/comments/:id/replies", post(proxy_collaboration))
        // 注解
        .route("/annotations", get(proxy_collaboration))
        .route("/annotations", post(proxy_collaboration))
        .route("/annotations/:id", get(proxy_collaboration))
        .route("/annotations/:id", put(proxy_collaboration))
        .route("/annotations/:id", delete(proxy_collaboration))
        // 分享
        .route("/shares", get(proxy_collaboration))
        .route("/shares", post(proxy_collaboration))
        .route("/shares/:id", get(proxy_collaboration))
        .route("/shares/:id", put(proxy_collaboration))
        .route("/shares/:id", delete(proxy_collaboration))
        // 工作空间
        .route("/workspaces", get(proxy_collaboration))
        .route("/workspaces", post(proxy_collaboration))
        .route("/workspaces/:id", get(proxy_collaboration))
        .route("/workspaces/:id", put(proxy_collaboration))
        .route("/workspaces/:id", delete(proxy_collaboration))
        .route("/workspaces/:id/members", get(proxy_collaboration))
        .route("/workspaces/:id/members", post(proxy_collaboration))
        .route("/workspaces/:id/members/:user_id", delete(proxy_collaboration))
        // 通知
        .route("/notifications", get(proxy_collaboration))
        .route("/notifications/:id/read", post(proxy_collaboration))
        .route("/notifications/read-all", post(proxy_collaboration))
}

/// 嵌入路由
pub fn embed_routes() -> Router<AppState> {
    Router::new()
        .route("/tokens", get(proxy_embedding))
        .route("/tokens", post(proxy_embedding))
        .route("/tokens/:id", get(proxy_embedding))
        .route("/tokens/:id", put(proxy_embedding))
        .route("/tokens/:id", delete(proxy_embedding))
        .route("/dashboards/:id", get(proxy_embedding))
        .route("/widgets/:id", get(proxy_embedding))
        .route("/config", get(proxy_embedding))
        .route("/config", put(proxy_embedding))
        .route("/validate", post(proxy_embedding))
}

/// 分析路由
pub fn analytics_routes() -> Router<AppState> {
    Router::new()
        .route("/anomalies", post(proxy_analytics))
        .route("/anomalies/configure", post(proxy_analytics))
        .route("/trends", post(proxy_analytics))
        .route("/trends/compare", post(proxy_analytics))
        .route("/drivers", post(proxy_analytics))
        .route("/forecast", post(proxy_analytics))
        .route("/forecast/models", get(proxy_analytics))
        .route("/correlations", post(proxy_analytics))
        .route("/segments", post(proxy_analytics))
        .route("/segments/recommend", post(proxy_analytics))
        .route("/cohorts", post(proxy_analytics))
        .route("/cohorts/analysis", post(proxy_analytics))
        .route("/statistics", post(proxy_analytics))
}

/// 查询路由
pub fn query_routes() -> Router<AppState> {
    Router::new()
        .route("/execute", post(proxy_query))
        .route("/validate", post(proxy_query))
        .route("/explain", post(proxy_query))
        .route("/cancel/:query_id", post(proxy_query))
        .route("/status/:query_id", get(proxy_query))
        .route("/history", get(proxy_query))
        .route("/history/:id", get(proxy_query))
}

// ============================================================================
// 代理处理函数 - 将请求转发到对应的后端服务
// ============================================================================

/// 通用代理处理函数
async fn proxy_to_service(
    state: AppState,
    service: &str,
    uri: Uri,
    request: Request<Body>,
) -> impl IntoResponse {
    let path = uri.path();

    // 构建后端路径
    let backend_path = if let Some(query) = uri.query() {
        format!("{}?{}", path, query)
    } else {
        path.to_string()
    };

    info!(service = service, path = %backend_path, "Proxying request to backend");

    match state
        .service_registry
        .proxy_request(service, &backend_path, request)
        .await
    {
        Ok(response) => response,
        Err(e) => {
            error!(service = service, path = %path, error = %e, "Proxy request failed");
            e.into_response()
        }
    }
}

/// Auth 服务代理
async fn proxy_auth(
    State(state): State<AppState>,
    uri: Uri,
    request: Request<Body>,
) -> impl IntoResponse {
    proxy_to_service(state, "auth", uri, request).await
}

/// Tenant 服务代理
async fn proxy_tenant(
    State(state): State<AppState>,
    uri: Uri,
    request: Request<Body>,
) -> impl IntoResponse {
    proxy_to_service(state, "tenant", uri, request).await
}

/// Datasource 服务代理
async fn proxy_datasource(
    State(state): State<AppState>,
    uri: Uri,
    request: Request<Body>,
) -> impl IntoResponse {
    proxy_to_service(state, "datasource", uri, request).await
}

/// Modeling 服务代理
async fn proxy_modeling(
    State(state): State<AppState>,
    uri: Uri,
    request: Request<Body>,
) -> impl IntoResponse {
    proxy_to_service(state, "modeling", uri, request).await
}

/// Query 服务代理
async fn proxy_query(
    State(state): State<AppState>,
    uri: Uri,
    request: Request<Body>,
) -> impl IntoResponse {
    proxy_to_service(state, "query", uri, request).await
}

/// Visualization 服务代理
async fn proxy_visualization(
    State(state): State<AppState>,
    uri: Uri,
    request: Request<Body>,
) -> impl IntoResponse {
    proxy_to_service(state, "visualization", uri, request).await
}

/// Report 服务代理
async fn proxy_report(
    State(state): State<AppState>,
    uri: Uri,
    request: Request<Body>,
) -> impl IntoResponse {
    proxy_to_service(state, "report", uri, request).await
}

/// NLQ 服务代理
async fn proxy_nlq(
    State(state): State<AppState>,
    uri: Uri,
    request: Request<Body>,
) -> impl IntoResponse {
    proxy_to_service(state, "nlq", uri, request).await
}

/// Analytics 服务代理
async fn proxy_analytics(
    State(state): State<AppState>,
    uri: Uri,
    request: Request<Body>,
) -> impl IntoResponse {
    proxy_to_service(state, "analytics", uri, request).await
}

/// Collaboration 服务代理
async fn proxy_collaboration(
    State(state): State<AppState>,
    uri: Uri,
    request: Request<Body>,
) -> impl IntoResponse {
    proxy_to_service(state, "collaboration", uri, request).await
}

/// Embedding 服务代理
async fn proxy_embedding(
    State(state): State<AppState>,
    uri: Uri,
    request: Request<Body>,
) -> impl IntoResponse {
    proxy_to_service(state, "embedding", uri, request).await
}

/// Streaming 服务代理
async fn proxy_streaming(
    State(state): State<AppState>,
    uri: Uri,
    request: Request<Body>,
) -> impl IntoResponse {
    proxy_to_service(state, "streaming", uri, request).await
}

/// Quality 服务代理
async fn proxy_quality(
    State(state): State<AppState>,
    uri: Uri,
    request: Request<Body>,
) -> impl IntoResponse {
    proxy_to_service(state, "quality", uri, request).await
}

/// Governance 服务代理
async fn proxy_governance(
    State(state): State<AppState>,
    uri: Uri,
    request: Request<Body>,
) -> impl IntoResponse {
    proxy_to_service(state, "governance", uri, request).await
}

/// Cache 服务代理
async fn proxy_cache(
    State(state): State<AppState>,
    uri: Uri,
    request: Request<Body>,
) -> impl IntoResponse {
    proxy_to_service(state, "cache", uri, request).await
}

/// Performance 服务代理
async fn proxy_performance(
    State(state): State<AppState>,
    uri: Uri,
    request: Request<Body>,
) -> impl IntoResponse {
    proxy_to_service(state, "performance", uri, request).await
}
