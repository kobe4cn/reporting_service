//! API 路由定义
//!
//! 将前端请求路由到后端微服务，支持认证、限流和代理转发。

use axum::{
    body::Body,
    extract::State,
    http::{HeaderMap, Request, StatusCode, Uri},
    response::IntoResponse,
    routing::{delete, get, post, put},
    Json, Router,
};
use insightflow_auth_service::{
    LoginRequest as AuthLoginRequest, RefreshTokenRequest, RegisterRequest,
};
use crate::dataset::handlers as dataset_handlers;
use crate::datasource::handlers as ds_handlers;
use serde::{Deserialize, Serialize};
use tracing::{error, info, warn};

use crate::AppState;
use crate::rbac::handlers as rbac_handlers;
use crate::etl::handlers as etl_handlers;
use crate::dashboard::handlers as dashboard_handlers;
use crate::nlq::handlers as nlq_handlers;
use crate::report::handlers as report_handlers;

// ============================================================================
// 认证类型定义
// ============================================================================

/// 前端登录请求 (兼容前端字段命名)
#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
    #[serde(default)]
    pub remember_me: bool,
}

/// 错误响应
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub success: bool,
    pub error: String,
}

/// 认证路由 - 使用真实的 AuthService 实现
pub fn auth_routes() -> Router<AppState> {
    Router::new()
        .route("/login", post(handle_login))
        .route("/logout", post(handle_logout))
        .route("/refresh", post(handle_refresh))
        .route("/register", post(handle_register))
        .route("/me", get(handle_get_current_user))
        .route("/me", put(handle_update_profile))
        .route("/me/preferences", put(handle_update_preferences))
        .route("/forgot-password", post(proxy_auth))
        .route("/reset-password", post(proxy_auth))
}

/// 租户路由
pub fn tenant_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(proxy_tenant))
        .route("/", post(proxy_tenant))
        .route("/{id}", get(proxy_tenant))
        .route("/{id}", put(proxy_tenant))
        .route("/{id}", delete(proxy_tenant))
        .route("/{id}/users", get(proxy_tenant))
        .route("/{id}/settings", get(proxy_tenant))
        .route("/{id}/settings", put(proxy_tenant))
}

/// 数据源路由 - 集成 datasource-service handlers
pub fn datasource_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(ds_handlers::list_datasources))
        .route("/", post(ds_handlers::create_datasource))
        .route("/test", post(ds_handlers::test_new_connection))  // 测试新连接（创建前）- 真实实现
        .route("/{id}", get(ds_handlers::get_datasource))
        .route("/{id}", put(ds_handlers::update_datasource))
        .route("/{id}", delete(ds_handlers::delete_datasource))
        .route("/{id}/test", post(ds_handlers::test_connection))
        .route("/{id}/sync", post(ds_handlers::sync_metadata))
        .route("/{id}/schema", get(ds_handlers::get_schema))
        .route("/{id}/preview", get(ds_handlers::preview_data))
        .route("/{id}/tables", get(ds_handlers::list_tables))
        .route("/{id}/tables/{table}/columns", get(ds_handlers::list_columns))
        .route("/{id}/health-check", post(ds_handlers::health_check))
}

/// 数据集路由 - 使用真实数据库实现
pub fn dataset_routes() -> Router<AppState> {
    Router::new()
        // 基本 CRUD - 真实实现
        .route("/", get(dataset_handlers::list_datasets))
        .route("/", post(dataset_handlers::create_dataset))
        .route("/{id}", get(dataset_handlers::get_dataset))
        .route("/{id}", put(dataset_handlers::update_dataset))
        .route("/{id}", delete(dataset_handlers::delete_dataset))
        // 以下路由暂时使用 mock，待后续实现
        .route("/{id}/query", post(mock_query_resource))
        .route("/{id}/schema", get(mock_get_schema))
        .route("/{id}/fields", get(mock_list_fields))
        .route("/{id}/fields", post(mock_create_resource))
        .route("/{id}/fields/{field_id}", get(mock_get_resource))
        .route("/{id}/fields/{field_id}", put(mock_update_resource))
        .route("/{id}/fields/{field_id}", delete(mock_delete_resource))
        .route("/{id}/fields/{field_id}/statistics", get(mock_field_statistics))
        .route("/{id}/relationships", get(mock_list_relationships))
        .route("/{id}/relationships", post(mock_create_resource))
        .route("/{id}/relationships/{rel_id}", put(mock_update_resource))
        .route("/{id}/relationships/{rel_id}", delete(mock_delete_resource))
        .route("/{id}/calculated-fields", get(mock_list_fields))
        .route("/{id}/calculated-fields", post(mock_create_resource))
        .route("/{id}/calculated-fields/{field_id}", put(mock_update_resource))
        .route("/{id}/calculated-fields/{field_id}", delete(mock_delete_resource))
        .route("/{id}/calculated-fields/validate", post(dataset_handlers::validate_calculated_field_expression))
        .route("/{id}/calculated-fields/preview", post(dataset_handlers::preview_calculated_field))
        // 发布功能 - 真实实现
        .route("/{id}/publish", post(dataset_handlers::publish_dataset))
        .route("/{id}/unpublish", post(dataset_handlers::unpublish_dataset))
        .route("/{id}/validate-publish", post(dataset_handlers::validate_publish))
        // 版本管理 - 真实实现
        .route("/{id}/versions", get(dataset_handlers::list_dataset_versions))
        .route("/{id}/versions/{version}", get(dataset_handlers::get_dataset_version))
        .route("/{id}/versions/{version}/restore", post(dataset_handlers::restore_dataset_version))
        .route("/{id}/preview", get(mock_preview_data))
        .route("/{id}/validate", post(mock_validate_resource))
        .route("/{id}/analyze", post(mock_analyze_dataset))
        .route("/{id}/refresh", post(mock_refresh_resource))
}

/// 仪表板路由 - 使用真实的 visualization-service
pub fn dashboard_routes() -> Router<AppState> {
    Router::new()
        // 列表和收藏
        .route("/", get(dashboard_handlers::list_dashboards))
        .route("/", post(dashboard_handlers::create_dashboard))
        .route("/recent", get(dashboard_handlers::list_dashboards))
        .route("/favorites", get(dashboard_handlers::list_dashboards))
        // 图表类型和主题
        .route("/chart-types", get(dashboard_handlers::get_chart_types))
        .route("/chart-types/{chart_type}/config", get(dashboard_handlers::get_chart_default_config))
        .route("/themes", get(dashboard_handlers::get_themes))
        // 单个仪表板 CRUD
        .route("/{id}", get(dashboard_handlers::get_dashboard))
        .route("/{id}", put(dashboard_handlers::update_dashboard))
        .route("/{id}", delete(dashboard_handlers::delete_dashboard))
        .route("/{id}/duplicate", post(dashboard_handlers::duplicate_dashboard))
        .route("/{id}/export/pdf", get(dashboard_handlers::export_dashboard_pdf))
        .route("/{id}/export/image", get(dashboard_handlers::export_dashboard_image))
        .route("/{id}/publish", post(dashboard_handlers::publish_dashboard))
        .route("/{id}/unpublish", post(dashboard_handlers::unpublish_dashboard))
        .route("/{id}/refresh", post(dashboard_handlers::refresh_dashboard))
        .route("/{id}/favorite", post(dashboard_handlers::favorite_dashboard))
        .route("/{id}/favorite", delete(dashboard_handlers::unfavorite_dashboard))
        .route("/{id}/thumbnail", get(dashboard_handlers::get_thumbnail))
        .route("/{id}/thumbnail", post(dashboard_handlers::generate_thumbnail))
        // 版本管理
        .route("/{id}/versions", get(dashboard_handlers::list_versions))
        .route("/{id}/versions/{version}", get(dashboard_handlers::get_version))
        .route("/{id}/versions/{version}/rollback", post(dashboard_handlers::rollback_version))
        // Widgets
        .route("/{id}/widgets", get(dashboard_handlers::list_widgets))
        .route("/{id}/widgets", post(dashboard_handlers::add_widget))
        .route("/{id}/widgets/positions", put(dashboard_handlers::batch_update_positions))
        .route("/{id}/widgets/{widget_id}", get(dashboard_handlers::get_widget))
        .route("/{id}/widgets/{widget_id}", put(dashboard_handlers::update_widget))
        .route("/{id}/widgets/{widget_id}", delete(dashboard_handlers::delete_widget))
        .route("/{id}/widgets/{widget_id}/duplicate", post(dashboard_handlers::duplicate_widget))
        // Filters
        .route("/{id}/filters", get(dashboard_handlers::list_filters))
        .route("/{id}/filters", post(dashboard_handlers::add_global_filter))
        .route("/{id}/filters/{filter_id}", delete(dashboard_handlers::delete_global_filter))
        // 分享
        .route("/{id}/share", get(dashboard_handlers::get_share_settings))
        .route("/{id}/share", put(dashboard_handlers::update_share_settings))
        .route("/{id}/share/public-link", post(dashboard_handlers::create_public_link))
        .route("/{id}/share/public-link", delete(dashboard_handlers::delete_public_link))
        // 订阅
        .route("/{id}/subscriptions", get(dashboard_handlers::list_subscriptions))
        .route("/{id}/subscriptions", post(dashboard_handlers::create_subscription))
        .route("/{id}/subscriptions/{sub_id}", put(dashboard_handlers::update_subscription))
        .route("/{id}/subscriptions/{sub_id}", delete(dashboard_handlers::delete_subscription))
}

/// 报表路由 - 使用真实的 report-service
pub fn report_routes() -> Router<AppState> {
    Router::new()
        // 模板管理
        .route("/templates", get(report_handlers::list_templates))
        .route("/templates", post(report_handlers::create_template))
        .route("/templates/system", get(report_handlers::list_system_templates))
        .route("/templates/{id}", get(report_handlers::get_template))
        .route("/templates/{id}", put(report_handlers::update_template))
        .route("/templates/{id}", delete(report_handlers::delete_template))
        .route("/from-template", post(report_handlers::create_from_template))
        // 报表 CRUD
        .route("/", get(report_handlers::list_reports))
        .route("/", post(report_handlers::create_report))
        .route("/{id}", get(report_handlers::get_report))
        .route("/{id}", put(report_handlers::update_report))
        .route("/{id}", delete(report_handlers::delete_report))
        .route("/{id}/enable", post(report_handlers::enable_report))
        .route("/{id}/disable", post(report_handlers::disable_report))
        .route("/{id}/stats", get(report_handlers::get_report_stats))
        // 调度管理
        .route("/{id}/schedule", get(report_handlers::get_schedule))
        .route("/{id}/schedule", put(report_handlers::update_schedule))
        .route("/{id}/schedule/pause", post(report_handlers::pause_schedule))
        .route("/{id}/schedule/resume", post(report_handlers::resume_schedule))
        // 执行管理
        .route("/{id}/execute", post(report_handlers::execute_report))
        .route("/{id}/executions", get(report_handlers::list_executions))
        .route("/{id}/executions/{exec_id}", get(report_handlers::get_execution))
        .route("/{id}/executions/{exec_id}/download", get(report_handlers::download_execution))
        .route("/{id}/executions/{exec_id}/retry", post(report_handlers::retry_execution))
        .route("/{id}/executions/{exec_id}/cancel", post(report_handlers::cancel_execution))
        // 收件人管理
        .route("/{id}/recipients", get(report_handlers::list_recipients))
        .route("/{id}/recipients", put(report_handlers::update_recipients))
        // 订阅管理
        .route("/{id}/subscriptions", get(report_handlers::list_subscriptions))
        .route("/subscriptions", post(report_handlers::create_subscription))
        .route("/subscriptions/{id}", get(report_handlers::get_subscription))
        .route("/subscriptions/{id}", delete(report_handlers::delete_subscription))
        .route("/subscriptions/{id}/toggle", post(report_handlers::toggle_subscription))
        // 预览和测试
        .route("/{id}/preview", post(report_handlers::preview_report))
        .route("/{id}/test-email", post(report_handlers::test_email))
}

/// NLQ 路由 - 使用真实的 nlq-service
pub fn nlq_routes() -> Router<AppState> {
    Router::new()
        // 查询
        .route("/query", post(nlq_handlers::process_query))
        .route("/translate", post(nlq_handlers::translate_query))
        .route("/explain", post(nlq_handlers::explain_query))
        .route("/suggestions", post(nlq_handlers::get_suggestions))
        .route("/autocomplete", post(nlq_handlers::autocomplete))
        .route("/related", post(nlq_handlers::related_queries))
        .route("/visualizations", post(nlq_handlers::visualizations))
        .route("/auto-chart", post(nlq_handlers::auto_chart))
        // 会话管理
        .route("/sessions", get(nlq_handlers::list_sessions))
        .route("/sessions", post(nlq_handlers::create_session))
        .route("/sessions", delete(nlq_handlers::delete_all_sessions))
        .route("/sessions/{id}", get(nlq_handlers::get_session))
        .route("/sessions/{id}", delete(nlq_handlers::delete_session))
        .route("/sessions/{id}/messages", get(nlq_handlers::list_session_messages))
        .route("/sessions/{id}/messages", post(nlq_handlers::send_message))
        .route("/sessions/{id}/messages/{msg_id}/regenerate", post(nlq_handlers::regenerate_message))
        .route("/sessions/{id}/messages/{msg_id}/feedback", post(nlq_handlers::submit_message_feedback))
        // 配置
        .route("/config", get(nlq_handlers::get_config))
        .route("/config", put(nlq_handlers::update_config))
        .route("/models", get(nlq_handlers::list_models))
        // 流式处理
        .route("/stream", post(nlq_handlers::stream_query))
        // 智能洞察
        .route("/insights", post(nlq_handlers::get_insights))
        .route("/insights/{type}", post(nlq_handlers::get_insights_by_type))
        .route("/insights/anomalies", post(nlq_handlers::get_anomalies))
        .route("/insights/trends", post(nlq_handlers::get_trends))
        .route("/insights/correlations", post(nlq_handlers::get_correlations))
        // 预测
        .route("/forecast", post(nlq_handlers::get_forecast))
        .route("/forecast/methods", get(nlq_handlers::list_forecast_methods))
        .route("/forecast/validate", post(nlq_handlers::validate_forecast))
        // Copilot
        .route("/copilot/sessions", get(nlq_handlers::list_copilot_sessions))
        .route("/copilot/sessions", post(nlq_handlers::create_copilot_session))
        .route("/copilot/sessions/{id}", get(nlq_handlers::get_copilot_session))
        .route("/copilot/sessions/{id}", delete(nlq_handlers::delete_copilot_session))
        .route("/copilot/chat", post(nlq_handlers::copilot_chat))
        .route("/copilot/sessions/{session_id}/actions/{action_id}", post(nlq_handlers::execute_copilot_action))
        .route("/copilot/capabilities", get(nlq_handlers::get_copilot_capabilities))
        // 数据模型上下文
        .route("/contexts", post(nlq_handlers::register_context))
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
        .route("/{id}", get(proxy_streaming))
        .route("/{id}", put(proxy_streaming))
        .route("/{id}", delete(proxy_streaming))
        .route("/{id}/start", post(proxy_streaming))
        .route("/{id}/stop", post(proxy_streaming))
        .route("/{id}/metrics", get(proxy_streaming))
        .route("/{id}/checkpoints", get(proxy_streaming))
}

/// 物化视图路由
pub fn mv_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(proxy_performance))
        .route("/", post(proxy_performance))
        .route("/{id}", get(proxy_performance))
        .route("/{id}", put(proxy_performance))
        .route("/{id}", delete(proxy_performance))
        .route("/{id}/refresh", post(proxy_performance))
        .route("/{id}/status", get(proxy_performance))
        .route("/suggestions", get(proxy_performance))
        .route("/suggestions", post(proxy_performance))
}

/// 数据质量路由
pub fn quality_routes() -> Router<AppState> {
    Router::new()
        .route("/rules", get(proxy_quality))
        .route("/rules", post(proxy_quality))
        .route("/rules/{id}", get(proxy_quality))
        .route("/rules/{id}", put(proxy_quality))
        .route("/rules/{id}", delete(proxy_quality))
        .route("/rules/{id}/run", post(proxy_quality))
        .route("/profile/{dataset_id}", get(proxy_quality))
        .route("/profile/{dataset_id}", post(proxy_quality))
        .route("/reports/{dataset_id}", get(proxy_quality))
        .route("/reports/{dataset_id}/latest", get(proxy_quality))
        .route("/cleanse", post(proxy_quality))
        .route("/alerts", get(proxy_quality))
        .route("/alerts/{id}", put(proxy_quality))
}

/// 缓存管理路由
pub fn cache_routes() -> Router<AppState> {
    Router::new()
        .route("/stats", get(proxy_cache))
        .route("/stats/{key_pattern}", get(proxy_cache))
        .route("/invalidate", post(proxy_cache))
        .route("/invalidate/{key}", delete(proxy_cache))
        .route("/warm", post(proxy_cache))
        .route("/config", get(proxy_cache))
        .route("/config", put(proxy_cache))
}

/// 数据治理路由
pub fn governance_routes() -> Router<AppState> {
    Router::new()
        // 血缘追踪
        .route("/lineage/{asset_id}", get(proxy_governance))
        .route("/lineage/{asset_id}/upstream", get(proxy_governance))
        .route("/lineage/{asset_id}/downstream", get(proxy_governance))
        .route("/lineage", post(proxy_governance))
        // 数据目录
        .route("/catalog", get(proxy_governance))
        .route("/catalog/search", post(proxy_governance))
        .route("/catalog/{id}", get(proxy_governance))
        .route("/catalog", post(proxy_governance))
        .route("/catalog/{id}", put(proxy_governance))
        .route("/catalog/{id}", delete(proxy_governance))
        // 标签管理
        .route("/tags", get(proxy_governance))
        .route("/tags/{id}", get(proxy_governance))
        .route("/tags", post(proxy_governance))
        .route("/tags/{id}", put(proxy_governance))
        .route("/tags/{id}", delete(proxy_governance))
        .route("/tags/{id}/assets", get(proxy_governance))
        // 敏感数据
        .route("/sensitive-data/scan", post(proxy_governance))
        .route("/sensitive-data/classify", post(proxy_governance))
        .route("/sensitive-data/rules", get(proxy_governance))
        .route("/sensitive-data/rules", post(proxy_governance))
        // 数据脱敏
        .route("/masking/rules", get(proxy_governance))
        .route("/masking/rules", post(proxy_governance))
        .route("/masking/rules/{id}", get(proxy_governance))
        .route("/masking/rules/{id}", put(proxy_governance))
        .route("/masking/rules/{id}", delete(proxy_governance))
        .route("/masking/preview", post(proxy_governance))
        // 审计日志
        .route("/audit/logs", get(proxy_governance))
        .route("/audit/logs/{id}", get(proxy_governance))
        .route("/audit/export", post(proxy_governance))
        // 合规
        .route("/compliance/reports", get(proxy_governance))
        .route("/compliance/reports/{id}", get(proxy_governance))
        .route("/compliance/policies", get(proxy_governance))
        .route("/compliance/policies", post(proxy_governance))
        .route("/compliance/policies/{id}", put(proxy_governance))
        .route("/compliance/check", post(proxy_governance))
}

/// 协作路由
pub fn collaboration_routes() -> Router<AppState> {
    Router::new()
        // 评论
        .route("/comments", get(proxy_collaboration))
        .route("/comments", post(proxy_collaboration))
        .route("/comments/{id}", get(proxy_collaboration))
        .route("/comments/{id}", put(proxy_collaboration))
        .route("/comments/{id}", delete(proxy_collaboration))
        .route("/comments/{id}/replies", get(proxy_collaboration))
        .route("/comments/{id}/replies", post(proxy_collaboration))
        // 注解
        .route("/annotations", get(proxy_collaboration))
        .route("/annotations", post(proxy_collaboration))
        .route("/annotations/{id}", get(proxy_collaboration))
        .route("/annotations/{id}", put(proxy_collaboration))
        .route("/annotations/{id}", delete(proxy_collaboration))
        // 分享
        .route("/shares", get(proxy_collaboration))
        .route("/shares", post(proxy_collaboration))
        .route("/shares/{id}", get(proxy_collaboration))
        .route("/shares/{id}", put(proxy_collaboration))
        .route("/shares/{id}", delete(proxy_collaboration))
        // 工作空间
        .route("/workspaces", get(proxy_collaboration))
        .route("/workspaces", post(proxy_collaboration))
        .route("/workspaces/{id}", get(proxy_collaboration))
        .route("/workspaces/{id}", put(proxy_collaboration))
        .route("/workspaces/{id}", delete(proxy_collaboration))
        .route("/workspaces/{id}/members", get(proxy_collaboration))
        .route("/workspaces/{id}/members", post(proxy_collaboration))
        .route("/workspaces/{id}/members/{user_id}", delete(proxy_collaboration))
        // 通知
        .route("/notifications", get(proxy_collaboration))
        .route("/notifications/{id}/read", post(proxy_collaboration))
        .route("/notifications/read-all", post(proxy_collaboration))
}

/// 嵌入路由
pub fn embed_routes() -> Router<AppState> {
    Router::new()
        .route("/tokens", get(proxy_embedding))
        .route("/tokens", post(proxy_embedding))
        .route("/tokens/{id}", get(proxy_embedding))
        .route("/tokens/{id}", put(proxy_embedding))
        .route("/tokens/{id}", delete(proxy_embedding))
        .route("/dashboards/{id}", get(proxy_embedding))
        .route("/widgets/{id}", get(proxy_embedding))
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
        .route("/cancel/{query_id}", post(proxy_query))
        .route("/status/{query_id}", get(proxy_query))
        .route("/history", get(proxy_query))
        .route("/history/{id}", get(proxy_query))
}

/// 角色管理路由 - 使用真实的 RBAC 服务
pub fn roles_routes() -> Router<AppState> {
    Router::new()
        // 角色 CRUD
        .route("/", get(rbac_handlers::list_roles))
        .route("/", post(rbac_handlers::create_role))
        .route("/{id}", get(rbac_handlers::get_role))
        .route("/{id}", put(rbac_handlers::update_role))
        .route("/{id}", delete(rbac_handlers::delete_role))
        .route("/batch-delete", post(rbac_handlers::batch_delete_roles))
        .route("/{id}/duplicate", post(rbac_handlers::duplicate_role))
        // 用户角色分配
        .route("/assignments", get(rbac_handlers::list_role_assignments))
        .route("/{id}/users", get(rbac_handlers::list_role_users))
        .route("/{id}/assign-users", post(rbac_handlers::assign_users_to_role))
        .route("/batch-remove", post(rbac_handlers::batch_remove_user_roles))
        // 权限模板
        .route("/{id}/apply-template", post(rbac_handlers::apply_template_to_role))
}

/// 权限管理路由 - 使用真实的 RBAC 服务
pub fn permissions_routes() -> Router<AppState> {
    Router::new()
        // 资源权限
        .route("/resources", get(rbac_handlers::list_resource_permissions))
        .route("/resources", post(rbac_handlers::grant_resource_permission))
        .route("/resources/batch", post(rbac_handlers::batch_grant_permissions))
        .route("/resources/{type}/{id}", get(rbac_handlers::get_resource_permissions))
        .route("/resources/{type}/{id}/{principal_type}/{principal_id}", delete(rbac_handlers::revoke_resource_permission))
        // 权限检查
        .route("/check", post(rbac_handlers::check_permission))
        .route("/check-batch", post(rbac_handlers::batch_check_permissions))
        .route("/effective/{type}", get(rbac_handlers::get_effective_permissions))
        // 权限模板
        .route("/templates", get(rbac_handlers::list_permission_templates))
}

/// 用户路由 (用于权限管理) - 使用真实的 RBAC 服务
pub fn users_routes() -> Router<AppState> {
    Router::new()
        .route("/{id}/roles", get(rbac_handlers::get_user_roles))
        .route("/{id}/roles/{role_id}", delete(rbac_handlers::remove_user_role))
        .route("/{id}/assign-roles", post(rbac_handlers::assign_roles_to_user))
}

/// ETL 路由 - 使用真实的 ETL 服务
pub fn etl_routes() -> Router<AppState> {
    Router::new()
        // 流程 CRUD
        .route("/pipelines", get(etl_handlers::list_pipelines))
        .route("/pipelines", post(etl_handlers::create_pipeline))
        .route("/pipelines/validate", post(etl_handlers::validate_pipeline))
        .route("/pipelines/import", post(etl_handlers::import_pipeline))
        .route("/pipelines/{id}", get(etl_handlers::get_pipeline))
        .route("/pipelines/{id}", put(etl_handlers::update_pipeline))
        .route("/pipelines/{id}", delete(etl_handlers::delete_pipeline))
        .route("/pipelines/{id}/duplicate", post(etl_handlers::duplicate_pipeline))
        .route("/pipelines/{id}/export", get(etl_handlers::export_pipeline))
        // 验证和执行
        .route("/pipelines/{id}/validate", post(etl_handlers::validate_pipeline))
        .route("/pipelines/{id}/execute", post(etl_handlers::execute_pipeline))
        .route("/pipelines/{id}/publish", post(etl_handlers::publish_pipeline))
        .route("/pipelines/{id}/archive", post(etl_handlers::archive_pipeline))
        .route("/pipelines/{id}/schedule", put(etl_handlers::update_schedule))
        // 执行历史
        .route("/pipelines/{id}/executions", get(etl_handlers::list_executions))
        .route("/pipelines/{id}/executions/{exec_id}", get(etl_handlers::get_execution))
        .route("/pipelines/{id}/executions/{exec_id}/stop", post(etl_handlers::stop_execution))
        // 节点操作
        .route("/pipelines/{id}/nodes", post(etl_handlers::add_node))
        .route("/pipelines/{id}/nodes/{node_id}", put(etl_handlers::update_node))
        .route("/pipelines/{id}/nodes/{node_id}", delete(etl_handlers::delete_node))
        .route("/pipelines/{id}/nodes/{node_id}/preview", post(etl_handlers::preview_node))
        .route("/pipelines/{id}/nodes/{node_id}/infer-schema", post(etl_handlers::infer_node_schema))
        // 连线操作
        .route("/pipelines/{id}/edges", post(etl_handlers::add_edge))
        .route("/pipelines/{id}/edges/{edge_id}", delete(etl_handlers::delete_edge))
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

// ============================================================================
// 真实认证处理函数 - 使用 AuthService
// ============================================================================

/// 从请求头中提取 IP 地址
fn extract_ip_from_headers(headers: &HeaderMap) -> Option<String> {
    if let Some(forwarded) = headers.get("x-forwarded-for") {
        if let Ok(value) = forwarded.to_str() {
            return Some(value.split(',').next().unwrap_or(value).trim().to_string());
        }
    }
    if let Some(real_ip) = headers.get("x-real-ip") {
        if let Ok(value) = real_ip.to_str() {
            return Some(value.to_string());
        }
    }
    None
}

/// 从请求头中提取 User-Agent
fn extract_user_agent(headers: &HeaderMap) -> Option<String> {
    headers
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
}

/// 从请求头中提取 Bearer Token
fn extract_bearer_token(headers: &HeaderMap) -> Option<String> {
    headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
        .map(|s| s.to_string())
}

/// 登录处理 - 使用真实数据库认证
async fn handle_login(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<LoginRequest>,
) -> impl IntoResponse {
    info!(email = %req.email, "Login attempt");

    let ip_address = extract_ip_from_headers(&headers);
    let user_agent = extract_user_agent(&headers);

    // 转换为 auth-service 的请求格式
    let auth_request = AuthLoginRequest {
        email: req.email.clone(),
        password: req.password,
        remember_me: req.remember_me,
    };

    let mut auth_service = state.auth_service.write().await;
    match auth_service.login(auth_request, ip_address, user_agent).await {
        Ok(response) => {
            info!(email = %req.email, user_id = %response.user.id, "Login successful");
            (
                StatusCode::OK,
                Json(serde_json::json!({
                    "success": true,
                    "data": {
                        "access_token": response.access_token,
                        "refresh_token": response.refresh_token,
                        "token_type": response.token_type,
                        "expires_in": response.expires_in,
                        "user": {
                            "id": response.user.id,
                            "email": response.user.email,
                            "name": response.user.name,
                            "role": response.user.role,
                            "tenantId": response.user.tenant_id,
                            "avatarUrl": response.user.avatar_url,
                            "status": response.user.status
                        }
                    }
                })),
            ).into_response()
        }
        Err(e) => {
            warn!(email = %req.email, error = %e, "Login failed");
            (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({
                    "success": false,
                    "error": {
                        "code": e.error_code(),
                        "message": e.to_string()
                    }
                })),
            ).into_response()
        }
    }
}

/// 登出处理
async fn handle_logout(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    let token = match extract_bearer_token(&headers) {
        Some(t) => t,
        None => {
            return (
                StatusCode::OK,
                Json(serde_json::json!({
                    "success": true,
                    "message": "登出成功"
                })),
            ).into_response();
        }
    };

    let mut auth_service = state.auth_service.write().await;
    match auth_service.logout(&token).await {
        Ok(_) => {
            info!("Logout successful");
            (
                StatusCode::OK,
                Json(serde_json::json!({
                    "success": true,
                    "message": "登出成功"
                })),
            ).into_response()
        }
        Err(e) => {
            // 即使 token 无效也返回成功（用户体验更好）
            warn!(error = %e, "Logout with invalid token");
            (
                StatusCode::OK,
                Json(serde_json::json!({
                    "success": true,
                    "message": "登出成功"
                })),
            ).into_response()
        }
    }
}

/// Token 刷新处理
async fn handle_refresh(
    State(state): State<AppState>,
    Json(req): Json<RefreshTokenRequest>,
) -> impl IntoResponse {
    let mut auth_service = state.auth_service.write().await;
    match auth_service.refresh_token(req).await {
        Ok(response) => {
            info!("Token refresh successful");
            (
                StatusCode::OK,
                Json(serde_json::json!({
                    "success": true,
                    "data": {
                        "access_token": response.access_token,
                        "refresh_token": response.refresh_token,
                        "token_type": response.token_type,
                        "expires_in": response.expires_in
                    }
                })),
            ).into_response()
        }
        Err(e) => {
            warn!(error = %e, "Token refresh failed");
            (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({
                    "success": false,
                    "error": {
                        "code": e.error_code(),
                        "message": e.to_string()
                    }
                })),
            ).into_response()
        }
    }
}

/// 注册处理
async fn handle_register(
    State(state): State<AppState>,
    Json(req): Json<RegisterRequest>,
) -> impl IntoResponse {
    info!(email = %req.email, "Register attempt");

    let mut auth_service = state.auth_service.write().await;
    match auth_service.register(req).await {
        Ok(response) => {
            info!(user_id = %response.user.id, "Registration successful");
            (
                StatusCode::CREATED,
                Json(serde_json::json!({
                    "success": true,
                    "data": {
                        "user": {
                            "id": response.user.id,
                            "email": response.user.email,
                            "name": response.user.name,
                            "role": response.user.role,
                            "tenantId": response.user.tenant_id
                        },
                        "access_token": response.access_token,
                        "refresh_token": response.refresh_token,
                        "expires_in": response.expires_in
                    }
                })),
            ).into_response()
        }
        Err(e) => {
            warn!(error = %e, "Registration failed");
            let status = StatusCode::from_u16(e.http_status()).unwrap_or(StatusCode::BAD_REQUEST);
            (
                status,
                Json(serde_json::json!({
                    "success": false,
                    "error": {
                        "code": e.error_code(),
                        "message": e.to_string()
                    }
                })),
            ).into_response()
        }
    }
}

/// 获取当前用户
async fn handle_get_current_user(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    let token = match extract_bearer_token(&headers) {
        Some(t) => t,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({
                    "success": false,
                    "error": {
                        "code": "UNAUTHORIZED",
                        "message": "未提供认证令牌"
                    }
                })),
            ).into_response();
        }
    };

    let auth_service = state.auth_service.read().await;
    match auth_service.verify_token(&token).await {
        Ok(response) if response.valid => {
            if let Some(user) = response.user {
                (
                    StatusCode::OK,
                    Json(serde_json::json!({
                        "success": true,
                        "data": {
                            "id": user.id,
                            "email": user.email,
                            "name": user.name,
                            "role": user.role,
                            "tenantId": user.tenant_id,
                            "avatarUrl": user.avatar_url,
                            "status": user.status,
                            "lastLoginAt": user.last_login_at,
                            "createdAt": user.created_at
                        }
                    })),
                ).into_response()
            } else {
                (
                    StatusCode::UNAUTHORIZED,
                    Json(serde_json::json!({
                        "success": false,
                        "error": {
                            "code": "USER_NOT_FOUND",
                            "message": "用户不存在"
                        }
                    })),
                ).into_response()
            }
        }
        _ => {
            (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({
                    "success": false,
                    "error": {
                        "code": "INVALID_TOKEN",
                        "message": "无效的认证令牌"
                    }
                })),
            ).into_response()
        }
    }
}

/// 更新用户资料请求
#[derive(Debug, Deserialize)]
pub struct UpdateProfileRequest {
    pub name: Option<String>,
}

/// 更新用户偏好请求
#[derive(Debug, Deserialize)]
pub struct UpdatePreferencesRequest {
    pub theme: Option<String>,
    pub language: Option<String>,
    pub timezone: Option<String>,
}

/// 更新用户资料
async fn handle_update_profile(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<UpdateProfileRequest>,
) -> impl IntoResponse {
    let token = match extract_bearer_token(&headers) {
        Some(t) => t,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({
                    "success": false,
                    "error": {
                        "code": "UNAUTHORIZED",
                        "message": "未提供认证令牌"
                    }
                })),
            ).into_response();
        }
    };

    let auth_service = state.auth_service.read().await;
    match auth_service.verify_token(&token).await {
        Ok(response) if response.valid => {
            if let Some(user) = response.user {
                // 更新用户资料
                if let Some(name) = req.name {
                    match auth_service.update_user_name(&user.id, &name).await {
                        Ok(_) => {
                            info!(user_id = %user.id, "Profile updated");
                            (
                                StatusCode::OK,
                                Json(serde_json::json!({
                                    "success": true,
                                    "message": "资料更新成功"
                                })),
                            ).into_response()
                        }
                        Err(e) => {
                            error!(error = %e, "Failed to update profile");
                            (
                                StatusCode::INTERNAL_SERVER_ERROR,
                                Json(serde_json::json!({
                                    "success": false,
                                    "error": {
                                        "code": "UPDATE_FAILED",
                                        "message": e.to_string()
                                    }
                                })),
                            ).into_response()
                        }
                    }
                } else {
                    (
                        StatusCode::OK,
                        Json(serde_json::json!({
                            "success": true,
                            "message": "无需更新"
                        })),
                    ).into_response()
                }
            } else {
                (
                    StatusCode::UNAUTHORIZED,
                    Json(serde_json::json!({
                        "success": false,
                        "error": {
                            "code": "USER_NOT_FOUND",
                            "message": "用户不存在"
                        }
                    })),
                ).into_response()
            }
        }
        _ => {
            (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({
                    "success": false,
                    "error": {
                        "code": "INVALID_TOKEN",
                        "message": "无效的认证令牌"
                    }
                })),
            ).into_response()
        }
    }
}

/// 更新用户偏好设置
async fn handle_update_preferences(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<UpdatePreferencesRequest>,
) -> impl IntoResponse {
    let token = match extract_bearer_token(&headers) {
        Some(t) => t,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({
                    "success": false,
                    "error": {
                        "code": "UNAUTHORIZED",
                        "message": "未提供认证令牌"
                    }
                })),
            ).into_response();
        }
    };

    let auth_service = state.auth_service.read().await;
    match auth_service.verify_token(&token).await {
        Ok(response) if response.valid => {
            if let Some(user) = response.user {
                // 构建偏好设置 JSON
                let preferences = serde_json::json!({
                    "theme": req.theme.unwrap_or_else(|| "light".to_string()),
                    "language": req.language.unwrap_or_else(|| "en".to_string()),
                    "timezone": req.timezone.unwrap_or_else(|| "UTC".to_string()),
                });

                match auth_service.update_user_preferences(&user.id, preferences).await {
                    Ok(_) => {
                        info!(user_id = %user.id, "Preferences updated");
                        (
                            StatusCode::OK,
                            Json(serde_json::json!({
                                "success": true,
                                "message": "偏好设置更新成功"
                            })),
                        ).into_response()
                    }
                    Err(e) => {
                        error!(error = %e, "Failed to update preferences");
                        (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            Json(serde_json::json!({
                                "success": false,
                                "error": {
                                    "code": "UPDATE_FAILED",
                                    "message": e.to_string()
                                }
                            })),
                        ).into_response()
                    }
                }
            } else {
                (
                    StatusCode::UNAUTHORIZED,
                    Json(serde_json::json!({
                        "success": false,
                        "error": {
                            "code": "USER_NOT_FOUND",
                            "message": "用户不存在"
                        }
                    })),
                ).into_response()
            }
        }
        _ => {
            (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({
                    "success": false,
                    "error": {
                        "code": "INVALID_TOKEN",
                        "message": "无效的认证令牌"
                    }
                })),
            ).into_response()
        }
    }
}

// ============================================================================
// Mock Handlers - 用于后端微服务未启动时返回空数据
// ============================================================================

/// Mock: 返回空数据源列表
async fn mock_list_datasources() -> impl IntoResponse {
    Json(serde_json::json!({
        "items": [],
        "total": 0,
        "page": 1,
        "pageSize": 20,
        "totalPages": 0
    }))
}

/// Mock: 返回空仪表板列表
async fn mock_list_dashboards() -> impl IntoResponse {
    Json(serde_json::json!({
        "items": [],
        "total": 0,
        "page": 1,
        "pageSize": 20,
        "totalPages": 0
    }))
}

/// Mock: 返回空报表列表
async fn mock_list_reports() -> impl IntoResponse {
    Json(serde_json::json!({
        "items": [],
        "total": 0,
        "page": 1,
        "pageSize": 20,
        "totalPages": 0
    }))
}

/// Mock: 创建资源 (返回成功但不实际创建)
async fn mock_create_resource() -> impl IntoResponse {
    (
        StatusCode::CREATED,
        Json(serde_json::json!({
            "success": true,
            "data": {
                "id": uuid::Uuid::new_v4().to_string(),
                "message": "资源创建成功（Mock 模式）"
            }
        })),
    )
}

/// Mock: 获取单个资源 (返回不存在)
async fn mock_get_resource() -> impl IntoResponse {
    (
        StatusCode::NOT_FOUND,
        Json(serde_json::json!({
            "success": false,
            "error": {
                "code": "NOT_FOUND",
                "message": "资源不存在（Mock 模式，后端服务未启动）"
            }
        })),
    )
}

/// Mock: 更新资源
async fn mock_update_resource() -> impl IntoResponse {
    Json(serde_json::json!({
        "success": true,
        "message": "资源更新成功（Mock 模式）"
    }))
}

/// Mock: 删除资源
async fn mock_delete_resource() -> impl IntoResponse {
    Json(serde_json::json!({
        "success": true,
        "message": "资源删除成功（Mock 模式）"
    }))
}

/// Mock: 测试连接
async fn mock_test_connection() -> impl IntoResponse {
    Json(serde_json::json!({
        "success": true,
        "data": {
            "connected": false,
            "message": "连接测试功能暂不可用（Mock 模式）"
        }
    }))
}

/// Mock: 同步资源
async fn mock_sync_resource() -> impl IntoResponse {
    Json(serde_json::json!({
        "success": true,
        "message": "同步功能暂不可用（Mock 模式）"
    }))
}

/// Mock: 获取 Schema
async fn mock_get_schema() -> impl IntoResponse {
    Json(serde_json::json!({
        "success": true,
        "data": {
            "tables": [],
            "columns": []
        }
    }))
}

/// Mock: 预览数据
async fn mock_preview_data() -> impl IntoResponse {
    Json(serde_json::json!({
        "success": true,
        "data": {
            "columns": [],
            "rows": [],
            "total": 0
        }
    }))
}

/// Mock: 查询资源
async fn mock_query_resource() -> impl IntoResponse {
    Json(serde_json::json!({
        "success": true,
        "data": {
            "columns": [],
            "rows": [],
            "total": 0,
            "execution_time_ms": 0
        }
    }))
}

/// Mock: 列表字段
async fn mock_list_fields() -> impl IntoResponse {
    Json(serde_json::json!({
        "success": true,
        "data": []
    }))
}

/// Mock: 列表关系
async fn mock_list_relationships() -> impl IntoResponse {
    Json(serde_json::json!({
        "success": true,
        "data": []
    }))
}

/// Mock: 验证资源
async fn mock_validate_resource() -> impl IntoResponse {
    Json(serde_json::json!({
        "success": true,
        "data": {
            "valid": true,
            "errors": []
        }
    }))
}

/// Mock: 发布资源
async fn mock_publish_resource() -> impl IntoResponse {
    Json(serde_json::json!({
        "success": true,
        "message": "发布功能暂不可用（Mock 模式）"
    }))
}

/// Mock: 列表版本
async fn mock_list_versions() -> impl IntoResponse {
    Json(serde_json::json!({
        "success": true,
        "data": []
    }))
}

/// Mock: 复制资源
async fn mock_duplicate_resource() -> impl IntoResponse {
    (
        StatusCode::CREATED,
        Json(serde_json::json!({
            "success": true,
            "data": {
                "id": uuid::Uuid::new_v4().to_string(),
                "message": "复制功能暂不可用（Mock 模式）"
            }
        })),
    )
}

/// Mock: 导出资源
async fn mock_export_resource() -> impl IntoResponse {
    Json(serde_json::json!({
        "success": true,
        "data": {
            "url": null,
            "message": "导出功能暂不可用（Mock 模式）"
        }
    }))
}

/// Mock: 列表 Widgets
async fn mock_list_widgets() -> impl IntoResponse {
    Json(serde_json::json!({
        "success": true,
        "data": []
    }))
}

/// Mock: 列表 Filters
async fn mock_list_filters() -> impl IntoResponse {
    Json(serde_json::json!({
        "success": true,
        "data": []
    }))
}

// ============================================================================
// 额外的 Mock Handlers - 匹配前端 API 调用
// ============================================================================

/// Mock: 测试新连接（创建数据源前）
async fn mock_test_new_connection() -> impl IntoResponse {
    Json(serde_json::json!({
        "success": true,
        "connected": true,
        "message": "连接测试成功（Mock 模式）",
        "latencyMs": 50,
        "serverVersion": "Mock Server 1.0"
    }))
}

/// Mock: 列表表
async fn mock_list_tables() -> impl IntoResponse {
    Json(serde_json::json!([]))
}

/// Mock: 列表列
async fn mock_list_columns() -> impl IntoResponse {
    Json(serde_json::json!([]))
}

/// Mock: 健康检查
async fn mock_health_check() -> impl IntoResponse {
    Json(serde_json::json!({
        "healthy": true,
        "latencyMs": 10,
        "message": "健康检查成功（Mock 模式）"
    }))
}

/// Mock: 字段统计
async fn mock_field_statistics() -> impl IntoResponse {
    Json(serde_json::json!({
        "min": null,
        "max": null,
        "mean": null,
        "median": null,
        "distinctCount": 0,
        "nullCount": 0
    }))
}

/// Mock: 分析数据集
async fn mock_analyze_dataset() -> impl IntoResponse {
    Json(serde_json::json!({
        "success": true,
        "analysis": {
            "rowCount": 0,
            "columnCount": 0,
            "suggestions": []
        }
    }))
}

/// Mock: 刷新资源
async fn mock_refresh_resource() -> impl IntoResponse {
    Json(serde_json::json!({
        "success": true,
        "message": "刷新成功（Mock 模式）"
    }))
}

/// Mock: 通用成功响应
async fn mock_success_response() -> impl IntoResponse {
    Json(serde_json::json!({
        "success": true,
        "message": "操作成功（Mock 模式）"
    }))
}

/// Mock: 分享设置
async fn mock_share_settings() -> impl IntoResponse {
    Json(serde_json::json!({
        "isPublic": false,
        "publicUrl": null,
        "allowedUsers": [],
        "allowedGroups": []
    }))
}

/// Mock: 创建公开链接
async fn mock_create_public_link() -> impl IntoResponse {
    Json(serde_json::json!({
        "success": true,
        "publicUrl": format!("https://example.com/share/{}", uuid::Uuid::new_v4()),
        "expiresAt": null
    }))
}

/// Mock: 列表订阅
async fn mock_list_subscriptions() -> impl IntoResponse {
    Json(serde_json::json!({
        "items": [],
        "total": 0
    }))
}

/// Mock: 列表模板
async fn mock_list_templates() -> impl IntoResponse {
    Json(serde_json::json!({
        "items": [],
        "total": 0
    }))
}

/// Mock: 获取调度
async fn mock_get_schedule() -> impl IntoResponse {
    Json(serde_json::json!({
        "enabled": false,
        "cron": null,
        "timezone": "UTC",
        "nextRunAt": null
    }))
}

/// Mock: 执行报表
async fn mock_execute_report() -> impl IntoResponse {
    Json(serde_json::json!({
        "executionId": uuid::Uuid::new_v4().to_string(),
        "status": "pending",
        "startedAt": chrono::Utc::now().to_rfc3339()
    }))
}

/// Mock: 列表执行记录
async fn mock_list_executions() -> impl IntoResponse {
    Json(serde_json::json!({
        "items": [],
        "total": 0
    }))
}

/// Mock: 下载资源
async fn mock_download_resource() -> impl IntoResponse {
    (
        StatusCode::NOT_FOUND,
        Json(serde_json::json!({
            "success": false,
            "error": "下载功能暂不可用（Mock 模式）"
        }))
    )
}

/// Mock: 列表收件人
async fn mock_list_recipients() -> impl IntoResponse {
    Json(serde_json::json!({
        "items": [],
        "total": 0
    }))
}

/// Mock: 预览报表
async fn mock_preview_report() -> impl IntoResponse {
    Json(serde_json::json!({
        "success": true,
        "preview": {
            "content": null,
            "format": "html"
        }
    }))
}

/// Mock: NLQ 查询
async fn mock_nlq_query() -> impl IntoResponse {
    Json(serde_json::json!({
        "success": true,
        "sql": null,
        "explanation": "NLQ 服务暂不可用（Mock 模式）",
        "confidence": 0.0,
        "suggestedVisualizations": []
    }))
}

/// Mock: NLQ 翻译
async fn mock_nlq_translate() -> impl IntoResponse {
    Json(serde_json::json!({
        "success": true,
        "sql": null,
        "explanation": "翻译功能暂不可用（Mock 模式）"
    }))
}

/// Mock: NLQ 解释
async fn mock_nlq_explain() -> impl IntoResponse {
    Json(serde_json::json!({
        "success": true,
        "explanation": "解释功能暂不可用（Mock 模式）"
    }))
}

/// Mock: NLQ 建议
async fn mock_nlq_suggestions() -> impl IntoResponse {
    Json(serde_json::json!({
        "suggestions": []
    }))
}

/// Mock: NLQ 可视化建议
async fn mock_nlq_visualizations() -> impl IntoResponse {
    Json(serde_json::json!({
        "visualizations": []
    }))
}

/// Mock: 列表会话
async fn mock_list_sessions() -> impl IntoResponse {
    Json(serde_json::json!({
        "items": [],
        "total": 0,
        "page": 1,
        "pageSize": 20
    }))
}

/// Mock: 创建会话
async fn mock_create_session() -> impl IntoResponse {
    Json(serde_json::json!({
        "id": uuid::Uuid::new_v4().to_string(),
        "createdAt": chrono::Utc::now().to_rfc3339()
    }))
}

/// Mock: 列表消息
async fn mock_list_messages() -> impl IntoResponse {
    Json(serde_json::json!({
        "items": [],
        "total": 0
    }))
}

/// Mock: 创建消息
async fn mock_create_message() -> impl IntoResponse {
    Json(serde_json::json!({
        "id": uuid::Uuid::new_v4().to_string(),
        "content": "消息功能暂不可用（Mock 模式）",
        "createdAt": chrono::Utc::now().to_rfc3339()
    }))
}

/// Mock: NLQ 配置
async fn mock_nlq_config() -> impl IntoResponse {
    Json(serde_json::json!({
        "defaultModel": "gpt-4",
        "maxTokens": 4096,
        "temperature": 0.7
    }))
}

/// Mock: NLQ 模型列表
async fn mock_nlq_models() -> impl IntoResponse {
    Json(serde_json::json!({
        "models": [
            {"id": "gpt-4", "name": "GPT-4", "provider": "openai"},
            {"id": "claude-3", "name": "Claude 3", "provider": "anthropic"}
        ]
    }))
}

/// Mock: NLQ 洞察
async fn mock_nlq_insights() -> impl IntoResponse {
    Json(serde_json::json!({
        "insights": [],
        "message": "洞察功能暂不可用（Mock 模式）"
    }))
}

/// Mock: NLQ 预测
async fn mock_nlq_forecast() -> impl IntoResponse {
    Json(serde_json::json!({
        "success": true,
        "forecast": null,
        "message": "预测功能暂不可用（Mock 模式）"
    }))
}

/// Mock: 预测方法
async fn mock_forecast_methods() -> impl IntoResponse {
    Json(serde_json::json!({
        "methods": [
            {"id": "linear", "name": "线性回归"},
            {"id": "arima", "name": "ARIMA"},
            {"id": "prophet", "name": "Prophet"}
        ]
    }))
}

/// Mock: Copilot 能力
async fn mock_copilot_capabilities() -> impl IntoResponse {
    Json(serde_json::json!({
        "capabilities": [
            "query",
            "explain",
            "visualize",
            "suggest"
        ]
    }))
}

// ============================================================================
// 角色和权限管理 Mock Handlers
// ============================================================================

/// Mock: 角色列表
async fn mock_list_roles() -> impl IntoResponse {
    Json(serde_json::json!({
        "items": [
            {
                "id": "role-admin",
                "name": "管理员",
                "description": "系统管理员，拥有全部权限",
                "permissions": ["*"],
                "isSystem": true,
                "userCount": 1,
                "createdAt": "2024-01-01T00:00:00Z",
                "updatedAt": "2024-01-01T00:00:00Z"
            },
            {
                "id": "role-viewer",
                "name": "查看者",
                "description": "只读权限",
                "permissions": ["read:*"],
                "isSystem": true,
                "userCount": 0,
                "createdAt": "2024-01-01T00:00:00Z",
                "updatedAt": "2024-01-01T00:00:00Z"
            }
        ],
        "total": 2,
        "page": 1,
        "pageSize": 100,
        "totalPages": 1
    }))
}

/// Mock: 角色分配列表
async fn mock_list_role_assignments() -> impl IntoResponse {
    Json(serde_json::json!({
        "items": [],
        "total": 0,
        "page": 1,
        "pageSize": 20,
        "totalPages": 0
    }))
}

/// Mock: 角色用户列表
async fn mock_list_role_users() -> impl IntoResponse {
    Json(serde_json::json!({
        "items": [],
        "total": 0,
        "page": 1,
        "pageSize": 20,
        "totalPages": 0
    }))
}

/// Mock: 用户角色列表
async fn mock_list_user_roles() -> impl IntoResponse {
    Json(serde_json::json!([]))
}

/// Mock: 资源权限列表
async fn mock_list_resource_permissions() -> impl IntoResponse {
    Json(serde_json::json!({
        "items": [],
        "total": 0,
        "page": 1,
        "pageSize": 20,
        "totalPages": 0
    }))
}

/// Mock: 获取资源权限
async fn mock_get_resource_permissions() -> impl IntoResponse {
    Json(serde_json::json!([]))
}

/// Mock: 检查单个权限
async fn mock_check_permission() -> impl IntoResponse {
    Json(serde_json::json!({
        "allowed": true,
        "reason": "Mock 模式 - 默认允许"
    }))
}

/// Mock: 批量检查权限
async fn mock_batch_check_permissions() -> impl IntoResponse {
    Json(serde_json::json!({
        "results": []
    }))
}

/// Mock: 获取有效权限
async fn mock_get_effective_permissions() -> impl IntoResponse {
    Json(serde_json::json!(["read", "write", "delete"]))
}

/// Mock: 权限模板列表
async fn mock_list_permission_templates() -> impl IntoResponse {
    Json(serde_json::json!([
        {
            "id": "template-admin",
            "name": "管理员模板",
            "description": "完整管理权限",
            "permissions": {
                "dashboards": ["create", "read", "update", "delete"],
                "datasources": ["create", "read", "update", "delete"],
                "datasets": ["create", "read", "update", "delete"]
            }
        },
        {
            "id": "template-viewer",
            "name": "查看者模板",
            "description": "只读权限",
            "permissions": {
                "dashboards": ["read"],
                "datasources": ["read"],
                "datasets": ["read"]
            }
        }
    ]))
}

// ============================================================================
// ETL Mock Handlers
// ============================================================================

/// Mock: ETL 流程列表
async fn mock_list_etl_pipelines() -> impl IntoResponse {
    Json(serde_json::json!({
        "items": [],
        "total": 0,
        "page": 1,
        "pageSize": 20,
        "totalPages": 0
    }))
}

/// Mock: 创建 ETL 流程
async fn mock_create_etl_pipeline() -> impl IntoResponse {
    (
        StatusCode::CREATED,
        Json(serde_json::json!({
            "id": uuid::Uuid::new_v4().to_string(),
            "name": "新建流程",
            "description": "",
            "status": "draft",
            "nodes": [],
            "edges": [],
            "tags": [],
            "createdAt": chrono::Utc::now().to_rfc3339(),
            "updatedAt": chrono::Utc::now().to_rfc3339()
        })),
    )
}

/// Mock: 执行 ETL 流程
async fn mock_execute_pipeline() -> impl IntoResponse {
    Json(serde_json::json!({
        "id": uuid::Uuid::new_v4().to_string(),
        "pipelineId": uuid::Uuid::new_v4().to_string(),
        "status": "running",
        "startTime": chrono::Utc::now().to_rfc3339(),
        "endTime": null,
        "nodeStates": {},
        "metrics": {
            "rowsProcessed": 0,
            "errors": 0
        }
    }))
}

/// Mock: 推断 Schema
async fn mock_infer_schema() -> impl IntoResponse {
    Json(serde_json::json!([]))
}
