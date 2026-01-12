//! 分析服务数据模型
//!
//! 定义统计分析、预测、异常检测等核心数据结构

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 数据点
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataPoint {
    pub timestamp: Option<chrono::DateTime<chrono::Utc>>,
    pub value: f64,
    pub label: Option<String>,
    pub metadata: HashMap<String, serde_json::Value>,
}

/// 时间序列数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeSeries {
    pub name: String,
    pub points: Vec<DataPoint>,
    pub frequency: Option<TimeFrequency>,
}

/// 时间频率
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TimeFrequency {
    Minutely,
    Hourly,
    Daily,
    Weekly,
    Monthly,
    Quarterly,
    Yearly,
}

/// 数据集
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dataset {
    pub id: String,
    pub name: String,
    pub columns: Vec<Column>,
    pub rows: Vec<Vec<serde_json::Value>>,
    pub row_count: usize,
}

/// 数据列
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Column {
    pub name: String,
    pub data_type: DataType,
    pub nullable: bool,
}

/// 数据类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DataType {
    Integer,
    Float,
    String,
    Boolean,
    DateTime,
    Date,
    Time,
}

// ==================== 统计分析模型 ====================

/// 描述性统计结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DescriptiveStats {
    pub count: usize,
    pub mean: f64,
    pub median: f64,
    pub mode: Option<f64>,
    pub std_dev: f64,
    pub variance: f64,
    pub min: f64,
    pub max: f64,
    pub range: f64,
    pub sum: f64,
    pub quartiles: Quartiles,
    pub skewness: f64,
    pub kurtosis: f64,
}

/// 四分位数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Quartiles {
    pub q1: f64,
    pub q2: f64,
    pub q3: f64,
    pub iqr: f64,
}

/// 相关性分析结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrelationResult {
    pub variables: Vec<String>,
    pub matrix: Vec<Vec<f64>>,
    pub method: CorrelationMethod,
}

/// 相关性计算方法
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CorrelationMethod {
    Pearson,
    Spearman,
    Kendall,
}

/// 回归分析结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegressionResult {
    pub model_type: RegressionType,
    pub coefficients: Vec<f64>,
    pub intercept: f64,
    pub r_squared: f64,
    pub adjusted_r_squared: f64,
    pub mse: f64,
    pub mae: f64,
    pub residuals: Vec<f64>,
    pub p_values: Vec<f64>,
    pub confidence_intervals: Vec<(f64, f64)>,
}

/// 回归类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RegressionType {
    Linear,
    Polynomial,
    Ridge,
    Lasso,
    ElasticNet,
}

/// 假设检验结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HypothesisTestResult {
    pub test_type: HypothesisTestType,
    pub statistic: f64,
    pub p_value: f64,
    pub degrees_of_freedom: Option<f64>,
    pub confidence_level: f64,
    pub reject_null: bool,
    pub effect_size: Option<f64>,
}

/// 假设检验类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HypothesisTestType {
    TTest,
    PairedTTest,
    Anova,
    ChiSquare,
    MannWhitney,
    WilcoxonSignedRank,
    KruskalWallis,
}

/// 分布拟合结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DistributionFitResult {
    pub distribution: DistributionType,
    pub parameters: HashMap<String, f64>,
    pub goodness_of_fit: f64,
    pub aic: f64,
    pub bic: f64,
}

/// 分布类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DistributionType {
    Normal,
    Uniform,
    Exponential,
    Poisson,
    Binomial,
    LogNormal,
    Gamma,
    Beta,
    Weibull,
}

// ==================== 预测分析模型 ====================

/// 预测请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForecastRequest {
    pub series: TimeSeries,
    pub method: ForecastMethod,
    pub horizon: usize,
    pub confidence_level: f64,
    pub parameters: HashMap<String, serde_json::Value>,
}

/// 预测方法
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ForecastMethod {
    /// 移动平均
    MovingAverage,
    /// 指数平滑
    ExponentialSmoothing,
    /// Holt-Winters
    HoltWinters,
    /// ARIMA
    Arima,
    /// Prophet (类似)
    Prophet,
    /// 线性回归
    LinearRegression,
    /// 季节性分解
    SeasonalDecomposition,
}

/// 预测结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForecastResult {
    pub method: ForecastMethod,
    pub predictions: Vec<Prediction>,
    pub model_metrics: ModelMetrics,
    pub seasonality: Option<SeasonalityInfo>,
    pub trend: Option<TrendInfo>,
}

/// 单个预测点
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Prediction {
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub value: f64,
    pub lower_bound: f64,
    pub upper_bound: f64,
}

/// 模型评估指标
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelMetrics {
    pub mse: f64,
    pub rmse: f64,
    pub mae: f64,
    pub mape: f64,
    pub r_squared: f64,
    pub aic: Option<f64>,
    pub bic: Option<f64>,
}

/// 季节性信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeasonalityInfo {
    pub period: usize,
    pub strength: f64,
    pub pattern: Vec<f64>,
}

/// 趋势信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendInfo {
    pub direction: TrendDirection,
    pub slope: f64,
    pub strength: f64,
}

/// 趋势方向
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TrendDirection {
    Increasing,
    Decreasing,
    Stable,
}

// ==================== 异常检测模型 ====================

/// 异常检测请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnomalyDetectionRequest {
    pub data: Vec<DataPoint>,
    pub method: AnomalyDetectionMethod,
    pub sensitivity: f64,
    pub parameters: HashMap<String, serde_json::Value>,
}

/// 异常检测方法
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnomalyDetectionMethod {
    /// Z-Score 方法
    ZScore,
    /// IQR 方法
    Iqr,
    /// 隔离森林
    IsolationForest,
    /// DBSCAN
    Dbscan,
    /// 局部离群因子
    Lof,
    /// 移动平均偏差
    MovingAverageDeviation,
    /// 季节性分解残差
    SeasonalResidual,
}

/// 异常检测结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnomalyDetectionResult {
    pub method: AnomalyDetectionMethod,
    pub anomalies: Vec<Anomaly>,
    pub threshold: f64,
    pub summary: AnomalySummary,
}

/// 异常点
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Anomaly {
    pub index: usize,
    pub timestamp: Option<chrono::DateTime<chrono::Utc>>,
    pub value: f64,
    pub expected_value: f64,
    pub deviation: f64,
    pub score: f64,
    pub severity: AnomalySeverity,
    pub anomaly_type: AnomalyType,
}

/// 异常严重程度
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AnomalySeverity {
    Low,
    Medium,
    High,
    Critical,
}

/// 异常类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnomalyType {
    /// 点异常
    PointAnomaly,
    /// 上下文异常
    ContextualAnomaly,
    /// 集体异常
    CollectiveAnomaly,
}

/// 异常摘要
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnomalySummary {
    pub total_points: usize,
    pub anomaly_count: usize,
    pub anomaly_rate: f64,
    pub severity_distribution: HashMap<String, usize>,
}

// ==================== 聚类分析模型 ====================

/// 聚类请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClusteringRequest {
    pub data: Vec<Vec<f64>>,
    pub method: ClusteringMethod,
    pub n_clusters: Option<usize>,
    pub parameters: HashMap<String, serde_json::Value>,
}

/// 聚类方法
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClusteringMethod {
    /// K-Means
    KMeans,
    /// 层次聚类
    Hierarchical,
    /// DBSCAN
    Dbscan,
    /// 高斯混合模型
    GaussianMixture,
}

/// 聚类结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClusteringResult {
    pub method: ClusteringMethod,
    pub n_clusters: usize,
    pub labels: Vec<i32>,
    pub centroids: Option<Vec<Vec<f64>>>,
    pub metrics: ClusterMetrics,
    pub cluster_info: Vec<ClusterInfo>,
}

/// 聚类评估指标
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClusterMetrics {
    pub silhouette_score: f64,
    pub calinski_harabasz_score: f64,
    pub davies_bouldin_score: f64,
    pub inertia: Option<f64>,
}

/// 聚类信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClusterInfo {
    pub cluster_id: i32,
    pub size: usize,
    pub centroid: Option<Vec<f64>>,
    pub radius: Option<f64>,
}

// ==================== 分析任务模型 ====================

/// 分析任务
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisTask {
    pub id: String,
    pub tenant_id: String,
    pub name: String,
    pub task_type: AnalysisTaskType,
    pub status: TaskStatus,
    pub config: serde_json::Value,
    pub result: Option<serde_json::Value>,
    pub error: Option<String>,
    pub created_by: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub started_at: Option<chrono::DateTime<chrono::Utc>>,
    pub completed_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// 分析任务类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnalysisTaskType {
    DescriptiveStats,
    Correlation,
    Regression,
    HypothesisTest,
    Forecast,
    AnomalyDetection,
    Clustering,
}

/// 任务状态
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TaskStatus {
    Pending,
    Running,
    Completed,
    Failed,
    Cancelled,
}

/// 分析结果摘要
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisSummary {
    pub task_id: String,
    pub task_type: AnalysisTaskType,
    pub key_findings: Vec<String>,
    pub visualizations: Vec<VisualizationSpec>,
    pub recommendations: Vec<String>,
}

/// 可视化规格
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VisualizationSpec {
    pub chart_type: String,
    pub title: String,
    pub data: serde_json::Value,
    pub config: serde_json::Value,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_data_point_serialization() {
        let point = DataPoint {
            timestamp: Some(chrono::Utc::now()),
            value: 42.5,
            label: Some("test".to_string()),
            metadata: HashMap::new(),
        };

        let json = serde_json::to_string(&point).unwrap();
        assert!(json.contains("42.5"));
    }

    #[test]
    fn test_descriptive_stats() {
        let stats = DescriptiveStats {
            count: 100,
            mean: 50.0,
            median: 48.0,
            mode: Some(45.0),
            std_dev: 10.0,
            variance: 100.0,
            min: 20.0,
            max: 80.0,
            range: 60.0,
            sum: 5000.0,
            quartiles: Quartiles {
                q1: 40.0,
                q2: 48.0,
                q3: 60.0,
                iqr: 20.0,
            },
            skewness: 0.1,
            kurtosis: -0.5,
        };

        assert_eq!(stats.count, 100);
        assert_eq!(stats.quartiles.iqr, 20.0);
    }
}
