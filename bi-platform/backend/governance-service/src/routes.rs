//! # Routes Configuration
//!
//! Governance 服务的路由配置，组织所有 API 端点。

use axum::{
    routing::{get, post, put},
    Router,
};
use std::sync::Arc;

use crate::handlers::{self, AppState};

/// 创建应用路由
pub fn create_routes(state: Arc<AppState>) -> Router {
    Router::new()
        // Health
        .route("/health", get(handlers::health_check))
        // Catalog routes
        .nest("/api/v1/catalog", catalog_routes())
        // Lineage routes
        .nest("/api/v1/lineage", lineage_routes())
        // Policy routes
        .nest("/api/v1/policies", policy_routes())
        // Audit routes
        .nest("/api/v1/audit", audit_routes())
        // Compliance routes
        .nest("/api/v1/compliance", compliance_routes())
        // Retention routes
        .nest("/api/v1/retention", retention_routes())
        // Quality routes
        .nest("/api/v1/quality", quality_routes())
        .with_state(state)
}

/// 数据目录路由
fn catalog_routes() -> Router<Arc<AppState>> {
    Router::new()
        // Assets
        .route("/assets", post(handlers::create_asset))
        .route("/assets", get(handlers::list_assets))
        .route(
            "/assets/{tenant_id}/{asset_id}",
            get(handlers::get_asset)
                .put(handlers::update_asset)
                .delete(handlers::delete_asset),
        )
        // Classifications
        .route("/classifications", post(handlers::create_classification))
        .route(
            "/classifications/{tenant_id}",
            get(handlers::list_classifications),
        )
        // Glossary
        .route("/glossary", post(handlers::create_glossary_term))
        .route("/glossary/{tenant_id}", get(handlers::list_glossary_terms))
        .route(
            "/glossary/{tenant_id}/{term_id}",
            get(handlers::get_glossary_term),
        )
}

/// 数据血缘路由
fn lineage_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/upstream/{tenant_id}/{asset_id}",
            get(handlers::get_upstream_lineage),
        )
        .route(
            "/downstream/{tenant_id}/{asset_id}",
            get(handlers::get_downstream_lineage),
        )
        .route("/edges/{tenant_id}", post(handlers::add_lineage_edge))
        .route(
            "/impact/{tenant_id}/{asset_id}",
            get(handlers::get_impact_analysis),
        )
        .route("/trace", post(handlers::trace_lineage))
}

/// 访问策略路由
fn policy_routes() -> Router<Arc<AppState>> {
    Router::new()
        // Access Policies
        .route("/", post(handlers::create_policy))
        .route("/{tenant_id}", get(handlers::list_policies))
        .route(
            "/{tenant_id}/{policy_id}",
            get(handlers::get_policy)
                .put(handlers::update_policy)
                .delete(handlers::delete_policy),
        )
        // Masking Rules
        .route("/masking", post(handlers::create_masking_rule))
        .route("/masking/{tenant_id}", get(handlers::list_masking_rules))
        // Evaluation
        .route("/evaluate", post(handlers::evaluate_policy))
}

/// 审计路由
fn audit_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/events", post(handlers::log_audit_event))
        .route("/events/query", post(handlers::query_audit_events))
        .route(
            "/events/{tenant_id}/{event_id}",
            get(handlers::get_audit_event),
        )
        .route("/reports", post(handlers::generate_audit_report))
        .route(
            "/activity/{tenant_id}/{actor_id}",
            get(handlers::get_actor_activity),
        )
        .route("/anomalies/{tenant_id}", get(handlers::detect_anomalies))
}

/// 合规路由
fn compliance_routes() -> Router<Arc<AppState>> {
    Router::new()
        // Frameworks
        .route("/frameworks", post(handlers::create_framework))
        .route("/frameworks/{tenant_id}", get(handlers::list_frameworks))
        .route(
            "/frameworks/{tenant_id}/{framework_id}",
            get(handlers::get_framework),
        )
        // Assessments
        .route("/assessments", post(handlers::run_assessment))
        .route("/assessments/{tenant_id}", get(handlers::list_assessments))
        .route(
            "/assessments/{tenant_id}/{assessment_id}",
            get(handlers::get_assessment),
        )
        // Findings
        .route("/findings", post(handlers::create_finding))
        .route("/findings/query", post(handlers::list_findings))
        .route(
            "/findings/{tenant_id}/{finding_id}/status",
            put(handlers::update_finding_status),
        )
        // Dashboard
        .route("/dashboard/{tenant_id}", get(handlers::get_compliance_dashboard))
}

/// 数据保留路由
fn retention_routes() -> Router<Arc<AppState>> {
    Router::new()
        // Policies
        .route("/policies", post(handlers::create_retention_policy))
        .route("/policies/{tenant_id}", get(handlers::list_retention_policies))
        .route(
            "/policies/{tenant_id}/{policy_id}",
            get(handlers::get_retention_policy),
        )
        // Disposals
        .route("/disposals", post(handlers::schedule_disposal))
        .route("/disposals/query", post(handlers::list_disposals))
        .route(
            "/disposals/{tenant_id}/{disposal_id}/execute",
            post(handlers::execute_disposal),
        )
        // Stats
        .route("/stats/{tenant_id}", get(handlers::get_retention_stats))
        .route("/expiring/{tenant_id}", get(handlers::get_expiring_assets))
}

/// 数据质量路由
fn quality_routes() -> Router<Arc<AppState>> {
    use axum::routing::put;

    Router::new()
        // Rules
        .route("/rules", post(handlers::create_quality_rule))
        .route("/rules/{tenant_id}", get(handlers::list_quality_rules))
        .route(
            "/rules/{tenant_id}/{rule_id}",
            get(handlers::get_quality_rule)
                .put(handlers::update_quality_rule)
                .delete(handlers::delete_quality_rule),
        )
        .route(
            "/rules/{tenant_id}/{rule_id}/execute",
            post(handlers::execute_quality_rule),
        )
        // Execution
        .route(
            "/execute/{tenant_id}/{asset_id}",
            post(handlers::execute_rules_for_asset),
        )
        .route("/results/query", post(handlers::get_check_results))
        // Scores
        .route(
            "/scores/{tenant_id}/{asset_id}",
            get(handlers::get_quality_score),
        )
        .route(
            "/scores/{tenant_id}/{asset_id}/calculate",
            post(handlers::calculate_quality_score),
        )
        .route(
            "/scores/{tenant_id}/{asset_id}/history",
            get(handlers::get_score_history),
        )
        // Issues
        .route("/issues", post(handlers::create_quality_issue))
        .route("/issues/query", post(handlers::list_quality_issues))
        .route(
            "/issues/{tenant_id}/{issue_id}",
            get(handlers::get_quality_issue),
        )
        .route(
            "/issues/{tenant_id}/{issue_id}/status",
            put(handlers::update_quality_issue_status),
        )
        .route(
            "/issues/{tenant_id}/{issue_id}/resolve",
            post(handlers::resolve_quality_issue),
        )
        // Dashboard
        .route("/dashboard/{tenant_id}", get(handlers::get_quality_dashboard))
        .route("/trends/{tenant_id}", get(handlers::get_quality_trends))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_routes_structure() {
        // 验证路由函数可以被调用
        let _ = catalog_routes();
        let _ = lineage_routes();
        let _ = policy_routes();
        let _ = audit_routes();
        let _ = compliance_routes();
        let _ = retention_routes();
        let _ = quality_routes();
    }
}
