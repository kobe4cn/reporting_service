//! 数据质量服务数据模型
//!
//! 定义质量规则、评分、剖析和问题追踪的数据结构

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ==================== 质量规则 ====================

/// 质量规则定义
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualityRule {
    pub id: String,
    pub tenant_id: String,
    pub name: String,
    pub description: Option<String>,
    pub rule_type: RuleType,
    pub target: RuleTarget,
    pub config: RuleConfig,
    pub severity: Severity,
    pub enabled: bool,
    pub tags: Vec<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub created_by: String,
}

/// 规则类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum RuleType {
    /// 完整性检查（非空）
    Completeness,
    /// 唯一性检查
    Uniqueness,
    /// 有效性检查（格式、范围）
    Validity,
    /// 一致性检查（跨表/跨列）
    Consistency,
    /// 及时性检查（数据新鲜度）
    Timeliness,
    /// 准确性检查（参照完整性）
    Accuracy,
    /// 自定义规则
    Custom,
}

/// 规则目标
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleTarget {
    pub datasource_id: String,
    pub table_name: Option<String>,
    pub column_name: Option<String>,
    pub schema_name: Option<String>,
}

/// 规则配置
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RuleConfig {
    /// 非空检查
    NotNull,
    /// 唯一性检查
    Unique,
    /// 范围检查
    Range {
        min: Option<f64>,
        max: Option<f64>,
        inclusive: bool,
    },
    /// 正则表达式
    Regex { pattern: String },
    /// 枚举值检查
    Enum { allowed_values: Vec<String> },
    /// 长度检查
    Length {
        min_length: Option<i32>,
        max_length: Option<i32>,
    },
    /// 数据类型检查
    DataType { expected_type: String },
    /// 参照完整性
    ForeignKey {
        reference_table: String,
        reference_column: String,
    },
    /// 日期范围检查
    DateRange {
        min_date: Option<String>,
        max_date: Option<String>,
        format: Option<String>,
    },
    /// 数据新鲜度
    Freshness {
        max_age_hours: i64,
        timestamp_column: String,
    },
    /// 统计异常检测
    Statistical {
        method: StatisticalMethod,
        threshold: f64,
    },
    /// SQL 表达式
    SqlExpression { expression: String },
    /// 自定义校验
    Custom { validator_id: String, params: serde_json::Value },
}

/// 统计检测方法
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StatisticalMethod {
    ZScore,
    IQR,
    ModifiedZScore,
    Percentile,
}

/// 严重程度
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Info,
    Warning,
    Error,
    Critical,
}

// ==================== 规则执行 ====================

/// 规则执行结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleExecutionResult {
    pub rule_id: String,
    pub execution_id: String,
    pub status: ExecutionStatus,
    pub passed: bool,
    pub total_records: i64,
    pub passed_records: i64,
    pub failed_records: i64,
    pub pass_rate: f64,
    pub failed_samples: Vec<FailedSample>,
    pub execution_time_ms: i64,
    pub executed_at: chrono::DateTime<chrono::Utc>,
    pub error_message: Option<String>,
}

/// 执行状态
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionStatus {
    Pending,
    Running,
    Completed,
    Failed,
    Skipped,
}

/// 失败样本
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FailedSample {
    pub row_id: Option<String>,
    pub column_values: HashMap<String, serde_json::Value>,
    pub failure_reason: String,
}

// ==================== 数据剖析 ====================

/// 数据剖析配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfilingConfig {
    pub datasource_id: String,
    pub table_name: String,
    pub columns: Option<Vec<String>>,
    pub sample_size: Option<i64>,
    pub include_stats: bool,
    pub include_patterns: bool,
    pub include_distribution: bool,
}

/// 表剖析结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableProfile {
    pub id: String,
    pub profile_id: String,
    pub tenant_id: String,
    pub datasource_id: String,
    pub table_name: String,
    pub row_count: i64,
    pub column_count: i32,
    pub size_bytes: Option<i64>,
    pub columns: Vec<ColumnProfile>,
    pub profiled_at: chrono::DateTime<chrono::Utc>,
    pub profiling_time_ms: i64,
}

/// 列剖析结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColumnProfile {
    pub column_name: String,
    pub data_type: String,
    pub nullable: bool,
    pub stats: Option<ColumnStats>,
    pub patterns: Option<PatternAnalysis>,
    pub distribution: Option<Distribution>,
}

/// 列统计信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColumnStats {
    pub total_count: i64,
    pub null_count: i64,
    pub null_percentage: f64,
    pub distinct_count: i64,
    pub uniqueness: f64,
    pub min_value: Option<serde_json::Value>,
    pub max_value: Option<serde_json::Value>,
    pub avg_value: Option<f64>,
    pub sum_value: Option<f64>,
    pub std_dev: Option<f64>,
    pub min_length: Option<i32>,
    pub max_length: Option<i32>,
    pub avg_length: Option<f64>,
}

/// 模式分析
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatternAnalysis {
    pub patterns: Vec<PatternInfo>,
    pub suggested_regex: Option<String>,
    pub is_email: bool,
    pub is_phone: bool,
    pub is_url: bool,
    pub is_date: bool,
    pub is_numeric_string: bool,
}

/// 模式信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatternInfo {
    pub pattern: String,
    pub count: i64,
    pub percentage: f64,
    pub examples: Vec<String>,
}

/// 数据分布
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Distribution {
    pub distribution_type: DistributionType,
    pub buckets: Vec<DistributionBucket>,
    pub percentiles: Option<Percentiles>,
}

/// 分布类型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DistributionType {
    Numeric,
    Categorical,
    Temporal,
}

/// 分布桶
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DistributionBucket {
    pub label: String,
    pub lower_bound: Option<f64>,
    pub upper_bound: Option<f64>,
    pub count: i64,
    pub percentage: f64,
}

/// 百分位数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Percentiles {
    pub p1: f64,
    pub p5: f64,
    pub p10: f64,
    pub p25: f64,
    pub p50: f64,
    pub p75: f64,
    pub p90: f64,
    pub p95: f64,
    pub p99: f64,
}

// ==================== 质量评分 ====================

/// 质量评分配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoringConfig {
    pub id: String,
    pub tenant_id: String,
    pub name: String,
    pub dimensions: Vec<DimensionWeight>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// 维度权重
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DimensionWeight {
    pub dimension: QualityDimension,
    pub weight: f64,
}

/// 质量维度
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum QualityDimension {
    Completeness,
    Uniqueness,
    Validity,
    Consistency,
    Timeliness,
    Accuracy,
}

/// 质量评分结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualityScore {
    pub id: String,
    pub score_id: String,
    pub tenant_id: String,
    pub target_id: String,
    pub target_type: ScoreTargetType,
    pub overall_score: f64,
    pub grade: QualityGrade,
    pub dimension_scores: HashMap<QualityDimension, DimensionScore>,
    pub trend: ScoreTrend,
    pub computed_at: chrono::DateTime<chrono::Utc>,
    pub calculated_at: chrono::DateTime<chrono::Utc>,
}

/// 评分目标类型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ScoreTargetType {
    Datasource,
    Table,
    Column,
    Dataset,
}

/// 质量等级
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum QualityGrade {
    A,  // 90-100
    B,  // 80-89
    C,  // 70-79
    D,  // 60-69
    F,  // < 60
}

impl QualityGrade {
    pub fn from_score(score: f64) -> Self {
        match score {
            s if s >= 90.0 => QualityGrade::A,
            s if s >= 80.0 => QualityGrade::B,
            s if s >= 70.0 => QualityGrade::C,
            s if s >= 60.0 => QualityGrade::D,
            _ => QualityGrade::F,
        }
    }
}

/// 维度评分
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DimensionScore {
    pub score: f64,
    pub weight: f64,
    pub weighted_score: f64,
    pub rule_count: i32,
    pub passed_rules: i32,
    pub details: Vec<RuleScoreDetail>,
}

/// 规则评分详情
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleScoreDetail {
    pub rule_id: String,
    pub rule_name: String,
    pub pass_rate: f64,
    pub weight: f64,
}

/// 评分趋势
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ScoreTrend {
    Up,
    Down,
    Stable,
    Unknown,
}

// ==================== 质量问题 ====================

/// 质量问题
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualityIssue {
    pub id: String,
    pub tenant_id: String,
    pub rule_id: String,
    pub execution_id: String,
    pub issue_type: IssueType,
    pub severity: Severity,
    pub status: IssueStatus,
    pub target: RuleTarget,
    pub description: String,
    pub affected_records: i64,
    pub sample_data: Vec<FailedSample>,
    pub resolution: Option<IssueResolution>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub resolved_at: Option<chrono::DateTime<chrono::Utc>>,
    pub assigned_to: Option<String>,
}

/// 问题类型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum IssueType {
    MissingData,
    DuplicateData,
    InvalidFormat,
    OutOfRange,
    ReferenceViolation,
    StaleData,
    Anomaly,
    Custom,
}

/// 问题状态
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum IssueStatus {
    Open,
    Acknowledged,
    InProgress,
    Resolved,
    Ignored,
    AutoResolved,
}

/// 问题优先级
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum IssuePriority {
    Critical,
    High,
    Medium,
    Low,
}

/// 问题解决方案
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IssueResolution {
    pub resolution_type: ResolutionType,
    pub description: String,
    pub resolved_by: String,
    pub resolved_at: chrono::DateTime<chrono::Utc>,
}

/// 解决类型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ResolutionType {
    DataFixed,
    RuleAdjusted,
    FalsePositive,
    KnownIssue,
    WontFix,
}

// ==================== 质量监控 ====================

/// 质量监控作业
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualityJob {
    pub id: String,
    pub tenant_id: String,
    pub name: String,
    pub description: Option<String>,
    pub rule_ids: Vec<String>,
    pub schedule: JobSchedule,
    pub status: JobStatus,
    pub enabled: bool,
    pub notification_config: Option<NotificationConfig>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub last_run_at: Option<chrono::DateTime<chrono::Utc>>,
    pub next_run_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// 作业调度
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum JobSchedule {
    Cron { expression: String },
    Interval { interval_minutes: i64 },
    Manual,
    OnDataChange { datasource_id: String },
}

/// 通知配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationConfig {
    pub channels: Vec<NotificationChannel>,
    pub min_severity: Severity,
    pub notify_on_success: bool,
}

/// 通知渠道
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum NotificationChannel {
    Email { recipients: Vec<String> },
    Slack { webhook_url: String, channel: String },
    Webhook { url: String, headers: HashMap<String, String> },
}

/// 作业运行记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobRun {
    pub id: String,
    pub job_id: String,
    pub status: JobRunStatus,
    pub started_at: chrono::DateTime<chrono::Utc>,
    pub completed_at: Option<chrono::DateTime<chrono::Utc>>,
    pub duration_ms: Option<i64>,
    pub rule_results: Vec<RuleExecutionResult>,
    pub total_rules: i32,
    pub passed_rules: i32,
    pub failed_rules: i32,
    pub new_issues: i32,
    pub error_message: Option<String>,
}

/// 作业运行状态
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum JobRunStatus {
    Pending,
    Running,
    Completed,
    PartiallyCompleted,
    Failed,
    Cancelled,
}

/// 作业状态
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum JobStatus {
    Idle,
    Running,
    Paused,
    Error,
}

// ==================== API 请求/响应 ====================

/// 创建规则请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateRuleRequest {
    pub name: String,
    pub description: Option<String>,
    pub rule_type: RuleType,
    pub target: RuleTarget,
    pub config: RuleConfig,
    pub severity: Severity,
    pub tags: Option<Vec<String>>,
}

/// 更新规则请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateRuleRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub config: Option<RuleConfig>,
    pub severity: Option<Severity>,
    pub enabled: Option<bool>,
    pub tags: Option<Vec<String>>,
}

/// 执行规则请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecuteRulesRequest {
    pub rule_ids: Vec<String>,
    pub sample_size: Option<i64>,
    pub fail_fast: bool,
}

/// 创建作业请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateJobRequest {
    pub name: String,
    pub description: Option<String>,
    pub rule_ids: Vec<String>,
    pub schedule: JobSchedule,
    pub notification_config: Option<NotificationConfig>,
}

/// 更新问题状态请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateIssueRequest {
    pub status: Option<IssueStatus>,
    pub assigned_to: Option<String>,
    pub resolution: Option<IssueResolution>,
}

/// 质量报告
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualityReport {
    pub report_id: String,
    pub tenant_id: String,
    pub generated_at: chrono::DateTime<chrono::Utc>,
    pub period_start: chrono::DateTime<chrono::Utc>,
    pub period_end: chrono::DateTime<chrono::Utc>,
    pub overall_score: f64,
    pub previous_score: Option<f64>,
    pub score_change: Option<f64>,
    pub dimension_summary: HashMap<QualityDimension, DimensionSummary>,
    pub top_issues: Vec<QualityIssue>,
    pub trend_data: Vec<TrendPoint>,
}

/// 维度汇总
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DimensionSummary {
    pub score: f64,
    pub rule_count: i32,
    pub passed_count: i32,
    pub failed_count: i32,
    pub issue_count: i32,
}

/// 趋势数据点
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendPoint {
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub score: f64,
    pub issue_count: i32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_quality_grade_from_score() {
        assert_eq!(QualityGrade::from_score(95.0), QualityGrade::A);
        assert_eq!(QualityGrade::from_score(85.0), QualityGrade::B);
        assert_eq!(QualityGrade::from_score(75.0), QualityGrade::C);
        assert_eq!(QualityGrade::from_score(65.0), QualityGrade::D);
        assert_eq!(QualityGrade::from_score(55.0), QualityGrade::F);
    }

    #[test]
    fn test_rule_config_serialization() {
        let config = RuleConfig::Range {
            min: Some(0.0),
            max: Some(100.0),
            inclusive: true,
        };
        let json = serde_json::to_string(&config).unwrap();
        assert!(json.contains("range"));
    }

    #[test]
    fn test_severity_ordering() {
        assert!(Severity::Critical > Severity::Error);
        assert!(Severity::Error > Severity::Warning);
        assert!(Severity::Warning > Severity::Info);
    }
}
