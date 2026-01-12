//! # 数据质量管理
//!
//! 数据质量管理模块，提供质量规则定义、评分计算和问题追踪能力。
//!
//! ## 核心功能
//! - 质量规则：定义和管理数据质量检查规则
//! - 评分计算：基于规则执行结果计算质量评分
//! - 问题追踪：记录和追踪数据质量问题
//! - 趋势分析：监控质量变化趋势

use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::info;

use crate::error::{GovernanceError, Result};
use crate::models::AssetType;

// ============================================================================
// 质量规则相关类型
// ============================================================================

/// 数据质量规则
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualityRule {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub tenant_id: String,
    /// 规则类型：完整性、准确性、一致性等
    pub rule_type: QualityRuleType,
    /// 规则维度：用于分类评分
    pub dimension: QualityDimension,
    /// 适用的资产 ID 列表（为空时适用于所有资产）
    pub applicable_assets: Vec<String>,
    /// 适用的资产类型
    pub applicable_asset_types: Vec<AssetType>,
    /// 规则定义，例如 SQL 查询或校验表达式
    pub definition: RuleDefinition,
    /// 严重级别
    pub severity: QualitySeverity,
    /// 阈值配置
    pub threshold: QualityThreshold,
    /// 是否启用
    pub enabled: bool,
    /// 调度配置（cron 表达式或间隔）
    pub schedule: Option<String>,
    /// 标签，用于分组和过滤
    pub tags: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub created_by: String,
}

/// 质量规则类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QualityRuleType {
    /// 完整性检查：非空、必填字段
    Completeness,
    /// 准确性检查：数据格式、范围
    Accuracy,
    /// 一致性检查：跨表/跨系统一致性
    Consistency,
    /// 有效性检查：数据值是否符合业务规则
    Validity,
    /// 及时性检查：数据新鲜度
    Timeliness,
    /// 唯一性检查：主键、业务键唯一性
    Uniqueness,
    /// 引用完整性：外键关系
    ReferentialIntegrity,
    /// 自定义规则
    Custom,
}

/// 质量维度，用于分类计算加权评分
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QualityDimension {
    Completeness,
    Accuracy,
    Consistency,
    Validity,
    Timeliness,
    Uniqueness,
}

/// 规则定义
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RuleDefinition {
    /// SQL 查询规则：返回不符合规则的记录数
    SqlQuery { query: String },
    /// 空值检查：检查指定列的空值比例
    NullCheck { column: String },
    /// 唯一性检查：检查指定列的唯一性
    UniqueCheck { columns: Vec<String> },
    /// 范围检查：检查数值是否在指定范围内
    RangeCheck { column: String, min: Option<f64>, max: Option<f64> },
    /// 格式检查：使用正则表达式检查格式
    FormatCheck { column: String, pattern: String },
    /// 引用检查：检查外键引用完整性
    ReferenceCheck {
        source_column: String,
        target_table: String,
        target_column: String
    },
    /// 及时性检查：检查数据更新时间
    FreshnessCheck {
        timestamp_column: String,
        max_age_hours: i32
    },
    /// 自定义表达式
    Expression { expression: String },
}

/// 质量严重级别
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QualitySeverity {
    Critical,
    High,
    Medium,
    Low,
    Info,
}

/// 质量阈值配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualityThreshold {
    /// 通过阈值（百分比），高于此值视为通过
    pub pass_threshold: f64,
    /// 警告阈值（百分比），低于此值但高于失败阈值时发出警告
    pub warning_threshold: f64,
    /// 失败阈值（百分比），低于此值视为失败
    pub fail_threshold: f64,
}

impl Default for QualityThreshold {
    fn default() -> Self {
        Self {
            pass_threshold: 99.0,
            warning_threshold: 95.0,
            fail_threshold: 90.0,
        }
    }
}

// ============================================================================
// 质量检查执行结果
// ============================================================================

/// 质量检查执行结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualityCheckResult {
    pub id: String,
    pub rule_id: String,
    pub rule_name: String,
    pub tenant_id: String,
    pub asset_id: String,
    pub asset_name: String,
    /// 执行状态
    pub status: CheckStatus,
    /// 质量得分（0-100）
    pub score: f64,
    /// 检查的总记录数
    pub total_records: i64,
    /// 通过检查的记录数
    pub passed_records: i64,
    /// 未通过检查的记录数
    pub failed_records: i64,
    /// 详细信息
    pub details: Option<serde_json::Value>,
    /// 错误消息（如果执行失败）
    pub error_message: Option<String>,
    /// 执行开始时间
    pub started_at: DateTime<Utc>,
    /// 执行结束时间
    pub completed_at: DateTime<Utc>,
    /// 执行耗时（毫秒）
    pub duration_ms: i64,
}

/// 检查状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckStatus {
    /// 通过
    Passed,
    /// 警告
    Warning,
    /// 失败
    Failed,
    /// 错误（执行异常）
    Error,
    /// 跳过
    Skipped,
}

// ============================================================================
// 质量评分
// ============================================================================

/// 资产质量评分
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualityScore {
    pub asset_id: String,
    pub asset_name: String,
    pub tenant_id: String,
    /// 总体质量得分（0-100）
    pub overall_score: f64,
    /// 各维度得分
    pub dimension_scores: HashMap<QualityDimension, DimensionScore>,
    /// 规则执行摘要
    pub rule_summary: RuleSummary,
    /// 趋势（与上次相比）
    pub trend: ScoreTrend,
    /// 评分时间
    pub scored_at: DateTime<Utc>,
    /// 下次预定评估时间
    pub next_evaluation: Option<DateTime<Utc>>,
}

/// 维度得分
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DimensionScore {
    pub dimension: QualityDimension,
    pub score: f64,
    pub weight: f64,
    pub rules_count: i32,
    pub passed_count: i32,
    pub warning_count: i32,
    pub failed_count: i32,
}

/// 规则执行摘要
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleSummary {
    pub total_rules: i32,
    pub executed_rules: i32,
    pub passed_rules: i32,
    pub warning_rules: i32,
    pub failed_rules: i32,
    pub error_rules: i32,
    pub skipped_rules: i32,
}

/// 评分趋势
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScoreTrend {
    Improving,
    Stable,
    Declining,
    Unknown,
}

// ============================================================================
// 质量问题
// ============================================================================

/// 质量问题
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualityIssue {
    pub id: String,
    pub tenant_id: String,
    pub asset_id: String,
    pub asset_name: String,
    pub rule_id: String,
    pub rule_name: String,
    /// 问题类型
    pub issue_type: QualityIssueType,
    /// 严重程度
    pub severity: QualitySeverity,
    /// 问题标题
    pub title: String,
    /// 问题描述
    pub description: String,
    /// 影响范围（受影响的记录数）
    pub affected_records: i64,
    /// 问题状态
    pub status: QualityIssueStatus,
    /// 指派人
    pub assignee: Option<String>,
    /// 解决方案
    pub resolution: Option<String>,
    /// 根因分析
    pub root_cause: Option<String>,
    /// 截止日期
    pub due_date: Option<DateTime<Utc>>,
    /// 创建时间
    pub created_at: DateTime<Utc>,
    /// 更新时间
    pub updated_at: DateTime<Utc>,
    /// 解决时间
    pub resolved_at: Option<DateTime<Utc>>,
}

/// 质量问题类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QualityIssueType {
    /// 数据缺失
    MissingData,
    /// 数据重复
    DuplicateData,
    /// 格式错误
    InvalidFormat,
    /// 范围超出
    OutOfRange,
    /// 引用断裂
    BrokenReference,
    /// 数据过期
    StaleData,
    /// 一致性冲突
    InconsistentData,
    /// 其他
    Other,
}

/// 质量问题状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QualityIssueStatus {
    Open,
    InProgress,
    Resolved,
    Verified,
    Closed,
    WontFix,
    Deferred,
}

// ============================================================================
// 服务 Trait
// ============================================================================

/// 数据质量服务 trait
#[async_trait]
pub trait QualityService: Send + Sync {
    // 规则管理
    async fn create_rule(&self, rule: QualityRule) -> Result<String>;
    async fn get_rule(&self, tenant_id: &str, rule_id: &str) -> Result<QualityRule>;
    async fn list_rules(&self, tenant_id: &str) -> Result<Vec<QualityRule>>;
    async fn update_rule(&self, rule: QualityRule) -> Result<()>;
    async fn delete_rule(&self, tenant_id: &str, rule_id: &str) -> Result<()>;

    // 规则执行
    async fn execute_rule(&self, tenant_id: &str, rule_id: &str, asset_id: &str) -> Result<QualityCheckResult>;
    async fn execute_rules_for_asset(&self, tenant_id: &str, asset_id: &str) -> Result<Vec<QualityCheckResult>>;
    async fn get_check_results(&self, query: CheckResultQuery) -> Result<Vec<QualityCheckResult>>;

    // 质量评分
    async fn calculate_score(&self, tenant_id: &str, asset_id: &str) -> Result<QualityScore>;
    async fn get_score(&self, tenant_id: &str, asset_id: &str) -> Result<QualityScore>;
    async fn get_score_history(&self, tenant_id: &str, asset_id: &str, days: i32) -> Result<Vec<QualityScoreHistory>>;

    // 问题管理
    async fn create_issue(&self, issue: QualityIssue) -> Result<String>;
    async fn get_issue(&self, tenant_id: &str, issue_id: &str) -> Result<QualityIssue>;
    async fn list_issues(&self, query: IssueQuery) -> Result<Vec<QualityIssue>>;
    async fn update_issue_status(&self, tenant_id: &str, issue_id: &str, status: QualityIssueStatus) -> Result<()>;
    async fn resolve_issue(&self, tenant_id: &str, issue_id: &str, resolution: &str) -> Result<()>;

    // 统计和仪表板
    async fn get_quality_dashboard(&self, tenant_id: &str) -> Result<QualityDashboard>;
    async fn get_quality_trends(&self, tenant_id: &str, days: i32) -> Result<Vec<QualityTrendPoint>>;
}

/// 检查结果查询
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckResultQuery {
    pub tenant_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<CheckStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_time: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<DateTime<Utc>>,
    #[serde(default = "default_page")]
    pub page: i32,
    #[serde(default = "default_page_size")]
    pub page_size: i32,
}

fn default_page() -> i32 { 1 }
fn default_page_size() -> i32 { 50 }

/// 问题查询
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IssueQuery {
    pub tenant_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<QualityIssueStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub severity: Option<QualitySeverity>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assignee: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overdue_only: Option<bool>,
}

/// 质量评分历史
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualityScoreHistory {
    pub date: DateTime<Utc>,
    pub overall_score: f64,
    pub dimension_scores: HashMap<QualityDimension, f64>,
}

/// 质量仪表板
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualityDashboard {
    pub tenant_id: String,
    /// 总体质量得分
    pub overall_score: f64,
    /// 质量等级
    pub quality_grade: QualityGrade,
    /// 各维度得分汇总
    pub dimension_summary: Vec<DimensionSummary>,
    /// 资产质量排名（前 10 差的资产）
    pub worst_assets: Vec<AssetQualityRank>,
    /// 资产质量排名（前 10 好的资产）
    pub best_assets: Vec<AssetQualityRank>,
    /// 开放问题统计
    pub open_issues: IssueSummary,
    /// 规则执行统计
    pub rule_stats: RuleStats,
    /// 趋势（7 天）
    pub weekly_trend: Vec<QualityTrendPoint>,
    pub generated_at: DateTime<Utc>,
}

/// 质量等级
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QualityGrade {
    A,  // >= 95
    B,  // >= 85
    C,  // >= 75
    D,  // >= 65
    F,  // < 65
}

impl From<f64> for QualityGrade {
    fn from(score: f64) -> Self {
        match score {
            s if s >= 95.0 => QualityGrade::A,
            s if s >= 85.0 => QualityGrade::B,
            s if s >= 75.0 => QualityGrade::C,
            s if s >= 65.0 => QualityGrade::D,
            _ => QualityGrade::F,
        }
    }
}

/// 维度汇总
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DimensionSummary {
    pub dimension: QualityDimension,
    pub average_score: f64,
    pub assets_count: i32,
    pub rules_count: i32,
}

/// 资产质量排名
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetQualityRank {
    pub asset_id: String,
    pub asset_name: String,
    pub asset_type: AssetType,
    pub score: f64,
    pub grade: QualityGrade,
    pub trend: ScoreTrend,
}

/// 问题汇总
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IssueSummary {
    pub total: i32,
    pub by_severity: HashMap<QualitySeverity, i32>,
    pub by_status: HashMap<QualityIssueStatus, i32>,
    pub overdue: i32,
}

/// 规则统计
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleStats {
    pub total_rules: i32,
    pub active_rules: i32,
    pub executions_today: i32,
    pub pass_rate: f64,
}

/// 质量趋势点
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualityTrendPoint {
    pub date: DateTime<Utc>,
    pub score: f64,
    pub issues_count: i32,
    pub rules_executed: i32,
    pub pass_rate: f64,
}

// ============================================================================
// 服务实现
// ============================================================================

/// 质量服务实现
pub struct QualityServiceImpl {
    rules: Arc<RwLock<HashMap<String, Vec<QualityRule>>>>,
    results: Arc<RwLock<HashMap<String, Vec<QualityCheckResult>>>>,
    scores: Arc<RwLock<HashMap<String, HashMap<String, QualityScore>>>>,
    issues: Arc<RwLock<HashMap<String, Vec<QualityIssue>>>>,
    /// 维度权重配置
    dimension_weights: HashMap<QualityDimension, f64>,
}

impl QualityServiceImpl {
    pub fn new() -> Self {
        let mut dimension_weights = HashMap::new();
        // 配置各维度的默认权重，总和为 1.0
        dimension_weights.insert(QualityDimension::Completeness, 0.2);
        dimension_weights.insert(QualityDimension::Accuracy, 0.2);
        dimension_weights.insert(QualityDimension::Consistency, 0.15);
        dimension_weights.insert(QualityDimension::Validity, 0.2);
        dimension_weights.insert(QualityDimension::Timeliness, 0.15);
        dimension_weights.insert(QualityDimension::Uniqueness, 0.1);

        Self {
            rules: Arc::new(RwLock::new(HashMap::new())),
            results: Arc::new(RwLock::new(HashMap::new())),
            scores: Arc::new(RwLock::new(HashMap::new())),
            issues: Arc::new(RwLock::new(HashMap::new())),
            dimension_weights,
        }
    }

    /// 创建预定义的常用质量规则
    pub fn create_default_rules(tenant_id: &str) -> Vec<QualityRule> {
        let now = Utc::now();

        vec![
            QualityRule {
                id: uuid::Uuid::new_v4().to_string(),
                name: "主键唯一性检查".to_string(),
                description: Some("检查主键字段的唯一性，确保没有重复值".to_string()),
                tenant_id: tenant_id.to_string(),
                rule_type: QualityRuleType::Uniqueness,
                dimension: QualityDimension::Uniqueness,
                applicable_assets: vec![],
                applicable_asset_types: vec![AssetType::Table],
                definition: RuleDefinition::UniqueCheck {
                    columns: vec!["id".to_string()],
                },
                severity: QualitySeverity::Critical,
                threshold: QualityThreshold {
                    pass_threshold: 100.0,
                    warning_threshold: 99.9,
                    fail_threshold: 99.0,
                },
                enabled: true,
                schedule: Some("0 */4 * * *".to_string()),
                tags: vec!["uniqueness".to_string(), "primary-key".to_string()],
                created_at: now,
                updated_at: now,
                created_by: "system".to_string(),
            },
            QualityRule {
                id: uuid::Uuid::new_v4().to_string(),
                name: "必填字段非空检查".to_string(),
                description: Some("检查必填字段是否存在空值".to_string()),
                tenant_id: tenant_id.to_string(),
                rule_type: QualityRuleType::Completeness,
                dimension: QualityDimension::Completeness,
                applicable_assets: vec![],
                applicable_asset_types: vec![AssetType::Table, AssetType::Column],
                definition: RuleDefinition::NullCheck {
                    column: "name".to_string(),
                },
                severity: QualitySeverity::High,
                threshold: QualityThreshold::default(),
                enabled: true,
                schedule: Some("0 */6 * * *".to_string()),
                tags: vec!["completeness".to_string(), "required".to_string()],
                created_at: now,
                updated_at: now,
                created_by: "system".to_string(),
            },
            QualityRule {
                id: uuid::Uuid::new_v4().to_string(),
                name: "邮箱格式检查".to_string(),
                description: Some("检查邮箱字段是否符合标准格式".to_string()),
                tenant_id: tenant_id.to_string(),
                rule_type: QualityRuleType::Validity,
                dimension: QualityDimension::Validity,
                applicable_assets: vec![],
                applicable_asset_types: vec![AssetType::Column],
                definition: RuleDefinition::FormatCheck {
                    column: "email".to_string(),
                    pattern: r"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$".to_string(),
                },
                severity: QualitySeverity::Medium,
                threshold: QualityThreshold {
                    pass_threshold: 98.0,
                    warning_threshold: 95.0,
                    fail_threshold: 90.0,
                },
                enabled: true,
                schedule: Some("0 0 * * *".to_string()),
                tags: vec!["validity".to_string(), "format".to_string(), "email".to_string()],
                created_at: now,
                updated_at: now,
                created_by: "system".to_string(),
            },
            QualityRule {
                id: uuid::Uuid::new_v4().to_string(),
                name: "数据新鲜度检查".to_string(),
                description: Some("检查数据是否在指定时间内有更新".to_string()),
                tenant_id: tenant_id.to_string(),
                rule_type: QualityRuleType::Timeliness,
                dimension: QualityDimension::Timeliness,
                applicable_assets: vec![],
                applicable_asset_types: vec![AssetType::Table],
                definition: RuleDefinition::FreshnessCheck {
                    timestamp_column: "updated_at".to_string(),
                    max_age_hours: 24,
                },
                severity: QualitySeverity::Medium,
                threshold: QualityThreshold {
                    pass_threshold: 95.0,
                    warning_threshold: 80.0,
                    fail_threshold: 50.0,
                },
                enabled: true,
                schedule: Some("0 */2 * * *".to_string()),
                tags: vec!["timeliness".to_string(), "freshness".to_string()],
                created_at: now,
                updated_at: now,
                created_by: "system".to_string(),
            },
        ]
    }

    /// 模拟执行规则检查
    async fn simulate_rule_execution(
        &self,
        rule: &QualityRule,
        asset_id: &str,
        asset_name: &str,
    ) -> QualityCheckResult {
        let started_at = Utc::now();

        // 模拟执行延迟
        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;

        // 模拟检查结果
        // 实际实现中会根据 rule.definition 执行真正的数据检查
        let total_records = 10000_i64;
        let score = 95.0 + (rand_simple() * 5.0);
        let passed_records = (total_records as f64 * score / 100.0) as i64;
        let failed_records = total_records - passed_records;

        let status = if score >= rule.threshold.pass_threshold {
            CheckStatus::Passed
        } else if score >= rule.threshold.warning_threshold {
            CheckStatus::Warning
        } else {
            CheckStatus::Failed
        };

        let completed_at = Utc::now();
        let duration_ms = (completed_at - started_at).num_milliseconds();

        QualityCheckResult {
            id: uuid::Uuid::new_v4().to_string(),
            rule_id: rule.id.clone(),
            rule_name: rule.name.clone(),
            tenant_id: rule.tenant_id.clone(),
            asset_id: asset_id.to_string(),
            asset_name: asset_name.to_string(),
            status,
            score,
            total_records,
            passed_records,
            failed_records,
            details: Some(serde_json::json!({
                "dimension": rule.dimension,
                "rule_type": rule.rule_type,
            })),
            error_message: None,
            started_at,
            completed_at,
            duration_ms,
        }
    }

    /// 计算加权质量评分
    fn calculate_weighted_score(&self, dimension_scores: &HashMap<QualityDimension, DimensionScore>) -> f64 {
        let mut weighted_sum = 0.0;
        let mut total_weight = 0.0;

        for (dimension, score) in dimension_scores {
            let weight = self.dimension_weights.get(dimension).copied().unwrap_or(0.1);
            weighted_sum += score.score * weight;
            total_weight += weight;
        }

        if total_weight > 0.0 {
            weighted_sum / total_weight
        } else {
            0.0
        }
    }
}

impl Default for QualityServiceImpl {
    fn default() -> Self {
        Self::new()
    }
}

/// 简单的伪随机数生成
fn rand_simple() -> f64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_nanos();
    (nanos % 100) as f64 / 100.0
}

#[async_trait]
impl QualityService for QualityServiceImpl {
    async fn create_rule(&self, rule: QualityRule) -> Result<String> {
        let rule_id = rule.id.clone();
        let tenant_id = rule.tenant_id.clone();

        let mut storage = self.rules.write().await;
        storage.entry(tenant_id).or_default().push(rule);

        info!("Created quality rule: {}", rule_id);
        Ok(rule_id)
    }

    async fn get_rule(&self, tenant_id: &str, rule_id: &str) -> Result<QualityRule> {
        let storage = self.rules.read().await;

        storage
            .get(tenant_id)
            .and_then(|rules| rules.iter().find(|r| r.id == rule_id))
            .cloned()
            .ok_or_else(|| GovernanceError::ValidationError(format!("Quality rule not found: {}", rule_id)))
    }

    async fn list_rules(&self, tenant_id: &str) -> Result<Vec<QualityRule>> {
        let storage = self.rules.read().await;
        Ok(storage.get(tenant_id).cloned().unwrap_or_default())
    }

    async fn update_rule(&self, rule: QualityRule) -> Result<()> {
        let mut storage = self.rules.write().await;

        if let Some(rules) = storage.get_mut(&rule.tenant_id) {
            if let Some(existing) = rules.iter_mut().find(|r| r.id == rule.id) {
                *existing = rule;
                return Ok(());
            }
        }

        Err(GovernanceError::ValidationError(format!("Quality rule not found: {}", rule.id)))
    }

    async fn delete_rule(&self, tenant_id: &str, rule_id: &str) -> Result<()> {
        let mut storage = self.rules.write().await;

        if let Some(rules) = storage.get_mut(tenant_id) {
            let original_len = rules.len();
            rules.retain(|r| r.id != rule_id);

            if rules.len() < original_len {
                return Ok(());
            }
        }

        Err(GovernanceError::ValidationError(format!("Quality rule not found: {}", rule_id)))
    }

    async fn execute_rule(&self, tenant_id: &str, rule_id: &str, asset_id: &str) -> Result<QualityCheckResult> {
        let rule = self.get_rule(tenant_id, rule_id).await?;

        let result = self.simulate_rule_execution(&rule, asset_id, asset_id).await;

        // 存储结果
        {
            let mut storage = self.results.write().await;
            storage.entry(tenant_id.to_string()).or_default().push(result.clone());
        }

        // 如果检查失败，自动创建质量问题
        if result.status == CheckStatus::Failed {
            let issue = QualityIssue {
                id: uuid::Uuid::new_v4().to_string(),
                tenant_id: tenant_id.to_string(),
                asset_id: asset_id.to_string(),
                asset_name: asset_id.to_string(),
                rule_id: rule_id.to_string(),
                rule_name: rule.name.clone(),
                issue_type: QualityIssueType::Other,
                severity: rule.severity,
                title: format!("质量检查失败: {}", rule.name),
                description: format!(
                    "规则 '{}' 检查失败，得分 {:.1}%，低于阈值 {:.1}%",
                    rule.name, result.score, rule.threshold.fail_threshold
                ),
                affected_records: result.failed_records,
                status: QualityIssueStatus::Open,
                assignee: None,
                resolution: None,
                root_cause: None,
                due_date: Some(Utc::now() + Duration::days(7)),
                created_at: Utc::now(),
                updated_at: Utc::now(),
                resolved_at: None,
            };

            let mut issues = self.issues.write().await;
            issues.entry(tenant_id.to_string()).or_default().push(issue);
        }

        info!("Executed quality rule {} for asset {}, score: {:.1}%", rule_id, asset_id, result.score);
        Ok(result)
    }

    async fn execute_rules_for_asset(&self, tenant_id: &str, asset_id: &str) -> Result<Vec<QualityCheckResult>> {
        let rules = self.list_rules(tenant_id).await?;
        let mut results = Vec::new();

        for rule in rules {
            if rule.enabled {
                let result = self.execute_rule(tenant_id, &rule.id, asset_id).await?;
                results.push(result);
            }
        }

        Ok(results)
    }

    async fn get_check_results(&self, query: CheckResultQuery) -> Result<Vec<QualityCheckResult>> {
        let storage = self.results.read().await;
        let mut results = storage.get(&query.tenant_id).cloned().unwrap_or_default();

        if let Some(ref asset_id) = query.asset_id {
            results.retain(|r| &r.asset_id == asset_id);
        }

        if let Some(ref rule_id) = query.rule_id {
            results.retain(|r| &r.rule_id == rule_id);
        }

        if let Some(ref status) = query.status {
            results.retain(|r| &r.status == status);
        }

        if let Some(start) = query.start_time {
            results.retain(|r| r.started_at >= start);
        }

        if let Some(end) = query.end_time {
            results.retain(|r| r.started_at <= end);
        }

        results.sort_by(|a, b| b.started_at.cmp(&a.started_at));

        let start = ((query.page - 1) * query.page_size) as usize;
        let results: Vec<_> = results.into_iter().skip(start).take(query.page_size as usize).collect();

        Ok(results)
    }

    async fn calculate_score(&self, tenant_id: &str, asset_id: &str) -> Result<QualityScore> {
        let results = self.get_check_results(CheckResultQuery {
            tenant_id: tenant_id.to_string(),
            asset_id: Some(asset_id.to_string()),
            rule_id: None,
            status: None,
            start_time: Some(Utc::now() - Duration::hours(24)),
            end_time: None,
            page: 1,
            page_size: 1000,
        }).await?;

        // 按维度分组计算得分
        let mut dimension_scores: HashMap<QualityDimension, DimensionScore> = HashMap::new();
        let mut rule_summary = RuleSummary {
            total_rules: 0,
            executed_rules: results.len() as i32,
            passed_rules: 0,
            warning_rules: 0,
            failed_rules: 0,
            error_rules: 0,
            skipped_rules: 0,
        };

        for result in &results {
            // 从详情中提取维度信息
            let dimension = result.details
                .as_ref()
                .and_then(|d| d.get("dimension"))
                .and_then(|v| serde_json::from_value::<QualityDimension>(v.clone()).ok())
                .unwrap_or(QualityDimension::Accuracy);

            let entry = dimension_scores.entry(dimension).or_insert(DimensionScore {
                dimension,
                score: 0.0,
                weight: self.dimension_weights.get(&dimension).copied().unwrap_or(0.1),
                rules_count: 0,
                passed_count: 0,
                warning_count: 0,
                failed_count: 0,
            });

            entry.rules_count += 1;
            entry.score = (entry.score * (entry.rules_count - 1) as f64 + result.score) / entry.rules_count as f64;

            match result.status {
                CheckStatus::Passed => {
                    entry.passed_count += 1;
                    rule_summary.passed_rules += 1;
                }
                CheckStatus::Warning => {
                    entry.warning_count += 1;
                    rule_summary.warning_rules += 1;
                }
                CheckStatus::Failed => {
                    entry.failed_count += 1;
                    rule_summary.failed_rules += 1;
                }
                CheckStatus::Error => rule_summary.error_rules += 1,
                CheckStatus::Skipped => rule_summary.skipped_rules += 1,
            }
        }

        let overall_score = self.calculate_weighted_score(&dimension_scores);

        // 获取上次得分以计算趋势
        let previous_score = {
            let scores = self.scores.read().await;
            scores.get(tenant_id)
                .and_then(|s| s.get(asset_id))
                .map(|s| s.overall_score)
        };

        let trend = match previous_score {
            Some(prev) if overall_score > prev + 1.0 => ScoreTrend::Improving,
            Some(prev) if overall_score < prev - 1.0 => ScoreTrend::Declining,
            Some(_) => ScoreTrend::Stable,
            None => ScoreTrend::Unknown,
        };

        let score = QualityScore {
            asset_id: asset_id.to_string(),
            asset_name: asset_id.to_string(),
            tenant_id: tenant_id.to_string(),
            overall_score,
            dimension_scores,
            rule_summary,
            trend,
            scored_at: Utc::now(),
            next_evaluation: Some(Utc::now() + Duration::hours(6)),
        };

        // 存储得分
        {
            let mut scores = self.scores.write().await;
            scores.entry(tenant_id.to_string())
                .or_default()
                .insert(asset_id.to_string(), score.clone());
        }

        Ok(score)
    }

    async fn get_score(&self, tenant_id: &str, asset_id: &str) -> Result<QualityScore> {
        let scores = self.scores.read().await;

        scores
            .get(tenant_id)
            .and_then(|s| s.get(asset_id))
            .cloned()
            .ok_or_else(|| GovernanceError::ValidationError(format!("Quality score not found for asset: {}", asset_id)))
    }

    async fn get_score_history(&self, _tenant_id: &str, _asset_id: &str, days: i32) -> Result<Vec<QualityScoreHistory>> {
        // 简化实现：返回模拟的历史数据
        // 实际实现中应从数据库获取历史评分
        let mut history = Vec::new();
        let now = Utc::now();

        for i in 0..days {
            let date = now - Duration::days(i as i64);
            let base_score = 90.0 + rand_simple() * 8.0;

            let mut dimension_scores = HashMap::new();
            dimension_scores.insert(QualityDimension::Completeness, base_score + rand_simple() * 5.0);
            dimension_scores.insert(QualityDimension::Accuracy, base_score + rand_simple() * 5.0);
            dimension_scores.insert(QualityDimension::Consistency, base_score + rand_simple() * 5.0);

            history.push(QualityScoreHistory {
                date,
                overall_score: base_score,
                dimension_scores,
            });
        }

        history.reverse();
        Ok(history)
    }

    async fn create_issue(&self, issue: QualityIssue) -> Result<String> {
        let issue_id = issue.id.clone();
        let tenant_id = issue.tenant_id.clone();

        let mut storage = self.issues.write().await;
        storage.entry(tenant_id).or_default().push(issue);

        info!("Created quality issue: {}", issue_id);
        Ok(issue_id)
    }

    async fn get_issue(&self, tenant_id: &str, issue_id: &str) -> Result<QualityIssue> {
        let storage = self.issues.read().await;

        storage
            .get(tenant_id)
            .and_then(|issues| issues.iter().find(|i| i.id == issue_id))
            .cloned()
            .ok_or_else(|| GovernanceError::ValidationError(format!("Quality issue not found: {}", issue_id)))
    }

    async fn list_issues(&self, query: IssueQuery) -> Result<Vec<QualityIssue>> {
        let storage = self.issues.read().await;
        let mut issues = storage.get(&query.tenant_id).cloned().unwrap_or_default();

        if let Some(ref asset_id) = query.asset_id {
            issues.retain(|i| &i.asset_id == asset_id);
        }

        if let Some(ref status) = query.status {
            issues.retain(|i| &i.status == status);
        }

        if let Some(ref severity) = query.severity {
            issues.retain(|i| &i.severity == severity);
        }

        if let Some(ref assignee) = query.assignee {
            issues.retain(|i| i.assignee.as_ref() == Some(assignee));
        }

        if query.overdue_only == Some(true) {
            let now = Utc::now();
            issues.retain(|i| {
                i.due_date.map(|d| d < now).unwrap_or(false)
                    && i.status != QualityIssueStatus::Resolved
                    && i.status != QualityIssueStatus::Closed
            });
        }

        // 按严重程度和创建时间排序
        issues.sort_by(|a, b| {
            a.severity.cmp(&b.severity)
                .then_with(|| b.created_at.cmp(&a.created_at))
        });

        Ok(issues)
    }

    async fn update_issue_status(&self, tenant_id: &str, issue_id: &str, status: QualityIssueStatus) -> Result<()> {
        let mut storage = self.issues.write().await;

        if let Some(issues) = storage.get_mut(tenant_id) {
            if let Some(issue) = issues.iter_mut().find(|i| i.id == issue_id) {
                issue.status = status;
                issue.updated_at = Utc::now();

                if status == QualityIssueStatus::Resolved || status == QualityIssueStatus::Closed {
                    issue.resolved_at = Some(Utc::now());
                }

                return Ok(());
            }
        }

        Err(GovernanceError::ValidationError(format!("Quality issue not found: {}", issue_id)))
    }

    async fn resolve_issue(&self, tenant_id: &str, issue_id: &str, resolution: &str) -> Result<()> {
        let mut storage = self.issues.write().await;

        if let Some(issues) = storage.get_mut(tenant_id) {
            if let Some(issue) = issues.iter_mut().find(|i| i.id == issue_id) {
                issue.status = QualityIssueStatus::Resolved;
                issue.resolution = Some(resolution.to_string());
                issue.updated_at = Utc::now();
                issue.resolved_at = Some(Utc::now());
                return Ok(());
            }
        }

        Err(GovernanceError::ValidationError(format!("Quality issue not found: {}", issue_id)))
    }

    async fn get_quality_dashboard(&self, tenant_id: &str) -> Result<QualityDashboard> {
        let rules = self.list_rules(tenant_id).await?;
        let issues = self.list_issues(IssueQuery {
            tenant_id: tenant_id.to_string(),
            asset_id: None,
            status: None,
            severity: None,
            assignee: None,
            overdue_only: None,
        }).await?;

        let scores = self.scores.read().await;
        let tenant_scores = scores.get(tenant_id).cloned().unwrap_or_default();

        // 计算总体得分
        let overall_score = if !tenant_scores.is_empty() {
            tenant_scores.values().map(|s| s.overall_score).sum::<f64>() / tenant_scores.len() as f64
        } else {
            0.0
        };

        let quality_grade = QualityGrade::from(overall_score);

        // 维度汇总
        let mut dimension_summary: HashMap<QualityDimension, (f64, i32, i32)> = HashMap::new();
        for score in tenant_scores.values() {
            for (dim, dim_score) in &score.dimension_scores {
                let entry = dimension_summary.entry(*dim).or_insert((0.0, 0, 0));
                entry.0 += dim_score.score;
                entry.1 += 1;
                entry.2 += dim_score.rules_count;
            }
        }

        let dimension_summary: Vec<DimensionSummary> = dimension_summary
            .into_iter()
            .map(|(dim, (total_score, count, rules))| DimensionSummary {
                dimension: dim,
                average_score: if count > 0 { total_score / count as f64 } else { 0.0 },
                assets_count: count,
                rules_count: rules,
            })
            .collect();

        // 资产排名
        let mut asset_ranks: Vec<AssetQualityRank> = tenant_scores
            .values()
            .map(|s| AssetQualityRank {
                asset_id: s.asset_id.clone(),
                asset_name: s.asset_name.clone(),
                asset_type: AssetType::Table,
                score: s.overall_score,
                grade: QualityGrade::from(s.overall_score),
                trend: s.trend,
            })
            .collect();

        asset_ranks.sort_by(|a, b| a.score.partial_cmp(&b.score).unwrap_or(std::cmp::Ordering::Equal));
        let worst_assets: Vec<_> = asset_ranks.iter().take(10).cloned().collect();

        asset_ranks.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
        let best_assets: Vec<_> = asset_ranks.iter().take(10).cloned().collect();

        // 问题统计
        let now = Utc::now();
        let mut by_severity: HashMap<QualitySeverity, i32> = HashMap::new();
        let mut by_status: HashMap<QualityIssueStatus, i32> = HashMap::new();
        let mut overdue = 0;

        for issue in &issues {
            *by_severity.entry(issue.severity).or_default() += 1;
            *by_status.entry(issue.status).or_default() += 1;

            if issue.due_date.map(|d| d < now).unwrap_or(false)
                && issue.status != QualityIssueStatus::Resolved
                && issue.status != QualityIssueStatus::Closed
            {
                overdue += 1;
            }
        }

        let open_issues = IssueSummary {
            total: issues.len() as i32,
            by_severity,
            by_status,
            overdue,
        };

        // 规则统计
        let active_rules = rules.iter().filter(|r| r.enabled).count() as i32;
        let results = self.results.read().await;
        let today_start = Utc::now().date_naive().and_hms_opt(0, 0, 0).unwrap();
        let executions_today = results
            .get(tenant_id)
            .map(|r| r.iter().filter(|res| res.started_at >= Utc::now().date_naive().and_hms_opt(0, 0, 0).unwrap().and_utc()).count())
            .unwrap_or(0) as i32;

        let all_results = results.get(tenant_id).cloned().unwrap_or_default();
        let pass_rate = if !all_results.is_empty() {
            all_results.iter().filter(|r| r.status == CheckStatus::Passed).count() as f64
                / all_results.len() as f64
                * 100.0
        } else {
            0.0
        };

        let rule_stats = RuleStats {
            total_rules: rules.len() as i32,
            active_rules,
            executions_today,
            pass_rate,
        };

        // 周趋势
        let weekly_trend = self.get_quality_trends(tenant_id, 7).await?;

        Ok(QualityDashboard {
            tenant_id: tenant_id.to_string(),
            overall_score,
            quality_grade,
            dimension_summary,
            worst_assets,
            best_assets,
            open_issues,
            rule_stats,
            weekly_trend,
            generated_at: Utc::now(),
        })
    }

    async fn get_quality_trends(&self, tenant_id: &str, days: i32) -> Result<Vec<QualityTrendPoint>> {
        // 简化实现：返回模拟的趋势数据
        let mut trends = Vec::new();
        let now = Utc::now();

        for i in 0..days {
            let date = now - Duration::days((days - 1 - i) as i64);
            trends.push(QualityTrendPoint {
                date,
                score: 90.0 + rand_simple() * 8.0,
                issues_count: (rand_simple() * 10.0) as i32,
                rules_executed: 20 + (rand_simple() * 10.0) as i32,
                pass_rate: 85.0 + rand_simple() * 12.0,
            });
        }

        Ok(trends)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_create_and_list_rules() {
        let service = QualityServiceImpl::new();

        let rules = QualityServiceImpl::create_default_rules("tenant_1");
        for rule in rules {
            service.create_rule(rule).await.unwrap();
        }

        let result = service.list_rules("tenant_1").await.unwrap();
        assert_eq!(result.len(), 4);
    }

    #[tokio::test]
    async fn test_execute_rule() {
        let service = QualityServiceImpl::new();

        let rule = QualityRule {
            id: "rule_1".to_string(),
            name: "Test Rule".to_string(),
            description: None,
            tenant_id: "tenant_1".to_string(),
            rule_type: QualityRuleType::Completeness,
            dimension: QualityDimension::Completeness,
            applicable_assets: vec![],
            applicable_asset_types: vec![AssetType::Table],
            definition: RuleDefinition::NullCheck { column: "name".to_string() },
            severity: QualitySeverity::Medium,
            threshold: QualityThreshold::default(),
            enabled: true,
            schedule: None,
            tags: vec![],
            created_at: Utc::now(),
            updated_at: Utc::now(),
            created_by: "test".to_string(),
        };

        service.create_rule(rule).await.unwrap();

        let result = service.execute_rule("tenant_1", "rule_1", "asset_1").await.unwrap();
        assert!(result.score > 0.0);
    }

    #[tokio::test]
    async fn test_quality_dashboard() {
        let service = QualityServiceImpl::new();

        let rules = QualityServiceImpl::create_default_rules("tenant_1");
        for rule in rules {
            service.create_rule(rule).await.unwrap();
        }

        let dashboard = service.get_quality_dashboard("tenant_1").await.unwrap();
        assert_eq!(dashboard.rule_stats.total_rules, 4);
    }

    #[test]
    fn test_quality_grade() {
        assert_eq!(QualityGrade::from(98.0), QualityGrade::A);
        assert_eq!(QualityGrade::from(88.0), QualityGrade::B);
        assert_eq!(QualityGrade::from(78.0), QualityGrade::C);
        assert_eq!(QualityGrade::from(68.0), QualityGrade::D);
        assert_eq!(QualityGrade::from(50.0), QualityGrade::F);
    }
}
