//! # HTTP Handlers
//!
//! Governance 服务的 HTTP 处理器，提供 RESTful API 端点。

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tracing::info;

use crate::audit::{AuditQuery, AuditService, ReportRequest};
use crate::catalog::{CatalogQuery, CatalogService, CreateAssetRequest, UpdateAssetRequest};
use crate::compliance::{AssessmentRequest, ComplianceService, FindingQuery};
use crate::error::Result;
use crate::lineage::{LineageService, LineageTraceRequest};
use crate::models::{
    AccessPolicy, AuditEvent, ComplianceFinding, ComplianceFramework, DataAsset,
    DataClassification, FindingStatus, GlossaryTerm, LineageEdge, MaskingRule, RetentionPolicy,
};
use crate::policy::PolicyService;
use crate::quality::{
    CheckResultQuery, IssueQuery, QualityIssue, QualityIssueStatus, QualityRule, QualityService,
};
use crate::retention::{DisposalQuery, DisposalRequest, RetentionService};

/// 应用状态
pub struct AppState {
    pub catalog: Arc<dyn CatalogService>,
    pub lineage: Arc<dyn LineageService>,
    pub policy: Arc<dyn PolicyService>,
    pub audit: Arc<dyn AuditService>,
    pub compliance: Arc<dyn ComplianceService>,
    pub retention: Arc<dyn RetentionService>,
    pub quality: Arc<dyn QualityService>,
}

// ============================================================================
// Health Check
// ============================================================================

#[derive(Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub service: String,
    pub version: String,
}

pub async fn health_check() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "healthy".to_string(),
        service: "governance-service".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}

// ============================================================================
// Catalog Handlers
// ============================================================================

pub async fn create_asset(
    State(state): State<Arc<AppState>>,
    Json(request): Json<CreateAssetRequest>,
) -> Result<impl IntoResponse> {
    let asset_id = state.catalog.create_asset(request).await?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "id": asset_id }))))
}

pub async fn get_asset(
    State(state): State<Arc<AppState>>,
    Path((tenant_id, asset_id)): Path<(String, String)>,
) -> Result<Json<DataAsset>> {
    let asset = state.catalog.get_asset(&tenant_id, &asset_id).await?;
    Ok(Json(asset))
}

pub async fn list_assets(
    State(state): State<Arc<AppState>>,
    Query(query): Query<CatalogQuery>,
) -> Result<Json<Vec<DataAsset>>> {
    let assets = state.catalog.search_assets(query).await?;
    Ok(Json(assets))
}

pub async fn update_asset(
    State(state): State<Arc<AppState>>,
    Path((tenant_id, asset_id)): Path<(String, String)>,
    Json(request): Json<UpdateAssetRequest>,
) -> Result<impl IntoResponse> {
    state.catalog.update_asset(&tenant_id, &asset_id, request).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn delete_asset(
    State(state): State<Arc<AppState>>,
    Path((tenant_id, asset_id)): Path<(String, String)>,
) -> Result<impl IntoResponse> {
    state.catalog.delete_asset(&tenant_id, &asset_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

// Classifications
pub async fn create_classification(
    State(state): State<Arc<AppState>>,
    Json(classification): Json<DataClassification>,
) -> Result<impl IntoResponse> {
    let id = state.catalog.create_classification(classification).await?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "id": id }))))
}

pub async fn list_classifications(
    State(state): State<Arc<AppState>>,
    Path(tenant_id): Path<String>,
) -> Result<Json<Vec<DataClassification>>> {
    let classifications = state.catalog.list_classifications(&tenant_id).await?;
    Ok(Json(classifications))
}

// Glossary
pub async fn create_glossary_term(
    State(state): State<Arc<AppState>>,
    Json(term): Json<GlossaryTerm>,
) -> Result<impl IntoResponse> {
    let id = state.catalog.create_glossary_term(term).await?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "id": id }))))
}

pub async fn get_glossary_term(
    State(state): State<Arc<AppState>>,
    Path((tenant_id, term_id)): Path<(String, String)>,
) -> Result<Json<GlossaryTerm>> {
    let term = state.catalog.get_glossary_term(&tenant_id, &term_id).await?;
    Ok(Json(term))
}

pub async fn list_glossary_terms(
    State(state): State<Arc<AppState>>,
    Path(tenant_id): Path<String>,
) -> Result<Json<Vec<GlossaryTerm>>> {
    let terms = state.catalog.list_glossary_terms(&tenant_id).await?;
    Ok(Json(terms))
}

// ============================================================================
// Lineage Handlers
// ============================================================================

pub async fn get_upstream_lineage(
    State(state): State<Arc<AppState>>,
    Path((tenant_id, asset_id)): Path<(String, String)>,
    Query(params): Query<LineageQueryParams>,
) -> Result<impl IntoResponse> {
    let graph = state
        .lineage
        .get_upstream(&tenant_id, &asset_id, params.depth.unwrap_or(3))
        .await?;
    Ok(Json(graph))
}

pub async fn get_downstream_lineage(
    State(state): State<Arc<AppState>>,
    Path((tenant_id, asset_id)): Path<(String, String)>,
    Query(params): Query<LineageQueryParams>,
) -> Result<impl IntoResponse> {
    let graph = state
        .lineage
        .get_downstream(&tenant_id, &asset_id, params.depth.unwrap_or(3))
        .await?;
    Ok(Json(graph))
}

#[derive(Debug, Deserialize)]
pub struct LineageQueryParams {
    pub depth: Option<i32>,
}

pub async fn add_lineage_edge(
    State(state): State<Arc<AppState>>,
    Path(tenant_id): Path<String>,
    Json(edge): Json<LineageEdge>,
) -> Result<impl IntoResponse> {
    let id = state.lineage.add_edge(&tenant_id, edge).await?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "id": id }))))
}

pub async fn get_impact_analysis(
    State(state): State<Arc<AppState>>,
    Path((tenant_id, asset_id)): Path<(String, String)>,
) -> Result<impl IntoResponse> {
    let impact = state.lineage.analyze_impact(&tenant_id, &asset_id).await?;
    Ok(Json(impact))
}

pub async fn trace_lineage(
    State(state): State<Arc<AppState>>,
    Json(request): Json<LineageTraceRequest>,
) -> Result<impl IntoResponse> {
    let result = state.lineage.trace_lineage(request).await?;
    Ok(Json(result))
}

// ============================================================================
// Policy Handlers
// ============================================================================

pub async fn create_policy(
    State(state): State<Arc<AppState>>,
    Json(policy): Json<AccessPolicy>,
) -> Result<impl IntoResponse> {
    let id = state.policy.create_policy(policy).await?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "id": id }))))
}

pub async fn get_policy(
    State(state): State<Arc<AppState>>,
    Path((tenant_id, policy_id)): Path<(String, String)>,
) -> Result<Json<AccessPolicy>> {
    let policy = state.policy.get_policy(&tenant_id, &policy_id).await?;
    Ok(Json(policy))
}

pub async fn list_policies(
    State(state): State<Arc<AppState>>,
    Path(tenant_id): Path<String>,
) -> Result<Json<Vec<AccessPolicy>>> {
    let policies = state.policy.list_policies(&tenant_id).await?;
    Ok(Json(policies))
}

pub async fn update_policy(
    State(state): State<Arc<AppState>>,
    Json(policy): Json<AccessPolicy>,
) -> Result<impl IntoResponse> {
    state.policy.update_policy(policy).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn delete_policy(
    State(state): State<Arc<AppState>>,
    Path((tenant_id, policy_id)): Path<(String, String)>,
) -> Result<impl IntoResponse> {
    state.policy.delete_policy(&tenant_id, &policy_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

// Masking Rules
pub async fn create_masking_rule(
    State(state): State<Arc<AppState>>,
    Json(rule): Json<MaskingRule>,
) -> Result<impl IntoResponse> {
    let id = state.policy.create_masking_rule(rule).await?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "id": id }))))
}

pub async fn list_masking_rules(
    State(state): State<Arc<AppState>>,
    Path(tenant_id): Path<String>,
) -> Result<Json<Vec<MaskingRule>>> {
    let rules = state.policy.list_masking_rules(&tenant_id).await?;
    Ok(Json(rules))
}

// Policy Evaluation
#[derive(Debug, Deserialize)]
pub struct EvaluatePolicyRequest {
    pub tenant_id: String,
    pub user_id: String,
    pub asset_id: String,
    pub action: String,
}

pub async fn evaluate_policy(
    State(state): State<Arc<AppState>>,
    Json(request): Json<EvaluatePolicyRequest>,
) -> Result<impl IntoResponse> {
    use crate::policy::PolicyEvalContext;

    let context = PolicyEvalContext {
        user_id: request.user_id,
        roles: vec![],
        groups: vec![],
        asset_id: request.asset_id,
        classifications: vec![],
        tags: vec![],
        action: request.action,
        attributes: std::collections::HashMap::new(),
    };

    let result = state.policy.evaluate(&request.tenant_id, &context).await?;
    Ok(Json(result))
}

// ============================================================================
// Audit Handlers
// ============================================================================

pub async fn log_audit_event(
    State(state): State<Arc<AppState>>,
    Json(event): Json<AuditEvent>,
) -> Result<impl IntoResponse> {
    let id = state.audit.log_event(event).await?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "id": id }))))
}

pub async fn query_audit_events(
    State(state): State<Arc<AppState>>,
    Json(query): Json<AuditQuery>,
) -> Result<impl IntoResponse> {
    let result = state.audit.query_events(query).await?;
    Ok(Json(result))
}

pub async fn get_audit_event(
    State(state): State<Arc<AppState>>,
    Path((tenant_id, event_id)): Path<(String, String)>,
) -> Result<Json<AuditEvent>> {
    let event = state.audit.get_event(&tenant_id, &event_id).await?;
    Ok(Json(event))
}

pub async fn generate_audit_report(
    State(state): State<Arc<AppState>>,
    Json(request): Json<ReportRequest>,
) -> Result<impl IntoResponse> {
    let report = state.audit.generate_report(request).await?;
    Ok(Json(report))
}

pub async fn get_actor_activity(
    State(state): State<Arc<AppState>>,
    Path((tenant_id, actor_id)): Path<(String, String)>,
) -> Result<impl IntoResponse> {
    let activity = state.audit.get_actor_activity(&tenant_id, &actor_id).await?;
    Ok(Json(activity))
}

pub async fn detect_anomalies(
    State(state): State<Arc<AppState>>,
    Path(tenant_id): Path<String>,
) -> Result<impl IntoResponse> {
    let anomalies = state.audit.detect_anomalies(&tenant_id).await?;
    Ok(Json(anomalies))
}

// ============================================================================
// Compliance Handlers
// ============================================================================

pub async fn create_framework(
    State(state): State<Arc<AppState>>,
    Json(framework): Json<ComplianceFramework>,
) -> Result<impl IntoResponse> {
    let id = state.compliance.create_framework(framework).await?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "id": id }))))
}

pub async fn get_framework(
    State(state): State<Arc<AppState>>,
    Path((tenant_id, framework_id)): Path<(String, String)>,
) -> Result<Json<ComplianceFramework>> {
    let framework = state.compliance.get_framework(&tenant_id, &framework_id).await?;
    Ok(Json(framework))
}

pub async fn list_frameworks(
    State(state): State<Arc<AppState>>,
    Path(tenant_id): Path<String>,
) -> Result<Json<Vec<ComplianceFramework>>> {
    let frameworks = state.compliance.list_frameworks(&tenant_id).await?;
    Ok(Json(frameworks))
}

pub async fn run_assessment(
    State(state): State<Arc<AppState>>,
    Json(request): Json<AssessmentRequest>,
) -> Result<impl IntoResponse> {
    info!("Running compliance assessment for framework {}", request.framework_id);
    let assessment = state.compliance.run_assessment(request).await?;
    Ok((StatusCode::CREATED, Json(assessment)))
}

pub async fn get_assessment(
    State(state): State<Arc<AppState>>,
    Path((tenant_id, assessment_id)): Path<(String, String)>,
) -> Result<impl IntoResponse> {
    let assessment = state.compliance.get_assessment(&tenant_id, &assessment_id).await?;
    Ok(Json(assessment))
}

pub async fn list_assessments(
    State(state): State<Arc<AppState>>,
    Path(tenant_id): Path<String>,
    Query(params): Query<AssessmentListParams>,
) -> Result<impl IntoResponse> {
    let assessments = state
        .compliance
        .list_assessments(&tenant_id, params.framework_id.as_deref())
        .await?;
    Ok(Json(assessments))
}

#[derive(Debug, Deserialize)]
pub struct AssessmentListParams {
    pub framework_id: Option<String>,
}

pub async fn create_finding(
    State(state): State<Arc<AppState>>,
    Json(finding): Json<ComplianceFinding>,
) -> Result<impl IntoResponse> {
    let id = state.compliance.create_finding(finding).await?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "id": id }))))
}

pub async fn list_findings(
    State(state): State<Arc<AppState>>,
    Json(query): Json<FindingQuery>,
) -> Result<Json<Vec<ComplianceFinding>>> {
    let findings = state.compliance.list_findings(query).await?;
    Ok(Json(findings))
}

#[derive(Debug, Deserialize)]
pub struct UpdateFindingStatusRequest {
    pub status: FindingStatus,
}

pub async fn update_finding_status(
    State(state): State<Arc<AppState>>,
    Path((tenant_id, finding_id)): Path<(String, String)>,
    Json(request): Json<UpdateFindingStatusRequest>,
) -> Result<impl IntoResponse> {
    state
        .compliance
        .update_finding_status(&tenant_id, &finding_id, request.status)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn get_compliance_dashboard(
    State(state): State<Arc<AppState>>,
    Path(tenant_id): Path<String>,
) -> Result<impl IntoResponse> {
    let dashboard = state.compliance.get_compliance_dashboard(&tenant_id).await?;
    Ok(Json(dashboard))
}

// ============================================================================
// Retention Handlers
// ============================================================================

pub async fn create_retention_policy(
    State(state): State<Arc<AppState>>,
    Json(policy): Json<RetentionPolicy>,
) -> Result<impl IntoResponse> {
    let id = state.retention.create_policy(policy).await?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "id": id }))))
}

pub async fn get_retention_policy(
    State(state): State<Arc<AppState>>,
    Path((tenant_id, policy_id)): Path<(String, String)>,
) -> Result<Json<RetentionPolicy>> {
    let policy = state.retention.get_policy(&tenant_id, &policy_id).await?;
    Ok(Json(policy))
}

pub async fn list_retention_policies(
    State(state): State<Arc<AppState>>,
    Path(tenant_id): Path<String>,
) -> Result<Json<Vec<RetentionPolicy>>> {
    let policies = state.retention.list_policies(&tenant_id).await?;
    Ok(Json(policies))
}

pub async fn schedule_disposal(
    State(state): State<Arc<AppState>>,
    Json(request): Json<DisposalRequest>,
) -> Result<impl IntoResponse> {
    let id = state.retention.schedule_disposal(request).await?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "id": id }))))
}

pub async fn list_disposals(
    State(state): State<Arc<AppState>>,
    Json(query): Json<DisposalQuery>,
) -> Result<impl IntoResponse> {
    let disposals = state.retention.list_disposals(query).await?;
    Ok(Json(disposals))
}

pub async fn execute_disposal(
    State(state): State<Arc<AppState>>,
    Path((tenant_id, disposal_id)): Path<(String, String)>,
) -> Result<impl IntoResponse> {
    state.retention.execute_disposal(&tenant_id, &disposal_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn get_retention_stats(
    State(state): State<Arc<AppState>>,
    Path(tenant_id): Path<String>,
) -> Result<impl IntoResponse> {
    let stats = state.retention.get_retention_stats(&tenant_id).await?;
    Ok(Json(stats))
}

#[derive(Debug, Deserialize)]
pub struct ExpiringAssetsParams {
    #[serde(default = "default_days_ahead")]
    pub days_ahead: i32,
}

fn default_days_ahead() -> i32 {
    30
}

pub async fn get_expiring_assets(
    State(state): State<Arc<AppState>>,
    Path(tenant_id): Path<String>,
    Query(params): Query<ExpiringAssetsParams>,
) -> Result<impl IntoResponse> {
    let assets = state
        .retention
        .get_expiring_assets(&tenant_id, params.days_ahead)
        .await?;
    Ok(Json(assets))
}

// ============================================================================
// Quality Handlers
// ============================================================================

pub async fn create_quality_rule(
    State(state): State<Arc<AppState>>,
    Json(rule): Json<QualityRule>,
) -> Result<impl IntoResponse> {
    let id = state.quality.create_rule(rule).await?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "id": id }))))
}

pub async fn get_quality_rule(
    State(state): State<Arc<AppState>>,
    Path((tenant_id, rule_id)): Path<(String, String)>,
) -> Result<impl IntoResponse> {
    let rule = state.quality.get_rule(&tenant_id, &rule_id).await?;
    Ok(Json(rule))
}

pub async fn list_quality_rules(
    State(state): State<Arc<AppState>>,
    Path(tenant_id): Path<String>,
) -> Result<impl IntoResponse> {
    let rules = state.quality.list_rules(&tenant_id).await?;
    Ok(Json(rules))
}

pub async fn update_quality_rule(
    State(state): State<Arc<AppState>>,
    Json(rule): Json<QualityRule>,
) -> Result<impl IntoResponse> {
    state.quality.update_rule(rule).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn delete_quality_rule(
    State(state): State<Arc<AppState>>,
    Path((tenant_id, rule_id)): Path<(String, String)>,
) -> Result<impl IntoResponse> {
    state.quality.delete_rule(&tenant_id, &rule_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Deserialize)]
pub struct ExecuteRuleParams {
    pub asset_id: String,
}

pub async fn execute_quality_rule(
    State(state): State<Arc<AppState>>,
    Path((tenant_id, rule_id)): Path<(String, String)>,
    Query(params): Query<ExecuteRuleParams>,
) -> Result<impl IntoResponse> {
    let result = state.quality.execute_rule(&tenant_id, &rule_id, &params.asset_id).await?;
    Ok(Json(result))
}

pub async fn execute_rules_for_asset(
    State(state): State<Arc<AppState>>,
    Path((tenant_id, asset_id)): Path<(String, String)>,
) -> Result<impl IntoResponse> {
    let results = state.quality.execute_rules_for_asset(&tenant_id, &asset_id).await?;
    Ok(Json(results))
}

pub async fn get_check_results(
    State(state): State<Arc<AppState>>,
    Json(query): Json<CheckResultQuery>,
) -> Result<impl IntoResponse> {
    let results = state.quality.get_check_results(query).await?;
    Ok(Json(results))
}

pub async fn calculate_quality_score(
    State(state): State<Arc<AppState>>,
    Path((tenant_id, asset_id)): Path<(String, String)>,
) -> Result<impl IntoResponse> {
    let score = state.quality.calculate_score(&tenant_id, &asset_id).await?;
    Ok(Json(score))
}

pub async fn get_quality_score(
    State(state): State<Arc<AppState>>,
    Path((tenant_id, asset_id)): Path<(String, String)>,
) -> Result<impl IntoResponse> {
    let score = state.quality.get_score(&tenant_id, &asset_id).await?;
    Ok(Json(score))
}

#[derive(Debug, Deserialize)]
pub struct ScoreHistoryParams {
    #[serde(default = "default_history_days")]
    pub days: i32,
}

fn default_history_days() -> i32 {
    30
}

pub async fn get_score_history(
    State(state): State<Arc<AppState>>,
    Path((tenant_id, asset_id)): Path<(String, String)>,
    Query(params): Query<ScoreHistoryParams>,
) -> Result<impl IntoResponse> {
    let history = state.quality.get_score_history(&tenant_id, &asset_id, params.days).await?;
    Ok(Json(history))
}

pub async fn create_quality_issue(
    State(state): State<Arc<AppState>>,
    Json(issue): Json<QualityIssue>,
) -> Result<impl IntoResponse> {
    let id = state.quality.create_issue(issue).await?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "id": id }))))
}

pub async fn get_quality_issue(
    State(state): State<Arc<AppState>>,
    Path((tenant_id, issue_id)): Path<(String, String)>,
) -> Result<impl IntoResponse> {
    let issue = state.quality.get_issue(&tenant_id, &issue_id).await?;
    Ok(Json(issue))
}

pub async fn list_quality_issues(
    State(state): State<Arc<AppState>>,
    Json(query): Json<IssueQuery>,
) -> Result<impl IntoResponse> {
    let issues = state.quality.list_issues(query).await?;
    Ok(Json(issues))
}

#[derive(Debug, Deserialize)]
pub struct UpdateIssueStatusRequest {
    pub status: QualityIssueStatus,
}

pub async fn update_quality_issue_status(
    State(state): State<Arc<AppState>>,
    Path((tenant_id, issue_id)): Path<(String, String)>,
    Json(request): Json<UpdateIssueStatusRequest>,
) -> Result<impl IntoResponse> {
    state.quality.update_issue_status(&tenant_id, &issue_id, request.status).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Deserialize)]
pub struct ResolveIssueRequest {
    pub resolution: String,
}

pub async fn resolve_quality_issue(
    State(state): State<Arc<AppState>>,
    Path((tenant_id, issue_id)): Path<(String, String)>,
    Json(request): Json<ResolveIssueRequest>,
) -> Result<impl IntoResponse> {
    state.quality.resolve_issue(&tenant_id, &issue_id, &request.resolution).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn get_quality_dashboard(
    State(state): State<Arc<AppState>>,
    Path(tenant_id): Path<String>,
) -> Result<impl IntoResponse> {
    let dashboard = state.quality.get_quality_dashboard(&tenant_id).await?;
    Ok(Json(dashboard))
}

#[derive(Debug, Deserialize)]
pub struct QualityTrendParams {
    #[serde(default = "default_trend_days")]
    pub days: i32,
}

fn default_trend_days() -> i32 {
    7
}

pub async fn get_quality_trends(
    State(state): State<Arc<AppState>>,
    Path(tenant_id): Path<String>,
    Query(params): Query<QualityTrendParams>,
) -> Result<impl IntoResponse> {
    let trends = state.quality.get_quality_trends(&tenant_id, params.days).await?;
    Ok(Json(trends))
}
