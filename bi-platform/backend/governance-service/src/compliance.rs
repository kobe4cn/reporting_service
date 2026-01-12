//! # Compliance Service
//!
//! 合规管理服务，支持多种合规框架（GDPR、CCPA、HIPAA 等），
//! 提供自动化合规评估、控制验证和发现项管理。

use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::info;

use crate::config::ComplianceConfig;
use crate::error::{GovernanceError, Result};
use crate::models::{
    ComplianceAssessment, ComplianceControl, ComplianceFinding, ComplianceFramework,
    ComplianceRequirement, ComplianceStatus, ControlType, FindingSeverity, FindingStatus,
    FindingType, FrameworkType, RequirementPriority, RequirementResult,
};

/// 合规服务 trait
#[async_trait]
pub trait ComplianceService: Send + Sync {
    // 框架管理
    async fn create_framework(&self, framework: ComplianceFramework) -> Result<String>;
    async fn get_framework(&self, tenant_id: &str, framework_id: &str)
        -> Result<ComplianceFramework>;
    async fn list_frameworks(&self, tenant_id: &str) -> Result<Vec<ComplianceFramework>>;
    async fn update_framework(&self, framework: ComplianceFramework) -> Result<()>;
    async fn delete_framework(&self, tenant_id: &str, framework_id: &str) -> Result<()>;

    // 评估管理
    async fn run_assessment(&self, request: AssessmentRequest) -> Result<ComplianceAssessment>;
    async fn get_assessment(
        &self,
        tenant_id: &str,
        assessment_id: &str,
    ) -> Result<ComplianceAssessment>;
    async fn list_assessments(
        &self,
        tenant_id: &str,
        framework_id: Option<&str>,
    ) -> Result<Vec<ComplianceAssessment>>;

    // 发现项管理
    async fn create_finding(&self, finding: ComplianceFinding) -> Result<String>;
    async fn get_finding(&self, tenant_id: &str, finding_id: &str) -> Result<ComplianceFinding>;
    async fn list_findings(&self, query: FindingQuery) -> Result<Vec<ComplianceFinding>>;
    async fn update_finding_status(
        &self,
        tenant_id: &str,
        finding_id: &str,
        status: FindingStatus,
    ) -> Result<()>;
    async fn resolve_finding(
        &self,
        tenant_id: &str,
        finding_id: &str,
        resolution: &str,
    ) -> Result<()>;

    // 合规仪表板
    async fn get_compliance_dashboard(&self, tenant_id: &str) -> Result<ComplianceDashboard>;
    async fn get_compliance_trend(
        &self,
        tenant_id: &str,
        framework_id: &str,
        days: i32,
    ) -> Result<Vec<ComplianceTrendPoint>>;
}

/// 评估请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssessmentRequest {
    pub tenant_id: String,
    pub framework_id: String,
    pub assessor: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<AssessmentScope>,
}

/// 评估范围
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssessmentScope {
    pub asset_ids: Option<Vec<String>>,
    pub requirement_ids: Option<Vec<String>>,
    pub exclude_automated: bool,
}

/// 发现项查询
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FindingQuery {
    pub tenant_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub framework_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assessment_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<FindingStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub severity: Option<FindingSeverity>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overdue_only: Option<bool>,
}

/// 合规仪表板
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceDashboard {
    pub tenant_id: String,
    pub overall_score: f64,
    pub overall_status: ComplianceStatus,
    pub frameworks: Vec<FrameworkSummary>,
    pub open_findings: FindingSummary,
    pub recent_assessments: Vec<AssessmentSummary>,
    pub upcoming_due_dates: Vec<DueDateItem>,
    pub generated_at: DateTime<Utc>,
}

/// 框架摘要
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrameworkSummary {
    pub framework_id: String,
    pub framework_name: String,
    pub framework_type: FrameworkType,
    pub compliance_score: f64,
    pub status: ComplianceStatus,
    pub last_assessment: Option<DateTime<Utc>>,
    pub next_assessment: Option<DateTime<Utc>>,
}

/// 发现项摘要
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FindingSummary {
    pub total: i32,
    pub by_severity: HashMap<FindingSeverity, i32>,
    pub by_status: HashMap<FindingStatus, i32>,
    pub overdue: i32,
}

/// 评估摘要
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssessmentSummary {
    pub assessment_id: String,
    pub framework_name: String,
    pub score: f64,
    pub status: ComplianceStatus,
    pub assessment_date: DateTime<Utc>,
}

/// 截止日期项
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DueDateItem {
    pub finding_id: String,
    pub title: String,
    pub severity: FindingSeverity,
    pub due_date: DateTime<Utc>,
    pub days_remaining: i32,
}

/// 合规趋势点
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceTrendPoint {
    pub date: DateTime<Utc>,
    pub score: f64,
    pub status: ComplianceStatus,
    pub findings_count: i32,
}

/// 合规服务实现
pub struct ComplianceServiceImpl {
    config: ComplianceConfig,
    frameworks: Arc<RwLock<HashMap<String, Vec<ComplianceFramework>>>>,
    assessments: Arc<RwLock<HashMap<String, Vec<ComplianceAssessment>>>>,
    findings: Arc<RwLock<HashMap<String, Vec<ComplianceFinding>>>>,
}

impl ComplianceServiceImpl {
    pub fn new(config: ComplianceConfig) -> Self {
        Self {
            config,
            frameworks: Arc::new(RwLock::new(HashMap::new())),
            assessments: Arc::new(RwLock::new(HashMap::new())),
            findings: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// 创建预定义的合规框架
    pub fn create_gdpr_framework(tenant_id: &str) -> ComplianceFramework {
        ComplianceFramework {
            id: uuid::Uuid::new_v4().to_string(),
            name: "GDPR".to_string(),
            version: "2016/679".to_string(),
            description: Some(
                "General Data Protection Regulation - EU data protection and privacy law"
                    .to_string(),
            ),
            tenant_id: tenant_id.to_string(),
            framework_type: FrameworkType::Gdpr,
            requirements: vec![
                ComplianceRequirement {
                    id: uuid::Uuid::new_v4().to_string(),
                    framework_id: String::new(),
                    code: "GDPR-7".to_string(),
                    name: "Lawfulness of Processing".to_string(),
                    description: "Personal data shall be processed lawfully, fairly and transparently".to_string(),
                    category: "Data Processing Principles".to_string(),
                    controls: vec![
                        ComplianceControl {
                            id: uuid::Uuid::new_v4().to_string(),
                            name: "Consent Management".to_string(),
                            description: "Verify consent is obtained before processing".to_string(),
                            control_type: ControlType::Technical,
                            automated: true,
                            validation_query: Some("SELECT COUNT(*) FROM data_access WHERE consent_obtained = false".to_string()),
                        },
                    ],
                    priority: RequirementPriority::Critical,
                },
                ComplianceRequirement {
                    id: uuid::Uuid::new_v4().to_string(),
                    framework_id: String::new(),
                    code: "GDPR-17".to_string(),
                    name: "Right to Erasure".to_string(),
                    description: "Data subjects have the right to erasure ('right to be forgotten')".to_string(),
                    category: "Data Subject Rights".to_string(),
                    controls: vec![
                        ComplianceControl {
                            id: uuid::Uuid::new_v4().to_string(),
                            name: "Data Deletion Capability".to_string(),
                            description: "Verify ability to delete personal data on request".to_string(),
                            control_type: ControlType::Technical,
                            automated: true,
                            validation_query: None,
                        },
                    ],
                    priority: RequirementPriority::High,
                },
                ComplianceRequirement {
                    id: uuid::Uuid::new_v4().to_string(),
                    framework_id: String::new(),
                    code: "GDPR-32".to_string(),
                    name: "Security of Processing".to_string(),
                    description: "Implement appropriate technical and organizational measures to ensure security".to_string(),
                    category: "Security".to_string(),
                    controls: vec![
                        ComplianceControl {
                            id: uuid::Uuid::new_v4().to_string(),
                            name: "Encryption at Rest".to_string(),
                            description: "Verify personal data is encrypted at rest".to_string(),
                            control_type: ControlType::Technical,
                            automated: true,
                            validation_query: None,
                        },
                        ComplianceControl {
                            id: uuid::Uuid::new_v4().to_string(),
                            name: "Access Controls".to_string(),
                            description: "Verify access controls are in place".to_string(),
                            control_type: ControlType::Technical,
                            automated: true,
                            validation_query: None,
                        },
                    ],
                    priority: RequirementPriority::Critical,
                },
            ],
            enabled: true,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    /// 创建 CCPA 合规框架模板
    pub fn create_ccpa_framework(tenant_id: &str) -> ComplianceFramework {
        ComplianceFramework {
            id: uuid::Uuid::new_v4().to_string(),
            name: "CCPA".to_string(),
            version: "2020".to_string(),
            description: Some(
                "California Consumer Privacy Act - 加州消费者隐私法案".to_string(),
            ),
            tenant_id: tenant_id.to_string(),
            framework_type: FrameworkType::Ccpa,
            requirements: vec![
                ComplianceRequirement {
                    id: uuid::Uuid::new_v4().to_string(),
                    framework_id: String::new(),
                    code: "CCPA-1798.100".to_string(),
                    name: "知情权".to_string(),
                    description: "消费者有权知道企业收集的个人信息类别和用途".to_string(),
                    category: "消费者权利".to_string(),
                    controls: vec![
                        ComplianceControl {
                            id: uuid::Uuid::new_v4().to_string(),
                            name: "隐私通知".to_string(),
                            description: "验证隐私通知是否完整披露数据收集实践".to_string(),
                            control_type: ControlType::Administrative,
                            automated: false,
                            validation_query: None,
                        },
                        ComplianceControl {
                            id: uuid::Uuid::new_v4().to_string(),
                            name: "数据目录".to_string(),
                            description: "验证是否维护完整的个人信息目录".to_string(),
                            control_type: ControlType::Technical,
                            automated: true,
                            validation_query: Some("SELECT COUNT(*) FROM data_catalog WHERE classification = 'PII'".to_string()),
                        },
                    ],
                    priority: RequirementPriority::Critical,
                },
                ComplianceRequirement {
                    id: uuid::Uuid::new_v4().to_string(),
                    framework_id: String::new(),
                    code: "CCPA-1798.105".to_string(),
                    name: "删除权".to_string(),
                    description: "消费者有权要求企业删除其个人信息".to_string(),
                    category: "消费者权利".to_string(),
                    controls: vec![
                        ComplianceControl {
                            id: uuid::Uuid::new_v4().to_string(),
                            name: "删除机制".to_string(),
                            description: "验证是否具备处理删除请求的能力".to_string(),
                            control_type: ControlType::Technical,
                            automated: true,
                            validation_query: None,
                        },
                        ComplianceControl {
                            id: uuid::Uuid::new_v4().to_string(),
                            name: "删除验证".to_string(),
                            description: "验证删除请求是否在规定时间内完成".to_string(),
                            control_type: ControlType::Technical,
                            automated: true,
                            validation_query: None,
                        },
                    ],
                    priority: RequirementPriority::High,
                },
                ComplianceRequirement {
                    id: uuid::Uuid::new_v4().to_string(),
                    framework_id: String::new(),
                    code: "CCPA-1798.120".to_string(),
                    name: "数据可携权".to_string(),
                    description: "消费者有权获取其个人信息的可移植副本".to_string(),
                    category: "消费者权利".to_string(),
                    controls: vec![
                        ComplianceControl {
                            id: uuid::Uuid::new_v4().to_string(),
                            name: "数据导出".to_string(),
                            description: "验证是否能够以机器可读格式导出数据".to_string(),
                            control_type: ControlType::Technical,
                            automated: true,
                            validation_query: None,
                        },
                    ],
                    priority: RequirementPriority::High,
                },
                ComplianceRequirement {
                    id: uuid::Uuid::new_v4().to_string(),
                    framework_id: String::new(),
                    code: "CCPA-1798.135".to_string(),
                    name: "选择退出权".to_string(),
                    description: "消费者有权选择退出个人信息的出售".to_string(),
                    category: "消费者权利".to_string(),
                    controls: vec![
                        ComplianceControl {
                            id: uuid::Uuid::new_v4().to_string(),
                            name: "退出机制".to_string(),
                            description: "验证是否提供清晰的'不出售我的个人信息'链接".to_string(),
                            control_type: ControlType::Technical,
                            automated: false,
                            validation_query: None,
                        },
                    ],
                    priority: RequirementPriority::Critical,
                },
            ],
            enabled: true,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    /// 创建 HIPAA 合规框架模板
    pub fn create_hipaa_framework(tenant_id: &str) -> ComplianceFramework {
        ComplianceFramework {
            id: uuid::Uuid::new_v4().to_string(),
            name: "HIPAA".to_string(),
            version: "2013".to_string(),
            description: Some(
                "Health Insurance Portability and Accountability Act - 健康保险流通与责任法案".to_string(),
            ),
            tenant_id: tenant_id.to_string(),
            framework_type: FrameworkType::Hipaa,
            requirements: vec![
                ComplianceRequirement {
                    id: uuid::Uuid::new_v4().to_string(),
                    framework_id: String::new(),
                    code: "HIPAA-164.312(a)".to_string(),
                    name: "访问控制".to_string(),
                    description: "实施技术策略和程序，仅允许授权人员访问电子受保护健康信息(ePHI)".to_string(),
                    category: "技术保障".to_string(),
                    controls: vec![
                        ComplianceControl {
                            id: uuid::Uuid::new_v4().to_string(),
                            name: "唯一用户标识".to_string(),
                            description: "验证每个用户是否有唯一标识符".to_string(),
                            control_type: ControlType::Technical,
                            automated: true,
                            validation_query: Some("SELECT COUNT(DISTINCT user_id) = COUNT(*) FROM users".to_string()),
                        },
                        ComplianceControl {
                            id: uuid::Uuid::new_v4().to_string(),
                            name: "紧急访问程序".to_string(),
                            description: "验证是否存在紧急情况下获取 ePHI 的程序".to_string(),
                            control_type: ControlType::Administrative,
                            automated: false,
                            validation_query: None,
                        },
                        ComplianceControl {
                            id: uuid::Uuid::new_v4().to_string(),
                            name: "自动注销".to_string(),
                            description: "验证系统是否在一定时间不活动后自动注销".to_string(),
                            control_type: ControlType::Technical,
                            automated: true,
                            validation_query: None,
                        },
                    ],
                    priority: RequirementPriority::Critical,
                },
                ComplianceRequirement {
                    id: uuid::Uuid::new_v4().to_string(),
                    framework_id: String::new(),
                    code: "HIPAA-164.312(b)".to_string(),
                    name: "审计控制".to_string(),
                    description: "实施硬件、软件和/或程序机制，记录和检查包含或使用 ePHI 的信息系统中的活动".to_string(),
                    category: "技术保障".to_string(),
                    controls: vec![
                        ComplianceControl {
                            id: uuid::Uuid::new_v4().to_string(),
                            name: "审计日志".to_string(),
                            description: "验证是否记录所有对 ePHI 的访问".to_string(),
                            control_type: ControlType::Technical,
                            automated: true,
                            validation_query: Some("SELECT COUNT(*) FROM audit_logs WHERE resource_type = 'PHI' AND created_at > NOW() - INTERVAL '24 hours'".to_string()),
                        },
                        ComplianceControl {
                            id: uuid::Uuid::new_v4().to_string(),
                            name: "审计日志保留".to_string(),
                            description: "验证审计日志是否保留至少6年".to_string(),
                            control_type: ControlType::Technical,
                            automated: true,
                            validation_query: None,
                        },
                    ],
                    priority: RequirementPriority::Critical,
                },
                ComplianceRequirement {
                    id: uuid::Uuid::new_v4().to_string(),
                    framework_id: String::new(),
                    code: "HIPAA-164.312(c)".to_string(),
                    name: "完整性控制".to_string(),
                    description: "实施策略和程序保护 ePHI 不被不当更改或销毁".to_string(),
                    category: "技术保障".to_string(),
                    controls: vec![
                        ComplianceControl {
                            id: uuid::Uuid::new_v4().to_string(),
                            name: "数据完整性验证".to_string(),
                            description: "验证是否实施了确保数据完整性的机制".to_string(),
                            control_type: ControlType::Technical,
                            automated: true,
                            validation_query: None,
                        },
                    ],
                    priority: RequirementPriority::High,
                },
                ComplianceRequirement {
                    id: uuid::Uuid::new_v4().to_string(),
                    framework_id: String::new(),
                    code: "HIPAA-164.312(d)".to_string(),
                    name: "人员或实体认证".to_string(),
                    description: "实施验证寻求访问 ePHI 的人员或实体身份的程序".to_string(),
                    category: "技术保障".to_string(),
                    controls: vec![
                        ComplianceControl {
                            id: uuid::Uuid::new_v4().to_string(),
                            name: "多因素认证".to_string(),
                            description: "验证是否为访问 ePHI 实施了多因素认证".to_string(),
                            control_type: ControlType::Technical,
                            automated: true,
                            validation_query: None,
                        },
                    ],
                    priority: RequirementPriority::Critical,
                },
                ComplianceRequirement {
                    id: uuid::Uuid::new_v4().to_string(),
                    framework_id: String::new(),
                    code: "HIPAA-164.312(e)".to_string(),
                    name: "传输安全".to_string(),
                    description: "实施技术安全措施，防止通过电子通信网络传输的 ePHI 被未授权访问".to_string(),
                    category: "技术保障".to_string(),
                    controls: vec![
                        ComplianceControl {
                            id: uuid::Uuid::new_v4().to_string(),
                            name: "传输加密".to_string(),
                            description: "验证 ePHI 在传输时是否加密".to_string(),
                            control_type: ControlType::Technical,
                            automated: true,
                            validation_query: None,
                        },
                        ComplianceControl {
                            id: uuid::Uuid::new_v4().to_string(),
                            name: "完整性控制".to_string(),
                            description: "验证是否有机制确保传输过程中 ePHI 未被修改".to_string(),
                            control_type: ControlType::Technical,
                            automated: true,
                            validation_query: None,
                        },
                    ],
                    priority: RequirementPriority::Critical,
                },
                ComplianceRequirement {
                    id: uuid::Uuid::new_v4().to_string(),
                    framework_id: String::new(),
                    code: "HIPAA-164.308(a)(1)".to_string(),
                    name: "安全管理过程".to_string(),
                    description: "实施策略和程序以防止、检测、遏制和纠正安全违规".to_string(),
                    category: "管理保障".to_string(),
                    controls: vec![
                        ComplianceControl {
                            id: uuid::Uuid::new_v4().to_string(),
                            name: "风险分析".to_string(),
                            description: "验证是否进行了准确和彻底的潜在风险评估".to_string(),
                            control_type: ControlType::Administrative,
                            automated: false,
                            validation_query: None,
                        },
                        ComplianceControl {
                            id: uuid::Uuid::new_v4().to_string(),
                            name: "风险管理".to_string(),
                            description: "验证是否实施了将风险降至合理水平的安全措施".to_string(),
                            control_type: ControlType::Administrative,
                            automated: false,
                            validation_query: None,
                        },
                    ],
                    priority: RequirementPriority::Critical,
                },
            ],
            enabled: true,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    /// 创建 SOC 2 合规框架模板
    pub fn create_soc2_framework(tenant_id: &str) -> ComplianceFramework {
        ComplianceFramework {
            id: uuid::Uuid::new_v4().to_string(),
            name: "SOC 2".to_string(),
            version: "2017".to_string(),
            description: Some(
                "Service Organization Control 2 - 服务组织控制标准，专注于安全性、可用性、处理完整性、保密性和隐私".to_string(),
            ),
            tenant_id: tenant_id.to_string(),
            framework_type: FrameworkType::Soc2,
            requirements: vec![
                ComplianceRequirement {
                    id: uuid::Uuid::new_v4().to_string(),
                    framework_id: String::new(),
                    code: "CC6.1".to_string(),
                    name: "逻辑和物理访问控制".to_string(),
                    description: "实体实施逻辑访问安全软件、基础设施和架构，以保护信息资产免受安全事件侵害".to_string(),
                    category: "通用标准".to_string(),
                    controls: vec![
                        ComplianceControl {
                            id: uuid::Uuid::new_v4().to_string(),
                            name: "访问控制策略".to_string(),
                            description: "验证是否定义并实施了访问控制策略".to_string(),
                            control_type: ControlType::Technical,
                            automated: true,
                            validation_query: None,
                        },
                        ComplianceControl {
                            id: uuid::Uuid::new_v4().to_string(),
                            name: "权限分配".to_string(),
                            description: "验证访问权限是否基于最小权限原则分配".to_string(),
                            control_type: ControlType::Technical,
                            automated: true,
                            validation_query: None,
                        },
                    ],
                    priority: RequirementPriority::Critical,
                },
                ComplianceRequirement {
                    id: uuid::Uuid::new_v4().to_string(),
                    framework_id: String::new(),
                    code: "CC7.2".to_string(),
                    name: "安全事件管理".to_string(),
                    description: "实体监控系统组件和这些组件的操作，以发现表明恶意行为、自然灾害和影响实体达成其目标能力的错误的异常".to_string(),
                    category: "通用标准".to_string(),
                    controls: vec![
                        ComplianceControl {
                            id: uuid::Uuid::new_v4().to_string(),
                            name: "安全监控".to_string(),
                            description: "验证是否实施了持续的安全监控".to_string(),
                            control_type: ControlType::Technical,
                            automated: true,
                            validation_query: None,
                        },
                        ComplianceControl {
                            id: uuid::Uuid::new_v4().to_string(),
                            name: "异常检测".to_string(),
                            description: "验证是否具备异常行为检测能力".to_string(),
                            control_type: ControlType::Technical,
                            automated: true,
                            validation_query: None,
                        },
                    ],
                    priority: RequirementPriority::High,
                },
                ComplianceRequirement {
                    id: uuid::Uuid::new_v4().to_string(),
                    framework_id: String::new(),
                    code: "CC8.1".to_string(),
                    name: "变更管理".to_string(),
                    description: "实体授权、设计、开发或获取、配置、记录、测试、批准和实施对基础设施、数据、软件和程序的更改".to_string(),
                    category: "通用标准".to_string(),
                    controls: vec![
                        ComplianceControl {
                            id: uuid::Uuid::new_v4().to_string(),
                            name: "变更控制流程".to_string(),
                            description: "验证是否存在正式的变更控制流程".to_string(),
                            control_type: ControlType::Administrative,
                            automated: false,
                            validation_query: None,
                        },
                    ],
                    priority: RequirementPriority::High,
                },
            ],
            enabled: true,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    /// 获取所有可用的预定义框架模板
    pub fn get_available_frameworks() -> Vec<&'static str> {
        vec!["GDPR", "CCPA", "HIPAA", "SOC2"]
    }

    /// 根据名称创建框架
    pub fn create_framework_by_name(tenant_id: &str, name: &str) -> Option<ComplianceFramework> {
        match name.to_uppercase().as_str() {
            "GDPR" => Some(Self::create_gdpr_framework(tenant_id)),
            "CCPA" => Some(Self::create_ccpa_framework(tenant_id)),
            "HIPAA" => Some(Self::create_hipaa_framework(tenant_id)),
            "SOC2" => Some(Self::create_soc2_framework(tenant_id)),
            _ => None,
        }
    }

    /// 评估单个要求
    async fn evaluate_requirement(
        &self,
        requirement: &ComplianceRequirement,
        _scope: &Option<AssessmentScope>,
    ) -> RequirementResult {
        // 模拟控制验证
        let mut passed_controls = 0;
        let total_controls = requirement.controls.len();

        for control in &requirement.controls {
            // 在实际实现中，这里会执行 validation_query 或调用外部验证
            if control.automated {
                // 模拟 80% 通过率
                if rand_simple() > 0.2 {
                    passed_controls += 1;
                }
            } else {
                // 非自动化控制假设已通过
                passed_controls += 1;
            }
        }

        let score = if total_controls > 0 {
            (passed_controls as f64 / total_controls as f64) * 100.0
        } else {
            100.0
        };

        let status = if score >= 90.0 {
            ComplianceStatus::Compliant
        } else if score >= 70.0 {
            ComplianceStatus::PartiallyCompliant
        } else {
            ComplianceStatus::NonCompliant
        };

        RequirementResult {
            requirement_id: requirement.id.clone(),
            requirement_code: requirement.code.clone(),
            status,
            score,
            evidence: vec!["Automated control validation".to_string()],
            notes: None,
        }
    }

    /// 计算总体合规分数
    fn calculate_overall_score(results: &[RequirementResult]) -> (f64, ComplianceStatus) {
        if results.is_empty() {
            return (0.0, ComplianceStatus::NotAssessed);
        }

        let total_score: f64 = results.iter().map(|r| r.score).sum();
        let avg_score = total_score / results.len() as f64;

        let status = if avg_score >= 90.0 {
            ComplianceStatus::Compliant
        } else if avg_score >= 70.0 {
            ComplianceStatus::PartiallyCompliant
        } else {
            ComplianceStatus::NonCompliant
        };

        (avg_score, status)
    }

    /// 从评估结果生成发现项
    fn generate_findings(
        assessment_id: &str,
        results: &[RequirementResult],
    ) -> Vec<ComplianceFinding> {
        let mut findings = Vec::new();

        for result in results {
            if result.status != ComplianceStatus::Compliant {
                let severity = match result.score {
                    s if s < 50.0 => FindingSeverity::Critical,
                    s if s < 70.0 => FindingSeverity::High,
                    s if s < 90.0 => FindingSeverity::Medium,
                    _ => FindingSeverity::Low,
                };

                let finding = ComplianceFinding {
                    id: uuid::Uuid::new_v4().to_string(),
                    assessment_id: assessment_id.to_string(),
                    requirement_id: result.requirement_id.clone(),
                    finding_type: FindingType::Gap,
                    severity,
                    title: format!(
                        "Non-compliance with requirement {}",
                        result.requirement_code
                    ),
                    description: format!(
                        "Requirement {} scored {:.1}%, below the compliance threshold",
                        result.requirement_code, result.score
                    ),
                    affected_assets: vec![],
                    remediation: Some(
                        "Review and implement missing controls to achieve compliance".to_string(),
                    ),
                    due_date: Some(Utc::now() + Duration::days(30)),
                    status: FindingStatus::Open,
                    created_at: Utc::now(),
                    resolved_at: None,
                };

                findings.push(finding);
            }
        }

        findings
    }
}

/// 简单的伪随机数生成（用于模拟）
fn rand_simple() -> f64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_nanos();
    (nanos % 100) as f64 / 100.0
}

#[async_trait]
impl ComplianceService for ComplianceServiceImpl {
    async fn create_framework(&self, framework: ComplianceFramework) -> Result<String> {
        let mut storage = self.frameworks.write().await;
        let framework_id = framework.id.clone();

        storage
            .entry(framework.tenant_id.clone())
            .or_default()
            .push(framework);

        info!("Created compliance framework: {}", framework_id);
        Ok(framework_id)
    }

    async fn get_framework(
        &self,
        tenant_id: &str,
        framework_id: &str,
    ) -> Result<ComplianceFramework> {
        let storage = self.frameworks.read().await;

        storage
            .get(tenant_id)
            .and_then(|frameworks| frameworks.iter().find(|f| f.id == framework_id))
            .cloned()
            .ok_or_else(|| GovernanceError::FrameworkNotFound(framework_id.to_string()))
    }

    async fn list_frameworks(&self, tenant_id: &str) -> Result<Vec<ComplianceFramework>> {
        let storage = self.frameworks.read().await;
        Ok(storage.get(tenant_id).cloned().unwrap_or_default())
    }

    async fn update_framework(&self, framework: ComplianceFramework) -> Result<()> {
        let mut storage = self.frameworks.write().await;

        if let Some(frameworks) = storage.get_mut(&framework.tenant_id) {
            if let Some(existing) = frameworks.iter_mut().find(|f| f.id == framework.id) {
                *existing = framework;
                return Ok(());
            }
        }

        Err(GovernanceError::FrameworkNotFound(framework.id))
    }

    async fn delete_framework(&self, tenant_id: &str, framework_id: &str) -> Result<()> {
        let mut storage = self.frameworks.write().await;

        if let Some(frameworks) = storage.get_mut(tenant_id) {
            let original_len = frameworks.len();
            frameworks.retain(|f| f.id != framework_id);

            if frameworks.len() < original_len {
                return Ok(());
            }
        }

        Err(GovernanceError::FrameworkNotFound(framework_id.to_string()))
    }

    async fn run_assessment(&self, request: AssessmentRequest) -> Result<ComplianceAssessment> {
        let framework = self
            .get_framework(&request.tenant_id, &request.framework_id)
            .await?;

        let mut requirement_results = Vec::new();

        for requirement in &framework.requirements {
            let result = self.evaluate_requirement(requirement, &request.scope).await;
            requirement_results.push(result);
        }

        let (overall_score, status) = Self::calculate_overall_score(&requirement_results);

        let assessment_id = uuid::Uuid::new_v4().to_string();
        let findings = Self::generate_findings(&assessment_id, &requirement_results);

        let assessment = ComplianceAssessment {
            id: assessment_id.clone(),
            framework_id: request.framework_id,
            tenant_id: request.tenant_id.clone(),
            assessment_date: Utc::now(),
            overall_score,
            status,
            requirement_results,
            findings: findings.clone(),
            assessor: request.assessor,
            next_assessment_date: Some(
                Utc::now() + Duration::days(self.config.auto_assessment_interval_days as i64),
            ),
        };

        // 存储评估结果
        {
            let mut assessments = self.assessments.write().await;
            assessments
                .entry(request.tenant_id.clone())
                .or_default()
                .push(assessment.clone());
        }

        // 存储发现项
        {
            let mut findings_storage = self.findings.write().await;
            findings_storage
                .entry(request.tenant_id)
                .or_default()
                .extend(findings);
        }

        info!(
            "Completed compliance assessment {} with score {:.1}%",
            assessment_id, overall_score
        );
        Ok(assessment)
    }

    async fn get_assessment(
        &self,
        tenant_id: &str,
        assessment_id: &str,
    ) -> Result<ComplianceAssessment> {
        let storage = self.assessments.read().await;

        storage
            .get(tenant_id)
            .and_then(|assessments| assessments.iter().find(|a| a.id == assessment_id))
            .cloned()
            .ok_or_else(|| GovernanceError::AssessmentNotFound(assessment_id.to_string()))
    }

    async fn list_assessments(
        &self,
        tenant_id: &str,
        framework_id: Option<&str>,
    ) -> Result<Vec<ComplianceAssessment>> {
        let storage = self.assessments.read().await;

        let mut assessments = storage.get(tenant_id).cloned().unwrap_or_default();

        if let Some(fid) = framework_id {
            assessments.retain(|a| a.framework_id == fid);
        }

        assessments.sort_by(|a, b| b.assessment_date.cmp(&a.assessment_date));
        Ok(assessments)
    }

    async fn create_finding(&self, finding: ComplianceFinding) -> Result<String> {
        let mut storage = self.findings.write().await;
        let finding_id = finding.id.clone();
        let tenant_id = finding.assessment_id.clone(); // 使用 assessment_id 作为 key

        // 获取 assessment 的 tenant_id
        let assessments = self.assessments.read().await;
        let tenant = assessments
            .iter()
            .find(|(_, v)| v.iter().any(|a| a.id == finding.assessment_id))
            .map(|(k, _)| k.clone())
            .unwrap_or(tenant_id);

        drop(assessments);

        storage.entry(tenant).or_default().push(finding);

        info!("Created compliance finding: {}", finding_id);
        Ok(finding_id)
    }

    async fn get_finding(&self, tenant_id: &str, finding_id: &str) -> Result<ComplianceFinding> {
        let storage = self.findings.read().await;

        storage
            .get(tenant_id)
            .and_then(|findings| findings.iter().find(|f| f.id == finding_id))
            .cloned()
            .ok_or_else(|| GovernanceError::FindingNotFound(finding_id.to_string()))
    }

    async fn list_findings(&self, query: FindingQuery) -> Result<Vec<ComplianceFinding>> {
        let storage = self.findings.read().await;
        let mut findings = storage.get(&query.tenant_id).cloned().unwrap_or_default();

        if let Some(ref status) = query.status {
            findings.retain(|f| &f.status == status);
        }

        if let Some(ref severity) = query.severity {
            findings.retain(|f| &f.severity == severity);
        }

        if let Some(ref assessment_id) = query.assessment_id {
            findings.retain(|f| &f.assessment_id == assessment_id);
        }

        if query.overdue_only == Some(true) {
            let now = Utc::now();
            findings.retain(|f| {
                f.due_date.map(|d| d < now).unwrap_or(false)
                    && f.status != FindingStatus::Resolved
            });
        }

        findings.sort_by(|a, b| {
            let severity_order = |s: &FindingSeverity| match s {
                FindingSeverity::Critical => 0,
                FindingSeverity::High => 1,
                FindingSeverity::Medium => 2,
                FindingSeverity::Low => 3,
            };
            severity_order(&a.severity).cmp(&severity_order(&b.severity))
        });

        Ok(findings)
    }

    async fn update_finding_status(
        &self,
        tenant_id: &str,
        finding_id: &str,
        status: FindingStatus,
    ) -> Result<()> {
        let mut storage = self.findings.write().await;

        if let Some(findings) = storage.get_mut(tenant_id) {
            if let Some(finding) = findings.iter_mut().find(|f| f.id == finding_id) {
                finding.status = status;
                if status == FindingStatus::Resolved {
                    finding.resolved_at = Some(Utc::now());
                }
                return Ok(());
            }
        }

        Err(GovernanceError::FindingNotFound(finding_id.to_string()))
    }

    async fn resolve_finding(
        &self,
        tenant_id: &str,
        finding_id: &str,
        resolution: &str,
    ) -> Result<()> {
        let mut storage = self.findings.write().await;

        if let Some(findings) = storage.get_mut(tenant_id) {
            if let Some(finding) = findings.iter_mut().find(|f| f.id == finding_id) {
                finding.status = FindingStatus::Resolved;
                finding.resolved_at = Some(Utc::now());
                finding.remediation = Some(resolution.to_string());
                return Ok(());
            }
        }

        Err(GovernanceError::FindingNotFound(finding_id.to_string()))
    }

    async fn get_compliance_dashboard(&self, tenant_id: &str) -> Result<ComplianceDashboard> {
        let frameworks = self.list_frameworks(tenant_id).await?;
        let all_findings = self
            .list_findings(FindingQuery {
                tenant_id: tenant_id.to_string(),
                framework_id: None,
                assessment_id: None,
                status: None,
                severity: None,
                overdue_only: None,
            })
            .await?;

        let now = Utc::now();

        // 框架摘要
        let mut framework_summaries = Vec::new();
        let mut total_score = 0.0;

        for framework in &frameworks {
            let assessments = self
                .list_assessments(tenant_id, Some(&framework.id))
                .await?;

            let latest = assessments.first();
            let (score, status) = latest
                .map(|a| (a.overall_score, a.status))
                .unwrap_or((0.0, ComplianceStatus::NotAssessed));

            total_score += score;

            framework_summaries.push(FrameworkSummary {
                framework_id: framework.id.clone(),
                framework_name: framework.name.clone(),
                framework_type: framework.framework_type,
                compliance_score: score,
                status,
                last_assessment: latest.map(|a| a.assessment_date),
                next_assessment: latest.and_then(|a| a.next_assessment_date),
            });
        }

        // 总体分数
        let overall_score = if !frameworks.is_empty() {
            total_score / frameworks.len() as f64
        } else {
            0.0
        };

        let overall_status = if overall_score >= 90.0 {
            ComplianceStatus::Compliant
        } else if overall_score >= 70.0 {
            ComplianceStatus::PartiallyCompliant
        } else if overall_score > 0.0 {
            ComplianceStatus::NonCompliant
        } else {
            ComplianceStatus::NotAssessed
        };

        // 发现项摘要
        let mut by_severity: HashMap<FindingSeverity, i32> = HashMap::new();
        let mut by_status: HashMap<FindingStatus, i32> = HashMap::new();
        let mut overdue = 0;

        for finding in &all_findings {
            *by_severity.entry(finding.severity).or_default() += 1;
            *by_status.entry(finding.status).or_default() += 1;

            if finding.due_date.map(|d| d < now).unwrap_or(false)
                && finding.status != FindingStatus::Resolved
            {
                overdue += 1;
            }
        }

        let finding_summary = FindingSummary {
            total: all_findings.len() as i32,
            by_severity,
            by_status,
            overdue,
        };

        // 最近评估
        let assessments_storage = self.assessments.read().await;
        let mut recent_assessments: Vec<AssessmentSummary> = assessments_storage
            .get(tenant_id)
            .map(|assessments| {
                assessments
                    .iter()
                    .take(5)
                    .map(|a| {
                        let framework_name = frameworks
                            .iter()
                            .find(|f| f.id == a.framework_id)
                            .map(|f| f.name.clone())
                            .unwrap_or_else(|| "Unknown".to_string());

                        AssessmentSummary {
                            assessment_id: a.id.clone(),
                            framework_name,
                            score: a.overall_score,
                            status: a.status,
                            assessment_date: a.assessment_date,
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();

        recent_assessments.sort_by(|a, b| b.assessment_date.cmp(&a.assessment_date));

        // 即将到期的发现项
        let mut upcoming_due_dates: Vec<DueDateItem> = all_findings
            .iter()
            .filter(|f| {
                f.due_date.is_some()
                    && f.status != FindingStatus::Resolved
                    && f.due_date.unwrap() > now
            })
            .map(|f| {
                let due = f.due_date.unwrap();
                let days_remaining = (due - now).num_days() as i32;
                DueDateItem {
                    finding_id: f.id.clone(),
                    title: f.title.clone(),
                    severity: f.severity,
                    due_date: due,
                    days_remaining,
                }
            })
            .collect();

        upcoming_due_dates.sort_by(|a, b| a.days_remaining.cmp(&b.days_remaining));
        upcoming_due_dates.truncate(10);

        Ok(ComplianceDashboard {
            tenant_id: tenant_id.to_string(),
            overall_score,
            overall_status,
            frameworks: framework_summaries,
            open_findings: finding_summary,
            recent_assessments,
            upcoming_due_dates,
            generated_at: Utc::now(),
        })
    }

    async fn get_compliance_trend(
        &self,
        tenant_id: &str,
        framework_id: &str,
        days: i32,
    ) -> Result<Vec<ComplianceTrendPoint>> {
        let assessments = self
            .list_assessments(tenant_id, Some(framework_id))
            .await?;

        let cutoff = Utc::now() - Duration::days(days as i64);

        let trend: Vec<ComplianceTrendPoint> = assessments
            .into_iter()
            .filter(|a| a.assessment_date >= cutoff)
            .map(|a| ComplianceTrendPoint {
                date: a.assessment_date,
                score: a.overall_score,
                status: a.status,
                findings_count: a.findings.len() as i32,
            })
            .collect();

        Ok(trend)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_create_and_run_assessment() {
        let config = ComplianceConfig {
            assessment_retention_days: 730,
            auto_assessment_interval_days: 30,
            default_finding_due_days: 30,
            realtime_check_enabled: false,
        };

        let service = ComplianceServiceImpl::new(config);

        let framework = ComplianceServiceImpl::create_gdpr_framework("tenant_1");
        let framework_id = service.create_framework(framework).await.unwrap();

        let request = AssessmentRequest {
            tenant_id: "tenant_1".to_string(),
            framework_id,
            assessor: "system".to_string(),
            scope: None,
        };

        let assessment = service.run_assessment(request).await.unwrap();
        assert!(!assessment.requirement_results.is_empty());
    }

    #[tokio::test]
    async fn test_compliance_dashboard() {
        let config = ComplianceConfig {
            assessment_retention_days: 730,
            auto_assessment_interval_days: 30,
            default_finding_due_days: 30,
            realtime_check_enabled: false,
        };

        let service = ComplianceServiceImpl::new(config);

        let framework = ComplianceServiceImpl::create_gdpr_framework("tenant_1");
        service.create_framework(framework).await.unwrap();

        let dashboard = service.get_compliance_dashboard("tenant_1").await.unwrap();
        assert_eq!(dashboard.frameworks.len(), 1);
    }
}
