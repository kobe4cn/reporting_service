//! # Performance Service
//!
//! 性能监控服务的核心业务逻辑，协调指标收集、告警和基准测试。

use chrono::{DateTime, Duration, Utc};
use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::RwLock;

use crate::alerts::{AlertError, AlertManager};
use crate::benchmarks::{BenchmarkError, BenchmarkManager};
use crate::metrics::{InMemoryMetricsCollector, MetricsAggregator, MetricsCollector, MetricsError};
use crate::models::{
    AlertInstance, AlertRule, BenchmarkComparison, BenchmarkDefinition, BenchmarkResult,
    CapacityPlanningReport, CapacityRecommendation, CapacityReportType, HealthStatus,
    MetricDataPoint, MetricDefinition, MetricSummary, MetricTimeSeries, MetricType,
    OptimizationCategory, OptimizationPriority, OptimizationRecommendation, PerformanceDashboard,
    QueryExecutionStats, RecommendationStatus, ResourceUsage, ResourceUsageSummary,
    SlowQueryRecord, TimeGranularity, TimeRange, EffortLevel,
};

// ============================================================================
// Errors
// ============================================================================

/// 服务错误
#[derive(Debug, Error)]
pub enum ServiceError {
    #[error("Metrics error: {0}")]
    Metrics(#[from] MetricsError),

    #[error("Alert error: {0}")]
    Alert(#[from] AlertError),

    #[error("Benchmark error: {0}")]
    Benchmark(#[from] BenchmarkError),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Invalid request: {0}")]
    InvalidRequest(String),
}

// ============================================================================
// Performance Service
// ============================================================================

/// 性能监控服务
pub struct PerformanceService {
    metrics_collector: Arc<dyn MetricsCollector>,
    metrics_aggregator: MetricsAggregator,
    alert_manager: AlertManager,
    benchmark_manager: BenchmarkManager,
    query_stats: Arc<RwLock<HashMap<String, QueryExecutionStats>>>,
    slow_queries: Arc<RwLock<Vec<SlowQueryRecord>>>,
    recommendations: Arc<RwLock<HashMap<String, OptimizationRecommendation>>>,
    resource_usage: Arc<RwLock<Vec<ResourceUsage>>>,
}

impl PerformanceService {
    pub fn new() -> Self {
        let collector = Arc::new(InMemoryMetricsCollector::new(100000));
        let aggregator = MetricsAggregator::new(collector.clone());

        Self {
            metrics_collector: collector,
            metrics_aggregator: aggregator,
            alert_manager: AlertManager::new(),
            benchmark_manager: BenchmarkManager::with_default_runner(),
            query_stats: Arc::new(RwLock::new(HashMap::new())),
            slow_queries: Arc::new(RwLock::new(Vec::new())),
            recommendations: Arc::new(RwLock::new(HashMap::new())),
            resource_usage: Arc::new(RwLock::new(Vec::new())),
        }
    }

    // ========================================================================
    // Metrics Operations
    // ========================================================================

    /// 记录指标数据点
    pub async fn record_metric(
        &self,
        metric_id: &str,
        value: f64,
        tags: HashMap<String, String>,
    ) -> Result<(), ServiceError> {
        self.metrics_collector
            .record(metric_id, value, tags)
            .await?;
        Ok(())
    }

    /// 批量记录指标
    pub async fn record_metrics_batch(
        &self,
        metric_id: &str,
        data_points: Vec<MetricDataPoint>,
    ) -> Result<(), ServiceError> {
        self.metrics_collector
            .record_batch(metric_id, data_points)
            .await?;
        Ok(())
    }

    /// 获取指标时间序列
    pub async fn get_metric_time_series(
        &self,
        metric_id: &str,
        start_time: DateTime<Utc>,
        end_time: DateTime<Utc>,
        granularity: TimeGranularity,
    ) -> Result<MetricTimeSeries, ServiceError> {
        let time_series = self
            .metrics_aggregator
            .get_time_series(
                metric_id,
                start_time,
                end_time,
                granularity,
                crate::models::AggregationType::Average,
            )
            .await?;
        Ok(time_series)
    }

    /// 获取指标摘要
    pub async fn get_metric_summary(
        &self,
        metric_id: &str,
        metric_type: MetricType,
        data_points: &[MetricDataPoint],
        period_start: DateTime<Utc>,
        period_end: DateTime<Utc>,
    ) -> MetricSummary {
        self.metrics_aggregator.calculate_summary(
            metric_id,
            metric_id,
            metric_type,
            data_points,
            period_start,
            period_end,
        )
    }

    // ========================================================================
    // Query Performance
    // ========================================================================

    /// 记录查询执行
    pub async fn record_query_execution(
        &self,
        tenant_id: &str,
        datasource_id: &str,
        query_text: &str,
        duration_ms: i64,
        rows_returned: i64,
        error: Option<String>,
    ) -> Result<(), ServiceError> {
        let query_hash = format!("{:x}", md5_hash(query_text));

        let mut stats = self.query_stats.write().await;
        let entry = stats.entry(query_hash.clone()).or_insert_with(|| {
            QueryExecutionStats {
                query_id: uuid::Uuid::new_v4().to_string(),
                query_hash: query_hash.clone(),
                query_text: query_text.to_string(),
                tenant_id: tenant_id.to_string(),
                datasource_id: datasource_id.to_string(),
                execution_count: 0,
                total_duration_ms: 0,
                avg_duration_ms: 0.0,
                min_duration_ms: i64::MAX,
                max_duration_ms: 0,
                p50_duration_ms: 0.0,
                p90_duration_ms: 0.0,
                p99_duration_ms: 0.0,
                total_rows_returned: 0,
                avg_rows_returned: 0.0,
                error_count: 0,
                last_executed_at: Utc::now(),
                first_executed_at: Utc::now(),
            }
        });

        entry.execution_count += 1;
        entry.total_duration_ms += duration_ms;
        entry.avg_duration_ms = entry.total_duration_ms as f64 / entry.execution_count as f64;
        entry.min_duration_ms = entry.min_duration_ms.min(duration_ms);
        entry.max_duration_ms = entry.max_duration_ms.max(duration_ms);
        entry.total_rows_returned += rows_returned;
        entry.avg_rows_returned = entry.total_rows_returned as f64 / entry.execution_count as f64;
        entry.last_executed_at = Utc::now();

        if error.is_some() {
            entry.error_count += 1;
        }

        // 记录慢查询
        let slow_threshold = 1000; // 1 秒
        if duration_ms > slow_threshold {
            let mut slow_queries = self.slow_queries.write().await;
            slow_queries.push(SlowQueryRecord {
                id: uuid::Uuid::new_v4().to_string(),
                query_hash,
                query_text: query_text.to_string(),
                tenant_id: tenant_id.to_string(),
                datasource_id: datasource_id.to_string(),
                user_id: "system".to_string(),
                duration_ms,
                rows_returned,
                rows_examined: 0,
                bytes_sent: 0,
                execution_plan: None,
                error_message: error,
                executed_at: Utc::now(),
                tags: HashMap::new(),
            });

            // 保持最近 1000 条慢查询
            if slow_queries.len() > 1000 {
                slow_queries.remove(0);
            }
        }

        Ok(())
    }

    /// 获取查询统计
    pub async fn get_query_stats(
        &self,
        tenant_id: &str,
    ) -> Result<Vec<QueryExecutionStats>, ServiceError> {
        let stats = self.query_stats.read().await;
        let result: Vec<_> = stats
            .values()
            .filter(|s| s.tenant_id == tenant_id)
            .cloned()
            .collect();
        Ok(result)
    }

    /// 获取慢查询列表
    pub async fn get_slow_queries(
        &self,
        tenant_id: &str,
        limit: usize,
    ) -> Result<Vec<SlowQueryRecord>, ServiceError> {
        let slow_queries = self.slow_queries.read().await;
        let result: Vec<_> = slow_queries
            .iter()
            .rev()
            .filter(|q| q.tenant_id == tenant_id)
            .take(limit)
            .cloned()
            .collect();
        Ok(result)
    }

    /// 获取 Top N 慢查询
    pub async fn get_top_slow_queries(
        &self,
        tenant_id: &str,
        n: usize,
    ) -> Result<Vec<QueryExecutionStats>, ServiceError> {
        let stats = self.query_stats.read().await;
        let mut result: Vec<_> = stats
            .values()
            .filter(|s| s.tenant_id == tenant_id)
            .cloned()
            .collect();
        result.sort_by(|a, b| b.avg_duration_ms.partial_cmp(&a.avg_duration_ms).unwrap());
        result.truncate(n);
        Ok(result)
    }

    // ========================================================================
    // Alert Operations
    // ========================================================================

    /// 创建告警规则
    pub async fn create_alert_rule(&self, rule: AlertRule) -> Result<AlertRule, ServiceError> {
        let created = self.alert_manager.create_rule(rule).await?;
        Ok(created)
    }

    /// 获取告警规则
    pub async fn get_alert_rule(&self, id: &str) -> Result<Option<AlertRule>, ServiceError> {
        let rule = self.alert_manager.get_rule(id).await?;
        Ok(rule)
    }

    /// 列出告警规则
    pub async fn list_alert_rules(&self, tenant_id: &str) -> Result<Vec<AlertRule>, ServiceError> {
        let rules = self.alert_manager.list_rules(tenant_id).await?;
        Ok(rules)
    }

    /// 更新告警规则
    pub async fn update_alert_rule(&self, rule: AlertRule) -> Result<AlertRule, ServiceError> {
        let updated = self.alert_manager.update_rule(rule).await?;
        Ok(updated)
    }

    /// 删除告警规则
    pub async fn delete_alert_rule(&self, id: &str) -> Result<bool, ServiceError> {
        let deleted = self.alert_manager.delete_rule(id).await?;
        Ok(deleted)
    }

    /// 列出活动告警
    pub async fn list_active_alerts(
        &self,
        tenant_id: &str,
    ) -> Result<Vec<AlertInstance>, ServiceError> {
        let alerts = self.alert_manager.list_active_alerts(tenant_id).await?;
        Ok(alerts)
    }

    /// 确认告警
    pub async fn acknowledge_alert(
        &self,
        id: &str,
        acknowledged_by: &str,
    ) -> Result<AlertInstance, ServiceError> {
        let alert = self
            .alert_manager
            .acknowledge_alert(id, acknowledged_by)
            .await?;
        Ok(alert)
    }

    /// 解决告警
    pub async fn resolve_alert(
        &self,
        id: &str,
        resolved_by: &str,
        notes: Option<String>,
    ) -> Result<AlertInstance, ServiceError> {
        let alert = self
            .alert_manager
            .resolve_alert(id, resolved_by, notes)
            .await?;
        Ok(alert)
    }

    // ========================================================================
    // Benchmark Operations
    // ========================================================================

    /// 创建基准测试
    pub async fn create_benchmark(
        &self,
        definition: BenchmarkDefinition,
    ) -> Result<BenchmarkDefinition, ServiceError> {
        let created = self.benchmark_manager.create_benchmark(definition).await?;
        Ok(created)
    }

    /// 获取基准测试
    pub async fn get_benchmark(
        &self,
        id: &str,
    ) -> Result<Option<BenchmarkDefinition>, ServiceError> {
        let benchmark = self.benchmark_manager.get_benchmark(id).await?;
        Ok(benchmark)
    }

    /// 列出基准测试
    pub async fn list_benchmarks(
        &self,
        tenant_id: &str,
    ) -> Result<Vec<BenchmarkDefinition>, ServiceError> {
        let benchmarks = self.benchmark_manager.list_benchmarks(tenant_id).await?;
        Ok(benchmarks)
    }

    /// 运行基准测试
    pub async fn run_benchmark(&self, id: &str) -> Result<BenchmarkResult, ServiceError> {
        let result = self.benchmark_manager.run_benchmark(id).await?;
        Ok(result)
    }

    /// 获取基准测试结果
    pub async fn get_benchmark_result(
        &self,
        id: &str,
    ) -> Result<Option<BenchmarkResult>, ServiceError> {
        let result = self.benchmark_manager.get_result(id).await?;
        Ok(result)
    }

    /// 比较基准测试结果
    pub async fn compare_benchmarks(
        &self,
        baseline_id: &str,
        compare_id: &str,
    ) -> Result<BenchmarkComparison, ServiceError> {
        let comparison = self
            .benchmark_manager
            .compare_results(baseline_id, compare_id)
            .await?;
        Ok(comparison)
    }

    // ========================================================================
    // Optimization Recommendations
    // ========================================================================

    /// 创建优化建议
    pub async fn create_recommendation(
        &self,
        recommendation: OptimizationRecommendation,
    ) -> Result<OptimizationRecommendation, ServiceError> {
        let mut recommendations = self.recommendations.write().await;
        recommendations.insert(recommendation.id.clone(), recommendation.clone());
        Ok(recommendation)
    }

    /// 列出优化建议
    pub async fn list_recommendations(
        &self,
        tenant_id: &str,
    ) -> Result<Vec<OptimizationRecommendation>, ServiceError> {
        let recommendations = self.recommendations.read().await;
        let result: Vec<_> = recommendations
            .values()
            .filter(|r| r.tenant_id == tenant_id)
            .cloned()
            .collect();
        Ok(result)
    }

    /// 更新建议状态
    pub async fn update_recommendation_status(
        &self,
        id: &str,
        status: RecommendationStatus,
    ) -> Result<OptimizationRecommendation, ServiceError> {
        let mut recommendations = self.recommendations.write().await;
        if let Some(rec) = recommendations.get_mut(id) {
            rec.status = status;
            match status {
                RecommendationStatus::Implemented => rec.implemented_at = Some(Utc::now()),
                RecommendationStatus::Dismissed => rec.dismissed_at = Some(Utc::now()),
                _ => {}
            }
            Ok(rec.clone())
        } else {
            Err(ServiceError::NotFound(format!(
                "Recommendation not found: {}",
                id
            )))
        }
    }

    /// 生成优化建议
    pub async fn generate_recommendations(
        &self,
        tenant_id: &str,
    ) -> Result<Vec<OptimizationRecommendation>, ServiceError> {
        let mut new_recommendations = Vec::new();

        // 分析慢查询
        let slow_queries = self.get_top_slow_queries(tenant_id, 10).await?;
        for query in slow_queries {
            if query.avg_duration_ms > 5000.0 {
                new_recommendations.push(OptimizationRecommendation {
                    id: uuid::Uuid::new_v4().to_string(),
                    tenant_id: tenant_id.to_string(),
                    category: OptimizationCategory::QueryOptimization,
                    priority: OptimizationPriority::High,
                    title: format!("Optimize slow query: {}", &query.query_text[..50.min(query.query_text.len())]),
                    description: format!(
                        "Query has average execution time of {:.0}ms. Consider adding indexes or rewriting the query.",
                        query.avg_duration_ms
                    ),
                    impact: format!(
                        "Could improve query performance by up to 80%, affecting {} executions",
                        query.execution_count
                    ),
                    effort: EffortLevel::Medium,
                    estimated_improvement: Some(50.0),
                    implementation_steps: vec![
                        "Analyze query execution plan".to_string(),
                        "Identify missing indexes".to_string(),
                        "Consider query rewrite options".to_string(),
                        "Test optimized query in staging".to_string(),
                    ],
                    status: RecommendationStatus::New,
                    created_at: Utc::now(),
                    implemented_at: None,
                    dismissed_at: None,
                });
            }
        }

        // 保存新建议
        for rec in &new_recommendations {
            self.create_recommendation(rec.clone()).await?;
        }

        Ok(new_recommendations)
    }

    // ========================================================================
    // Resource Monitoring
    // ========================================================================

    /// 记录资源使用情况
    pub async fn record_resource_usage(&self, usage: ResourceUsage) -> Result<(), ServiceError> {
        let mut resource_usage = self.resource_usage.write().await;
        resource_usage.push(usage);

        // 保持最近 10000 条记录
        if resource_usage.len() > 10000 {
            resource_usage.remove(0);
        }

        Ok(())
    }

    /// 获取资源使用摘要
    pub async fn get_resource_summary(
        &self,
        tenant_id: &str,
        period_hours: i64,
    ) -> Result<ResourceUsageSummary, ServiceError> {
        let resource_usage = self.resource_usage.read().await;
        let cutoff = Utc::now() - Duration::hours(period_hours);

        let filtered: Vec<_> = resource_usage
            .iter()
            .filter(|u| u.tenant_id == tenant_id && u.timestamp > cutoff)
            .collect();

        if filtered.is_empty() {
            return Ok(ResourceUsageSummary {
                avg_cpu_percent: 0.0,
                peak_cpu_percent: 0.0,
                avg_memory_percent: 0.0,
                peak_memory_percent: 0.0,
                avg_disk_usage_percent: 0.0,
                total_queries_executed: 0,
                avg_concurrent_users: 0.0,
                peak_concurrent_users: 0,
            });
        }

        let cpu_values: Vec<f64> = filtered.iter().map(|u| u.cpu_usage_percent).collect();
        let memory_percents: Vec<f64> = filtered
            .iter()
            .map(|u| (u.memory_usage_bytes as f64 / u.memory_total_bytes as f64) * 100.0)
            .collect();
        let connections: Vec<i32> = filtered.iter().map(|u| u.open_connections).collect();

        Ok(ResourceUsageSummary {
            avg_cpu_percent: cpu_values.iter().sum::<f64>() / cpu_values.len() as f64,
            peak_cpu_percent: cpu_values.iter().cloned().fold(0.0, f64::max),
            avg_memory_percent: memory_percents.iter().sum::<f64>() / memory_percents.len() as f64,
            peak_memory_percent: memory_percents.iter().cloned().fold(0.0, f64::max),
            avg_disk_usage_percent: 0.0,
            total_queries_executed: 0,
            avg_concurrent_users: connections.iter().sum::<i32>() as f64 / connections.len() as f64,
            peak_concurrent_users: *connections.iter().max().unwrap_or(&0) as i64,
        })
    }

    /// 生成容量规划报告
    pub async fn generate_capacity_report(
        &self,
        tenant_id: &str,
        report_type: CapacityReportType,
    ) -> Result<CapacityPlanningReport, ServiceError> {
        let period_hours = match report_type {
            CapacityReportType::Weekly => 168,
            CapacityReportType::Monthly => 720,
            CapacityReportType::Quarterly => 2160,
            CapacityReportType::Annual => 8760,
        };

        let current_usage = self.get_resource_summary(tenant_id, period_hours).await?;

        // 简单的线性预测
        let projected_usage = ResourceUsageSummary {
            avg_cpu_percent: current_usage.avg_cpu_percent * 1.1,
            peak_cpu_percent: current_usage.peak_cpu_percent * 1.15,
            avg_memory_percent: current_usage.avg_memory_percent * 1.1,
            peak_memory_percent: current_usage.peak_memory_percent * 1.15,
            avg_disk_usage_percent: current_usage.avg_disk_usage_percent * 1.2,
            total_queries_executed: (current_usage.total_queries_executed as f64 * 1.2) as i64,
            avg_concurrent_users: current_usage.avg_concurrent_users * 1.15,
            peak_concurrent_users: (current_usage.peak_concurrent_users as f64 * 1.2) as i64,
        };

        let mut recommendations = Vec::new();

        if projected_usage.peak_cpu_percent > 80.0 {
            recommendations.push(CapacityRecommendation {
                resource_type: "CPU".to_string(),
                current_allocation: format!("{:.0}%", current_usage.peak_cpu_percent),
                recommended_allocation: "Consider scaling up CPU resources".to_string(),
                reason: "Projected peak CPU usage exceeds 80%".to_string(),
                urgency: OptimizationPriority::High,
            });
        }

        if projected_usage.peak_memory_percent > 85.0 {
            recommendations.push(CapacityRecommendation {
                resource_type: "Memory".to_string(),
                current_allocation: format!("{:.0}%", current_usage.peak_memory_percent),
                recommended_allocation: "Increase memory allocation by 50%".to_string(),
                reason: "Projected peak memory usage exceeds 85%".to_string(),
                urgency: OptimizationPriority::High,
            });
        }

        Ok(CapacityPlanningReport {
            id: uuid::Uuid::new_v4().to_string(),
            tenant_id: tenant_id.to_string(),
            report_type,
            period_start: Utc::now() - Duration::hours(period_hours),
            period_end: Utc::now(),
            current_usage,
            projected_usage,
            recommendations,
            generated_at: Utc::now(),
        })
    }

    // ========================================================================
    // Dashboard
    // ========================================================================

    /// 获取性能仪表板数据
    pub async fn get_dashboard(
        &self,
        tenant_id: &str,
        hours: i64,
    ) -> Result<PerformanceDashboard, ServiceError> {
        let end_time = Utc::now();
        let start_time = end_time - Duration::hours(hours);

        let active_alerts = self.list_active_alerts(tenant_id).await?;
        let slow_queries = self.get_slow_queries(tenant_id, 10).await?;
        let recommendations = self.list_recommendations(tenant_id).await?;
        let resource_usage = self.get_resource_summary(tenant_id, hours).await?;

        // 确定整体健康状态
        let overall_health = if active_alerts.iter().any(|a| {
            a.severity == crate::models::AlertSeverity::Critical
        }) {
            HealthStatus::Unhealthy
        } else if !active_alerts.is_empty() {
            HealthStatus::Degraded
        } else {
            HealthStatus::Healthy
        };

        Ok(PerformanceDashboard {
            tenant_id: tenant_id.to_string(),
            generated_at: Utc::now(),
            time_range: TimeRange {
                start: start_time,
                end: end_time,
                granularity: TimeGranularity::Hour,
            },
            overall_health,
            key_metrics: Vec::new(),
            active_alerts,
            top_slow_queries: slow_queries,
            recent_recommendations: recommendations
                .into_iter()
                .filter(|r| r.status == RecommendationStatus::New)
                .take(5)
                .collect(),
            resource_usage,
        })
    }
}

impl Default for PerformanceService {
    fn default() -> Self {
        Self::new()
    }
}

// 简单的 MD5 哈希实现（用于查询指纹）
fn md5_hash(input: &str) -> u64 {
    let mut hash: u64 = 0;
    for byte in input.bytes() {
        hash = hash.wrapping_mul(31).wrapping_add(byte as u64);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_record_query_execution() {
        let service = PerformanceService::new();

        service
            .record_query_execution(
                "tenant-1",
                "ds-1",
                "SELECT * FROM users",
                100,
                50,
                None,
            )
            .await
            .unwrap();

        let stats = service.get_query_stats("tenant-1").await.unwrap();
        assert_eq!(stats.len(), 1);
        assert_eq!(stats[0].execution_count, 1);
    }

    #[tokio::test]
    async fn test_slow_query_recording() {
        let service = PerformanceService::new();

        // Record a slow query (> 1000ms)
        service
            .record_query_execution(
                "tenant-1",
                "ds-1",
                "SELECT * FROM large_table",
                2000,
                1000,
                None,
            )
            .await
            .unwrap();

        let slow_queries = service.get_slow_queries("tenant-1", 10).await.unwrap();
        assert_eq!(slow_queries.len(), 1);
        assert_eq!(slow_queries[0].duration_ms, 2000);
    }

    #[tokio::test]
    async fn test_dashboard() {
        let service = PerformanceService::new();

        let dashboard = service.get_dashboard("tenant-1", 24).await.unwrap();
        assert_eq!(dashboard.tenant_id, "tenant-1");
        assert_eq!(dashboard.overall_health, HealthStatus::Healthy);
    }
}
