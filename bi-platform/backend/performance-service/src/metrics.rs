//! # Metrics Collection and Analysis
//!
//! 指标收集、聚合和分析模块。

use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::RwLock;

use crate::models::{
    AggregationType, MetricDataPoint, MetricDefinition, MetricSummary, MetricTimeSeries,
    MetricType, TimeGranularity,
};

// ============================================================================
// Errors
// ============================================================================

/// 指标操作错误
#[derive(Debug, Error)]
pub enum MetricsError {
    #[error("Metric not found: {0}")]
    NotFound(String),

    #[error("Invalid metric data: {0}")]
    InvalidData(String),

    #[error("Aggregation error: {0}")]
    AggregationError(String),

    #[error("Storage error: {0}")]
    StorageError(String),
}

// ============================================================================
// Metrics Collector
// ============================================================================

/// 指标收集器 trait
#[async_trait]
pub trait MetricsCollector: Send + Sync {
    /// 记录单个数据点
    async fn record(
        &self,
        metric_id: &str,
        value: f64,
        tags: HashMap<String, String>,
    ) -> Result<(), MetricsError>;

    /// 批量记录数据点
    async fn record_batch(
        &self,
        metric_id: &str,
        data_points: Vec<MetricDataPoint>,
    ) -> Result<(), MetricsError>;

    /// 增量计数器
    async fn increment(
        &self,
        metric_id: &str,
        delta: f64,
        tags: HashMap<String, String>,
    ) -> Result<(), MetricsError>;

    /// 记录直方图值
    async fn histogram(
        &self,
        metric_id: &str,
        value: f64,
        tags: HashMap<String, String>,
    ) -> Result<(), MetricsError>;

    /// 记录计时器
    async fn timer(
        &self,
        metric_id: &str,
        duration_ms: i64,
        tags: HashMap<String, String>,
    ) -> Result<(), MetricsError>;
}

/// 内存指标收集器
pub struct InMemoryMetricsCollector {
    data: Arc<RwLock<HashMap<String, Vec<MetricDataPoint>>>>,
    definitions: Arc<RwLock<HashMap<String, MetricDefinition>>>,
    max_points_per_metric: usize,
}

impl InMemoryMetricsCollector {
    pub fn new(max_points_per_metric: usize) -> Self {
        Self {
            data: Arc::new(RwLock::new(HashMap::new())),
            definitions: Arc::new(RwLock::new(HashMap::new())),
            max_points_per_metric,
        }
    }

    /// 注册指标定义
    pub async fn register_metric(&self, definition: MetricDefinition) -> Result<(), MetricsError> {
        let mut definitions = self.definitions.write().await;
        definitions.insert(definition.id.clone(), definition);
        Ok(())
    }

    /// 获取指标定义
    pub async fn get_definition(&self, metric_id: &str) -> Option<MetricDefinition> {
        let definitions = self.definitions.read().await;
        definitions.get(metric_id).cloned()
    }

    /// 清理过期数据
    pub async fn cleanup_expired(&self, retention_hours: i64) -> Result<usize, MetricsError> {
        let cutoff = Utc::now() - Duration::hours(retention_hours);
        let mut data = self.data.write().await;
        let mut removed_count = 0;

        for points in data.values_mut() {
            let original_len = points.len();
            points.retain(|p| p.timestamp > cutoff);
            removed_count += original_len - points.len();
        }

        Ok(removed_count)
    }
}

impl Default for InMemoryMetricsCollector {
    fn default() -> Self {
        Self::new(100000)
    }
}

#[async_trait]
impl MetricsCollector for InMemoryMetricsCollector {
    async fn record(
        &self,
        metric_id: &str,
        value: f64,
        tags: HashMap<String, String>,
    ) -> Result<(), MetricsError> {
        let data_point = MetricDataPoint {
            timestamp: Utc::now(),
            value,
            tags,
        };

        let mut data = self.data.write().await;
        let points = data.entry(metric_id.to_string()).or_insert_with(Vec::new);
        points.push(data_point);

        // 保持数据点数量在限制内
        if points.len() > self.max_points_per_metric {
            let excess = points.len() - self.max_points_per_metric;
            points.drain(0..excess);
        }

        Ok(())
    }

    async fn record_batch(
        &self,
        metric_id: &str,
        data_points: Vec<MetricDataPoint>,
    ) -> Result<(), MetricsError> {
        let mut data = self.data.write().await;
        let points = data.entry(metric_id.to_string()).or_insert_with(Vec::new);
        points.extend(data_points);

        if points.len() > self.max_points_per_metric {
            let excess = points.len() - self.max_points_per_metric;
            points.drain(0..excess);
        }

        Ok(())
    }

    async fn increment(
        &self,
        metric_id: &str,
        delta: f64,
        tags: HashMap<String, String>,
    ) -> Result<(), MetricsError> {
        self.record(metric_id, delta, tags).await
    }

    async fn histogram(
        &self,
        metric_id: &str,
        value: f64,
        tags: HashMap<String, String>,
    ) -> Result<(), MetricsError> {
        self.record(metric_id, value, tags).await
    }

    async fn timer(
        &self,
        metric_id: &str,
        duration_ms: i64,
        tags: HashMap<String, String>,
    ) -> Result<(), MetricsError> {
        self.record(metric_id, duration_ms as f64, tags).await
    }
}

// ============================================================================
// Metrics Aggregator
// ============================================================================

/// 指标聚合器
pub struct MetricsAggregator {
    collector: Arc<dyn MetricsCollector>,
}

impl MetricsAggregator {
    pub fn new(collector: Arc<dyn MetricsCollector>) -> Self {
        Self { collector }
    }

    /// 获取时间序列数据
    pub async fn get_time_series(
        &self,
        metric_id: &str,
        start_time: DateTime<Utc>,
        end_time: DateTime<Utc>,
        granularity: TimeGranularity,
        aggregation: AggregationType,
    ) -> Result<MetricTimeSeries, MetricsError> {
        // 这里简化实现，实际应该从存储中查询
        Ok(MetricTimeSeries {
            metric_id: metric_id.to_string(),
            metric_name: metric_id.to_string(),
            granularity,
            start_time,
            end_time,
            data_points: Vec::new(),
            aggregation,
        })
    }

    /// 计算指标摘要
    pub fn calculate_summary(
        &self,
        metric_id: &str,
        metric_name: &str,
        metric_type: MetricType,
        data_points: &[MetricDataPoint],
        period_start: DateTime<Utc>,
        period_end: DateTime<Utc>,
    ) -> MetricSummary {
        if data_points.is_empty() {
            return MetricSummary {
                metric_id: metric_id.to_string(),
                metric_name: metric_name.to_string(),
                metric_type,
                current_value: 0.0,
                previous_value: None,
                change_percent: None,
                min_value: 0.0,
                max_value: 0.0,
                avg_value: 0.0,
                p50_value: 0.0,
                p90_value: 0.0,
                p99_value: 0.0,
                sample_count: 0,
                period_start,
                period_end,
            };
        }

        let values: Vec<f64> = data_points.iter().map(|p| p.value).collect();
        let mut sorted_values = values.clone();
        sorted_values.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let sum: f64 = values.iter().sum();
        let count = values.len();
        let avg = sum / count as f64;
        let min = sorted_values.first().copied().unwrap_or(0.0);
        let max = sorted_values.last().copied().unwrap_or(0.0);

        let p50 = self.percentile(&sorted_values, 50.0);
        let p90 = self.percentile(&sorted_values, 90.0);
        let p99 = self.percentile(&sorted_values, 99.0);

        let current = values.last().copied().unwrap_or(0.0);

        MetricSummary {
            metric_id: metric_id.to_string(),
            metric_name: metric_name.to_string(),
            metric_type,
            current_value: current,
            previous_value: None,
            change_percent: None,
            min_value: min,
            max_value: max,
            avg_value: avg,
            p50_value: p50,
            p90_value: p90,
            p99_value: p99,
            sample_count: count as i64,
            period_start,
            period_end,
        }
    }

    /// 聚合数据点
    pub fn aggregate(
        &self,
        data_points: &[MetricDataPoint],
        aggregation: AggregationType,
    ) -> f64 {
        if data_points.is_empty() {
            return 0.0;
        }

        let values: Vec<f64> = data_points.iter().map(|p| p.value).collect();

        match aggregation {
            AggregationType::Average => {
                let sum: f64 = values.iter().sum();
                sum / values.len() as f64
            }
            AggregationType::Sum => values.iter().sum(),
            AggregationType::Min => values.iter().cloned().fold(f64::INFINITY, f64::min),
            AggregationType::Max => values.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
            AggregationType::Count => values.len() as f64,
            AggregationType::Percentile50 => {
                let mut sorted = values.clone();
                sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
                self.percentile(&sorted, 50.0)
            }
            AggregationType::Percentile90 => {
                let mut sorted = values.clone();
                sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
                self.percentile(&sorted, 90.0)
            }
            AggregationType::Percentile95 => {
                let mut sorted = values.clone();
                sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
                self.percentile(&sorted, 95.0)
            }
            AggregationType::Percentile99 => {
                let mut sorted = values.clone();
                sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
                self.percentile(&sorted, 99.0)
            }
            AggregationType::Rate => {
                if data_points.len() < 2 {
                    return 0.0;
                }
                let first = data_points.first().unwrap();
                let last = data_points.last().unwrap();
                let duration = (last.timestamp - first.timestamp).num_seconds() as f64;
                if duration > 0.0 {
                    (last.value - first.value) / duration
                } else {
                    0.0
                }
            }
        }
    }

    /// 计算百分位数
    fn percentile(&self, sorted_values: &[f64], percentile: f64) -> f64 {
        if sorted_values.is_empty() {
            return 0.0;
        }

        let index = (percentile / 100.0 * (sorted_values.len() - 1) as f64).round() as usize;
        sorted_values.get(index).copied().unwrap_or(0.0)
    }

    /// 检测异常值
    pub fn detect_anomalies(
        &self,
        data_points: &[MetricDataPoint],
        std_dev_threshold: f64,
    ) -> Vec<MetricDataPoint> {
        if data_points.len() < 3 {
            return Vec::new();
        }

        let values: Vec<f64> = data_points.iter().map(|p| p.value).collect();
        let mean: f64 = values.iter().sum::<f64>() / values.len() as f64;
        let variance: f64 = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / values.len() as f64;
        let std_dev = variance.sqrt();

        data_points
            .iter()
            .filter(|p| (p.value - mean).abs() > std_dev_threshold * std_dev)
            .cloned()
            .collect()
    }
}

// ============================================================================
// Metrics Query Builder
// ============================================================================

/// 指标查询构建器
pub struct MetricsQueryBuilder {
    metric_id: Option<String>,
    metric_type: Option<MetricType>,
    start_time: Option<DateTime<Utc>>,
    end_time: Option<DateTime<Utc>>,
    granularity: Option<TimeGranularity>,
    aggregation: Option<AggregationType>,
    tags: HashMap<String, String>,
    limit: Option<usize>,
}

impl MetricsQueryBuilder {
    pub fn new() -> Self {
        Self {
            metric_id: None,
            metric_type: None,
            start_time: None,
            end_time: None,
            granularity: None,
            aggregation: None,
            tags: HashMap::new(),
            limit: None,
        }
    }

    pub fn metric_id(mut self, id: impl Into<String>) -> Self {
        self.metric_id = Some(id.into());
        self
    }

    pub fn metric_type(mut self, metric_type: MetricType) -> Self {
        self.metric_type = Some(metric_type);
        self
    }

    pub fn time_range(mut self, start: DateTime<Utc>, end: DateTime<Utc>) -> Self {
        self.start_time = Some(start);
        self.end_time = Some(end);
        self
    }

    pub fn granularity(mut self, granularity: TimeGranularity) -> Self {
        self.granularity = Some(granularity);
        self
    }

    pub fn aggregation(mut self, aggregation: AggregationType) -> Self {
        self.aggregation = Some(aggregation);
        self
    }

    pub fn tag(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.tags.insert(key.into(), value.into());
        self
    }

    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }

    pub fn build(self) -> MetricsQuery {
        MetricsQuery {
            metric_id: self.metric_id,
            metric_type: self.metric_type,
            start_time: self.start_time.unwrap_or_else(|| Utc::now() - Duration::hours(1)),
            end_time: self.end_time.unwrap_or_else(Utc::now),
            granularity: self.granularity.unwrap_or(TimeGranularity::Minute),
            aggregation: self.aggregation.unwrap_or(AggregationType::Average),
            tags: self.tags,
            limit: self.limit,
        }
    }
}

impl Default for MetricsQueryBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// 指标查询
#[derive(Debug, Clone)]
pub struct MetricsQuery {
    pub metric_id: Option<String>,
    pub metric_type: Option<MetricType>,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub granularity: TimeGranularity,
    pub aggregation: AggregationType,
    pub tags: HashMap<String, String>,
    pub limit: Option<usize>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_metrics_collector_record() {
        let collector = InMemoryMetricsCollector::new(100);

        let result = collector
            .record("test_metric", 42.0, HashMap::new())
            .await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_metrics_collector_batch() {
        let collector = InMemoryMetricsCollector::new(100);

        let data_points = vec![
            MetricDataPoint {
                timestamp: Utc::now(),
                value: 1.0,
                tags: HashMap::new(),
            },
            MetricDataPoint {
                timestamp: Utc::now(),
                value: 2.0,
                tags: HashMap::new(),
            },
        ];

        let result = collector.record_batch("test_metric", data_points).await;
        assert!(result.is_ok());
    }

    #[test]
    fn test_aggregator_aggregate() {
        let collector = Arc::new(InMemoryMetricsCollector::new(100));
        let aggregator = MetricsAggregator::new(collector);

        let data_points = vec![
            MetricDataPoint {
                timestamp: Utc::now(),
                value: 10.0,
                tags: HashMap::new(),
            },
            MetricDataPoint {
                timestamp: Utc::now(),
                value: 20.0,
                tags: HashMap::new(),
            },
            MetricDataPoint {
                timestamp: Utc::now(),
                value: 30.0,
                tags: HashMap::new(),
            },
        ];

        let avg = aggregator.aggregate(&data_points, AggregationType::Average);
        assert!((avg - 20.0).abs() < 0.001);

        let sum = aggregator.aggregate(&data_points, AggregationType::Sum);
        assert!((sum - 60.0).abs() < 0.001);

        let min = aggregator.aggregate(&data_points, AggregationType::Min);
        assert!((min - 10.0).abs() < 0.001);

        let max = aggregator.aggregate(&data_points, AggregationType::Max);
        assert!((max - 30.0).abs() < 0.001);
    }

    #[test]
    fn test_anomaly_detection() {
        let collector = Arc::new(InMemoryMetricsCollector::new(100));
        let aggregator = MetricsAggregator::new(collector);

        let data_points = vec![
            MetricDataPoint { timestamp: Utc::now(), value: 10.0, tags: HashMap::new() },
            MetricDataPoint { timestamp: Utc::now(), value: 11.0, tags: HashMap::new() },
            MetricDataPoint { timestamp: Utc::now(), value: 10.5, tags: HashMap::new() },
            MetricDataPoint { timestamp: Utc::now(), value: 100.0, tags: HashMap::new() }, // Anomaly
            MetricDataPoint { timestamp: Utc::now(), value: 10.2, tags: HashMap::new() },
        ];

        let anomalies = aggregator.detect_anomalies(&data_points, 2.0);
        assert_eq!(anomalies.len(), 1);
        assert!((anomalies[0].value - 100.0).abs() < 0.001);
    }

    #[test]
    fn test_query_builder() {
        let query = MetricsQueryBuilder::new()
            .metric_id("cpu_usage")
            .metric_type(MetricType::CpuUsage)
            .granularity(TimeGranularity::Minute)
            .aggregation(AggregationType::Average)
            .tag("service", "api")
            .limit(100)
            .build();

        assert_eq!(query.metric_id, Some("cpu_usage".to_string()));
        assert_eq!(query.granularity, TimeGranularity::Minute);
        assert_eq!(query.aggregation, AggregationType::Average);
        assert_eq!(query.tags.get("service"), Some(&"api".to_string()));
        assert_eq!(query.limit, Some(100));
    }
}
