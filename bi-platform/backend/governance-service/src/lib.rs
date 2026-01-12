//! # InsightFlow Governance Service
//!
//! 企业级数据治理服务，提供完整的数据管理能力：
//!
//! ## 核心功能
//!
//! ### 数据目录 (Data Catalog)
//! - 元数据管理和资产发现
//! - 自动数据分类和标签
//! - 业务术语表管理
//!
//! ### 数据血缘 (Data Lineage)
//! - 端到端数据流追踪
//! - 影响分析
//! - 依赖关系可视化
//!
//! ### 访问策略 (Access Policy)
//! - 基于属性的访问控制 (ABAC)
//! - 动态数据掩码
//! - 行级/列级安全
//!
//! ### 审计日志 (Audit)
//! - 全面的操作审计
//! - 异常检测
//! - 合规报告
//!
//! ### 合规管理 (Compliance)
//! - 多框架支持 (GDPR, CCPA, HIPAA 等)
//! - 自动化合规评估
//! - 发现项跟踪
//!
//! ### 数据保留 (Retention)
//! - 保留策略管理
//! - 自动归档和删除
//! - 处置证明
//!
//! ### 数据质量 (Quality)
//! - 质量规则定义和执行
//! - 质量评分计算
//! - 问题追踪和管理
//!
//! ## 示例
//!
//! ```rust,ignore
//! use insightflow_governance_service::{
//!     catalog::CatalogServiceImpl,
//!     config::GovernanceConfig,
//! };
//!
//! let config = GovernanceConfig::from_env();
//! let catalog = CatalogServiceImpl::new(config.catalog);
//! ```

pub mod audit;
pub mod catalog;
pub mod compliance;
pub mod config;
pub mod error;
pub mod handlers;
pub mod lineage;
pub mod models;
pub mod policy;
pub mod quality;
pub mod retention;
pub mod routes;

pub use config::GovernanceConfig;
pub use error::{GovernanceError, Result};

use std::sync::Arc;
use tracing::info;

use audit::AuditServiceImpl;
use catalog::CatalogServiceImpl;
use compliance::ComplianceServiceImpl;
use handlers::AppState;
use lineage::LineageServiceImpl;
use policy::PolicyServiceImpl;
use quality::QualityServiceImpl;
use retention::RetentionServiceImpl;

/// 创建应用状态
pub fn create_app_state(config: &GovernanceConfig) -> Arc<AppState> {
    let catalog = Arc::new(CatalogServiceImpl::new(config.catalog.clone()));
    let lineage = Arc::new(LineageServiceImpl::new(config.lineage.clone()));
    let policy = Arc::new(PolicyServiceImpl::new(config.policy.clone()));
    let audit = Arc::new(AuditServiceImpl::new(config.audit.clone()));
    let compliance = Arc::new(ComplianceServiceImpl::new(config.compliance.clone()));
    let retention = Arc::new(RetentionServiceImpl::new());
    let quality = Arc::new(QualityServiceImpl::new());

    Arc::new(AppState {
        catalog,
        lineage,
        policy,
        audit,
        compliance,
        retention,
        quality,
    })
}

/// 创建应用路由器
pub fn create_app(config: &GovernanceConfig) -> axum::Router {
    let state = create_app_state(config);
    info!("Governance service initialized with all components");
    routes::create_routes(state)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_app_state() {
        let config = GovernanceConfig::default();
        let state = create_app_state(&config);
        assert!(Arc::strong_count(&state) >= 1);
    }

    #[test]
    fn test_create_app() {
        let config = GovernanceConfig::default();
        let _app = create_app(&config);
    }
}
