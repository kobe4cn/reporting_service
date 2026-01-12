//! 分析服务业务逻辑层
//!
//! 提供统计分析、预测、异常检测、聚类等分析功能

use crate::anomaly::{AnomalyDetector, AnomalyError, ClusteringAnalyzer};
use crate::forecasting::{ForecastEngine, ForecastError};
use crate::models::*;
use crate::repositories::{AnalysisResultCache, AnalysisTaskRepository, Repositories, TaskSearchQuery, TaskStatistics};
use crate::statistics::{StatisticsCalculator, StatisticsError};
use std::sync::Arc;
use thiserror::Error;

/// 分析服务错误
#[derive(Debug, Error)]
pub enum AnalyticsError {
    #[error("统计计算错误: {0}")]
    StatisticsError(#[from] StatisticsError),

    #[error("预测错误: {0}")]
    ForecastError(#[from] ForecastError),

    #[error("异常检测错误: {0}")]
    AnomalyError(#[from] AnomalyError),

    #[error("任务未找到: {0}")]
    TaskNotFound(String),

    #[error("任务已存在: {0}")]
    TaskAlreadyExists(String),

    #[error("无效请求: {0}")]
    InvalidRequest(String),

    #[error("仓储错误: {0}")]
    RepositoryError(String),

    #[error("序列化错误: {0}")]
    SerializationError(String),
}

/// 分析服务
pub struct AnalyticsService {
    task_repo: Arc<AnalysisTaskRepository>,
    cache: Arc<AnalysisResultCache>,
    statistics: StatisticsCalculator,
    forecast_engine: ForecastEngine,
    anomaly_detector: AnomalyDetector,
    clustering_analyzer: ClusteringAnalyzer,
}

impl AnalyticsService {
    pub fn new(repositories: &Repositories) -> Self {
        Self {
            task_repo: Arc::clone(&repositories.tasks),
            cache: Arc::clone(&repositories.cache),
            statistics: StatisticsCalculator::new(),
            forecast_engine: ForecastEngine::new(),
            anomaly_detector: AnomalyDetector::new(),
            clustering_analyzer: ClusteringAnalyzer::new(),
        }
    }

    // ==================== 任务管理 ====================

    /// 创建分析任务
    pub async fn create_task(
        &self,
        tenant_id: &str,
        name: &str,
        task_type: AnalysisTaskType,
        config: serde_json::Value,
        created_by: &str,
    ) -> Result<AnalysisTask, AnalyticsError> {
        let task = AnalysisTask {
            id: uuid::Uuid::new_v4().to_string(),
            tenant_id: tenant_id.to_string(),
            name: name.to_string(),
            task_type,
            status: TaskStatus::Pending,
            config,
            result: None,
            error: None,
            created_by: created_by.to_string(),
            created_at: chrono::Utc::now(),
            started_at: None,
            completed_at: None,
        };

        self.task_repo
            .create(task)
            .await
            .map_err(|e| AnalyticsError::RepositoryError(e.to_string()))
    }

    /// 获取任务
    pub async fn get_task(&self, task_id: &str) -> Result<AnalysisTask, AnalyticsError> {
        self.task_repo
            .get(task_id)
            .await
            .map_err(|e| AnalyticsError::TaskNotFound(e.to_string()))
    }

    /// 列出租户任务
    pub async fn list_tasks(
        &self,
        tenant_id: &str,
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> Result<Vec<AnalysisTask>, AnalyticsError> {
        self.task_repo
            .list_by_tenant(tenant_id, limit, offset)
            .await
            .map_err(|e| AnalyticsError::RepositoryError(e.to_string()))
    }

    /// 搜索任务
    pub async fn search_tasks(
        &self,
        query: TaskSearchQuery,
    ) -> Result<Vec<AnalysisTask>, AnalyticsError> {
        self.task_repo
            .search(&query)
            .await
            .map_err(|e| AnalyticsError::RepositoryError(e.to_string()))
    }

    /// 取消任务
    pub async fn cancel_task(&self, task_id: &str) -> Result<AnalysisTask, AnalyticsError> {
        self.task_repo
            .update_status(task_id, TaskStatus::Cancelled)
            .await
            .map_err(|e| AnalyticsError::RepositoryError(e.to_string()))
    }

    /// 删除任务
    pub async fn delete_task(&self, task_id: &str) -> Result<(), AnalyticsError> {
        self.task_repo
            .delete(task_id)
            .await
            .map_err(|e| AnalyticsError::RepositoryError(e.to_string()))
    }

    /// 获取任务统计
    pub async fn get_task_statistics(
        &self,
        tenant_id: &str,
    ) -> Result<TaskStatistics, AnalyticsError> {
        self.task_repo
            .get_statistics(tenant_id)
            .await
            .map_err(|e| AnalyticsError::RepositoryError(e.to_string()))
    }

    // ==================== 同步分析 ====================

    /// 计算描述性统计
    pub fn compute_descriptive_stats(
        &self,
        data: &[f64],
    ) -> Result<DescriptiveStats, AnalyticsError> {
        self.statistics
            .descriptive_stats(data)
            .map_err(AnalyticsError::from)
    }

    /// 计算相关性矩阵
    pub fn compute_correlation(
        &self,
        data: &[Vec<f64>],
        variables: Vec<String>,
        method: CorrelationMethod,
    ) -> Result<CorrelationResult, AnalyticsError> {
        self.statistics
            .correlation_matrix(data, variables, method)
            .map_err(AnalyticsError::from)
    }

    /// 执行线性回归
    pub fn compute_regression(
        &self,
        x: &[Vec<f64>],
        y: &[f64],
    ) -> Result<RegressionResult, AnalyticsError> {
        self.statistics
            .linear_regression(x, y)
            .map_err(AnalyticsError::from)
    }

    /// 执行假设检验
    pub fn compute_hypothesis_test(
        &self,
        test_type: HypothesisTestType,
        sample1: &[f64],
        sample2: Option<&[f64]>,
        confidence_level: f64,
    ) -> Result<HypothesisTestResult, AnalyticsError> {
        self.statistics
            .hypothesis_test(test_type, sample1, sample2, confidence_level)
            .map_err(AnalyticsError::from)
    }

    /// 执行预测
    pub fn compute_forecast(
        &self,
        request: &ForecastRequest,
    ) -> Result<ForecastResult, AnalyticsError> {
        self.forecast_engine
            .forecast(request)
            .map_err(AnalyticsError::from)
    }

    /// 执行异常检测
    pub fn detect_anomalies(
        &self,
        request: &AnomalyDetectionRequest,
    ) -> Result<AnomalyDetectionResult, AnalyticsError> {
        self.anomaly_detector
            .detect(request)
            .map_err(AnalyticsError::from)
    }

    /// 执行聚类分析
    pub fn compute_clustering(
        &self,
        request: &ClusteringRequest,
    ) -> Result<ClusteringResult, AnalyticsError> {
        self.clustering_analyzer
            .cluster(request)
            .map_err(AnalyticsError::from)
    }

    // ==================== 异步任务执行 ====================

    /// 执行分析任务
    pub async fn execute_task(&self, task_id: &str) -> Result<AnalysisTask, AnalyticsError> {
        // 获取任务
        let task = self.get_task(task_id).await?;

        // 更新状态为运行中
        self.task_repo
            .update_status(task_id, TaskStatus::Running)
            .await
            .map_err(|e| AnalyticsError::RepositoryError(e.to_string()))?;

        // 执行分析
        let result = self.execute_analysis(&task).await;

        // 更新任务结果
        match result {
            Ok(result_value) => {
                self.task_repo
                    .set_result(task_id, result_value)
                    .await
                    .map_err(|e| AnalyticsError::RepositoryError(e.to_string()))
            }
            Err(e) => {
                self.task_repo
                    .set_error(task_id, e.to_string())
                    .await
                    .map_err(|e| AnalyticsError::RepositoryError(e.to_string()))
            }
        }
    }

    /// 根据任务配置执行分析
    async fn execute_analysis(
        &self,
        task: &AnalysisTask,
    ) -> Result<serde_json::Value, AnalyticsError> {
        match task.task_type {
            AnalysisTaskType::DescriptiveStats => {
                let data: Vec<f64> = serde_json::from_value(
                    task.config
                        .get("data")
                        .cloned()
                        .ok_or_else(|| AnalyticsError::InvalidRequest("缺少 data 字段".to_string()))?,
                )
                .map_err(|e| AnalyticsError::SerializationError(e.to_string()))?;

                let result = self.compute_descriptive_stats(&data)?;
                serde_json::to_value(result)
                    .map_err(|e| AnalyticsError::SerializationError(e.to_string()))
            }

            AnalysisTaskType::Correlation => {
                let data: Vec<Vec<f64>> = serde_json::from_value(
                    task.config
                        .get("data")
                        .cloned()
                        .ok_or_else(|| AnalyticsError::InvalidRequest("缺少 data 字段".to_string()))?,
                )
                .map_err(|e| AnalyticsError::SerializationError(e.to_string()))?;

                let variables: Vec<String> = serde_json::from_value(
                    task.config
                        .get("variables")
                        .cloned()
                        .unwrap_or_else(|| serde_json::json!([])),
                )
                .map_err(|e| AnalyticsError::SerializationError(e.to_string()))?;

                let method: CorrelationMethod = serde_json::from_value(
                    task.config
                        .get("method")
                        .cloned()
                        .unwrap_or_else(|| serde_json::json!("pearson")),
                )
                .map_err(|e| AnalyticsError::SerializationError(e.to_string()))?;

                let result = self.compute_correlation(&data, variables, method)?;
                serde_json::to_value(result)
                    .map_err(|e| AnalyticsError::SerializationError(e.to_string()))
            }

            AnalysisTaskType::Regression => {
                let x: Vec<Vec<f64>> = serde_json::from_value(
                    task.config
                        .get("x")
                        .cloned()
                        .ok_or_else(|| AnalyticsError::InvalidRequest("缺少 x 字段".to_string()))?,
                )
                .map_err(|e| AnalyticsError::SerializationError(e.to_string()))?;

                let y: Vec<f64> = serde_json::from_value(
                    task.config
                        .get("y")
                        .cloned()
                        .ok_or_else(|| AnalyticsError::InvalidRequest("缺少 y 字段".to_string()))?,
                )
                .map_err(|e| AnalyticsError::SerializationError(e.to_string()))?;

                let result = self.compute_regression(&x, &y)?;
                serde_json::to_value(result)
                    .map_err(|e| AnalyticsError::SerializationError(e.to_string()))
            }

            AnalysisTaskType::HypothesisTest => {
                let test_type: HypothesisTestType = serde_json::from_value(
                    task.config
                        .get("test_type")
                        .cloned()
                        .ok_or_else(|| AnalyticsError::InvalidRequest("缺少 test_type 字段".to_string()))?,
                )
                .map_err(|e| AnalyticsError::SerializationError(e.to_string()))?;

                let sample1: Vec<f64> = serde_json::from_value(
                    task.config
                        .get("sample1")
                        .cloned()
                        .ok_or_else(|| AnalyticsError::InvalidRequest("缺少 sample1 字段".to_string()))?,
                )
                .map_err(|e| AnalyticsError::SerializationError(e.to_string()))?;

                let sample2: Option<Vec<f64>> = task
                    .config
                    .get("sample2")
                    .map(|v| serde_json::from_value(v.clone()))
                    .transpose()
                    .map_err(|e| AnalyticsError::SerializationError(e.to_string()))?;

                let confidence_level = task
                    .config
                    .get("confidence_level")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.95);

                let result = self.compute_hypothesis_test(
                    test_type,
                    &sample1,
                    sample2.as_deref(),
                    confidence_level,
                )?;
                serde_json::to_value(result)
                    .map_err(|e| AnalyticsError::SerializationError(e.to_string()))
            }

            AnalysisTaskType::Forecast => {
                let request: ForecastRequest = serde_json::from_value(task.config.clone())
                    .map_err(|e| AnalyticsError::SerializationError(e.to_string()))?;

                let result = self.compute_forecast(&request)?;
                serde_json::to_value(result)
                    .map_err(|e| AnalyticsError::SerializationError(e.to_string()))
            }

            AnalysisTaskType::AnomalyDetection => {
                let request: AnomalyDetectionRequest = serde_json::from_value(task.config.clone())
                    .map_err(|e| AnalyticsError::SerializationError(e.to_string()))?;

                let result = self.detect_anomalies(&request)?;
                serde_json::to_value(result)
                    .map_err(|e| AnalyticsError::SerializationError(e.to_string()))
            }

            AnalysisTaskType::Clustering => {
                let request: ClusteringRequest = serde_json::from_value(task.config.clone())
                    .map_err(|e| AnalyticsError::SerializationError(e.to_string()))?;

                let result = self.compute_clustering(&request)?;
                serde_json::to_value(result)
                    .map_err(|e| AnalyticsError::SerializationError(e.to_string()))
            }
        }
    }

    // ==================== 缓存管理 ====================

    /// 获取缓存的分析结果
    pub async fn get_cached_result(&self, cache_key: &str) -> Option<serde_json::Value> {
        self.cache.get(cache_key).await
    }

    /// 缓存分析结果
    pub async fn cache_result(
        &self,
        cache_key: &str,
        result: serde_json::Value,
        ttl_seconds: i64,
    ) -> Result<(), AnalyticsError> {
        self.cache
            .set(cache_key, result, ttl_seconds)
            .await
            .map_err(|e| AnalyticsError::RepositoryError(e.to_string()))
    }

    /// 清除租户缓存
    pub async fn invalidate_tenant_cache(&self, tenant_id: &str) -> usize {
        self.cache.invalidate_tenant(tenant_id).await
    }

    // ==================== 便捷分析方法 ====================

    /// 快速统计分析
    pub fn quick_stats(&self, data: &[f64]) -> Result<QuickStatsResult, AnalyticsError> {
        let stats = self.compute_descriptive_stats(data)?;

        Ok(QuickStatsResult {
            count: stats.count,
            mean: stats.mean,
            median: stats.median,
            std_dev: stats.std_dev,
            min: stats.min,
            max: stats.max,
            q1: stats.quartiles.q1,
            q3: stats.quartiles.q3,
        })
    }

    /// 趋势分析
    pub fn analyze_trend(&self, series: &TimeSeries) -> Result<TrendAnalysisResult, AnalyticsError> {
        if series.points.len() < 2 {
            return Err(AnalyticsError::InvalidRequest(
                "至少需要2个数据点进行趋势分析".to_string(),
            ));
        }

        let values: Vec<f64> = series.points.iter().map(|p| p.value).collect();
        let n = values.len();

        // 计算线性趋势
        let x: Vec<f64> = (0..n).map(|i| i as f64).collect();
        let x_mean = x.iter().sum::<f64>() / n as f64;
        let y_mean = values.iter().sum::<f64>() / n as f64;

        let numerator: f64 = x
            .iter()
            .zip(values.iter())
            .map(|(xi, yi)| (xi - x_mean) * (yi - y_mean))
            .sum();
        let denominator: f64 = x.iter().map(|xi| (xi - x_mean).powi(2)).sum();

        let slope = if denominator != 0.0 {
            numerator / denominator
        } else {
            0.0
        };

        let direction = if slope > 0.01 {
            TrendDirection::Increasing
        } else if slope < -0.01 {
            TrendDirection::Decreasing
        } else {
            TrendDirection::Stable
        };

        // 计算趋势强度（R²）
        let ss_res: f64 = values
            .iter()
            .enumerate()
            .map(|(i, yi)| {
                let y_pred = y_mean + slope * (i as f64 - x_mean);
                (yi - y_pred).powi(2)
            })
            .sum();

        let ss_tot: f64 = values.iter().map(|yi| (yi - y_mean).powi(2)).sum();

        let r_squared = if ss_tot != 0.0 {
            1.0 - ss_res / ss_tot
        } else {
            0.0
        };

        // 检测季节性
        let seasonality = self.forecast_engine.detect_seasonality(series);

        Ok(TrendAnalysisResult {
            direction,
            slope,
            strength: r_squared,
            seasonality,
            change_rate: if values[0] != 0.0 {
                (values[n - 1] - values[0]) / values[0] * 100.0
            } else {
                0.0
            },
        })
    }

    /// 数据质量评估
    pub fn assess_data_quality(&self, data: &[f64]) -> DataQualityReport {
        let n = data.len();

        // 统计缺失值（NaN）
        let missing_count = data.iter().filter(|v| v.is_nan()).count();

        // 统计无穷值
        let infinite_count = data.iter().filter(|v| v.is_infinite()).count();

        // 计算有效数据的统计信息
        let valid_data: Vec<f64> = data
            .iter()
            .filter(|v| !v.is_nan() && !v.is_infinite())
            .cloned()
            .collect();

        let valid_count = valid_data.len();

        // 检测异常值
        let outlier_count = if valid_count >= 3 {
            let mut sorted = valid_data.clone();
            sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());

            let q1 = sorted[valid_count / 4];
            let q3 = sorted[3 * valid_count / 4];
            let iqr = q3 - q1;
            let lower = q1 - 1.5 * iqr;
            let upper = q3 + 1.5 * iqr;

            valid_data
                .iter()
                .filter(|v| **v < lower || **v > upper)
                .count()
        } else {
            0
        };

        // 检测重复值
        let unique_count = {
            let mut unique = valid_data.clone();
            unique.sort_by(|a, b| a.partial_cmp(b).unwrap());
            unique.dedup();
            unique.len()
        };
        let duplicate_count = valid_count.saturating_sub(unique_count);

        // 计算质量分数
        let completeness = if n > 0 {
            valid_count as f64 / n as f64
        } else {
            0.0
        };

        let validity = if n > 0 {
            (n - missing_count - infinite_count) as f64 / n as f64
        } else {
            0.0
        };

        let uniqueness = if valid_count > 0 {
            unique_count as f64 / valid_count as f64
        } else {
            0.0
        };

        let outlier_rate = if valid_count > 0 {
            outlier_count as f64 / valid_count as f64
        } else {
            0.0
        };

        let quality_score = (completeness * 0.4
            + validity * 0.3
            + uniqueness * 0.2
            + (1.0 - outlier_rate) * 0.1)
            * 100.0;

        DataQualityReport {
            total_count: n,
            valid_count,
            missing_count,
            infinite_count,
            outlier_count,
            duplicate_count,
            completeness,
            validity,
            uniqueness,
            quality_score,
        }
    }
}

/// 创建分析服务
pub fn create_analytics_service(repositories: &Repositories) -> AnalyticsService {
    AnalyticsService::new(repositories)
}

/// 快速统计结果
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct QuickStatsResult {
    pub count: usize,
    pub mean: f64,
    pub median: f64,
    pub std_dev: f64,
    pub min: f64,
    pub max: f64,
    pub q1: f64,
    pub q3: f64,
}

/// 趋势分析结果
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TrendAnalysisResult {
    pub direction: TrendDirection,
    pub slope: f64,
    pub strength: f64,
    pub seasonality: Option<SeasonalityInfo>,
    pub change_rate: f64,
}

/// 数据质量报告
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DataQualityReport {
    pub total_count: usize,
    pub valid_count: usize,
    pub missing_count: usize,
    pub infinite_count: usize,
    pub outlier_count: usize,
    pub duplicate_count: usize,
    pub completeness: f64,
    pub validity: f64,
    pub uniqueness: f64,
    pub quality_score: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_service() -> AnalyticsService {
        let repos = Repositories::new();
        AnalyticsService::new(&repos)
    }

    #[test]
    fn test_quick_stats() {
        let service = create_test_service();
        let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];

        let result = service.quick_stats(&data).unwrap();

        assert_eq!(result.count, 10);
        assert!((result.mean - 5.5).abs() < 0.001);
        assert!((result.min - 1.0).abs() < 0.001);
        assert!((result.max - 10.0).abs() < 0.001);
    }

    #[test]
    fn test_data_quality() {
        let service = create_test_service();
        let data = vec![1.0, 2.0, 3.0, f64::NAN, 5.0, 100.0]; // 含 NaN 和异常值

        let report = service.assess_data_quality(&data);

        assert_eq!(report.total_count, 6);
        assert_eq!(report.missing_count, 1);
        assert_eq!(report.valid_count, 5);
        assert!(report.quality_score < 100.0);
    }

    #[tokio::test]
    async fn test_task_lifecycle() {
        let repos = Repositories::new();
        let service = AnalyticsService::new(&repos);

        // 创建任务
        let task = service
            .create_task(
                "tenant-1",
                "Test Stats",
                AnalysisTaskType::DescriptiveStats,
                serde_json::json!({
                    "data": [1.0, 2.0, 3.0, 4.0, 5.0]
                }),
                "user-1",
            )
            .await
            .unwrap();

        assert_eq!(task.name, "Test Stats");
        assert!(matches!(task.status, TaskStatus::Pending));

        // 执行任务
        let executed = service.execute_task(&task.id).await.unwrap();
        assert!(matches!(executed.status, TaskStatus::Completed));
        assert!(executed.result.is_some());
    }
}
