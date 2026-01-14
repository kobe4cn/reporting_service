//! Report API handlers
//!
//! 报表服务的 HTTP 处理器，集成 report-service

use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use insightflow_report_service::{
    create_report_service,
    models::{
        DistributionChannel, DistributionConfig, ExecutionTrigger, ExportFormat, FilterOperator,
        OnFailure, Report, ReportConfig, ReportFilter, ReportStatus, ReportTemplate, ReportType,
        ScheduleConfig, ScheduleType, Subscription, SubscriptionChannel, TemplateContent,
        TemplateParameter, TemplateType, TimeRange,
    },
    repositories::ReportSearchQuery,
    services::{ReportService, ReportStats, ServiceError},
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};
use thiserror::Error;
use tokio::sync::RwLock;
use tracing::{error, info};

use crate::AppState;

// ============================================================================
// 服务初始化
// ============================================================================

static REPORT_SERVICE: OnceLock<Arc<RwLock<ReportService>>> = OnceLock::new();

fn get_report_service_ref() -> &'static Arc<RwLock<ReportService>> {
    REPORT_SERVICE.get_or_init(|| Arc::new(RwLock::new(create_report_service())))
}

async fn get_report_service() -> tokio::sync::RwLockReadGuard<'static, ReportService> {
    get_report_service_ref().read().await
}

// ============================================================================
// 错误处理
// ============================================================================

#[derive(Debug, Error)]
pub enum ReportApiError {
    #[error("{0}")]
    Service(#[from] ServiceError),
    #[error("请求参数无效: {0}")]
    InvalidRequest(String),
    #[error("未授权")]
    Unauthorized,
    #[error("内部错误: {0}")]
    Internal(String),
}

impl IntoResponse for ReportApiError {
    fn into_response(self) -> axum::response::Response {
        let (status, message) = match &self {
            ReportApiError::Service(e) => match e {
                ServiceError::ReportNotFound(_) => (StatusCode::NOT_FOUND, e.to_string()),
                ServiceError::TemplateNotFound(_) => (StatusCode::NOT_FOUND, e.to_string()),
                ServiceError::ExecutionNotFound(_) => (StatusCode::NOT_FOUND, e.to_string()),
                ServiceError::SubscriptionNotFound(_) => (StatusCode::NOT_FOUND, e.to_string()),
                ServiceError::ValidationError(_) => (StatusCode::BAD_REQUEST, e.to_string()),
                _ => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
            },
            ReportApiError::InvalidRequest(msg) => (StatusCode::BAD_REQUEST, msg.clone()),
            ReportApiError::Unauthorized => {
                (StatusCode::UNAUTHORIZED, "未授权访问".to_string())
            }
            ReportApiError::Internal(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg.clone()),
        };

        let body = serde_json::json!({
            "success": false,
            "error": message
        });

        (status, Json(body)).into_response()
    }
}

// ============================================================================
// 请求/响应模型
// ============================================================================

fn extract_tenant_id(headers: &HeaderMap) -> Result<String, ReportApiError> {
    headers
        .get("x-tenant-id")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
        .ok_or(ReportApiError::Unauthorized)
}

fn extract_user_id(headers: &HeaderMap) -> Result<String, ReportApiError> {
    headers
        .get("x-user-id")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
        .ok_or(ReportApiError::Unauthorized)
}

#[derive(Debug, Deserialize)]
pub struct ListReportsQuery {
    pub page: Option<usize>,
    pub page_size: Option<usize>,
    pub status: Option<String>,
    pub report_type: Option<String>,
    pub search: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ReportListResponse {
    pub success: bool,
    pub data: Vec<Report>,
    pub total: u64,
    pub page: usize,
    pub page_size: usize,
}

#[derive(Debug, Deserialize)]
pub struct CreateReportRequest {
    pub name: String,
    pub description: Option<String>,
    pub report_type: String,
    pub template_id: Option<String>,
    pub dashboard_id: Option<String>,
    pub config: ReportConfigRequest,
    pub schedule: Option<ScheduleConfigRequest>,
    pub distribution: Option<DistributionConfigRequest>,
}

#[derive(Debug, Deserialize)]
pub struct ReportConfigRequest {
    pub format: String,
    pub filters: Option<Vec<FilterRequest>>,
    pub parameters: Option<HashMap<String, serde_json::Value>>,
    pub included_widgets: Option<Vec<String>>,
    pub time_range: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct FilterRequest {
    pub field_id: String,
    pub operator: String,
    pub value: serde_json::Value,
}

#[derive(Debug, Deserialize)]
pub struct ScheduleConfigRequest {
    pub enabled: bool,
    pub schedule_type: serde_json::Value,
    pub timezone: String,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DistributionConfigRequest {
    pub channels: Vec<serde_json::Value>,
    pub on_failure: Option<String>,
    pub retry_count: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateReportRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub config: Option<ReportConfigRequest>,
    pub schedule: Option<ScheduleConfigRequest>,
    pub distribution: Option<DistributionConfigRequest>,
}

#[derive(Debug, Deserialize)]
pub struct ExecuteReportRequest {
    pub parameters: Option<HashMap<String, serde_json::Value>>,
    pub time_range: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct ExecutionResponse {
    pub success: bool,
    pub data: insightflow_report_service::models::ReportExecution,
}

#[derive(Debug, Deserialize)]
pub struct ListExecutionsQuery {
    pub limit: Option<usize>,
}

#[derive(Debug, Deserialize)]
pub struct CreateTemplateRequest {
    pub name: String,
    pub description: Option<String>,
    pub template_type: String,
    pub content: TemplateContentRequest,
    pub parameters: Option<Vec<TemplateParameterRequest>>,
}

#[derive(Debug, Deserialize)]
pub struct TemplateContentRequest {
    pub body: String,
    pub styles: Option<String>,
    pub scripts: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct TemplateParameterRequest {
    pub name: String,
    pub label: String,
    pub param_type: String,
    pub default_value: Option<serde_json::Value>,
    pub required: bool,
}

#[derive(Debug, Deserialize)]
pub struct CreateSubscriptionRequest {
    pub report_id: String,
    pub channel: String,
    pub webhook_url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateRecipientsRequest {
    pub recipients: Vec<RecipientRequest>,
}

#[derive(Debug, Deserialize)]
pub struct RecipientRequest {
    pub email: String,
    pub name: Option<String>,
    pub cc: Option<bool>,
    pub bcc: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct RecipientResponse {
    pub email: String,
    pub name: Option<String>,
    pub cc: bool,
    pub bcc: bool,
}

#[derive(Debug, Deserialize)]
pub struct CreateFromTemplateRequest {
    pub template_id: String,
    pub name: String,
    pub description: Option<String>,
    pub parameters: Option<HashMap<String, serde_json::Value>>,
}

// ============================================================================
// 辅助函数
// ============================================================================

fn parse_report_type(s: &str) -> ReportType {
    match s.to_lowercase().as_str() {
        "dashboard_snapshot" => ReportType::DashboardSnapshot,
        "data_export" => ReportType::DataExport,
        "custom" => ReportType::Custom,
        "summary" => ReportType::Summary,
        _ => ReportType::DataExport,
    }
}

fn parse_export_format(s: &str) -> ExportFormat {
    match s.to_lowercase().as_str() {
        "pdf" => ExportFormat::Pdf,
        "excel" => ExportFormat::Excel,
        "csv" => ExportFormat::Csv,
        "html" => ExportFormat::Html,
        "png" => ExportFormat::Png,
        "pptx" => ExportFormat::Pptx,
        _ => ExportFormat::Pdf,
    }
}

fn parse_filter_operator(s: &str) -> FilterOperator {
    match s.to_lowercase().as_str() {
        "equal" | "eq" => FilterOperator::Equal,
        "not_equal" | "ne" => FilterOperator::NotEqual,
        "in" => FilterOperator::In,
        "not_in" => FilterOperator::NotIn,
        "greater_than" | "gt" => FilterOperator::GreaterThan,
        "greater_equal" | "gte" => FilterOperator::GreaterEqual,
        "less_than" | "lt" => FilterOperator::LessThan,
        "less_equal" | "lte" => FilterOperator::LessEqual,
        "between" => FilterOperator::Between,
        "like" => FilterOperator::Like,
        "is_null" => FilterOperator::IsNull,
        "is_not_null" => FilterOperator::IsNotNull,
        _ => FilterOperator::Equal,
    }
}

fn parse_template_type(s: &str) -> TemplateType {
    match s.to_lowercase().as_str() {
        "html" => TemplateType::Html,
        "markdown" => TemplateType::Markdown,
        "excel" => TemplateType::Excel,
        "custom" => TemplateType::Custom,
        _ => TemplateType::Html,
    }
}

fn parse_subscription_channel(s: &str, webhook_url: Option<String>) -> SubscriptionChannel {
    match s.to_lowercase().as_str() {
        "email" => SubscriptionChannel::Email,
        "in_app" => SubscriptionChannel::InApp,
        "webhook" => SubscriptionChannel::Webhook {
            url: webhook_url.unwrap_or_default(),
        },
        _ => SubscriptionChannel::Email,
    }
}

// ============================================================================
// 报表 CRUD 处理器
// ============================================================================

/// 列出报表
pub async fn list_reports(
    headers: HeaderMap,
    Query(query): Query<ListReportsQuery>,
) -> Result<impl IntoResponse, ReportApiError> {
    let tenant_id = extract_tenant_id(&headers)?;
    let service = get_report_service().await;

    let search_query = ReportSearchQuery {
        tenant_id: Some(tenant_id),
        name: query.search,
        status: query.status.map(|s| match s.as_str() {
            "draft" => ReportStatus::Draft,
            "active" => ReportStatus::Active,
            "paused" => ReportStatus::Paused,
            "archived" => ReportStatus::Archived,
            _ => ReportStatus::Draft,
        }),
        created_by: None,
        sort_by: None,
        sort_desc: false,
        page: Some(query.page.unwrap_or(1) as u32),
        page_size: Some(query.page_size.unwrap_or(20) as u32),
    };

    let result = service.search_reports(&search_query).await;

    Ok(Json(ReportListResponse {
        success: true,
        data: result.items,
        total: result.total,
        page: result.page as usize,
        page_size: result.page_size as usize,
    }))
}

/// 创建报表
pub async fn create_report(
    headers: HeaderMap,
    Json(req): Json<CreateReportRequest>,
) -> Result<impl IntoResponse, ReportApiError> {
    let tenant_id = extract_tenant_id(&headers)?;
    let user_id = extract_user_id(&headers)?;
    let service = get_report_service().await;

    let filters = req
        .config
        .filters
        .unwrap_or_default()
        .into_iter()
        .map(|f| ReportFilter {
            field_id: f.field_id,
            operator: parse_filter_operator(&f.operator),
            value: f.value,
        })
        .collect();

    let report = Report {
        id: String::new(),
        name: req.name,
        description: req.description,
        tenant_id,
        template_id: req.template_id,
        dashboard_id: req.dashboard_id,
        report_type: parse_report_type(&req.report_type),
        config: ReportConfig {
            format: parse_export_format(&req.config.format),
            page_settings: None,
            filters,
            parameters: req.config.parameters.unwrap_or_default(),
            included_widgets: req.config.included_widgets,
            time_range: None, // TODO: 解析 time_range
        },
        schedule: None, // TODO: 解析 schedule
        distribution: None, // TODO: 解析 distribution
        status: ReportStatus::Draft,
        created_by: user_id,
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
    };

    let created = service.create_report(report).await?;
    info!(report_id = %created.id, "创建报表成功");

    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({
            "success": true,
            "data": created
        })),
    ))
}

/// 获取报表详情
pub async fn get_report(
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ReportApiError> {
    let _tenant_id = extract_tenant_id(&headers)?;
    let service = get_report_service().await;

    let report = service.get_report(&id).await?;

    Ok(Json(serde_json::json!({
        "success": true,
        "data": report
    })))
}

/// 更新报表
pub async fn update_report(
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(req): Json<UpdateReportRequest>,
) -> Result<impl IntoResponse, ReportApiError> {
    let _tenant_id = extract_tenant_id(&headers)?;
    let service = get_report_service().await;

    let mut report = service.get_report(&id).await?;

    if let Some(name) = req.name {
        report.name = name;
    }
    if let Some(desc) = req.description {
        report.description = Some(desc);
    }
    if let Some(config) = req.config {
        report.config.format = parse_export_format(&config.format);
        if let Some(filters) = config.filters {
            report.config.filters = filters
                .into_iter()
                .map(|f| ReportFilter {
                    field_id: f.field_id,
                    operator: parse_filter_operator(&f.operator),
                    value: f.value,
                })
                .collect();
        }
        if let Some(params) = config.parameters {
            report.config.parameters = params;
        }
        if let Some(widgets) = config.included_widgets {
            report.config.included_widgets = Some(widgets);
        }
    }

    let updated = service.update_report(report).await?;
    info!(report_id = %id, "更新报表成功");

    Ok(Json(serde_json::json!({
        "success": true,
        "data": updated
    })))
}

/// 删除报表
pub async fn delete_report(
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ReportApiError> {
    let _tenant_id = extract_tenant_id(&headers)?;
    let service = get_report_service().await;

    service.delete_report(&id).await?;
    info!(report_id = %id, "删除报表成功");

    Ok(Json(serde_json::json!({
        "success": true,
        "message": "报表已删除"
    })))
}

/// 启用报表
pub async fn enable_report(
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ReportApiError> {
    let _tenant_id = extract_tenant_id(&headers)?;
    let service = get_report_service().await;

    let report = service
        .update_report_status(&id, ReportStatus::Active)
        .await?;
    info!(report_id = %id, "启用报表成功");

    Ok(Json(serde_json::json!({
        "success": true,
        "data": report
    })))
}

/// 禁用报表
pub async fn disable_report(
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ReportApiError> {
    let _tenant_id = extract_tenant_id(&headers)?;
    let service = get_report_service().await;

    let report = service
        .update_report_status(&id, ReportStatus::Paused)
        .await?;
    info!(report_id = %id, "禁用报表成功");

    Ok(Json(serde_json::json!({
        "success": true,
        "data": report
    })))
}

// ============================================================================
// 调度管理
// ============================================================================

/// 获取报表调度配置
pub async fn get_schedule(
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ReportApiError> {
    let _tenant_id = extract_tenant_id(&headers)?;
    let service = get_report_service().await;

    let report = service.get_report(&id).await?;

    Ok(Json(serde_json::json!({
        "success": true,
        "data": report.schedule
    })))
}

/// 更新报表调度配置
pub async fn update_schedule(
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(req): Json<ScheduleConfigRequest>,
) -> Result<impl IntoResponse, ReportApiError> {
    let _tenant_id = extract_tenant_id(&headers)?;
    let service = get_report_service().await;

    let mut report = service.get_report(&id).await?;

    // 简化的调度配置解析，实际应根据 schedule_type 的具体类型解析
    let schedule = ScheduleConfig {
        enabled: req.enabled,
        schedule_type: ScheduleType::Daily {
            time: chrono::NaiveTime::from_hms_opt(9, 0, 0).unwrap(),
        },
        timezone: req.timezone,
        start_date: None,
        end_date: None,
        next_run: None,
    };

    report.schedule = Some(schedule.clone());
    let _ = service.update_report(report).await?;
    info!(report_id = %id, "更新调度配置成功");

    Ok(Json(serde_json::json!({
        "success": true,
        "data": schedule
    })))
}

/// 暂停调度
pub async fn pause_schedule(
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ReportApiError> {
    let _tenant_id = extract_tenant_id(&headers)?;
    let service = get_report_service().await;

    let mut report = service.get_report(&id).await?;
    if let Some(ref mut schedule) = report.schedule {
        schedule.enabled = false;
    }
    let updated = service.update_report(report).await?;
    info!(report_id = %id, "暂停调度成功");

    Ok(Json(serde_json::json!({
        "success": true,
        "data": updated.schedule
    })))
}

/// 恢复调度
pub async fn resume_schedule(
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ReportApiError> {
    let _tenant_id = extract_tenant_id(&headers)?;
    let service = get_report_service().await;

    let mut report = service.get_report(&id).await?;
    if let Some(ref mut schedule) = report.schedule {
        schedule.enabled = true;
    }
    let updated = service.update_report(report).await?;
    info!(report_id = %id, "恢复调度成功");

    Ok(Json(serde_json::json!({
        "success": true,
        "data": updated.schedule
    })))
}

// ============================================================================
// 执行管理
// ============================================================================

/// 执行报表
pub async fn execute_report(
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(req): Json<Option<ExecuteReportRequest>>,
) -> Result<impl IntoResponse, ReportApiError> {
    let _tenant_id = extract_tenant_id(&headers)?;
    let user_id = extract_user_id(&headers)?;
    let service = get_report_service().await;

    let trigger = ExecutionTrigger::Manual { user_id };
    let execution = service.execute_report(&id, trigger).await?;
    info!(report_id = %id, execution_id = %execution.id, "执行报表成功");

    Ok(Json(ExecutionResponse {
        success: true,
        data: execution,
    }))
}

/// 获取执行历史
pub async fn list_executions(
    headers: HeaderMap,
    Path(id): Path<String>,
    Query(query): Query<ListExecutionsQuery>,
) -> Result<impl IntoResponse, ReportApiError> {
    let _tenant_id = extract_tenant_id(&headers)?;
    let service = get_report_service().await;

    let executions = service
        .get_execution_history(&id, query.limit)
        .await;

    Ok(Json(serde_json::json!({
        "success": true,
        "data": executions
    })))
}

/// 获取执行详情
pub async fn get_execution(
    headers: HeaderMap,
    Path((report_id, exec_id)): Path<(String, String)>,
) -> Result<impl IntoResponse, ReportApiError> {
    let _tenant_id = extract_tenant_id(&headers)?;
    let service = get_report_service().await;

    let execution = service.get_execution(&exec_id).await?;

    // 验证执行属于指定报表
    if execution.report_id != report_id {
        return Err(ReportApiError::InvalidRequest("执行记录不属于此报表".to_string()));
    }

    Ok(Json(serde_json::json!({
        "success": true,
        "data": execution
    })))
}

/// 下载执行结果
pub async fn download_execution(
    headers: HeaderMap,
    Path((report_id, exec_id)): Path<(String, String)>,
) -> Result<impl IntoResponse, ReportApiError> {
    let _tenant_id = extract_tenant_id(&headers)?;
    let service = get_report_service().await;

    let execution = service.get_execution(&exec_id).await?;

    // 验证执行属于指定报表
    if execution.report_id != report_id {
        return Err(ReportApiError::InvalidRequest("执行记录不属于此报表".to_string()));
    }

    // 获取报表信息来确定格式
    let report = service.get_report(&report_id).await?;

    // 生成文件名
    let ext = match report.config.format {
        ExportFormat::Pdf => "pdf",
        ExportFormat::Excel => "xlsx",
        ExportFormat::Csv => "csv",
        ExportFormat::Html => "html",
        ExportFormat::Png => "png",
        ExportFormat::Pptx => "pptx",
    };
    let filename = format!(
        "{}_{}.{}",
        report.name,
        execution.started_at.format("%Y%m%d_%H%M%S"),
        ext
    );

    // 返回占位内容（实际应从存储服务获取文件）
    let body = format!("Report: {}\nExecution: {}", report.name, exec_id);

    // 构建响应
    let content_type = match report.config.format {
        ExportFormat::Pdf => "application/pdf",
        ExportFormat::Excel => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        ExportFormat::Csv => "text/csv",
        ExportFormat::Html => "text/html",
        ExportFormat::Png => "image/png",
        ExportFormat::Pptx => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
    };
    let content_disposition = format!("attachment; filename=\"{}\"", filename);

    // 使用 Response::builder 来避免生命周期问题
    use axum::response::Response;
    use axum::body::Body;

    let response = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CONTENT_DISPOSITION, content_disposition)
        .body(Body::from(body))
        .unwrap();

    Ok(response)
}

/// 重试执行
pub async fn retry_execution(
    headers: HeaderMap,
    Path((report_id, _exec_id)): Path<(String, String)>,
) -> Result<impl IntoResponse, ReportApiError> {
    let _tenant_id = extract_tenant_id(&headers)?;
    let user_id = extract_user_id(&headers)?;
    let service = get_report_service().await;

    let trigger = ExecutionTrigger::Manual { user_id };
    let execution = service.execute_report(&report_id, trigger).await?;
    info!(report_id = %report_id, execution_id = %execution.id, "重试执行成功");

    Ok(Json(ExecutionResponse {
        success: true,
        data: execution,
    }))
}

/// 取消执行
pub async fn cancel_execution(
    headers: HeaderMap,
    Path((report_id, exec_id)): Path<(String, String)>,
) -> Result<impl IntoResponse, ReportApiError> {
    let _tenant_id = extract_tenant_id(&headers)?;
    let service = get_report_service().await;

    // 先验证执行属于指定报表
    let execution = service.get_execution(&exec_id).await?;
    if execution.report_id != report_id {
        return Err(ReportApiError::InvalidRequest("执行记录不属于此报表".to_string()));
    }

    let cancelled = service.cancel_execution(&exec_id).await?;
    info!(report_id = %report_id, execution_id = %exec_id, "取消执行成功");

    Ok(Json(serde_json::json!({
        "success": true,
        "data": cancelled
    })))
}

// ============================================================================
// 模板管理
// ============================================================================

/// 列出模板
pub async fn list_templates(
    headers: HeaderMap,
) -> Result<impl IntoResponse, ReportApiError> {
    let tenant_id = extract_tenant_id(&headers)?;
    let service = get_report_service().await;

    let templates = service.list_templates_by_tenant(&tenant_id).await;

    Ok(Json(serde_json::json!({
        "success": true,
        "data": templates
    })))
}

/// 获取系统模板
pub async fn list_system_templates(
    headers: HeaderMap,
) -> Result<impl IntoResponse, ReportApiError> {
    let _tenant_id = extract_tenant_id(&headers)?;
    let service = get_report_service().await;

    let templates = service.get_system_templates().await;

    Ok(Json(serde_json::json!({
        "success": true,
        "data": templates
    })))
}

/// 创建模板
pub async fn create_template(
    headers: HeaderMap,
    Json(req): Json<CreateTemplateRequest>,
) -> Result<impl IntoResponse, ReportApiError> {
    let tenant_id = extract_tenant_id(&headers)?;
    let user_id = extract_user_id(&headers)?;
    let service = get_report_service().await;

    let parameters = req
        .parameters
        .unwrap_or_default()
        .into_iter()
        .map(|p| {
            use insightflow_report_service::models::ParameterType;
            TemplateParameter {
                name: p.name,
                label: p.label,
                param_type: match p.param_type.as_str() {
                    "string" => ParameterType::String,
                    "number" => ParameterType::Number,
                    "boolean" => ParameterType::Boolean,
                    "date" => ParameterType::Date,
                    "date_range" => ParameterType::DateRange,
                    "select" => ParameterType::Select,
                    "multi_select" => ParameterType::MultiSelect,
                    _ => ParameterType::String,
                },
                default_value: p.default_value,
                required: p.required,
                options: None,
            }
        })
        .collect();

    let template = ReportTemplate {
        id: String::new(),
        name: req.name,
        description: req.description,
        tenant_id,
        template_type: parse_template_type(&req.template_type),
        content: TemplateContent {
            body: req.content.body,
            styles: req.content.styles,
            scripts: req.content.scripts,
        },
        parameters,
        is_system: false,
        created_by: user_id,
        created_at: chrono::Utc::now(),
    };

    let created = service.create_template(template).await?;
    info!(template_id = %created.id, "创建模板成功");

    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({
            "success": true,
            "data": created
        })),
    ))
}

/// 获取模板详情
pub async fn get_template(
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ReportApiError> {
    let _tenant_id = extract_tenant_id(&headers)?;
    let service = get_report_service().await;

    let template = service.get_template(&id).await?;

    Ok(Json(serde_json::json!({
        "success": true,
        "data": template
    })))
}

/// 更新模板
pub async fn update_template(
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(req): Json<CreateTemplateRequest>,
) -> Result<impl IntoResponse, ReportApiError> {
    let _tenant_id = extract_tenant_id(&headers)?;
    let service = get_report_service().await;

    let mut template = service.get_template(&id).await?;

    template.name = req.name;
    template.description = req.description;
    template.template_type = parse_template_type(&req.template_type);
    template.content = TemplateContent {
        body: req.content.body,
        styles: req.content.styles,
        scripts: req.content.scripts,
    };

    if let Some(params) = req.parameters {
        use insightflow_report_service::models::ParameterType;
        template.parameters = params
            .into_iter()
            .map(|p| TemplateParameter {
                name: p.name,
                label: p.label,
                param_type: match p.param_type.as_str() {
                    "string" => ParameterType::String,
                    "number" => ParameterType::Number,
                    "boolean" => ParameterType::Boolean,
                    "date" => ParameterType::Date,
                    "date_range" => ParameterType::DateRange,
                    "select" => ParameterType::Select,
                    "multi_select" => ParameterType::MultiSelect,
                    _ => ParameterType::String,
                },
                default_value: p.default_value,
                required: p.required,
                options: None,
            })
            .collect();
    }

    let updated = service.update_template(template).await?;
    info!(template_id = %id, "更新模板成功");

    Ok(Json(serde_json::json!({
        "success": true,
        "data": updated
    })))
}

/// 删除模板
pub async fn delete_template(
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ReportApiError> {
    let _tenant_id = extract_tenant_id(&headers)?;
    let service = get_report_service().await;

    service.delete_template(&id).await?;
    info!(template_id = %id, "删除模板成功");

    Ok(Json(serde_json::json!({
        "success": true,
        "message": "模板已删除"
    })))
}

/// 从模板创建报表
pub async fn create_from_template(
    headers: HeaderMap,
    Json(req): Json<CreateFromTemplateRequest>,
) -> Result<impl IntoResponse, ReportApiError> {
    let tenant_id = extract_tenant_id(&headers)?;
    let user_id = extract_user_id(&headers)?;
    let service = get_report_service().await;

    // 获取模板
    let template = service.get_template(&req.template_id).await?;

    // 创建报表
    let report = Report {
        id: String::new(),
        name: req.name,
        description: req.description,
        tenant_id,
        template_id: Some(req.template_id),
        dashboard_id: None,
        report_type: ReportType::Custom,
        config: ReportConfig {
            format: ExportFormat::Pdf,
            page_settings: None,
            filters: vec![],
            parameters: req.parameters.unwrap_or_default(),
            included_widgets: None,
            time_range: None,
        },
        schedule: None,
        distribution: None,
        status: ReportStatus::Draft,
        created_by: user_id,
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
    };

    let created = service.create_report(report).await?;
    info!(report_id = %created.id, template_id = %template.id, "从模板创建报表成功");

    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({
            "success": true,
            "data": created
        })),
    ))
}

// ============================================================================
// 收件人管理
// ============================================================================

/// 获取报表收件人列表
pub async fn list_recipients(
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ReportApiError> {
    let _tenant_id = extract_tenant_id(&headers)?;
    let service = get_report_service().await;

    let report = service.get_report(&id).await?;

    // 从分发配置中提取邮件收件人
    let recipients: Vec<RecipientResponse> = if let Some(distribution) = &report.distribution {
        distribution
            .channels
            .iter()
            .filter_map(|ch| {
                if let DistributionChannel::Email {
                    recipients,
                    cc,
                    bcc,
                    ..
                } = ch
                {
                    let mut result = vec![];
                    for email in recipients {
                        result.push(RecipientResponse {
                            email: email.clone(),
                            name: None,
                            cc: false,
                            bcc: false,
                        });
                    }
                    for email in cc {
                        result.push(RecipientResponse {
                            email: email.clone(),
                            name: None,
                            cc: true,
                            bcc: false,
                        });
                    }
                    for email in bcc {
                        result.push(RecipientResponse {
                            email: email.clone(),
                            name: None,
                            cc: false,
                            bcc: true,
                        });
                    }
                    Some(result)
                } else {
                    None
                }
            })
            .flatten()
            .collect()
    } else {
        vec![]
    };

    Ok(Json(serde_json::json!({
        "success": true,
        "data": recipients
    })))
}

/// 更新报表收件人
pub async fn update_recipients(
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(req): Json<UpdateRecipientsRequest>,
) -> Result<impl IntoResponse, ReportApiError> {
    let _tenant_id = extract_tenant_id(&headers)?;
    let service = get_report_service().await;

    let mut report = service.get_report(&id).await?;

    // 将收件人转换为邮件渠道配置
    let to_recipients: Vec<String> = req
        .recipients
        .iter()
        .filter(|r| !r.cc.unwrap_or(false) && !r.bcc.unwrap_or(false))
        .map(|r| r.email.clone())
        .collect();

    let cc_recipients: Vec<String> = req
        .recipients
        .iter()
        .filter(|r| r.cc.unwrap_or(false))
        .map(|r| r.email.clone())
        .collect();

    let bcc_recipients: Vec<String> = req
        .recipients
        .iter()
        .filter(|r| r.bcc.unwrap_or(false))
        .map(|r| r.email.clone())
        .collect();

    let email_channel = DistributionChannel::Email {
        recipients: to_recipients,
        cc: cc_recipients,
        bcc: bcc_recipients,
        subject: format!("报表: {}", report.name),
        body: "请查收附件中的报表".to_string(),
        attach_report: true,
    };

    report.distribution = Some(DistributionConfig {
        channels: vec![email_channel],
        on_failure: OnFailure::Notify,
        retry_count: 3,
    });

    let updated = service.update_report(report).await?;
    info!(report_id = %id, "更新收件人成功");

    Ok(Json(serde_json::json!({
        "success": true,
        "data": updated.distribution
    })))
}

// ============================================================================
// 预览和测试
// ============================================================================

/// 预览报表
pub async fn preview_report(
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(params): Json<Option<HashMap<String, serde_json::Value>>>,
) -> Result<impl IntoResponse, ReportApiError> {
    let _tenant_id = extract_tenant_id(&headers)?;
    let service = get_report_service().await;

    let report = service.get_report(&id).await?;

    // 返回预览数据（实际应生成预览内容）
    Ok(Json(serde_json::json!({
        "success": true,
        "data": {
            "report_id": id,
            "name": report.name,
            "format": report.config.format,
            "preview_url": format!("/api/v1/reports/{}/preview-content", id),
            "parameters": params,
            "generated_at": chrono::Utc::now().to_rfc3339()
        }
    })))
}

/// 发送测试邮件
pub async fn test_email(
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ReportApiError> {
    let _tenant_id = extract_tenant_id(&headers)?;
    let user_id = extract_user_id(&headers)?;
    let service = get_report_service().await;

    let report = service.get_report(&id).await?;
    info!(report_id = %id, user_id = %user_id, "发送测试邮件");

    // 实际应调用邮件服务发送测试邮件
    Ok(Json(serde_json::json!({
        "success": true,
        "message": "测试邮件已发送",
        "data": {
            "report_id": id,
            "report_name": report.name,
            "sent_to": user_id,
            "sent_at": chrono::Utc::now().to_rfc3339()
        }
    })))
}

// ============================================================================
// 统计信息
// ============================================================================

/// 获取报表统计
pub async fn get_report_stats(
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ReportApiError> {
    let _tenant_id = extract_tenant_id(&headers)?;
    let service = get_report_service().await;

    let stats = service.get_report_stats(&id).await?;

    Ok(Json(serde_json::json!({
        "success": true,
        "data": stats
    })))
}

// ============================================================================
// 订阅管理
// ============================================================================

/// 获取报表订阅列表
pub async fn list_subscriptions(
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ReportApiError> {
    let _tenant_id = extract_tenant_id(&headers)?;
    let service = get_report_service().await;

    let subscriptions = service.get_subscriptions_by_report(&id).await;

    Ok(Json(serde_json::json!({
        "success": true,
        "data": subscriptions
    })))
}

/// 创建订阅
pub async fn create_subscription(
    headers: HeaderMap,
    Json(req): Json<CreateSubscriptionRequest>,
) -> Result<impl IntoResponse, ReportApiError> {
    let _tenant_id = extract_tenant_id(&headers)?;
    let user_id = extract_user_id(&headers)?;
    let service = get_report_service().await;

    let subscription = Subscription {
        id: String::new(),
        report_id: req.report_id,
        user_id,
        channel: parse_subscription_channel(&req.channel, req.webhook_url),
        enabled: true,
        created_at: chrono::Utc::now(),
    };

    let created = service.create_subscription(subscription).await?;
    info!(subscription_id = %created.id, "创建订阅成功");

    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({
            "success": true,
            "data": created
        })),
    ))
}

/// 获取订阅详情
pub async fn get_subscription(
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ReportApiError> {
    let _tenant_id = extract_tenant_id(&headers)?;
    let service = get_report_service().await;

    let subscription = service.get_subscription(&id).await?;

    Ok(Json(serde_json::json!({
        "success": true,
        "data": subscription
    })))
}

/// 删除订阅
pub async fn delete_subscription(
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ReportApiError> {
    let _tenant_id = extract_tenant_id(&headers)?;
    let service = get_report_service().await;

    service.delete_subscription(&id).await?;
    info!(subscription_id = %id, "删除订阅成功");

    Ok(Json(serde_json::json!({
        "success": true,
        "message": "订阅已删除"
    })))
}

/// 切换订阅状态
pub async fn toggle_subscription(
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ReportApiError> {
    let _tenant_id = extract_tenant_id(&headers)?;
    let service = get_report_service().await;

    let subscription = service.toggle_subscription(&id).await?;
    info!(subscription_id = %id, enabled = %subscription.enabled, "切换订阅状态成功");

    Ok(Json(serde_json::json!({
        "success": true,
        "data": subscription
    })))
}
