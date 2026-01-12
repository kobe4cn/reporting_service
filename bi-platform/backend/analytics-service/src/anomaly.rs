//! 异常检测模块
//!
//! 提供多种异常检测算法：Z-Score、IQR、隔离森林、DBSCAN、LOF 等

use crate::models::{
    Anomaly, AnomalyDetectionMethod, AnomalyDetectionRequest, AnomalyDetectionResult,
    AnomalySeverity, AnomalySummary, AnomalyType, DataPoint,
};
use std::collections::HashMap;
use thiserror::Error;

/// 异常检测错误
#[derive(Debug, Error)]
pub enum AnomalyError {
    #[error("数据不足: 至少需要 {required} 个数据点，实际 {actual}")]
    InsufficientData { required: usize, actual: usize },

    #[error("无效参数: {0}")]
    InvalidParameter(String),

    #[error("计算错误: {0}")]
    CalculationError(String),
}

/// 异常检测引擎
pub struct AnomalyDetector;

impl AnomalyDetector {
    pub fn new() -> Self {
        Self
    }

    /// 执行异常检测
    pub fn detect(
        &self,
        request: &AnomalyDetectionRequest,
    ) -> Result<AnomalyDetectionResult, AnomalyError> {
        if request.data.len() < 3 {
            return Err(AnomalyError::InsufficientData {
                required: 3,
                actual: request.data.len(),
            });
        }

        match request.method {
            AnomalyDetectionMethod::ZScore => self.detect_zscore(request),
            AnomalyDetectionMethod::Iqr => self.detect_iqr(request),
            AnomalyDetectionMethod::IsolationForest => self.detect_isolation_forest(request),
            AnomalyDetectionMethod::Dbscan => self.detect_dbscan(request),
            AnomalyDetectionMethod::Lof => self.detect_lof(request),
            AnomalyDetectionMethod::MovingAverageDeviation => {
                self.detect_moving_average_deviation(request)
            }
            AnomalyDetectionMethod::SeasonalResidual => self.detect_seasonal_residual(request),
        }
    }

    /// Z-Score 方法检测异常
    fn detect_zscore(
        &self,
        request: &AnomalyDetectionRequest,
    ) -> Result<AnomalyDetectionResult, AnomalyError> {
        let values: Vec<f64> = request.data.iter().map(|p| p.value).collect();
        let n = values.len() as f64;

        let mean = values.iter().sum::<f64>() / n;
        let variance = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n;
        let std_dev = variance.sqrt();

        if std_dev == 0.0 {
            return Ok(AnomalyDetectionResult {
                method: AnomalyDetectionMethod::ZScore,
                anomalies: vec![],
                threshold: 0.0,
                summary: self.create_summary(request.data.len(), &[]),
            });
        }

        // 根据敏感度调整阈值（敏感度越高，阈值越低，检测到的异常越多）
        let threshold = 3.0 - (request.sensitivity * 2.0).min(2.5);

        let mut anomalies = Vec::new();

        for (i, point) in request.data.iter().enumerate() {
            let z_score = (point.value - mean).abs() / std_dev;

            if z_score > threshold {
                let severity = self.calculate_severity(z_score, threshold);
                anomalies.push(Anomaly {
                    index: i,
                    timestamp: point.timestamp,
                    value: point.value,
                    expected_value: mean,
                    deviation: point.value - mean,
                    score: z_score,
                    severity,
                    anomaly_type: AnomalyType::PointAnomaly,
                });
            }
        }

        Ok(AnomalyDetectionResult {
            method: AnomalyDetectionMethod::ZScore,
            anomalies: anomalies.clone(),
            threshold,
            summary: self.create_summary(request.data.len(), &anomalies),
        })
    }

    /// IQR 方法检测异常
    fn detect_iqr(
        &self,
        request: &AnomalyDetectionRequest,
    ) -> Result<AnomalyDetectionResult, AnomalyError> {
        let mut values: Vec<f64> = request.data.iter().map(|p| p.value).collect();
        values.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let n = values.len();
        let q1 = self.percentile(&values, 25.0);
        let q3 = self.percentile(&values, 75.0);
        let iqr = q3 - q1;

        // 根据敏感度调整乘数（标准是1.5，敏感度高时降低）
        let multiplier = 1.5 * (1.0 - request.sensitivity * 0.5);
        let lower_bound = q1 - multiplier * iqr;
        let upper_bound = q3 + multiplier * iqr;

        let median = self.percentile(&values, 50.0);
        let mut anomalies = Vec::new();

        for (i, point) in request.data.iter().enumerate() {
            if point.value < lower_bound || point.value > upper_bound {
                let deviation = if point.value < lower_bound {
                    lower_bound - point.value
                } else {
                    point.value - upper_bound
                };
                let score = deviation / iqr.max(0.001);
                let severity = self.calculate_severity(score, 1.0);

                anomalies.push(Anomaly {
                    index: i,
                    timestamp: point.timestamp,
                    value: point.value,
                    expected_value: median,
                    deviation: point.value - median,
                    score,
                    severity,
                    anomaly_type: AnomalyType::PointAnomaly,
                });
            }
        }

        Ok(AnomalyDetectionResult {
            method: AnomalyDetectionMethod::Iqr,
            anomalies: anomalies.clone(),
            threshold: multiplier,
            summary: self.create_summary(request.data.len(), &anomalies),
        })
    }

    /// 隔离森林方法（简化实现）
    fn detect_isolation_forest(
        &self,
        request: &AnomalyDetectionRequest,
    ) -> Result<AnomalyDetectionResult, AnomalyError> {
        let values: Vec<f64> = request.data.iter().map(|p| p.value).collect();
        let n = values.len();

        // 获取参数
        let n_trees = request
            .parameters
            .get("n_trees")
            .and_then(|v| v.as_u64())
            .unwrap_or(100) as usize;
        let sample_size = request
            .parameters
            .get("sample_size")
            .and_then(|v| v.as_u64())
            .unwrap_or(256.min(n as u64)) as usize;

        // 计算每个点的异常分数
        let mut anomaly_scores: Vec<f64> = Vec::with_capacity(n);

        for value in &values {
            // 简化的隔离森林：使用多棵随机树计算平均路径长度
            let avg_path_length = self.compute_isolation_score(*value, &values, n_trees, sample_size);
            anomaly_scores.push(avg_path_length);
        }

        // 标准化分数
        let max_score = anomaly_scores.iter().cloned().fold(f64::MIN, f64::max);
        let min_score = anomaly_scores.iter().cloned().fold(f64::MAX, f64::min);
        let score_range = (max_score - min_score).max(0.001);

        let normalized_scores: Vec<f64> = anomaly_scores
            .iter()
            .map(|s| (s - min_score) / score_range)
            .collect();

        // 根据敏感度设置阈值
        let threshold = 1.0 - request.sensitivity * 0.5;
        let mean = values.iter().sum::<f64>() / n as f64;

        let mut anomalies = Vec::new();
        for (i, (point, &score)) in request.data.iter().zip(normalized_scores.iter()).enumerate() {
            if score > threshold {
                let severity = self.calculate_severity(score, threshold);
                anomalies.push(Anomaly {
                    index: i,
                    timestamp: point.timestamp,
                    value: point.value,
                    expected_value: mean,
                    deviation: point.value - mean,
                    score,
                    severity,
                    anomaly_type: AnomalyType::PointAnomaly,
                });
            }
        }

        Ok(AnomalyDetectionResult {
            method: AnomalyDetectionMethod::IsolationForest,
            anomalies: anomalies.clone(),
            threshold,
            summary: self.create_summary(request.data.len(), &anomalies),
        })
    }

    /// 计算隔离分数（简化实现）
    fn compute_isolation_score(
        &self,
        value: f64,
        all_values: &[f64],
        n_trees: usize,
        sample_size: usize,
    ) -> f64 {
        let mut total_path_length = 0.0;

        // 简化实现：使用值到其他点的距离来估计异常程度
        let n = all_values.len().min(sample_size);

        for _ in 0..n_trees {
            // 计算到随机采样点的平均距离
            let mut distances: Vec<f64> = all_values
                .iter()
                .take(n)
                .map(|v| (value - v).abs())
                .collect();
            distances.sort_by(|a, b| a.partial_cmp(b).unwrap());

            // 路径长度与最近邻距离成正比（异常点距离较远）
            let avg_distance = distances.iter().take(5).sum::<f64>() / 5.0;
            total_path_length += avg_distance;
        }

        total_path_length / n_trees as f64
    }

    /// DBSCAN 方法检测异常（噪声点为异常）
    fn detect_dbscan(
        &self,
        request: &AnomalyDetectionRequest,
    ) -> Result<AnomalyDetectionResult, AnomalyError> {
        let values: Vec<f64> = request.data.iter().map(|p| p.value).collect();
        let n = values.len();

        // 获取参数
        let eps = request
            .parameters
            .get("eps")
            .and_then(|v| v.as_f64())
            .unwrap_or_else(|| {
                // 自动计算 eps：使用数据标准差的一定比例
                let mean = values.iter().sum::<f64>() / n as f64;
                let variance = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n as f64;
                variance.sqrt() * (1.0 - request.sensitivity * 0.5)
            });

        let min_pts = request
            .parameters
            .get("min_pts")
            .and_then(|v| v.as_u64())
            .unwrap_or(3) as usize;

        // 执行 DBSCAN 聚类
        let labels = self.dbscan_1d(&values, eps, min_pts);

        let mean = values.iter().sum::<f64>() / n as f64;
        let mut anomalies = Vec::new();

        for (i, (point, &label)) in request.data.iter().zip(labels.iter()).enumerate() {
            // 噪声点（label = -1）被视为异常
            if label == -1 {
                // 计算到最近邻的距离作为分数
                let min_distance = values
                    .iter()
                    .enumerate()
                    .filter(|(j, _)| *j != i)
                    .map(|(_, v)| (point.value - v).abs())
                    .fold(f64::MAX, f64::min);

                let score = min_distance / eps.max(0.001);
                let severity = self.calculate_severity(score, 1.0);

                anomalies.push(Anomaly {
                    index: i,
                    timestamp: point.timestamp,
                    value: point.value,
                    expected_value: mean,
                    deviation: point.value - mean,
                    score,
                    severity,
                    anomaly_type: AnomalyType::PointAnomaly,
                });
            }
        }

        Ok(AnomalyDetectionResult {
            method: AnomalyDetectionMethod::Dbscan,
            anomalies: anomalies.clone(),
            threshold: eps,
            summary: self.create_summary(request.data.len(), &anomalies),
        })
    }

    /// 1D DBSCAN 实现
    fn dbscan_1d(&self, values: &[f64], eps: f64, min_pts: usize) -> Vec<i32> {
        let n = values.len();
        let mut labels = vec![-1i32; n]; // -1 表示噪声
        let mut cluster_id = 0;

        for i in 0..n {
            if labels[i] != -1 {
                continue;
            }

            // 找到邻域内的点
            let neighbors: Vec<usize> = (0..n)
                .filter(|&j| (values[i] - values[j]).abs() <= eps)
                .collect();

            if neighbors.len() < min_pts {
                // 标记为噪声（暂时）
                continue;
            }

            // 开始新聚类
            labels[i] = cluster_id;
            let mut seed_set: Vec<usize> = neighbors.into_iter().filter(|&j| j != i).collect();

            while let Some(q) = seed_set.pop() {
                if labels[q] == -1 {
                    labels[q] = cluster_id;
                }

                if labels[q] != -1 && labels[q] != cluster_id {
                    continue;
                }

                labels[q] = cluster_id;

                let q_neighbors: Vec<usize> = (0..n)
                    .filter(|&j| (values[q] - values[j]).abs() <= eps)
                    .collect();

                if q_neighbors.len() >= min_pts {
                    for neighbor in q_neighbors {
                        if labels[neighbor] == -1 || labels[neighbor] == -1 {
                            if !seed_set.contains(&neighbor) {
                                seed_set.push(neighbor);
                            }
                        }
                    }
                }
            }

            cluster_id += 1;
        }

        labels
    }

    /// LOF (局部离群因子) 方法
    fn detect_lof(
        &self,
        request: &AnomalyDetectionRequest,
    ) -> Result<AnomalyDetectionResult, AnomalyError> {
        let values: Vec<f64> = request.data.iter().map(|p| p.value).collect();
        let n = values.len();

        let k = request
            .parameters
            .get("k")
            .and_then(|v| v.as_u64())
            .unwrap_or(5.min(n as u64 - 1)) as usize;

        if k >= n {
            return Err(AnomalyError::InvalidParameter(format!(
                "k ({}) 必须小于数据点数 ({})",
                k, n
            )));
        }

        // 计算 LOF 分数
        let lof_scores = self.compute_lof(&values, k);

        // LOF > 1 表示异常，根据敏感度调整阈值
        let threshold = 1.0 + (1.0 - request.sensitivity) * 0.5;
        let mean = values.iter().sum::<f64>() / n as f64;

        let mut anomalies = Vec::new();
        for (i, (point, &lof)) in request.data.iter().zip(lof_scores.iter()).enumerate() {
            if lof > threshold {
                let severity = self.calculate_severity(lof, threshold);
                anomalies.push(Anomaly {
                    index: i,
                    timestamp: point.timestamp,
                    value: point.value,
                    expected_value: mean,
                    deviation: point.value - mean,
                    score: lof,
                    severity,
                    anomaly_type: AnomalyType::ContextualAnomaly,
                });
            }
        }

        Ok(AnomalyDetectionResult {
            method: AnomalyDetectionMethod::Lof,
            anomalies: anomalies.clone(),
            threshold,
            summary: self.create_summary(request.data.len(), &anomalies),
        })
    }

    /// 计算 LOF 分数
    fn compute_lof(&self, values: &[f64], k: usize) -> Vec<f64> {
        let n = values.len();

        // 计算每个点到其他所有点的距离
        let mut distances: Vec<Vec<(usize, f64)>> = Vec::with_capacity(n);
        for i in 0..n {
            let mut dists: Vec<(usize, f64)> = (0..n)
                .filter(|&j| j != i)
                .map(|j| (j, (values[i] - values[j]).abs()))
                .collect();
            dists.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
            distances.push(dists);
        }

        // k-距离
        let k_distances: Vec<f64> = distances
            .iter()
            .map(|d| d.get(k - 1).map(|(_, dist)| *dist).unwrap_or(0.0))
            .collect();

        // 可达距离
        let reachability_distance = |i: usize, j: usize| -> f64 {
            let dist = (values[i] - values[j]).abs();
            dist.max(k_distances[j])
        };

        // 局部可达密度 (LRD)
        let lrds: Vec<f64> = (0..n)
            .map(|i| {
                let k_neighbors: Vec<usize> =
                    distances[i].iter().take(k).map(|(j, _)| *j).collect();
                let sum_rd: f64 = k_neighbors
                    .iter()
                    .map(|&j| reachability_distance(i, j))
                    .sum();
                if sum_rd == 0.0 {
                    1.0
                } else {
                    k as f64 / sum_rd
                }
            })
            .collect();

        // LOF 分数
        (0..n)
            .map(|i| {
                let k_neighbors: Vec<usize> =
                    distances[i].iter().take(k).map(|(j, _)| *j).collect();
                let sum_lrd_ratio: f64 = k_neighbors.iter().map(|&j| lrds[j] / lrds[i]).sum();
                sum_lrd_ratio / k as f64
            })
            .collect()
    }

    /// 移动平均偏差方法
    fn detect_moving_average_deviation(
        &self,
        request: &AnomalyDetectionRequest,
    ) -> Result<AnomalyDetectionResult, AnomalyError> {
        let values: Vec<f64> = request.data.iter().map(|p| p.value).collect();
        let n = values.len();

        let window = request
            .parameters
            .get("window")
            .and_then(|v| v.as_u64())
            .unwrap_or(7) as usize;

        if window > n {
            return Err(AnomalyError::InvalidParameter(format!(
                "窗口大小 ({}) 不能大于数据点数 ({})",
                window, n
            )));
        }

        // 计算移动平均和移动标准差
        let mut ma = vec![0.0; n];
        let mut ma_std = vec![0.0; n];

        for i in 0..n {
            let start = if i >= window { i - window + 1 } else { 0 };
            let window_values: Vec<f64> = values[start..=i].to_vec();
            let window_n = window_values.len() as f64;

            let mean = window_values.iter().sum::<f64>() / window_n;
            let variance = window_values
                .iter()
                .map(|v| (v - mean).powi(2))
                .sum::<f64>()
                / window_n;

            ma[i] = mean;
            ma_std[i] = variance.sqrt();
        }

        // 根据敏感度设置阈值（标准差的倍数）
        let threshold = 2.0 + (1.0 - request.sensitivity) * 1.5;

        let mut anomalies = Vec::new();
        for (i, point) in request.data.iter().enumerate() {
            if ma_std[i] > 0.0 {
                let deviation = (point.value - ma[i]).abs();
                let z = deviation / ma_std[i];

                if z > threshold {
                    let severity = self.calculate_severity(z, threshold);
                    anomalies.push(Anomaly {
                        index: i,
                        timestamp: point.timestamp,
                        value: point.value,
                        expected_value: ma[i],
                        deviation: point.value - ma[i],
                        score: z,
                        severity,
                        anomaly_type: AnomalyType::ContextualAnomaly,
                    });
                }
            }
        }

        Ok(AnomalyDetectionResult {
            method: AnomalyDetectionMethod::MovingAverageDeviation,
            anomalies: anomalies.clone(),
            threshold,
            summary: self.create_summary(request.data.len(), &anomalies),
        })
    }

    /// 季节性残差方法
    fn detect_seasonal_residual(
        &self,
        request: &AnomalyDetectionRequest,
    ) -> Result<AnomalyDetectionResult, AnomalyError> {
        let values: Vec<f64> = request.data.iter().map(|p| p.value).collect();
        let n = values.len();

        let period = request
            .parameters
            .get("period")
            .and_then(|v| v.as_u64())
            .unwrap_or(7) as usize;

        if period > n / 2 {
            return Err(AnomalyError::InvalidParameter(format!(
                "周期 ({}) 不能大于数据长度的一半 ({})",
                period,
                n / 2
            )));
        }

        // 简单季节性分解：计算每个季节位置的平均值
        let mut seasonal = vec![0.0; period];
        let mut counts = vec![0usize; period];

        for (i, &v) in values.iter().enumerate() {
            let season_idx = i % period;
            seasonal[season_idx] += v;
            counts[season_idx] += 1;
        }

        for i in 0..period {
            if counts[i] > 0 {
                seasonal[i] /= counts[i] as f64;
            }
        }

        // 计算残差
        let residuals: Vec<f64> = values
            .iter()
            .enumerate()
            .map(|(i, v)| v - seasonal[i % period])
            .collect();

        // 对残差使用 Z-Score 方法检测异常
        let residual_mean = residuals.iter().sum::<f64>() / n as f64;
        let residual_variance = residuals
            .iter()
            .map(|r| (r - residual_mean).powi(2))
            .sum::<f64>()
            / n as f64;
        let residual_std = residual_variance.sqrt();

        let threshold = 2.0 + (1.0 - request.sensitivity) * 1.5;

        let mut anomalies = Vec::new();
        for (i, point) in request.data.iter().enumerate() {
            if residual_std > 0.0 {
                let z = (residuals[i] - residual_mean).abs() / residual_std;

                if z > threshold {
                    let expected = seasonal[i % period];
                    let severity = self.calculate_severity(z, threshold);
                    anomalies.push(Anomaly {
                        index: i,
                        timestamp: point.timestamp,
                        value: point.value,
                        expected_value: expected,
                        deviation: point.value - expected,
                        score: z,
                        severity,
                        anomaly_type: AnomalyType::ContextualAnomaly,
                    });
                }
            }
        }

        Ok(AnomalyDetectionResult {
            method: AnomalyDetectionMethod::SeasonalResidual,
            anomalies: anomalies.clone(),
            threshold,
            summary: self.create_summary(request.data.len(), &anomalies),
        })
    }

    /// 计算百分位数
    fn percentile(&self, sorted_values: &[f64], p: f64) -> f64 {
        let n = sorted_values.len();
        if n == 0 {
            return 0.0;
        }
        if n == 1 {
            return sorted_values[0];
        }

        let k = (p / 100.0) * (n - 1) as f64;
        let f = k.floor() as usize;
        let c = k.ceil() as usize;

        if f == c {
            sorted_values[f]
        } else {
            sorted_values[f] * (c as f64 - k) + sorted_values[c] * (k - f as f64)
        }
    }

    /// 根据分数计算严重程度
    fn calculate_severity(&self, score: f64, threshold: f64) -> AnomalySeverity {
        let ratio = score / threshold;
        if ratio > 3.0 {
            AnomalySeverity::Critical
        } else if ratio > 2.0 {
            AnomalySeverity::High
        } else if ratio > 1.5 {
            AnomalySeverity::Medium
        } else {
            AnomalySeverity::Low
        }
    }

    /// 创建异常摘要
    fn create_summary(&self, total_points: usize, anomalies: &[Anomaly]) -> AnomalySummary {
        let mut severity_distribution: HashMap<String, usize> = HashMap::new();

        for anomaly in anomalies {
            let severity_str = match anomaly.severity {
                AnomalySeverity::Low => "low",
                AnomalySeverity::Medium => "medium",
                AnomalySeverity::High => "high",
                AnomalySeverity::Critical => "critical",
            };
            *severity_distribution.entry(severity_str.to_string()).or_insert(0) += 1;
        }

        AnomalySummary {
            total_points,
            anomaly_count: anomalies.len(),
            anomaly_rate: if total_points > 0 {
                anomalies.len() as f64 / total_points as f64
            } else {
                0.0
            },
            severity_distribution,
        }
    }
}

impl Default for AnomalyDetector {
    fn default() -> Self {
        Self::new()
    }
}

// ==================== 聚类分析 ====================

use crate::models::{
    ClusterInfo, ClusterMetrics, ClusteringMethod, ClusteringRequest, ClusteringResult,
};

/// 聚类分析器
pub struct ClusteringAnalyzer;

impl ClusteringAnalyzer {
    pub fn new() -> Self {
        Self
    }

    /// 执行聚类分析
    pub fn cluster(&self, request: &ClusteringRequest) -> Result<ClusteringResult, AnomalyError> {
        if request.data.is_empty() {
            return Err(AnomalyError::InsufficientData {
                required: 1,
                actual: 0,
            });
        }

        match request.method {
            ClusteringMethod::KMeans => self.kmeans(request),
            ClusteringMethod::Hierarchical => self.hierarchical(request),
            ClusteringMethod::Dbscan => self.dbscan_cluster(request),
            ClusteringMethod::GaussianMixture => self.gaussian_mixture(request),
        }
    }

    /// K-Means 聚类
    fn kmeans(&self, request: &ClusteringRequest) -> Result<ClusteringResult, AnomalyError> {
        let n = request.data.len();
        let k = request.n_clusters.unwrap_or(3);

        if k > n {
            return Err(AnomalyError::InvalidParameter(format!(
                "聚类数 ({}) 不能大于数据点数 ({})",
                k, n
            )));
        }

        let max_iterations = request
            .parameters
            .get("max_iterations")
            .and_then(|v| v.as_u64())
            .unwrap_or(100) as usize;

        // 初始化质心（使用前 k 个点）
        let dim = request.data[0].len();
        let mut centroids: Vec<Vec<f64>> = request.data.iter().take(k).cloned().collect();

        let mut labels = vec![0i32; n];
        let mut prev_labels = vec![-1i32; n];

        for _ in 0..max_iterations {
            // 分配点到最近的质心
            for (i, point) in request.data.iter().enumerate() {
                let mut min_dist = f64::MAX;
                let mut min_cluster = 0;

                for (j, centroid) in centroids.iter().enumerate() {
                    let dist = self.euclidean_distance(point, centroid);
                    if dist < min_dist {
                        min_dist = dist;
                        min_cluster = j as i32;
                    }
                }

                labels[i] = min_cluster;
            }

            // 检查收敛
            if labels == prev_labels {
                break;
            }
            prev_labels = labels.clone();

            // 更新质心
            for j in 0..k {
                let cluster_points: Vec<&Vec<f64>> = request
                    .data
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| labels[*i] == j as i32)
                    .map(|(_, p)| p)
                    .collect();

                if !cluster_points.is_empty() {
                    centroids[j] = (0..dim)
                        .map(|d| {
                            cluster_points.iter().map(|p| p[d]).sum::<f64>()
                                / cluster_points.len() as f64
                        })
                        .collect();
                }
            }
        }

        // 计算指标
        let metrics = self.compute_cluster_metrics(&request.data, &labels, &centroids);
        let cluster_info = self.compute_cluster_info(&request.data, &labels, &centroids, k);

        Ok(ClusteringResult {
            method: ClusteringMethod::KMeans,
            n_clusters: k,
            labels,
            centroids: Some(centroids),
            metrics,
            cluster_info,
        })
    }

    /// 层次聚类（自底向上）
    fn hierarchical(&self, request: &ClusteringRequest) -> Result<ClusteringResult, AnomalyError> {
        let n = request.data.len();
        let k = request.n_clusters.unwrap_or(3);

        if k > n {
            return Err(AnomalyError::InvalidParameter(format!(
                "聚类数 ({}) 不能大于数据点数 ({})",
                k, n
            )));
        }

        // 初始化：每个点是一个聚类
        let mut labels: Vec<i32> = (0..n as i32).collect();
        let mut n_clusters = n;

        // 计算距离矩阵
        let mut distances: Vec<Vec<f64>> = vec![vec![f64::MAX; n]; n];
        for i in 0..n {
            for j in (i + 1)..n {
                let dist = self.euclidean_distance(&request.data[i], &request.data[j]);
                distances[i][j] = dist;
                distances[j][i] = dist;
            }
            distances[i][i] = 0.0;
        }

        // 合并直到达到目标聚类数
        while n_clusters > k {
            // 找到最近的两个聚类
            let mut min_dist = f64::MAX;
            let mut merge_i = 0;
            let mut merge_j = 0;

            for i in 0..n {
                for j in (i + 1)..n {
                    if labels[i] != labels[j] && distances[i][j] < min_dist {
                        min_dist = distances[i][j];
                        merge_i = i;
                        merge_j = j;
                    }
                }
            }

            // 合并聚类
            let old_label = labels[merge_j];
            let new_label = labels[merge_i];
            for i in 0..n {
                if labels[i] == old_label {
                    labels[i] = new_label;
                }
            }

            n_clusters -= 1;
        }

        // 重新编号标签
        let unique_labels: Vec<i32> = {
            let mut ul: Vec<i32> = labels.clone();
            ul.sort();
            ul.dedup();
            ul
        };

        for label in &mut labels {
            *label = unique_labels.iter().position(|&l| l == *label).unwrap() as i32;
        }

        // 计算质心
        let centroids = self.compute_centroids(&request.data, &labels, k);
        let metrics = self.compute_cluster_metrics(&request.data, &labels, &centroids);
        let cluster_info = self.compute_cluster_info(&request.data, &labels, &centroids, k);

        Ok(ClusteringResult {
            method: ClusteringMethod::Hierarchical,
            n_clusters: k,
            labels,
            centroids: Some(centroids),
            metrics,
            cluster_info,
        })
    }

    /// DBSCAN 聚类
    fn dbscan_cluster(&self, request: &ClusteringRequest) -> Result<ClusteringResult, AnomalyError> {
        let n = request.data.len();

        let eps = request
            .parameters
            .get("eps")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.5);

        let min_pts = request
            .parameters
            .get("min_pts")
            .and_then(|v| v.as_u64())
            .unwrap_or(5) as usize;

        let mut labels = vec![-1i32; n];
        let mut cluster_id = 0i32;

        for i in 0..n {
            if labels[i] != -1 {
                continue;
            }

            let neighbors: Vec<usize> = (0..n)
                .filter(|&j| self.euclidean_distance(&request.data[i], &request.data[j]) <= eps)
                .collect();

            if neighbors.len() < min_pts {
                continue;
            }

            labels[i] = cluster_id;
            let mut seed_set: Vec<usize> = neighbors.into_iter().filter(|&j| j != i).collect();

            while let Some(q) = seed_set.pop() {
                if labels[q] == -1 {
                    labels[q] = cluster_id;
                } else if labels[q] != -1 {
                    continue;
                }

                labels[q] = cluster_id;

                let q_neighbors: Vec<usize> = (0..n)
                    .filter(|&j| self.euclidean_distance(&request.data[q], &request.data[j]) <= eps)
                    .collect();

                if q_neighbors.len() >= min_pts {
                    for neighbor in q_neighbors {
                        if labels[neighbor] == -1 {
                            if !seed_set.contains(&neighbor) {
                                seed_set.push(neighbor);
                            }
                        }
                    }
                }
            }

            cluster_id += 1;
        }

        let actual_clusters = (cluster_id as usize).max(1);
        let centroids = self.compute_centroids(&request.data, &labels, actual_clusters);
        let metrics = self.compute_cluster_metrics(&request.data, &labels, &centroids);
        let cluster_info = self.compute_cluster_info(&request.data, &labels, &centroids, actual_clusters);

        Ok(ClusteringResult {
            method: ClusteringMethod::Dbscan,
            n_clusters: actual_clusters,
            labels,
            centroids: Some(centroids),
            metrics,
            cluster_info,
        })
    }

    /// 高斯混合模型（简化实现）
    fn gaussian_mixture(
        &self,
        request: &ClusteringRequest,
    ) -> Result<ClusteringResult, AnomalyError> {
        // 简化实现：使用 K-Means 作为基础
        // 真正的 GMM 需要 EM 算法迭代优化
        self.kmeans(request).map(|mut result| {
            result.method = ClusteringMethod::GaussianMixture;
            result
        })
    }

    /// 计算欧氏距离
    fn euclidean_distance(&self, a: &[f64], b: &[f64]) -> f64 {
        a.iter()
            .zip(b.iter())
            .map(|(x, y)| (x - y).powi(2))
            .sum::<f64>()
            .sqrt()
    }

    /// 计算质心
    fn compute_centroids(
        &self,
        data: &[Vec<f64>],
        labels: &[i32],
        n_clusters: usize,
    ) -> Vec<Vec<f64>> {
        let dim = data[0].len();
        let mut centroids = vec![vec![0.0; dim]; n_clusters];
        let mut counts = vec![0usize; n_clusters];

        for (i, point) in data.iter().enumerate() {
            let cluster = labels[i];
            if cluster >= 0 && (cluster as usize) < n_clusters {
                for (d, &v) in point.iter().enumerate() {
                    centroids[cluster as usize][d] += v;
                }
                counts[cluster as usize] += 1;
            }
        }

        for (j, centroid) in centroids.iter_mut().enumerate() {
            if counts[j] > 0 {
                for v in centroid.iter_mut() {
                    *v /= counts[j] as f64;
                }
            }
        }

        centroids
    }

    /// 计算聚类评估指标
    fn compute_cluster_metrics(
        &self,
        data: &[Vec<f64>],
        labels: &[i32],
        centroids: &[Vec<f64>],
    ) -> ClusterMetrics {
        let n = data.len();

        // 计算惯性（簇内平方和）
        let mut inertia = 0.0;
        for (i, point) in data.iter().enumerate() {
            let cluster = labels[i];
            if cluster >= 0 && (cluster as usize) < centroids.len() {
                inertia += self.euclidean_distance(point, &centroids[cluster as usize]).powi(2);
            }
        }

        // 计算轮廓系数（简化版本）
        let silhouette_score = self.compute_silhouette(data, labels);

        // Calinski-Harabasz 指数
        let calinski_harabasz = self.compute_calinski_harabasz(data, labels, centroids);

        // Davies-Bouldin 指数
        let davies_bouldin = self.compute_davies_bouldin(data, labels, centroids);

        ClusterMetrics {
            silhouette_score,
            calinski_harabasz_score: calinski_harabasz,
            davies_bouldin_score: davies_bouldin,
            inertia: Some(inertia),
        }
    }

    /// 计算轮廓系数
    fn compute_silhouette(&self, data: &[Vec<f64>], labels: &[i32]) -> f64 {
        let n = data.len();
        if n < 2 {
            return 0.0;
        }

        let unique_labels: Vec<i32> = {
            let mut ul: Vec<i32> = labels.iter().filter(|&&l| l >= 0).cloned().collect();
            ul.sort();
            ul.dedup();
            ul
        };

        if unique_labels.len() < 2 {
            return 0.0;
        }

        let mut total_silhouette = 0.0;
        let mut valid_count = 0;

        for i in 0..n {
            if labels[i] < 0 {
                continue;
            }

            // a(i): 同簇内平均距离
            let same_cluster: Vec<usize> = (0..n)
                .filter(|&j| j != i && labels[j] == labels[i])
                .collect();

            if same_cluster.is_empty() {
                continue;
            }

            let a_i = same_cluster
                .iter()
                .map(|&j| self.euclidean_distance(&data[i], &data[j]))
                .sum::<f64>()
                / same_cluster.len() as f64;

            // b(i): 最近其他簇的平均距离
            let mut b_i = f64::MAX;
            for &other_label in &unique_labels {
                if other_label == labels[i] {
                    continue;
                }

                let other_cluster: Vec<usize> =
                    (0..n).filter(|&j| labels[j] == other_label).collect();

                if !other_cluster.is_empty() {
                    let avg_dist = other_cluster
                        .iter()
                        .map(|&j| self.euclidean_distance(&data[i], &data[j]))
                        .sum::<f64>()
                        / other_cluster.len() as f64;
                    b_i = b_i.min(avg_dist);
                }
            }

            if b_i != f64::MAX {
                let s_i = (b_i - a_i) / a_i.max(b_i);
                total_silhouette += s_i;
                valid_count += 1;
            }
        }

        if valid_count > 0 {
            total_silhouette / valid_count as f64
        } else {
            0.0
        }
    }

    /// 计算 Calinski-Harabasz 指数
    fn compute_calinski_harabasz(
        &self,
        data: &[Vec<f64>],
        labels: &[i32],
        centroids: &[Vec<f64>],
    ) -> f64 {
        let n = data.len();
        let k = centroids.len();

        if k <= 1 || n <= k {
            return 0.0;
        }

        let dim = data[0].len();

        // 全局质心
        let global_centroid: Vec<f64> = (0..dim)
            .map(|d| data.iter().map(|p| p[d]).sum::<f64>() / n as f64)
            .collect();

        // 组间离散度 (Between-group dispersion)
        let mut bgss = 0.0;
        for (j, centroid) in centroids.iter().enumerate() {
            let cluster_size = labels.iter().filter(|&&l| l == j as i32).count();
            if cluster_size > 0 {
                bgss += cluster_size as f64
                    * self.euclidean_distance(centroid, &global_centroid).powi(2);
            }
        }

        // 组内离散度 (Within-group dispersion)
        let mut wgss = 0.0;
        for (i, point) in data.iter().enumerate() {
            let cluster = labels[i];
            if cluster >= 0 && (cluster as usize) < centroids.len() {
                wgss += self.euclidean_distance(point, &centroids[cluster as usize]).powi(2);
            }
        }

        if wgss == 0.0 {
            return 0.0;
        }

        (bgss / (k - 1) as f64) / (wgss / (n - k) as f64)
    }

    /// 计算 Davies-Bouldin 指数
    fn compute_davies_bouldin(
        &self,
        data: &[Vec<f64>],
        labels: &[i32],
        centroids: &[Vec<f64>],
    ) -> f64 {
        let k = centroids.len();

        if k <= 1 {
            return 0.0;
        }

        // 计算每个簇的平均簇内距离
        let mut s: Vec<f64> = vec![0.0; k];
        let mut counts: Vec<usize> = vec![0; k];

        for (i, point) in data.iter().enumerate() {
            let cluster = labels[i];
            if cluster >= 0 && (cluster as usize) < k {
                s[cluster as usize] +=
                    self.euclidean_distance(point, &centroids[cluster as usize]);
                counts[cluster as usize] += 1;
            }
        }

        for j in 0..k {
            if counts[j] > 0 {
                s[j] /= counts[j] as f64;
            }
        }

        // 计算 Davies-Bouldin 指数
        let mut db = 0.0;
        for i in 0..k {
            let mut max_r: f64 = 0.0;
            for j in 0..k {
                if i != j {
                    let d_ij = self.euclidean_distance(&centroids[i], &centroids[j]);
                    if d_ij > 0.0 {
                        let r_ij = (s[i] + s[j]) / d_ij;
                        max_r = max_r.max(r_ij);
                    }
                }
            }
            db += max_r;
        }

        db / k as f64
    }

    /// 计算聚类信息
    fn compute_cluster_info(
        &self,
        data: &[Vec<f64>],
        labels: &[i32],
        centroids: &[Vec<f64>],
        n_clusters: usize,
    ) -> Vec<ClusterInfo> {
        (0..n_clusters as i32)
            .map(|cluster_id| {
                let cluster_points: Vec<&Vec<f64>> = data
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| labels[*i] == cluster_id)
                    .map(|(_, p)| p)
                    .collect();

                let size = cluster_points.len();
                let centroid = if (cluster_id as usize) < centroids.len() {
                    Some(centroids[cluster_id as usize].clone())
                } else {
                    None
                };

                let radius = if let Some(ref c) = centroid {
                    cluster_points
                        .iter()
                        .map(|p| self.euclidean_distance(p, c))
                        .fold(0.0, f64::max)
                } else {
                    0.0
                };

                ClusterInfo {
                    cluster_id,
                    size,
                    centroid,
                    radius: Some(radius),
                }
            })
            .collect()
    }
}

impl Default for ClusteringAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_data() -> Vec<DataPoint> {
        vec![
            DataPoint {
                timestamp: None,
                value: 10.0,
                label: None,
                metadata: HashMap::new(),
            },
            DataPoint {
                timestamp: None,
                value: 12.0,
                label: None,
                metadata: HashMap::new(),
            },
            DataPoint {
                timestamp: None,
                value: 11.0,
                label: None,
                metadata: HashMap::new(),
            },
            DataPoint {
                timestamp: None,
                value: 100.0, // 异常值
                label: None,
                metadata: HashMap::new(),
            },
            DataPoint {
                timestamp: None,
                value: 13.0,
                label: None,
                metadata: HashMap::new(),
            },
            DataPoint {
                timestamp: None,
                value: 11.5,
                label: None,
                metadata: HashMap::new(),
            },
        ]
    }

    #[test]
    fn test_zscore_detection() {
        let detector = AnomalyDetector::new();
        let request = AnomalyDetectionRequest {
            data: create_test_data(),
            method: AnomalyDetectionMethod::ZScore,
            sensitivity: 0.5,
            parameters: HashMap::new(),
        };

        let result = detector.detect(&request).unwrap();
        assert!(!result.anomalies.is_empty());
        assert!(result.anomalies.iter().any(|a| a.value == 100.0));
    }

    #[test]
    fn test_iqr_detection() {
        let detector = AnomalyDetector::new();
        let request = AnomalyDetectionRequest {
            data: create_test_data(),
            method: AnomalyDetectionMethod::Iqr,
            sensitivity: 0.5,
            parameters: HashMap::new(),
        };

        let result = detector.detect(&request).unwrap();
        assert!(!result.anomalies.is_empty());
    }

    #[test]
    fn test_kmeans_clustering() {
        let analyzer = ClusteringAnalyzer::new();
        let data = vec![
            vec![1.0, 2.0],
            vec![1.5, 1.8],
            vec![5.0, 8.0],
            vec![6.0, 9.0],
            vec![1.0, 0.6],
            vec![9.0, 11.0],
        ];

        let request = ClusteringRequest {
            data,
            method: ClusteringMethod::KMeans,
            n_clusters: Some(2),
            parameters: HashMap::new(),
        };

        let result = analyzer.cluster(&request).unwrap();
        assert_eq!(result.n_clusters, 2);
        assert_eq!(result.labels.len(), 6);
    }
}
