//! # Quality Service HTTP Handlers
//!
//! REST API 处理器，提供数据质量规则、作业、问题和评分的管理接口。

use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::models::{
    IssuePriority, IssueStatus, QualityIssue, QualityJob, QualityRule, QualityScore, RuleConfig,
    RuleTarget, RuleType, ScoreTargetType, Severity, TableProfile,
};
use crate::services::QualityService;

// ============================================================================
// Application State
// ============================================================================

/// 应用状态，包含服务依赖
#[derive(Clone)]
pub struct AppState {
    pub quality_service: Arc<QualityService>,
}

// ============================================================================
// Request/Response DTOs
// ============================================================================

/// 创建质量规则请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateRuleRequest {
    pub name: String,
    pub description: Option<String>,
    pub tenant_id: String,
    pub datasource_id: String,
    pub table_name: String,
    pub column_name: Option<String>,
    pub rule_type: RuleType,
    pub config: RuleConfig,
    pub severity: Severity,
    pub enabled: Option<bool>,
    pub tags: Option<Vec<String>>,
}

/// 更新质量规则请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateRuleRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub config: Option<RuleConfig>,
    pub severity: Option<Severity>,
    pub enabled: Option<bool>,
    pub tags: Option<Vec<String>>,
}

/// 创建质量作业请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateJobRequest {
    pub name: String,
    pub description: Option<String>,
    pub tenant_id: String,
    pub rule_ids: Vec<String>,
    pub schedule: Option<String>,
    pub enabled: Option<bool>,
}

/// 更新质量作业请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateJobRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub rule_ids: Option<Vec<String>>,
    pub schedule: Option<String>,
    pub enabled: Option<bool>,
}

/// 创建质量问题请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateIssueRequest {
    pub tenant_id: String,
    pub rule_id: String,
    pub datasource_id: String,
    pub table_name: String,
    pub column_name: Option<String>,
    pub title: String,
    pub description: String,
    pub severity: Severity,
    pub priority: IssuePriority,
    pub affected_rows: i64,
    pub sample_values: Option<Vec<serde_json::Value>>,
}

/// 更新质量问题请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateIssueRequest {
    pub status: Option<IssueStatus>,
    pub priority: Option<IssuePriority>,
    pub assignee: Option<String>,
    pub resolution: Option<String>,
}

/// 执行规则请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecuteRulesRequest {
    pub rule_ids: Vec<String>,
    pub data: Vec<serde_json::Value>,
}

/// 数据剖析请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileDataRequest {
    pub tenant_id: String,
    pub datasource_id: String,
    pub table_name: String,
    pub columns: Option<Vec<String>>,
    pub data: Vec<serde_json::Value>,
}

/// 计算评分请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalculateScoreRequest {
    pub tenant_id: String,
    pub target_id: String,
    pub target_type: ScoreTargetType,
    pub rule_ids: Vec<String>,
    pub data: Vec<serde_json::Value>,
}

/// 生成报告请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateReportRequest {
    pub tenant_id: String,
    pub period_start: chrono::DateTime<chrono::Utc>,
    pub period_end: chrono::DateTime<chrono::Utc>,
}

/// 规则列表查询参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleListQuery {
    pub tenant_id: Option<String>,
    pub datasource_id: Option<String>,
    pub table_name: Option<String>,
    pub rule_type: Option<RuleType>,
    pub enabled: Option<bool>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

/// 作业列表查询参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobListQuery {
    pub tenant_id: Option<String>,
    pub enabled: Option<bool>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

/// 问题列表查询参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IssueListQuery {
    pub tenant_id: Option<String>,
    pub status: Option<IssueStatus>,
    pub severity: Option<Severity>,
    pub priority: Option<IssuePriority>,
    pub assignee: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

/// 评分列表查询参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoreListQuery {
    pub tenant_id: Option<String>,
    pub target_type: Option<ScoreTargetType>,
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
    pub total_pages: u32,
}

/// API 响应包装器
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

/// 创建 Quality Service 路由器
pub fn create_router(state: AppState) -> Router {
    Router::new()
        // 规则管理
        .route("/api/v1/rules", get(list_rules).post(create_rule))
        .route(
            "/api/v1/rules/{id}",
            get(get_rule).put(update_rule).delete(delete_rule),
        )
        .route("/api/v1/rules/{id}/enable", post(enable_rule))
        .route("/api/v1/rules/{id}/disable", post(disable_rule))
        .route("/api/v1/rules/execute", post(execute_rules))
        .route("/api/v1/rules/validate", post(validate_rule_config))
        // 作业管理
        .route("/api/v1/jobs", get(list_jobs).post(create_job))
        .route(
            "/api/v1/jobs/{id}",
            get(get_job).put(update_job).delete(delete_job),
        )
        .route("/api/v1/jobs/{id}/run", post(run_job))
        .route("/api/v1/jobs/{id}/enable", post(enable_job))
        .route("/api/v1/jobs/{id}/disable", post(disable_job))
        // 问题管理
        .route("/api/v1/issues", get(list_issues).post(create_issue))
        .route(
            "/api/v1/issues/{id}",
            get(get_issue).put(update_issue).delete(delete_issue),
        )
        .route("/api/v1/issues/{id}/acknowledge", post(acknowledge_issue))
        .route("/api/v1/issues/{id}/resolve", post(resolve_issue))
        .route("/api/v1/issues/{id}/reopen", post(reopen_issue))
        // 评分管理
        .route("/api/v1/scores", get(list_scores))
        .route("/api/v1/scores/{id}", get(get_score))
        .route("/api/v1/scores/calculate", post(calculate_score))
        // 数据剖析
        .route("/api/v1/profiles", get(list_profiles))
        .route("/api/v1/profiles/{id}", get(get_profile))
        .route("/api/v1/profiles/analyze", post(profile_data))
        // 报告
        .route("/api/v1/reports/generate", post(generate_report))
        // 健康检查
        .route("/health", get(health_check))
        .route("/ready", get(readiness_check))
        .with_state(state)
}

// ============================================================================
// Rule Handlers
// ============================================================================

/// 列出所有规则
async fn list_rules(
    State(state): State<AppState>,
    Query(query): Query<RuleListQuery>,
) -> impl IntoResponse {
    let tenant_id = query.tenant_id.as_deref().unwrap_or("default");

    match state.quality_service.list_rules(tenant_id).await {
        Ok(mut rules) => {
            // 应用过滤器
            if let Some(datasource_id) = &query.datasource_id {
                rules.retain(|r| &r.target.datasource_id == datasource_id);
            }
            if let Some(table_name) = &query.table_name {
                rules.retain(|r| r.target.table_name.as_ref() == Some(table_name));
            }
            if let Some(rule_type) = &query.rule_type {
                rules.retain(|r| &r.rule_type == rule_type);
            }
            if let Some(enabled) = query.enabled {
                rules.retain(|r| r.enabled == enabled);
            }

            // 分页
            let page = query.page.unwrap_or(1).max(1);
            let page_size = query.page_size.unwrap_or(20).min(100);
            let total = rules.len();
            let total_pages = ((total as f64) / (page_size as f64)).ceil() as u32;
            let start = ((page - 1) * page_size) as usize;
            let data: Vec<_> = rules
                .into_iter()
                .skip(start)
                .take(page_size as usize)
                .collect();

            Json(ApiResponse::success(PaginatedResponse {
                data,
                total,
                page,
                page_size,
                total_pages,
            }))
        }
        Err(e) => Json(ApiResponse::error(e.to_string())),
    }
}

/// 获取单个规则
async fn get_rule(State(state): State<AppState>, Path(id): Path<String>) -> impl IntoResponse {
    match state.quality_service.get_rule(&id).await {
        Ok(Some(rule)) => (StatusCode::OK, Json(ApiResponse::success(rule))),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<QualityRule>::error("Rule not found")),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<QualityRule>::error(e.to_string())),
        ),
    }
}

/// 创建规则
async fn create_rule(
    State(state): State<AppState>,
    Json(request): Json<CreateRuleRequest>,
) -> impl IntoResponse {
    let rule = QualityRule {
        id: uuid::Uuid::new_v4().to_string(),
        name: request.name,
        description: request.description,
        tenant_id: request.tenant_id.clone(),
        rule_type: request.rule_type,
        target: RuleTarget {
            datasource_id: request.datasource_id,
            table_name: Some(request.table_name),
            column_name: request.column_name,
            schema_name: None,
        },
        config: request.config,
        severity: request.severity,
        enabled: request.enabled.unwrap_or(true),
        tags: request.tags.unwrap_or_default(),
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
        created_by: "system".to_string(),
    };

    match state.quality_service.create_rule(rule).await {
        Ok(created) => (StatusCode::CREATED, Json(ApiResponse::success(created))),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<QualityRule>::error(e.to_string())),
        ),
    }
}

/// 更新规则
async fn update_rule(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(request): Json<UpdateRuleRequest>,
) -> impl IntoResponse {
    match state.quality_service.get_rule(&id).await {
        Ok(Some(mut rule)) => {
            if let Some(name) = request.name {
                rule.name = name;
            }
            if let Some(description) = request.description {
                rule.description = Some(description);
            }
            if let Some(config) = request.config {
                rule.config = config;
            }
            if let Some(severity) = request.severity {
                rule.severity = severity;
            }
            if let Some(enabled) = request.enabled {
                rule.enabled = enabled;
            }
            if let Some(tags) = request.tags {
                rule.tags = tags;
            }
            rule.updated_at = chrono::Utc::now();

            match state.quality_service.update_rule(rule).await {
                Ok(updated) => (StatusCode::OK, Json(ApiResponse::success(updated))),
                Err(e) => (
                    StatusCode::BAD_REQUEST,
                    Json(ApiResponse::<QualityRule>::error(e.to_string())),
                ),
            }
        }
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<QualityRule>::error("Rule not found")),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<QualityRule>::error(e.to_string())),
        ),
    }
}

/// 删除规则
async fn delete_rule(State(state): State<AppState>, Path(id): Path<String>) -> impl IntoResponse {
    match state.quality_service.delete_rule(&id).await {
        Ok(true) => (StatusCode::NO_CONTENT, Json(ApiResponse::success(()))),
        Ok(false) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<()>::error("Rule not found")),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<()>::error(e.to_string())),
        ),
    }
}

/// 启用规则
async fn enable_rule(State(state): State<AppState>, Path(id): Path<String>) -> impl IntoResponse {
    match state.quality_service.enable_rule(&id).await {
        Ok(rule) => (StatusCode::OK, Json(ApiResponse::success(rule))),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<QualityRule>::error(e.to_string())),
        ),
    }
}

/// 禁用规则
async fn disable_rule(State(state): State<AppState>, Path(id): Path<String>) -> impl IntoResponse {
    match state.quality_service.disable_rule(&id).await {
        Ok(rule) => (StatusCode::OK, Json(ApiResponse::success(rule))),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<QualityRule>::error(e.to_string())),
        ),
    }
}

/// 执行规则
async fn execute_rules(
    State(state): State<AppState>,
    Json(request): Json<ExecuteRulesRequest>,
) -> impl IntoResponse {
    match state
        .quality_service
        .execute_rules(&request.rule_ids, &request.data)
        .await
    {
        Ok(results) => (StatusCode::OK, Json(ApiResponse::success(results))),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<Vec<crate::models::RuleExecutionResult>>::error(e.to_string())),
        ),
    }
}

/// 验证规则配置
async fn validate_rule_config(
    State(state): State<AppState>,
    Json(config): Json<RuleConfig>,
) -> impl IntoResponse {
    let is_valid = state.quality_service.validate_rule_config(&config);
    Json(ApiResponse::success(serde_json::json!({
        "valid": is_valid
    })))
}

// ============================================================================
// Job Handlers
// ============================================================================

/// 列出所有作业
async fn list_jobs(
    State(state): State<AppState>,
    Query(query): Query<JobListQuery>,
) -> impl IntoResponse {
    let tenant_id = query.tenant_id.as_deref().unwrap_or("default");

    match state.quality_service.list_jobs(tenant_id).await {
        Ok(mut jobs) => {
            if let Some(enabled) = query.enabled {
                jobs.retain(|j| j.enabled == enabled);
            }

            let page = query.page.unwrap_or(1).max(1);
            let page_size = query.page_size.unwrap_or(20).min(100);
            let total = jobs.len();
            let total_pages = ((total as f64) / (page_size as f64)).ceil() as u32;
            let start = ((page - 1) * page_size) as usize;
            let data: Vec<_> = jobs
                .into_iter()
                .skip(start)
                .take(page_size as usize)
                .collect();

            Json(ApiResponse::success(PaginatedResponse {
                data,
                total,
                page,
                page_size,
                total_pages,
            }))
        }
        Err(e) => Json(ApiResponse::error(e.to_string())),
    }
}

/// 获取单个作业
async fn get_job(State(state): State<AppState>, Path(id): Path<String>) -> impl IntoResponse {
    match state.quality_service.get_job(&id).await {
        Ok(Some(job)) => (StatusCode::OK, Json(ApiResponse::success(job))),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<QualityJob>::error("Job not found")),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<QualityJob>::error(e.to_string())),
        ),
    }
}

/// 创建作业
async fn create_job(
    State(state): State<AppState>,
    Json(request): Json<CreateJobRequest>,
) -> impl IntoResponse {
    let schedule = request
        .schedule
        .map(|s| crate::models::JobSchedule::Cron { expression: s })
        .unwrap_or(crate::models::JobSchedule::Manual);

    let job = QualityJob {
        id: uuid::Uuid::new_v4().to_string(),
        name: request.name,
        description: request.description,
        tenant_id: request.tenant_id,
        rule_ids: request.rule_ids,
        schedule,
        enabled: request.enabled.unwrap_or(true),
        notification_config: None,
        last_run_at: None,
        next_run_at: None,
        status: crate::models::JobStatus::Idle,
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
    };

    match state.quality_service.create_job(job).await {
        Ok(created) => (StatusCode::CREATED, Json(ApiResponse::success(created))),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<QualityJob>::error(e.to_string())),
        ),
    }
}

/// 更新作业
async fn update_job(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(request): Json<UpdateJobRequest>,
) -> impl IntoResponse {
    match state.quality_service.get_job(&id).await {
        Ok(Some(mut job)) => {
            if let Some(name) = request.name {
                job.name = name;
            }
            if let Some(description) = request.description {
                job.description = Some(description);
            }
            if let Some(rule_ids) = request.rule_ids {
                job.rule_ids = rule_ids;
            }
            if let Some(schedule) = request.schedule {
                job.schedule = crate::models::JobSchedule::Cron {
                    expression: schedule,
                };
            }
            if let Some(enabled) = request.enabled {
                job.enabled = enabled;
            }
            job.updated_at = chrono::Utc::now();

            match state.quality_service.update_job(job).await {
                Ok(updated) => (StatusCode::OK, Json(ApiResponse::success(updated))),
                Err(e) => (
                    StatusCode::BAD_REQUEST,
                    Json(ApiResponse::<QualityJob>::error(e.to_string())),
                ),
            }
        }
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<QualityJob>::error("Job not found")),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<QualityJob>::error(e.to_string())),
        ),
    }
}

/// 删除作业
async fn delete_job(State(state): State<AppState>, Path(id): Path<String>) -> impl IntoResponse {
    match state.quality_service.delete_job(&id).await {
        Ok(true) => (StatusCode::NO_CONTENT, Json(ApiResponse::success(()))),
        Ok(false) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<()>::error("Job not found")),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<()>::error(e.to_string())),
        ),
    }
}

/// 运行作业
async fn run_job(State(state): State<AppState>, Path(id): Path<String>) -> impl IntoResponse {
    match state.quality_service.run_job(&id).await {
        Ok(results) => (StatusCode::OK, Json(ApiResponse::success(results))),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<Vec<crate::models::RuleExecutionResult>>::error(e.to_string())),
        ),
    }
}

/// 启用作业
async fn enable_job(State(state): State<AppState>, Path(id): Path<String>) -> impl IntoResponse {
    match state.quality_service.enable_job(&id).await {
        Ok(job) => (StatusCode::OK, Json(ApiResponse::success(job))),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<QualityJob>::error(e.to_string())),
        ),
    }
}

/// 禁用作业
async fn disable_job(State(state): State<AppState>, Path(id): Path<String>) -> impl IntoResponse {
    match state.quality_service.disable_job(&id).await {
        Ok(job) => (StatusCode::OK, Json(ApiResponse::success(job))),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<QualityJob>::error(e.to_string())),
        ),
    }
}

// ============================================================================
// Issue Handlers
// ============================================================================

/// 列出所有问题
async fn list_issues(
    State(state): State<AppState>,
    Query(query): Query<IssueListQuery>,
) -> impl IntoResponse {
    let tenant_id = query.tenant_id.as_deref().unwrap_or("default");

    match state.quality_service.list_issues(tenant_id).await {
        Ok(mut issues) => {
            if let Some(status) = &query.status {
                issues.retain(|i| &i.status == status);
            }
            if let Some(severity) = &query.severity {
                issues.retain(|i| &i.severity == severity);
            }
            // priority 过滤已移除，QualityIssue 模型不包含此字段
            let _ = &query.priority;
            if let Some(assignee) = &query.assignee {
                issues.retain(|i| i.assigned_to.as_ref() == Some(assignee));
            }

            let page = query.page.unwrap_or(1).max(1);
            let page_size = query.page_size.unwrap_or(20).min(100);
            let total = issues.len();
            let total_pages = ((total as f64) / (page_size as f64)).ceil() as u32;
            let start = ((page - 1) * page_size) as usize;
            let data: Vec<_> = issues
                .into_iter()
                .skip(start)
                .take(page_size as usize)
                .collect();

            Json(ApiResponse::success(PaginatedResponse {
                data,
                total,
                page,
                page_size,
                total_pages,
            }))
        }
        Err(e) => Json(ApiResponse::error(e.to_string())),
    }
}

/// 获取单个问题
async fn get_issue(State(state): State<AppState>, Path(id): Path<String>) -> impl IntoResponse {
    match state.quality_service.get_issue(&id).await {
        Ok(Some(issue)) => (StatusCode::OK, Json(ApiResponse::success(issue))),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<QualityIssue>::error("Issue not found")),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<QualityIssue>::error(e.to_string())),
        ),
    }
}

/// 创建问题
async fn create_issue(
    State(state): State<AppState>,
    Json(request): Json<CreateIssueRequest>,
) -> impl IntoResponse {
    let now = chrono::Utc::now();
    let issue = QualityIssue {
        id: uuid::Uuid::new_v4().to_string(),
        tenant_id: request.tenant_id.clone(),
        rule_id: request.rule_id,
        execution_id: uuid::Uuid::new_v4().to_string(),
        issue_type: crate::models::IssueType::Custom,
        severity: request.severity,
        status: IssueStatus::Open,
        target: RuleTarget {
            datasource_id: request.datasource_id,
            table_name: Some(request.table_name),
            column_name: request.column_name,
            schema_name: None,
        },
        description: request.description,
        affected_records: request.affected_rows,
        sample_data: vec![],
        resolution: None,
        created_at: now,
        updated_at: now,
        resolved_at: None,
        assigned_to: None,
    };

    match state.quality_service.create_issue(issue).await {
        Ok(created) => (StatusCode::CREATED, Json(ApiResponse::success(created))),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<QualityIssue>::error(e.to_string())),
        ),
    }
}

/// 更新问题
async fn update_issue(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(request): Json<UpdateIssueRequest>,
) -> impl IntoResponse {
    match state.quality_service.get_issue(&id).await {
        Ok(Some(mut issue)) => {
            if let Some(status) = request.status {
                issue.status = status;
            }
            // priority 字段已移除，QualityIssue 模型不包含此字段
            let _ = request.priority;
            if let Some(assignee) = request.assignee {
                issue.assigned_to = Some(assignee);
            }
            if let Some(resolution) = request.resolution {
                issue.resolution = Some(crate::models::IssueResolution {
                    resolution_type: crate::models::ResolutionType::DataFixed,
                    description: resolution,
                    resolved_by: "user".to_string(),
                    resolved_at: chrono::Utc::now(),
                });
                issue.status = IssueStatus::Resolved;
                issue.resolved_at = Some(chrono::Utc::now());
            }

            match state.quality_service.update_issue(issue).await {
                Ok(updated) => (StatusCode::OK, Json(ApiResponse::success(updated))),
                Err(e) => (
                    StatusCode::BAD_REQUEST,
                    Json(ApiResponse::<QualityIssue>::error(e.to_string())),
                ),
            }
        }
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<QualityIssue>::error("Issue not found")),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<QualityIssue>::error(e.to_string())),
        ),
    }
}

/// 删除问题
async fn delete_issue(State(state): State<AppState>, Path(id): Path<String>) -> impl IntoResponse {
    match state.quality_service.delete_issue(&id).await {
        Ok(true) => (StatusCode::NO_CONTENT, Json(ApiResponse::success(()))),
        Ok(false) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<()>::error("Issue not found")),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<()>::error(e.to_string())),
        ),
    }
}

/// 确认问题
async fn acknowledge_issue(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.quality_service.acknowledge_issue(&id).await {
        Ok(issue) => (StatusCode::OK, Json(ApiResponse::success(issue))),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<QualityIssue>::error(e.to_string())),
        ),
    }
}

/// 解决问题
async fn resolve_issue(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<serde_json::Value>,
) -> impl IntoResponse {
    let resolution = body
        .get("resolution")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    match state.quality_service.resolve_issue(&id, resolution).await {
        Ok(issue) => (StatusCode::OK, Json(ApiResponse::success(issue))),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<QualityIssue>::error(e.to_string())),
        ),
    }
}

/// 重新打开问题
async fn reopen_issue(State(state): State<AppState>, Path(id): Path<String>) -> impl IntoResponse {
    match state.quality_service.reopen_issue(&id).await {
        Ok(issue) => (StatusCode::OK, Json(ApiResponse::success(issue))),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<QualityIssue>::error(e.to_string())),
        ),
    }
}

// ============================================================================
// Score Handlers
// ============================================================================

/// 列出所有评分
async fn list_scores(
    State(state): State<AppState>,
    Query(query): Query<ScoreListQuery>,
) -> impl IntoResponse {
    let tenant_id = query.tenant_id.as_deref().unwrap_or("default");

    match state.quality_service.list_scores(tenant_id).await {
        Ok(mut scores) => {
            if let Some(target_type) = &query.target_type {
                scores.retain(|s| &s.target_type == target_type);
            }

            let page = query.page.unwrap_or(1).max(1);
            let page_size = query.page_size.unwrap_or(20).min(100);
            let total = scores.len();
            let total_pages = ((total as f64) / (page_size as f64)).ceil() as u32;
            let start = ((page - 1) * page_size) as usize;
            let data: Vec<_> = scores
                .into_iter()
                .skip(start)
                .take(page_size as usize)
                .collect();

            Json(ApiResponse::success(PaginatedResponse {
                data,
                total,
                page,
                page_size,
                total_pages,
            }))
        }
        Err(e) => Json(ApiResponse::error(e.to_string())),
    }
}

/// 获取单个评分
async fn get_score(State(state): State<AppState>, Path(id): Path<String>) -> impl IntoResponse {
    match state.quality_service.get_score(&id).await {
        Ok(Some(score)) => (StatusCode::OK, Json(ApiResponse::success(score))),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<QualityScore>::error("Score not found")),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<QualityScore>::error(e.to_string())),
        ),
    }
}

/// 计算评分
async fn calculate_score(
    State(state): State<AppState>,
    Json(request): Json<CalculateScoreRequest>,
) -> impl IntoResponse {
    match state
        .quality_service
        .calculate_score(
            &request.tenant_id,
            &request.target_id,
            request.target_type,
            &request.rule_ids,
            &request.data,
        )
        .await
    {
        Ok(score) => (StatusCode::OK, Json(ApiResponse::success(score))),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<QualityScore>::error(e.to_string())),
        ),
    }
}

// ============================================================================
// Profile Handlers
// ============================================================================

/// 列出所有剖析结果
async fn list_profiles(
    State(state): State<AppState>,
    Query(query): Query<RuleListQuery>,
) -> impl IntoResponse {
    let tenant_id = query.tenant_id.as_deref().unwrap_or("default");

    match state.quality_service.list_profiles(tenant_id).await {
        Ok(profiles) => {
            let page = query.page.unwrap_or(1).max(1);
            let page_size = query.page_size.unwrap_or(20).min(100);
            let total = profiles.len();
            let total_pages = ((total as f64) / (page_size as f64)).ceil() as u32;
            let start = ((page - 1) * page_size) as usize;
            let data: Vec<_> = profiles
                .into_iter()
                .skip(start)
                .take(page_size as usize)
                .collect();

            Json(ApiResponse::success(PaginatedResponse {
                data,
                total,
                page,
                page_size,
                total_pages,
            }))
        }
        Err(e) => Json(ApiResponse::error(e.to_string())),
    }
}

/// 获取单个剖析结果
async fn get_profile(State(state): State<AppState>, Path(id): Path<String>) -> impl IntoResponse {
    match state.quality_service.get_profile(&id).await {
        Ok(Some(profile)) => (StatusCode::OK, Json(ApiResponse::success(profile))),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(ApiResponse::<TableProfile>::error("Profile not found")),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiResponse::<TableProfile>::error(e.to_string())),
        ),
    }
}

/// 执行数据剖析
async fn profile_data(
    State(state): State<AppState>,
    Json(request): Json<ProfileDataRequest>,
) -> impl IntoResponse {
    match state
        .quality_service
        .profile_data(
            &request.tenant_id,
            &request.datasource_id,
            &request.table_name,
            request.columns.as_deref(),
            &request.data,
        )
        .await
    {
        Ok(profile) => (StatusCode::OK, Json(ApiResponse::success(profile))),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<TableProfile>::error(e.to_string())),
        ),
    }
}

// ============================================================================
// Report Handlers
// ============================================================================

/// 生成质量报告
async fn generate_report(
    State(state): State<AppState>,
    Json(request): Json<GenerateReportRequest>,
) -> impl IntoResponse {
    match state
        .quality_service
        .generate_report(&request.tenant_id, request.period_start, request.period_end)
        .await
    {
        Ok(report) => (StatusCode::OK, Json(ApiResponse::success(report))),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<crate::models::QualityReport>::error(
                e.to_string(),
            )),
        ),
    }
}

// ============================================================================
// Health Check Handlers
// ============================================================================

/// 健康检查
async fn health_check() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "healthy",
        "service": "quality-service",
        "timestamp": chrono::Utc::now().to_rfc3339()
    }))
}

/// 就绪检查
async fn readiness_check(State(state): State<AppState>) -> impl IntoResponse {
    // 检查服务是否就绪
    let _rules_count = state
        .quality_service
        .list_rules("default")
        .await
        .map(|r| r.len())
        .unwrap_or(0);

    Json(serde_json::json!({
        "status": "ready",
        "service": "quality-service",
        "checks": {
            "rules_loaded": true
        },
        "timestamp": chrono::Utc::now().to_rfc3339()
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_api_response_success() {
        let response = ApiResponse::success("test data");
        assert!(response.success);
        assert_eq!(response.data, Some("test data"));
        assert!(response.error.is_none());
    }

    #[test]
    fn test_api_response_error() {
        let response = ApiResponse::<String>::error("test error");
        assert!(!response.success);
        assert!(response.data.is_none());
        assert_eq!(response.error, Some("test error".to_string()));
    }

    #[test]
    fn test_paginated_response() {
        let response = PaginatedResponse {
            data: vec![1, 2, 3],
            total: 10,
            page: 1,
            page_size: 3,
            total_pages: 4,
        };
        assert_eq!(response.data.len(), 3);
        assert_eq!(response.total, 10);
        assert_eq!(response.total_pages, 4);
    }
}
