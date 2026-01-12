//! # Governance Service Models
//!
//! 数据治理服务的数据模型定义，包括数据目录、血缘、访问策略和合规性。

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ============================================================================
// Data Catalog
// ============================================================================

/// 数据资产类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssetType {
    Database,
    Schema,
    Table,
    View,
    Column,
    Report,
    Dashboard,
    Dataset,
    Pipeline,
    Model,
}

/// 数据资产
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataAsset {
    pub id: String,
    pub name: String,
    pub display_name: String,
    pub description: Option<String>,
    pub tenant_id: String,
    pub asset_type: AssetType,
    pub parent_id: Option<String>,
    pub datasource_id: Option<String>,
    pub schema_name: Option<String>,
    pub table_name: Option<String>,
    pub column_name: Option<String>,
    pub data_type: Option<String>,
    pub tags: Vec<String>,
    pub classifications: Vec<DataClassification>,
    pub owner: Option<String>,
    pub steward: Option<String>,
    pub metadata: HashMap<String, serde_json::Value>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub created_by: String,
}

/// 数据分类
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataClassification {
    pub id: String,
    pub name: String,
    pub category: ClassificationCategory,
    pub sensitivity_level: SensitivityLevel,
    pub description: Option<String>,
    pub rules: Vec<ClassificationRule>,
    pub created_at: DateTime<Utc>,
}

/// 分类类别
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClassificationCategory {
    Personal,
    Financial,
    Health,
    Legal,
    Intellectual,
    Operational,
    Custom,
}

/// 敏感级别
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SensitivityLevel {
    Public,
    Internal,
    Confidential,
    Restricted,
    TopSecret,
}

/// 分类规则
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassificationRule {
    pub rule_type: ClassificationRuleType,
    pub pattern: String,
    pub confidence_threshold: f64,
}

/// 分类规则类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClassificationRuleType {
    NamePattern,
    DataPattern,
    ColumnType,
    ValueRange,
    Custom,
}

/// 资产标签
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetTag {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub color: Option<String>,
    pub tenant_id: String,
    pub created_at: DateTime<Utc>,
}

/// 术语表条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlossaryTerm {
    pub id: String,
    pub name: String,
    pub definition: String,
    pub tenant_id: String,
    pub category: Option<String>,
    pub synonyms: Vec<String>,
    pub related_terms: Vec<String>,
    pub related_assets: Vec<String>,
    pub owner: Option<String>,
    pub status: TermStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 术语状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TermStatus {
    Draft,
    PendingApproval,
    Approved,
    Deprecated,
}

// ============================================================================
// Data Lineage
// ============================================================================

/// 血缘节点
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LineageNode {
    pub id: String,
    pub asset_id: String,
    pub asset_name: String,
    pub asset_type: AssetType,
    pub datasource_id: Option<String>,
    pub metadata: HashMap<String, serde_json::Value>,
}

/// 血缘边
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LineageEdge {
    pub id: String,
    pub source_id: String,
    pub target_id: String,
    pub edge_type: LineageEdgeType,
    pub transformation: Option<String>,
    pub confidence: f64,
    pub metadata: HashMap<String, serde_json::Value>,
    pub created_at: DateTime<Utc>,
}

/// 血缘边类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineageEdgeType {
    DirectCopy,
    Transformation,
    Aggregation,
    Join,
    Filter,
    Derivation,
    Reference,
}

/// 血缘图
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LineageGraph {
    pub root_asset_id: String,
    pub nodes: Vec<LineageNode>,
    pub edges: Vec<LineageEdge>,
    pub depth: i32,
    pub generated_at: DateTime<Utc>,
}

/// 影响分析结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImpactAnalysis {
    pub source_asset_id: String,
    pub affected_assets: Vec<AffectedAsset>,
    pub total_downstream: i32,
    pub by_type: HashMap<AssetType, i32>,
    pub by_sensitivity: HashMap<SensitivityLevel, i32>,
    pub analyzed_at: DateTime<Utc>,
}

/// 受影响的资产
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AffectedAsset {
    pub asset_id: String,
    pub asset_name: String,
    pub asset_type: AssetType,
    pub distance: i32,
    pub impact_type: ImpactType,
    pub sensitivity_level: Option<SensitivityLevel>,
}

/// 影响类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImpactType {
    Direct,
    Indirect,
    Potential,
}

// ============================================================================
// Access Control
// ============================================================================

/// 访问策略
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessPolicy {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub tenant_id: String,
    pub policy_type: PolicyType,
    pub priority: i32,
    pub conditions: Vec<PolicyCondition>,
    pub actions: Vec<PolicyAction>,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub created_by: String,
}

/// 策略类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PolicyType {
    Allow,
    Deny,
    Mask,
    RowFilter,
    ColumnFilter,
    Audit,
}

/// 策略条件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyCondition {
    pub condition_type: ConditionType,
    pub attribute: String,
    pub operator: ConditionOperator,
    pub values: Vec<String>,
}

/// 条件类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConditionType {
    User,
    Role,
    Group,
    Asset,
    Classification,
    Tag,
    Time,
    Location,
    Custom,
}

/// 条件操作符
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConditionOperator {
    Equals,
    NotEquals,
    Contains,
    NotContains,
    In,
    NotIn,
    StartsWith,
    EndsWith,
    Regex,
    GreaterThan,
    LessThan,
}

/// 策略动作
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyAction {
    pub action_type: ActionType,
    pub parameters: HashMap<String, serde_json::Value>,
}

/// 动作类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActionType {
    Allow,
    Deny,
    MaskFull,
    MaskPartial,
    MaskHash,
    FilterRows,
    FilterColumns,
    RequireApproval,
    LogAccess,
    Alert,
}

/// 数据掩码规则
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaskingRule {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub tenant_id: String,
    pub mask_type: MaskType,
    pub pattern: Option<String>,
    pub replacement: Option<String>,
    pub preserve_length: bool,
    pub preserve_format: bool,
    pub created_at: DateTime<Utc>,
}

/// 掩码类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MaskType {
    Full,
    Partial,
    Hash,
    Tokenize,
    Redact,
    Shuffle,
    Nullify,
    Custom,
}

// ============================================================================
// Compliance
// ============================================================================

/// 合规框架
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceFramework {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: Option<String>,
    pub tenant_id: String,
    pub framework_type: FrameworkType,
    pub requirements: Vec<ComplianceRequirement>,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 框架类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FrameworkType {
    Gdpr,
    Ccpa,
    Hipaa,
    Sox,
    Soc2,
    Pci,
    Iso27001,
    Custom,
}

/// 合规要求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceRequirement {
    pub id: String,
    pub framework_id: String,
    pub code: String,
    pub name: String,
    pub description: String,
    pub category: String,
    pub controls: Vec<ComplianceControl>,
    pub priority: RequirementPriority,
}

/// 要求优先级
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RequirementPriority {
    Critical,
    High,
    Medium,
    Low,
}

/// 合规控制
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceControl {
    pub id: String,
    pub name: String,
    pub description: String,
    pub control_type: ControlType,
    pub automated: bool,
    pub validation_query: Option<String>,
}

/// 控制类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ControlType {
    Technical,
    Administrative,
    Physical,
    Detective,
    Preventive,
    Corrective,
}

/// 合规评估
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceAssessment {
    pub id: String,
    pub framework_id: String,
    pub tenant_id: String,
    pub assessment_date: DateTime<Utc>,
    pub overall_score: f64,
    pub status: ComplianceStatus,
    pub requirement_results: Vec<RequirementResult>,
    pub findings: Vec<ComplianceFinding>,
    pub assessor: String,
    pub next_assessment_date: Option<DateTime<Utc>>,
}

/// 合规状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComplianceStatus {
    Compliant,
    PartiallyCompliant,
    NonCompliant,
    NotAssessed,
}

/// 要求评估结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequirementResult {
    pub requirement_id: String,
    pub requirement_code: String,
    pub status: ComplianceStatus,
    pub score: f64,
    pub evidence: Vec<String>,
    pub notes: Option<String>,
}

/// 合规发现
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceFinding {
    pub id: String,
    pub assessment_id: String,
    pub requirement_id: String,
    pub finding_type: FindingType,
    pub severity: FindingSeverity,
    pub title: String,
    pub description: String,
    pub affected_assets: Vec<String>,
    pub remediation: Option<String>,
    pub due_date: Option<DateTime<Utc>>,
    pub status: FindingStatus,
    pub created_at: DateTime<Utc>,
    pub resolved_at: Option<DateTime<Utc>>,
}

/// 发现类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingType {
    Gap,
    Violation,
    Risk,
    Observation,
}

/// 发现严重程度
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingSeverity {
    Critical,
    High,
    Medium,
    Low,
}

/// 发现状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingStatus {
    Open,
    InProgress,
    Resolved,
    Accepted,
    Deferred,
}

// ============================================================================
// Audit
// ============================================================================

/// 审计事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEvent {
    pub id: String,
    pub tenant_id: String,
    pub event_type: AuditEventType,
    pub action: String,
    pub actor_id: String,
    pub actor_type: ActorType,
    pub target_type: Option<String>,
    pub target_id: Option<String>,
    pub target_name: Option<String>,
    pub details: HashMap<String, serde_json::Value>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub status: EventStatus,
    pub error_message: Option<String>,
    pub timestamp: DateTime<Utc>,
}

/// 审计事件类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditEventType {
    DataAccess,
    DataModification,
    SchemaChange,
    PolicyChange,
    UserAction,
    SystemEvent,
    SecurityEvent,
    ComplianceEvent,
}

/// 操作者类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActorType {
    User,
    Service,
    System,
    Api,
}

/// 事件状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventStatus {
    Success,
    Failure,
    Denied,
    Pending,
}

/// 审计报告
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditReport {
    pub id: String,
    pub tenant_id: String,
    pub report_type: AuditReportType,
    pub period_start: DateTime<Utc>,
    pub period_end: DateTime<Utc>,
    pub total_events: i64,
    pub events_by_type: HashMap<AuditEventType, i64>,
    pub events_by_status: HashMap<EventStatus, i64>,
    pub top_actors: Vec<ActorSummary>,
    pub top_targets: Vec<TargetSummary>,
    pub generated_at: DateTime<Utc>,
}

/// 审计报告类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditReportType {
    Daily,
    Weekly,
    Monthly,
    Quarterly,
    Annual,
    Custom,
}

/// 操作者摘要
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActorSummary {
    pub actor_id: String,
    pub actor_type: ActorType,
    pub event_count: i64,
    pub last_activity: DateTime<Utc>,
}

/// 目标摘要
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TargetSummary {
    pub target_id: String,
    pub target_type: String,
    pub target_name: String,
    pub access_count: i64,
    pub last_accessed: DateTime<Utc>,
}

// ============================================================================
// Data Retention
// ============================================================================

/// 数据保留策略
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetentionPolicy {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub tenant_id: String,
    pub retention_period_days: i32,
    pub archive_after_days: Option<i32>,
    pub delete_after_days: Option<i32>,
    pub applicable_classifications: Vec<String>,
    pub applicable_asset_types: Vec<AssetType>,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 数据处置记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisposalRecord {
    pub id: String,
    pub tenant_id: String,
    pub policy_id: String,
    pub asset_id: String,
    pub asset_name: String,
    pub disposal_type: DisposalType,
    pub scheduled_date: DateTime<Utc>,
    pub executed_date: Option<DateTime<Utc>>,
    pub status: DisposalStatus,
    pub executor: Option<String>,
    pub verification: Option<String>,
}

/// 处置类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DisposalType {
    Archive,
    Delete,
    Anonymize,
    Transfer,
}

/// 处置状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DisposalStatus {
    Scheduled,
    InProgress,
    Completed,
    Failed,
    Cancelled,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_asset_type_serialization() {
        let asset_type = AssetType::Table;
        let json = serde_json::to_string(&asset_type).unwrap();
        assert_eq!(json, "\"table\"");
    }

    #[test]
    fn test_sensitivity_level_ordering() {
        assert!(SensitivityLevel::Public < SensitivityLevel::Internal);
        assert!(SensitivityLevel::Internal < SensitivityLevel::Confidential);
        assert!(SensitivityLevel::Confidential < SensitivityLevel::Restricted);
        assert!(SensitivityLevel::Restricted < SensitivityLevel::TopSecret);
    }

    #[test]
    fn test_policy_condition() {
        let condition = PolicyCondition {
            condition_type: ConditionType::Role,
            attribute: "role".to_string(),
            operator: ConditionOperator::Equals,
            values: vec!["admin".to_string()],
        };
        assert_eq!(condition.values.len(), 1);
    }
}
