//! HTTP 请求处理器
//!
//! 提供报表服务的 RESTful API

use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, post, put},
};
use serde::{Deserialize, Serialize};

use crate::models::{
    ExecutionTrigger, ExportFormat, Report, ReportConfig, ReportStatus, ReportTemplate, ReportType,
    Subscription, SubscriptionChannel,
};
use crate::repositories::ReportSearchQuery;
use crate::services::{ReportService, ReportStats, ServiceError};

/// 应用状态
pub struct AppState {
    pub service: Arc<ReportService>,
}

/// API 响应
#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<ApiError>,
}

impl<T> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    pub fn error(error: ApiError) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(error),
        }
    }
}

/// API 错误
#[derive(Debug, Serialize)]
pub struct ApiError {
    pub code: String,
    pub message: String,
}

impl From<ServiceError> for ApiError {
    fn from(e: ServiceError) -> Self {
        let code = match &e {
            ServiceError::ReportNotFound(_) => "REPORT_NOT_FOUND",
            ServiceError::TemplateNotFound(_) => "TEMPLATE_NOT_FOUND",
            ServiceError::ExecutionNotFound(_) => "EXECUTION_NOT_FOUND",
            ServiceError::SubscriptionNotFound(_) => "SUBSCRIPTION_NOT_FOUND",
            ServiceError::ValidationError(_) => "VALIDATION_ERROR",
            ServiceError::ExportError(_) => "EXPORT_ERROR",
            ServiceError::DistributionError(_) => "DISTRIBUTION_ERROR",
            ServiceError::SchedulerError(_) => "SCHEDULER_ERROR",
            ServiceError::RepositoryError(_) => "REPOSITORY_ERROR",
        };

        Self {
            code: code.to_string(),
            message: e.to_string(),
        }
    }
}

/// 分页响应
#[derive(Debug, Serialize)]
pub struct PaginatedResponse<T> {
    pub items: Vec<T>,
    pub total: u64,
    pub page: u32,
    pub page_size: u32,
    pub total_pages: u32,
}

/// 创建路由
pub fn create_router(state: Arc<AppState>) -> Router {
    Router::new()
        // 报表管理
        .route("/reports", post(create_report))
        .route("/reports", get(list_reports))
        .route("/reports/{id}", get(get_report))
        .route("/reports/{id}", put(update_report))
        .route("/reports/{id}", delete(delete_report))
        .route("/reports/{id}/status", put(update_report_status))
        .route("/reports/{id}/stats", get(get_report_stats))
        // 报表执行
        .route("/reports/{id}/execute", post(execute_report))
        .route("/reports/{id}/executions", get(get_report_executions))
        .route("/executions", get(get_recent_executions))
        .route("/executions/{id}", get(get_execution))
        .route("/executions/{id}/cancel", post(cancel_execution))
        // 模板管理
        .route("/templates", post(create_template))
        .route("/templates", get(list_templates))
        .route("/templates/{id}", get(get_template))
        .route("/templates/{id}", put(update_template))
        .route("/templates/{id}", delete(delete_template))
        .route("/templates/system", get(get_system_templates))
        // 订阅管理
        .route("/subscriptions", post(create_subscription))
        .route("/subscriptions/{id}", get(get_subscription))
        .route("/subscriptions/{id}", put(update_subscription))
        .route("/subscriptions/{id}", delete(delete_subscription))
        .route("/subscriptions/{id}/toggle", post(toggle_subscription))
        .route("/reports/{id}/subscriptions", get(get_report_subscriptions))
        .route(
            "/users/{user_id}/subscriptions",
            get(get_user_subscriptions),
        )
        // 导出格式
        .route("/formats", get(get_export_formats))
        .with_state(state)
}

// ==================== 报表管理 ====================

/// 创建报表请求
#[derive(Debug, Deserialize)]
pub struct CreateReportRequest {
    pub name: String,
    pub description: Option<String>,
    pub tenant_id: String,
    pub template_id: Option<String>,
    pub dashboard_id: Option<String>,
    pub report_type: ReportType,
    pub config: ReportConfig,
    pub created_by: String,
}

/// 创建报表
async fn create_report(
    State(state): State<Arc<AppState>>,
    Json(request): Json<CreateReportRequest>,
) -> impl IntoResponse {
    let report = Report {
        id: String::new(),
        name: request.name,
        description: request.description,
        tenant_id: request.tenant_id,
        template_id: request.template_id,
        dashboard_id: request.dashboard_id,
        report_type: request.report_type,
        config: request.config,
        schedule: None,
        distribution: None,
        status: ReportStatus::Draft,
        created_by: request.created_by,
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
    };

    match state.service.create_report(report).await {
        Ok(created) => (StatusCode::CREATED, Json(ApiResponse::success(created))),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<Report>::error(e.into())),
        ),
    }
}

/// 列表查询参数
#[derive(Debug, Deserialize)]
pub struct ListReportsQuery {
    pub tenant_id: Option<String>,
    pub name: Option<String>,
    pub status: Option<String>,
    pub created_by: Option<String>,
    pub sort_by: Option<String>,
    pub sort_desc: Option<bool>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

/// 列出报表
async fn list_reports(
    State(state): State<Arc<AppState>>,
    Query(query): Query<ListReportsQuery>,
) -> impl IntoResponse {
    let status = query.status.and_then(|s| match s.as_str() {
        "draft" => Some(ReportStatus::Draft),
        "active" => Some(ReportStatus::Active),
        "paused" => Some(ReportStatus::Paused),
        "archived" => Some(ReportStatus::Archived),
        _ => None,
    });

    let search_query = ReportSearchQuery {
        tenant_id: query.tenant_id,
        name: query.name,
        status,
        created_by: query.created_by,
        sort_by: query.sort_by,
        sort_desc: query.sort_desc.unwrap_or(false),
        page: query.page,
        page_size: query.page_size,
    };

    let result = state.service.search_reports(&search_query).await;

    let response = PaginatedResponse {
        items: result.items,
        total: result.total,
        page: result.page,
        page_size: result.page_size,
        total_pages: result.total_pages,
    };

    (StatusCode::OK, Json(ApiResponse::success(response)))
}

/// 获取报表
async fn get_report(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.get_report(&id).await {
        Ok(report) => (StatusCode::OK, Json(ApiResponse::success(report))),
        Err(e) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<Report>::error(e.into())),
        ),
    }
}

/// 更新报表
async fn update_report(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(mut report): Json<Report>,
) -> impl IntoResponse {
    report.id = id;

    match state.service.update_report(report).await {
        Ok(updated) => (StatusCode::OK, Json(ApiResponse::success(updated))),
        Err(e) => {
            let status = match &e {
                ServiceError::ReportNotFound(_) => StatusCode::NOT_FOUND,
                ServiceError::ValidationError(_) => StatusCode::BAD_REQUEST,
                _ => StatusCode::INTERNAL_SERVER_ERROR,
            };
            (status, Json(ApiResponse::<Report>::error(e.into())))
        }
    }
}

/// 删除报表
async fn delete_report(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.delete_report(&id).await {
        Ok(()) => (StatusCode::NO_CONTENT, Json(ApiResponse::success(()))),
        Err(e) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<()>::error(e.into())),
        ),
    }
}

/// 更新状态请求
#[derive(Debug, Deserialize)]
pub struct UpdateStatusRequest {
    pub status: String,
}

/// 更新报表状态
async fn update_report_status(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(request): Json<UpdateStatusRequest>,
) -> impl IntoResponse {
    let status = match request.status.as_str() {
        "draft" => ReportStatus::Draft,
        "active" => ReportStatus::Active,
        "paused" => ReportStatus::Paused,
        "archived" => ReportStatus::Archived,
        _ => {
            return (
                StatusCode::BAD_REQUEST,
                Json(ApiResponse::<Report>::error(ApiError {
                    code: "INVALID_STATUS".to_string(),
                    message: format!("无效的状态: {}", request.status),
                })),
            );
        }
    };

    match state.service.update_report_status(&id, status).await {
        Ok(report) => (StatusCode::OK, Json(ApiResponse::success(report))),
        Err(e) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<Report>::error(e.into())),
        ),
    }
}

/// 获取报表统计
async fn get_report_stats(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.get_report_stats(&id).await {
        Ok(stats) => (StatusCode::OK, Json(ApiResponse::success(stats))),
        Err(e) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<ReportStats>::error(e.into())),
        ),
    }
}

// ==================== 报表执行 ====================

/// 执行报表请求
#[derive(Debug, Deserialize)]
pub struct ExecuteReportRequest {
    pub user_id: Option<String>,
}

/// 执行报表
async fn execute_report(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(request): Json<ExecuteReportRequest>,
) -> impl IntoResponse {
    let trigger = match request.user_id {
        Some(user_id) => ExecutionTrigger::Manual { user_id },
        None => ExecutionTrigger::Api,
    };

    match state.service.execute_report(&id, trigger).await {
        Ok(execution) => (StatusCode::OK, Json(ApiResponse::success(execution))),
        Err(e) => {
            let status = match &e {
                ServiceError::ReportNotFound(_) => StatusCode::NOT_FOUND,
                _ => StatusCode::INTERNAL_SERVER_ERROR,
            };
            (
                status,
                Json(ApiResponse::<crate::models::ReportExecution>::error(
                    e.into(),
                )),
            )
        }
    }
}

/// 执行历史查询参数
#[derive(Debug, Deserialize)]
pub struct ExecutionHistoryQuery {
    pub limit: Option<usize>,
}

/// 获取报表执行历史
async fn get_report_executions(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Query(query): Query<ExecutionHistoryQuery>,
) -> impl IntoResponse {
    let executions = state.service.get_execution_history(&id, query.limit).await;

    (StatusCode::OK, Json(ApiResponse::success(executions)))
}

/// 最近执行查询参数
#[derive(Debug, Deserialize)]
pub struct RecentExecutionsQuery {
    #[serde(default = "default_limit")]
    pub limit: usize,
}

fn default_limit() -> usize {
    20
}

/// 获取最近执行记录
async fn get_recent_executions(
    State(state): State<Arc<AppState>>,
    Query(query): Query<RecentExecutionsQuery>,
) -> impl IntoResponse {
    let executions = state.service.get_recent_executions(query.limit).await;

    (StatusCode::OK, Json(ApiResponse::success(executions)))
}

/// 获取执行记录
async fn get_execution(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.get_execution(&id).await {
        Ok(execution) => (StatusCode::OK, Json(ApiResponse::success(execution))),
        Err(e) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<crate::models::ReportExecution>::error(
                e.into(),
            )),
        ),
    }
}

/// 取消执行
async fn cancel_execution(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.cancel_execution(&id).await {
        Ok(execution) => (StatusCode::OK, Json(ApiResponse::success(execution))),
        Err(e) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<crate::models::ReportExecution>::error(
                e.into(),
            )),
        ),
    }
}

// ==================== 模板管理 ====================

/// 创建模板请求
#[derive(Debug, Deserialize)]
pub struct CreateTemplateRequest {
    pub name: String,
    pub description: Option<String>,
    pub tenant_id: String,
    pub template_type: crate::models::TemplateType,
    pub content: crate::models::TemplateContent,
    pub parameters: Vec<crate::models::TemplateParameter>,
    pub is_system: bool,
    pub created_by: String,
}

/// 创建模板
async fn create_template(
    State(state): State<Arc<AppState>>,
    Json(request): Json<CreateTemplateRequest>,
) -> impl IntoResponse {
    let template = ReportTemplate {
        id: String::new(),
        name: request.name,
        description: request.description,
        tenant_id: request.tenant_id,
        template_type: request.template_type,
        content: request.content,
        parameters: request.parameters,
        is_system: request.is_system,
        created_by: request.created_by,
        created_at: chrono::Utc::now(),
    };

    match state.service.create_template(template).await {
        Ok(created) => (StatusCode::CREATED, Json(ApiResponse::success(created))),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<ReportTemplate>::error(e.into())),
        ),
    }
}

/// 模板列表查询参数
#[derive(Debug, Deserialize)]
pub struct ListTemplatesQuery {
    pub tenant_id: String,
}

/// 列出模板
async fn list_templates(
    State(state): State<Arc<AppState>>,
    Query(query): Query<ListTemplatesQuery>,
) -> impl IntoResponse {
    let templates = state
        .service
        .list_templates_by_tenant(&query.tenant_id)
        .await;

    (StatusCode::OK, Json(ApiResponse::success(templates)))
}

/// 获取模板
async fn get_template(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.get_template(&id).await {
        Ok(template) => (StatusCode::OK, Json(ApiResponse::success(template))),
        Err(e) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<ReportTemplate>::error(e.into())),
        ),
    }
}

/// 更新模板
async fn update_template(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(mut template): Json<ReportTemplate>,
) -> impl IntoResponse {
    template.id = id;

    match state.service.update_template(template).await {
        Ok(updated) => (StatusCode::OK, Json(ApiResponse::success(updated))),
        Err(e) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<ReportTemplate>::error(e.into())),
        ),
    }
}

/// 删除模板
async fn delete_template(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.delete_template(&id).await {
        Ok(()) => (StatusCode::NO_CONTENT, Json(ApiResponse::success(()))),
        Err(e) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<()>::error(e.into())),
        ),
    }
}

/// 获取系统模板
async fn get_system_templates(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let templates = state.service.get_system_templates().await;

    (StatusCode::OK, Json(ApiResponse::success(templates)))
}

// ==================== 订阅管理 ====================

/// 创建订阅请求
#[derive(Debug, Deserialize)]
pub struct CreateSubscriptionRequest {
    pub report_id: String,
    pub user_id: String,
    pub channel: SubscriptionChannel,
    pub enabled: bool,
}

/// 创建订阅
async fn create_subscription(
    State(state): State<Arc<AppState>>,
    Json(request): Json<CreateSubscriptionRequest>,
) -> impl IntoResponse {
    let subscription = Subscription {
        id: String::new(),
        report_id: request.report_id,
        user_id: request.user_id,
        channel: request.channel,
        enabled: request.enabled,
        created_at: chrono::Utc::now(),
    };

    match state.service.create_subscription(subscription).await {
        Ok(created) => (StatusCode::CREATED, Json(ApiResponse::success(created))),
        Err(e) => {
            let status = match &e {
                ServiceError::ReportNotFound(_) => StatusCode::NOT_FOUND,
                _ => StatusCode::BAD_REQUEST,
            };
            (status, Json(ApiResponse::<Subscription>::error(e.into())))
        }
    }
}

/// 获取订阅
async fn get_subscription(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.get_subscription(&id).await {
        Ok(subscription) => (StatusCode::OK, Json(ApiResponse::success(subscription))),
        Err(e) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<Subscription>::error(e.into())),
        ),
    }
}

/// 更新订阅
async fn update_subscription(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(mut subscription): Json<Subscription>,
) -> impl IntoResponse {
    subscription.id = id;

    match state.service.update_subscription(subscription).await {
        Ok(updated) => (StatusCode::OK, Json(ApiResponse::success(updated))),
        Err(e) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<Subscription>::error(e.into())),
        ),
    }
}

/// 删除订阅
async fn delete_subscription(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.delete_subscription(&id).await {
        Ok(()) => (StatusCode::NO_CONTENT, Json(ApiResponse::success(()))),
        Err(e) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<()>::error(e.into())),
        ),
    }
}

/// 切换订阅状态
async fn toggle_subscription(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.toggle_subscription(&id).await {
        Ok(subscription) => (StatusCode::OK, Json(ApiResponse::success(subscription))),
        Err(e) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<Subscription>::error(e.into())),
        ),
    }
}

/// 获取报表的订阅列表
async fn get_report_subscriptions(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let subscriptions = state.service.get_subscriptions_by_report(&id).await;

    (StatusCode::OK, Json(ApiResponse::success(subscriptions)))
}

/// 获取用户的订阅列表
async fn get_user_subscriptions(
    State(state): State<Arc<AppState>>,
    Path(user_id): Path<String>,
) -> impl IntoResponse {
    let subscriptions = state.service.get_subscriptions_by_user(&user_id).await;

    (StatusCode::OK, Json(ApiResponse::success(subscriptions)))
}

// ==================== 导出格式 ====================

/// 导出格式信息
#[derive(Debug, Serialize)]
pub struct ExportFormatInfo {
    pub format: String,
    pub name: String,
    pub extension: String,
    pub mime_type: String,
}

/// 获取支持的导出格式
async fn get_export_formats() -> impl IntoResponse {
    let formats = vec![
        ExportFormatInfo {
            format: "pdf".to_string(),
            name: "PDF 文档".to_string(),
            extension: "pdf".to_string(),
            mime_type: "application/pdf".to_string(),
        },
        ExportFormatInfo {
            format: "excel".to_string(),
            name: "Excel 电子表格".to_string(),
            extension: "xlsx".to_string(),
            mime_type: "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
                .to_string(),
        },
        ExportFormatInfo {
            format: "csv".to_string(),
            name: "CSV 文件".to_string(),
            extension: "csv".to_string(),
            mime_type: "text/csv".to_string(),
        },
        ExportFormatInfo {
            format: "html".to_string(),
            name: "HTML 页面".to_string(),
            extension: "html".to_string(),
            mime_type: "text/html".to_string(),
        },
        ExportFormatInfo {
            format: "png".to_string(),
            name: "PNG 图片".to_string(),
            extension: "png".to_string(),
            mime_type: "image/png".to_string(),
        },
        ExportFormatInfo {
            format: "pptx".to_string(),
            name: "PowerPoint 演示文稿".to_string(),
            extension: "pptx".to_string(),
            mime_type: "application/vnd.openxmlformats-officedocument.presentationml.presentation"
                .to_string(),
        },
    ];

    (StatusCode::OK, Json(ApiResponse::success(formats)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::create_report_service;

    fn create_test_state() -> Arc<AppState> {
        Arc::new(AppState {
            service: Arc::new(create_report_service()),
        })
    }

    #[tokio::test]
    async fn test_create_router() {
        let state = create_test_state();
        let _router = create_router(state);
    }
}
