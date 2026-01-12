//! # Performance Service Models
//!
//! 性能监控服务的数据模型定义，包括指标、基准测试、告警和优化建议。

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ============================================================================
// Metric Types
// ============================================================================

/// 指标类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MetricType {
    /// 查询响应时间
    QueryLatency,
    /// 查询吞吐量
    QueryThroughput,
    /// CPU 使用率
    CpuUsage,
    /// 内存使用率
    MemoryUsage,
    /// 磁盘 IO
    DiskIO,
    /// 网络 IO
    NetworkIO,
    /// 连接池使用率
    ConnectionPoolUsage,
    /// 缓存命中率
    CacheHitRate,
    /// 错误率
    ErrorRate,
    /// 并发连接数
    ConcurrentConnections,
    /// 队列深度
    QueueDepth,
    /// 自定义指标
    Custom,
}

/// 指标聚合方式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AggregationType {
    Average,
    Sum,
    Min,
    Max,
    Count,
    Percentile50,
    Percentile90,
    Percentile95,
    Percentile99,
    Rate,
}

/// 时间粒度
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TimeGranularity {
    Second,
    Minute,
    Hour,
    Day,
    Week,
    Month,
}

// ============================================================================
// Metric Data
// ============================================================================

/// 单个指标数据点
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricDataPoint {
    pub timestamp: DateTime<Utc>,
    pub value: f64,
    pub tags: HashMap<String, String>,
}

/// 指标定义
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricDefinition {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub tenant_id: String,
    pub metric_type: MetricType,
    pub unit: String,
    pub tags: Vec<String>,
    pub aggregations: Vec<AggregationType>,
    pub retention_days: i32,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 指标时间序列
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricTimeSeries {
    pub metric_id: String,
    pub metric_name: String,
    pub granularity: TimeGranularity,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub data_points: Vec<MetricDataPoint>,
    pub aggregation: AggregationType,
}

/// 指标摘要
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricSummary {
    pub metric_id: String,
    pub metric_name: String,
    pub metric_type: MetricType,
    pub current_value: f64,
    pub previous_value: Option<f64>,
    pub change_percent: Option<f64>,
    pub min_value: f64,
    pub max_value: f64,
    pub avg_value: f64,
    pub p50_value: f64,
    pub p90_value: f64,
    pub p99_value: f64,
    pub sample_count: i64,
    pub period_start: DateTime<Utc>,
    pub period_end: DateTime<Utc>,
}

// ============================================================================
// Query Performance
// ============================================================================

/// 查询执行统计
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryExecutionStats {
    pub query_id: String,
    pub query_hash: String,
    pub query_text: String,
    pub tenant_id: String,
    pub datasource_id: String,
    pub execution_count: i64,
    pub total_duration_ms: i64,
    pub avg_duration_ms: f64,
    pub min_duration_ms: i64,
    pub max_duration_ms: i64,
    pub p50_duration_ms: f64,
    pub p90_duration_ms: f64,
    pub p99_duration_ms: f64,
    pub total_rows_returned: i64,
    pub avg_rows_returned: f64,
    pub error_count: i64,
    pub last_executed_at: DateTime<Utc>,
    pub first_executed_at: DateTime<Utc>,
}

/// 慢查询记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SlowQueryRecord {
    pub id: String,
    pub query_hash: String,
    pub query_text: String,
    pub tenant_id: String,
    pub datasource_id: String,
    pub user_id: String,
    pub duration_ms: i64,
    pub rows_returned: i64,
    pub rows_examined: i64,
    pub bytes_sent: i64,
    pub execution_plan: Option<String>,
    pub error_message: Option<String>,
    pub executed_at: DateTime<Utc>,
    pub tags: HashMap<String, String>,
}

/// 查询性能分析
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryPerformanceAnalysis {
    pub query_hash: String,
    pub query_text: String,
    pub analysis_type: QueryAnalysisType,
    pub issues: Vec<QueryPerformanceIssue>,
    pub recommendations: Vec<OptimizationRecommendation>,
    pub estimated_improvement: Option<f64>,
    pub analyzed_at: DateTime<Utc>,
}

/// 查询分析类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QueryAnalysisType {
    ExecutionPlan,
    IndexAnalysis,
    JoinOptimization,
    FilterOptimization,
    AggregationOptimization,
    Comprehensive,
}

/// 查询性能问题
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryPerformanceIssue {
    pub issue_type: QueryIssueType,
    pub severity: IssueSeverity,
    pub description: String,
    pub location: Option<String>,
    pub impact: String,
}

/// 查询问题类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QueryIssueType {
    FullTableScan,
    MissingIndex,
    IneffientJoin,
    LargeResultSet,
    UnoptimizedFilter,
    CartesianProduct,
    SubqueryInSelect,
    ExcessiveColumns,
    NestedLoops,
    SortingLargeDataset,
}

/// 问题严重程度
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IssueSeverity {
    Critical,
    High,
    Medium,
    Low,
    Info,
}

// ============================================================================
// Benchmarks
// ============================================================================

/// 基准测试定义
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkDefinition {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub tenant_id: String,
    pub benchmark_type: BenchmarkType,
    pub config: BenchmarkConfig,
    pub schedule: Option<String>,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 基准测试类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BenchmarkType {
    QueryPerformance,
    DataIngestion,
    ConcurrentLoad,
    EndToEnd,
    Stress,
    Soak,
}

/// 基准测试配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkConfig {
    pub warmup_iterations: i32,
    pub test_iterations: i32,
    pub concurrent_users: i32,
    pub ramp_up_seconds: i32,
    pub duration_seconds: i32,
    pub target_queries: Vec<String>,
    pub target_datasources: Vec<String>,
    pub think_time_ms: i32,
    pub timeout_ms: i32,
}

/// 基准测试结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkResult {
    pub id: String,
    pub benchmark_id: String,
    pub benchmark_name: String,
    pub tenant_id: String,
    pub status: BenchmarkStatus,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub total_requests: i64,
    pub successful_requests: i64,
    pub failed_requests: i64,
    pub total_duration_ms: i64,
    pub avg_latency_ms: f64,
    pub min_latency_ms: i64,
    pub max_latency_ms: i64,
    pub p50_latency_ms: f64,
    pub p90_latency_ms: f64,
    pub p99_latency_ms: f64,
    pub throughput_rps: f64,
    pub error_rate: f64,
    pub detailed_results: Option<serde_json::Value>,
}

/// 基准测试状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BenchmarkStatus {
    Pending,
    Running,
    Completed,
    Failed,
    Cancelled,
}

/// 基准测试比较
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkComparison {
    pub baseline_result_id: String,
    pub compare_result_id: String,
    pub latency_change_percent: f64,
    pub throughput_change_percent: f64,
    pub error_rate_change_percent: f64,
    pub regression_detected: bool,
    pub improvements: Vec<String>,
    pub regressions: Vec<String>,
    pub compared_at: DateTime<Utc>,
}

// ============================================================================
// Alerts
// ============================================================================

/// 告警规则
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertRule {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub tenant_id: String,
    pub metric_type: MetricType,
    pub condition: AlertCondition,
    pub threshold: f64,
    pub duration_seconds: i32,
    pub severity: AlertSeverity,
    pub notification_channels: Vec<String>,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 告警条件
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AlertCondition {
    GreaterThan,
    GreaterThanOrEqual,
    LessThan,
    LessThanOrEqual,
    Equal,
    NotEqual,
    PercentageIncrease,
    PercentageDecrease,
}

/// 告警严重程度
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AlertSeverity {
    Critical,
    Warning,
    Info,
}

/// 告警实例
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertInstance {
    pub id: String,
    pub rule_id: String,
    pub rule_name: String,
    pub tenant_id: String,
    pub status: AlertStatus,
    pub severity: AlertSeverity,
    pub metric_value: f64,
    pub threshold_value: f64,
    pub message: String,
    pub triggered_at: DateTime<Utc>,
    pub acknowledged_at: Option<DateTime<Utc>>,
    pub resolved_at: Option<DateTime<Utc>>,
    pub acknowledged_by: Option<String>,
    pub resolved_by: Option<String>,
    pub notes: Option<String>,
}

/// 告警状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AlertStatus {
    Firing,
    Acknowledged,
    Resolved,
    Silenced,
}

// ============================================================================
// Optimization Recommendations
// ============================================================================

/// 优化建议
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizationRecommendation {
    pub id: String,
    pub tenant_id: String,
    pub category: OptimizationCategory,
    pub priority: OptimizationPriority,
    pub title: String,
    pub description: String,
    pub impact: String,
    pub effort: EffortLevel,
    pub estimated_improvement: Option<f64>,
    pub implementation_steps: Vec<String>,
    pub status: RecommendationStatus,
    pub created_at: DateTime<Utc>,
    pub implemented_at: Option<DateTime<Utc>>,
    pub dismissed_at: Option<DateTime<Utc>>,
}

/// 优化类别
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OptimizationCategory {
    QueryOptimization,
    IndexOptimization,
    CacheOptimization,
    ResourceAllocation,
    ConnectionPooling,
    DataPartitioning,
    Aggregation,
    Materialization,
    Configuration,
}

/// 优化优先级
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OptimizationPriority {
    Critical,
    High,
    Medium,
    Low,
}

/// 工作量级别
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EffortLevel {
    Trivial,
    Low,
    Medium,
    High,
    VeryHigh,
}

/// 建议状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecommendationStatus {
    New,
    UnderReview,
    Accepted,
    Implemented,
    Dismissed,
    Deferred,
}

// ============================================================================
// Resource Monitoring
// ============================================================================

/// 资源使用情况
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceUsage {
    pub timestamp: DateTime<Utc>,
    pub tenant_id: String,
    pub service_id: String,
    pub cpu_usage_percent: f64,
    pub memory_usage_bytes: i64,
    pub memory_total_bytes: i64,
    pub disk_read_bytes: i64,
    pub disk_write_bytes: i64,
    pub network_rx_bytes: i64,
    pub network_tx_bytes: i64,
    pub open_connections: i32,
    pub active_threads: i32,
}

/// 容量规划报告
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapacityPlanningReport {
    pub id: String,
    pub tenant_id: String,
    pub report_type: CapacityReportType,
    pub period_start: DateTime<Utc>,
    pub period_end: DateTime<Utc>,
    pub current_usage: ResourceUsageSummary,
    pub projected_usage: ResourceUsageSummary,
    pub recommendations: Vec<CapacityRecommendation>,
    pub generated_at: DateTime<Utc>,
}

/// 容量报告类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CapacityReportType {
    Weekly,
    Monthly,
    Quarterly,
    Annual,
}

/// 资源使用摘要
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceUsageSummary {
    pub avg_cpu_percent: f64,
    pub peak_cpu_percent: f64,
    pub avg_memory_percent: f64,
    pub peak_memory_percent: f64,
    pub avg_disk_usage_percent: f64,
    pub total_queries_executed: i64,
    pub avg_concurrent_users: f64,
    pub peak_concurrent_users: i64,
}

/// 容量建议
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapacityRecommendation {
    pub resource_type: String,
    pub current_allocation: String,
    pub recommended_allocation: String,
    pub reason: String,
    pub urgency: OptimizationPriority,
}

// ============================================================================
// Performance Dashboard
// ============================================================================

/// 性能仪表板数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceDashboard {
    pub tenant_id: String,
    pub generated_at: DateTime<Utc>,
    pub time_range: TimeRange,
    pub overall_health: HealthStatus,
    pub key_metrics: Vec<MetricSummary>,
    pub active_alerts: Vec<AlertInstance>,
    pub top_slow_queries: Vec<SlowQueryRecord>,
    pub recent_recommendations: Vec<OptimizationRecommendation>,
    pub resource_usage: ResourceUsageSummary,
}

/// 时间范围
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeRange {
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
    pub granularity: TimeGranularity,
}

/// 健康状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HealthStatus {
    Healthy,
    Degraded,
    Unhealthy,
    Unknown,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metric_type_serialization() {
        let metric_type = MetricType::QueryLatency;
        let json = serde_json::to_string(&metric_type).unwrap();
        assert_eq!(json, "\"query_latency\"");

        let deserialized: MetricType = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, MetricType::QueryLatency);
    }

    #[test]
    fn test_alert_condition_serialization() {
        let condition = AlertCondition::GreaterThan;
        let json = serde_json::to_string(&condition).unwrap();
        assert_eq!(json, "\"greater_than\"");
    }

    #[test]
    fn test_benchmark_config_defaults() {
        let config = BenchmarkConfig {
            warmup_iterations: 5,
            test_iterations: 100,
            concurrent_users: 10,
            ramp_up_seconds: 30,
            duration_seconds: 300,
            target_queries: vec!["SELECT * FROM users".to_string()],
            target_datasources: vec!["ds-1".to_string()],
            think_time_ms: 100,
            timeout_ms: 30000,
        };

        assert_eq!(config.warmup_iterations, 5);
        assert_eq!(config.concurrent_users, 10);
    }
}
