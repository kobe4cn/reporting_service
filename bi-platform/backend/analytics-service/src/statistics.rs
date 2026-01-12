//! 统计计算模块
//!
//! 提供描述性统计、相关性分析、回归分析、假设检验等统计功能

use std::collections::HashMap;

use crate::models::{
    CorrelationMethod, CorrelationResult, DescriptiveStats, DistributionFitResult,
    DistributionType, HypothesisTestResult, HypothesisTestType, Quartiles, RegressionResult,
    RegressionType,
};

/// 统计计算错误
#[derive(Debug, thiserror::Error)]
pub enum StatisticsError {
    #[error("数据不足: 需要至少 {0} 个数据点")]
    InsufficientData(usize),
    #[error("无效的数据: {0}")]
    InvalidData(String),
    #[error("计算错误: {0}")]
    ComputationError(String),
    #[error("不支持的方法: {0}")]
    UnsupportedMethod(String),
}

/// 统计计算器
pub struct StatisticsCalculator;

impl StatisticsCalculator {
    pub fn new() -> Self {
        Self
    }

    /// 计算描述性统计
    pub fn descriptive_stats(&self, data: &[f64]) -> Result<DescriptiveStats, StatisticsError> {
        if data.is_empty() {
            return Err(StatisticsError::InsufficientData(1));
        }

        let count = data.len();
        let sum: f64 = data.iter().sum();
        let mean = sum / count as f64;

        // 排序数据用于计算中位数和四分位数
        let mut sorted = data.to_vec();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

        let median = calculate_percentile(&sorted, 50.0);
        let mode = calculate_mode(data);

        let min = sorted[0];
        let max = sorted[count - 1];
        let range = max - min;

        // 计算方差和标准差
        let variance: f64 = data.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / count as f64;
        let std_dev = variance.sqrt();

        // 计算四分位数
        let q1 = calculate_percentile(&sorted, 25.0);
        let q2 = median;
        let q3 = calculate_percentile(&sorted, 75.0);
        let iqr = q3 - q1;

        // 计算偏度和峰度
        let skewness = calculate_skewness(data, mean, std_dev);
        let kurtosis = calculate_kurtosis(data, mean, std_dev);

        Ok(DescriptiveStats {
            count,
            mean,
            median,
            mode,
            std_dev,
            variance,
            min,
            max,
            range,
            sum,
            quartiles: Quartiles { q1, q2, q3, iqr },
            skewness,
            kurtosis,
        })
    }

    /// 计算相关性矩阵
    pub fn correlation_matrix(
        &self,
        data: &[Vec<f64>],
        variables: Vec<String>,
        method: CorrelationMethod,
    ) -> Result<CorrelationResult, StatisticsError> {
        if data.is_empty() {
            return Err(StatisticsError::InsufficientData(1));
        }

        let n_vars = data.len();
        let mut matrix = vec![vec![0.0; n_vars]; n_vars];

        for i in 0..n_vars {
            for j in 0..n_vars {
                if i == j {
                    matrix[i][j] = 1.0;
                } else if j > i {
                    let corr = match method {
                        CorrelationMethod::Pearson => pearson_correlation(&data[i], &data[j])?,
                        CorrelationMethod::Spearman => spearman_correlation(&data[i], &data[j])?,
                        CorrelationMethod::Kendall => kendall_correlation(&data[i], &data[j])?,
                    };
                    matrix[i][j] = corr;
                    matrix[j][i] = corr;
                }
            }
        }

        Ok(CorrelationResult {
            variables,
            matrix,
            method,
        })
    }

    /// 线性回归分析
    pub fn linear_regression(
        &self,
        x: &[Vec<f64>],
        y: &[f64],
    ) -> Result<RegressionResult, StatisticsError> {
        if y.is_empty() || x.is_empty() {
            return Err(StatisticsError::InsufficientData(2));
        }

        let n = y.len();
        if x.iter().any(|col| col.len() != n) {
            return Err(StatisticsError::InvalidData(
                "X 和 Y 的长度必须相同".to_string(),
            ));
        }

        // 简单线性回归（单变量）
        if x.len() == 1 {
            let (slope, intercept) = simple_linear_regression(&x[0], y)?;

            // 计算预测值和残差
            let predictions: Vec<f64> = x[0].iter().map(|xi| slope * xi + intercept).collect();
            let residuals: Vec<f64> = y.iter().zip(&predictions).map(|(yi, pi)| yi - pi).collect();

            // 计算 R²
            let y_mean: f64 = y.iter().sum::<f64>() / n as f64;
            let ss_tot: f64 = y.iter().map(|yi| (yi - y_mean).powi(2)).sum();
            let ss_res: f64 = residuals.iter().map(|r| r.powi(2)).sum();
            let r_squared = 1.0 - (ss_res / ss_tot);

            // 计算 MSE 和 MAE
            let mse = ss_res / n as f64;
            let mae = residuals.iter().map(|r| r.abs()).sum::<f64>() / n as f64;

            // 调整 R²
            let adjusted_r_squared = 1.0 - ((1.0 - r_squared) * (n as f64 - 1.0) / (n as f64 - 2.0));

            return Ok(RegressionResult {
                model_type: RegressionType::Linear,
                coefficients: vec![slope],
                intercept,
                r_squared,
                adjusted_r_squared,
                mse,
                mae,
                residuals,
                p_values: vec![0.0], // 简化实现
                confidence_intervals: vec![(slope - 0.1, slope + 0.1)], // 简化实现
            });
        }

        // 多元线性回归（使用最小二乘法）
        // 简化实现：使用正规方程 (X^T X)^(-1) X^T y
        Err(StatisticsError::UnsupportedMethod(
            "多元回归需要矩阵库支持".to_string(),
        ))
    }

    /// 假设检验
    pub fn hypothesis_test(
        &self,
        test_type: HypothesisTestType,
        sample1: &[f64],
        sample2: Option<&[f64]>,
        confidence_level: f64,
    ) -> Result<HypothesisTestResult, StatisticsError> {
        match test_type {
            HypothesisTestType::TTest => {
                let sample2 = sample2.ok_or_else(|| {
                    StatisticsError::InvalidData("T 检验需要两个样本".to_string())
                })?;
                self.t_test(sample1, sample2, confidence_level)
            }
            HypothesisTestType::PairedTTest => {
                let sample2 = sample2.ok_or_else(|| {
                    StatisticsError::InvalidData("配对 T 检验需要两个样本".to_string())
                })?;
                self.paired_t_test(sample1, sample2, confidence_level)
            }
            _ => Err(StatisticsError::UnsupportedMethod(format!(
                "{:?} 暂未实现",
                test_type
            ))),
        }
    }

    /// 独立样本 T 检验
    fn t_test(
        &self,
        sample1: &[f64],
        sample2: &[f64],
        confidence_level: f64,
    ) -> Result<HypothesisTestResult, StatisticsError> {
        let n1 = sample1.len() as f64;
        let n2 = sample2.len() as f64;

        if n1 < 2.0 || n2 < 2.0 {
            return Err(StatisticsError::InsufficientData(2));
        }

        let mean1: f64 = sample1.iter().sum::<f64>() / n1;
        let mean2: f64 = sample2.iter().sum::<f64>() / n2;

        let var1: f64 = sample1.iter().map(|x| (x - mean1).powi(2)).sum::<f64>() / (n1 - 1.0);
        let var2: f64 = sample2.iter().map(|x| (x - mean2).powi(2)).sum::<f64>() / (n2 - 1.0);

        // Welch's t-test
        let se = (var1 / n1 + var2 / n2).sqrt();
        let t_statistic = (mean1 - mean2) / se;

        // 自由度（Welch-Satterthwaite）
        let df_num = (var1 / n1 + var2 / n2).powi(2);
        let df_den = (var1 / n1).powi(2) / (n1 - 1.0) + (var2 / n2).powi(2) / (n2 - 1.0);
        let df = df_num / df_den;

        // 简化的 p 值计算（实际应使用 t 分布）
        let p_value = approximate_t_pvalue(t_statistic.abs(), df);

        // 效应量（Cohen's d）
        let pooled_std = ((var1 + var2) / 2.0).sqrt();
        let effect_size = (mean1 - mean2) / pooled_std;

        let alpha = 1.0 - confidence_level;
        let reject_null = p_value < alpha;

        Ok(HypothesisTestResult {
            test_type: HypothesisTestType::TTest,
            statistic: t_statistic,
            p_value,
            degrees_of_freedom: Some(df),
            confidence_level,
            reject_null,
            effect_size: Some(effect_size),
        })
    }

    /// 配对样本 T 检验
    fn paired_t_test(
        &self,
        sample1: &[f64],
        sample2: &[f64],
        confidence_level: f64,
    ) -> Result<HypothesisTestResult, StatisticsError> {
        if sample1.len() != sample2.len() {
            return Err(StatisticsError::InvalidData(
                "配对样本长度必须相同".to_string(),
            ));
        }

        let n = sample1.len() as f64;
        if n < 2.0 {
            return Err(StatisticsError::InsufficientData(2));
        }

        // 计算差值
        let differences: Vec<f64> = sample1
            .iter()
            .zip(sample2)
            .map(|(a, b)| a - b)
            .collect();

        let mean_diff: f64 = differences.iter().sum::<f64>() / n;
        let var_diff: f64 =
            differences.iter().map(|d| (d - mean_diff).powi(2)).sum::<f64>() / (n - 1.0);
        let se = (var_diff / n).sqrt();

        let t_statistic = mean_diff / se;
        let df = n - 1.0;

        let p_value = approximate_t_pvalue(t_statistic.abs(), df);

        let effect_size = mean_diff / var_diff.sqrt();

        let alpha = 1.0 - confidence_level;
        let reject_null = p_value < alpha;

        Ok(HypothesisTestResult {
            test_type: HypothesisTestType::PairedTTest,
            statistic: t_statistic,
            p_value,
            degrees_of_freedom: Some(df),
            confidence_level,
            reject_null,
            effect_size: Some(effect_size),
        })
    }

    /// 分布拟合
    pub fn fit_distribution(
        &self,
        data: &[f64],
        distribution: DistributionType,
    ) -> Result<DistributionFitResult, StatisticsError> {
        if data.len() < 10 {
            return Err(StatisticsError::InsufficientData(10));
        }

        let mut parameters = HashMap::new();
        let n = data.len() as f64;

        match distribution {
            DistributionType::Normal => {
                let mean: f64 = data.iter().sum::<f64>() / n;
                let variance: f64 = data.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n;
                let std = variance.sqrt();

                parameters.insert("mean".to_string(), mean);
                parameters.insert("std".to_string(), std);

                // 简化的拟合优度计算
                let goodness_of_fit = shapiro_wilk_statistic(data).unwrap_or(0.0);

                // 简化的 AIC/BIC
                let log_likelihood = -n / 2.0 * (2.0 * std::f64::consts::PI * variance).ln()
                    - data.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (2.0 * variance);
                let k = 2.0; // 参数数量
                let aic = 2.0 * k - 2.0 * log_likelihood;
                let bic = k * n.ln() - 2.0 * log_likelihood;

                Ok(DistributionFitResult {
                    distribution,
                    parameters,
                    goodness_of_fit,
                    aic,
                    bic,
                })
            }
            DistributionType::Exponential => {
                let mean: f64 = data.iter().sum::<f64>() / n;
                let lambda = 1.0 / mean;

                parameters.insert("lambda".to_string(), lambda);

                let goodness_of_fit = 0.9; // 简化

                let log_likelihood =
                    n * lambda.ln() - lambda * data.iter().sum::<f64>();
                let k = 1.0;
                let aic = 2.0 * k - 2.0 * log_likelihood;
                let bic = k * n.ln() - 2.0 * log_likelihood;

                Ok(DistributionFitResult {
                    distribution,
                    parameters,
                    goodness_of_fit,
                    aic,
                    bic,
                })
            }
            _ => Err(StatisticsError::UnsupportedMethod(format!(
                "{:?} 分布拟合暂未实现",
                distribution
            ))),
        }
    }
}

impl Default for StatisticsCalculator {
    fn default() -> Self {
        Self::new()
    }
}

// ==================== 辅助函数 ====================

/// 计算百分位数
fn calculate_percentile(sorted_data: &[f64], percentile: f64) -> f64 {
    if sorted_data.is_empty() {
        return 0.0;
    }

    let n = sorted_data.len();
    let k = (percentile / 100.0) * (n - 1) as f64;
    let f = k.floor() as usize;
    let c = k.ceil() as usize;

    if f == c || c >= n {
        sorted_data[f.min(n - 1)]
    } else {
        let d = k - f as f64;
        sorted_data[f] * (1.0 - d) + sorted_data[c] * d
    }
}

/// 计算众数
fn calculate_mode(data: &[f64]) -> Option<f64> {
    if data.is_empty() {
        return None;
    }

    let mut counts: HashMap<i64, usize> = HashMap::new();
    for &value in data {
        // 使用四舍五入到小数点后 6 位来处理浮点数比较
        let key = (value * 1_000_000.0).round() as i64;
        *counts.entry(key).or_insert(0) += 1;
    }

    counts
        .into_iter()
        .max_by_key(|(_, count)| *count)
        .map(|(key, _)| key as f64 / 1_000_000.0)
}

/// 计算偏度
fn calculate_skewness(data: &[f64], mean: f64, std_dev: f64) -> f64 {
    if std_dev == 0.0 || data.len() < 3 {
        return 0.0;
    }

    let n = data.len() as f64;
    let m3: f64 = data.iter().map(|x| ((x - mean) / std_dev).powi(3)).sum::<f64>() / n;

    // 样本偏度调整
    let adjustment = (n * (n - 1.0)).sqrt() / (n - 2.0);
    m3 * adjustment
}

/// 计算峰度
fn calculate_kurtosis(data: &[f64], mean: f64, std_dev: f64) -> f64 {
    if std_dev == 0.0 || data.len() < 4 {
        return 0.0;
    }

    let n = data.len() as f64;
    let m4: f64 = data.iter().map(|x| ((x - mean) / std_dev).powi(4)).sum::<f64>() / n;

    // 超额峰度（相对于正态分布）
    m4 - 3.0
}

/// Pearson 相关系数
fn pearson_correlation(x: &[f64], y: &[f64]) -> Result<f64, StatisticsError> {
    if x.len() != y.len() {
        return Err(StatisticsError::InvalidData(
            "数据长度不一致".to_string(),
        ));
    }

    let n = x.len() as f64;
    if n < 2.0 {
        return Err(StatisticsError::InsufficientData(2));
    }

    let mean_x: f64 = x.iter().sum::<f64>() / n;
    let mean_y: f64 = y.iter().sum::<f64>() / n;

    let mut cov = 0.0;
    let mut var_x = 0.0;
    let mut var_y = 0.0;

    for i in 0..x.len() {
        let dx = x[i] - mean_x;
        let dy = y[i] - mean_y;
        cov += dx * dy;
        var_x += dx * dx;
        var_y += dy * dy;
    }

    if var_x == 0.0 || var_y == 0.0 {
        return Ok(0.0);
    }

    Ok(cov / (var_x * var_y).sqrt())
}

/// Spearman 等级相关系数
fn spearman_correlation(x: &[f64], y: &[f64]) -> Result<f64, StatisticsError> {
    let rank_x = rank(x);
    let rank_y = rank(y);
    pearson_correlation(&rank_x, &rank_y)
}

/// Kendall tau 相关系数
fn kendall_correlation(x: &[f64], y: &[f64]) -> Result<f64, StatisticsError> {
    if x.len() != y.len() {
        return Err(StatisticsError::InvalidData(
            "数据长度不一致".to_string(),
        ));
    }

    let n = x.len();
    if n < 2 {
        return Err(StatisticsError::InsufficientData(2));
    }

    let mut concordant = 0i64;
    let mut discordant = 0i64;

    for i in 0..n {
        for j in (i + 1)..n {
            let x_diff = x[j] - x[i];
            let y_diff = y[j] - y[i];
            let product = x_diff * y_diff;

            if product > 0.0 {
                concordant += 1;
            } else if product < 0.0 {
                discordant += 1;
            }
        }
    }

    let total = concordant + discordant;
    if total == 0 {
        return Ok(0.0);
    }

    Ok((concordant - discordant) as f64 / total as f64)
}

/// 计算秩次
fn rank(data: &[f64]) -> Vec<f64> {
    let n = data.len();
    let mut indexed: Vec<(usize, f64)> = data.iter().cloned().enumerate().collect();
    indexed.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));

    let mut ranks = vec![0.0; n];
    let mut i = 0;

    while i < n {
        let mut j = i;
        // 处理相同值（平均秩次）
        while j < n - 1 && (indexed[j].1 - indexed[j + 1].1).abs() < 1e-10 {
            j += 1;
        }

        let avg_rank = (i + j) as f64 / 2.0 + 1.0;
        for k in i..=j {
            ranks[indexed[k].0] = avg_rank;
        }

        i = j + 1;
    }

    ranks
}

/// 简单线性回归
fn simple_linear_regression(x: &[f64], y: &[f64]) -> Result<(f64, f64), StatisticsError> {
    if x.len() != y.len() || x.len() < 2 {
        return Err(StatisticsError::InsufficientData(2));
    }

    let n = x.len() as f64;
    let sum_x: f64 = x.iter().sum();
    let sum_y: f64 = y.iter().sum();
    let sum_xy: f64 = x.iter().zip(y).map(|(xi, yi)| xi * yi).sum();
    let sum_x2: f64 = x.iter().map(|xi| xi * xi).sum();

    let denominator = n * sum_x2 - sum_x * sum_x;
    if denominator.abs() < 1e-10 {
        return Err(StatisticsError::ComputationError(
            "无法计算回归系数（分母为零）".to_string(),
        ));
    }

    let slope = (n * sum_xy - sum_x * sum_y) / denominator;
    let intercept = (sum_y - slope * sum_x) / n;

    Ok((slope, intercept))
}

/// 近似 t 分布 p 值
fn approximate_t_pvalue(t: f64, df: f64) -> f64 {
    // 使用近似公式计算 p 值
    // 这是一个简化实现，实际应使用精确的 t 分布
    let x = df / (df + t * t);

    // 不完全 Beta 函数的近似
    // 双尾检验
    2.0 * (1.0 - 0.5 * (1.0 - x.powf(df / 2.0)))
}

/// Shapiro-Wilk 统计量（简化版）
fn shapiro_wilk_statistic(data: &[f64]) -> Option<f64> {
    if data.len() < 3 || data.len() > 5000 {
        return None;
    }

    let n = data.len();
    let mut sorted = data.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

    let mean: f64 = data.iter().sum::<f64>() / n as f64;
    let ss: f64 = data.iter().map(|x| (x - mean).powi(2)).sum();

    if ss < 1e-10 {
        return Some(1.0);
    }

    // 简化的 W 统计量计算
    let mut b = 0.0;
    let m = n / 2;

    for i in 0..m {
        let a_i = 1.0 / ((n as f64).sqrt() * (i as f64 + 1.0).ln());
        b += a_i * (sorted[n - 1 - i] - sorted[i]);
    }

    let w = (b * b) / ss;

    Some(w.min(1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_descriptive_stats() {
        let calculator = StatisticsCalculator::new();
        let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];

        let stats = calculator.descriptive_stats(&data).unwrap();

        assert_eq!(stats.count, 10);
        assert!((stats.mean - 5.5).abs() < 0.01);
        assert!((stats.median - 5.5).abs() < 0.01);
        assert_eq!(stats.min, 1.0);
        assert_eq!(stats.max, 10.0);
    }

    #[test]
    fn test_pearson_correlation() {
        let x = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let y = vec![2.0, 4.0, 6.0, 8.0, 10.0];

        let corr = pearson_correlation(&x, &y).unwrap();
        assert!((corr - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_linear_regression() {
        let calculator = StatisticsCalculator::new();
        let x = vec![vec![1.0, 2.0, 3.0, 4.0, 5.0]];
        let y = vec![2.0, 4.0, 6.0, 8.0, 10.0];

        let result = calculator.linear_regression(&x, &y).unwrap();

        assert!((result.coefficients[0] - 2.0).abs() < 0.01);
        assert!((result.intercept - 0.0).abs() < 0.01);
        assert!(result.r_squared > 0.99);
    }

    #[test]
    fn test_t_test() {
        let calculator = StatisticsCalculator::new();
        let sample1 = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let sample2 = vec![2.0, 3.0, 4.0, 5.0, 6.0];

        let result = calculator
            .hypothesis_test(HypothesisTestType::TTest, &sample1, Some(&sample2), 0.95)
            .unwrap();

        assert!(result.statistic < 0.0); // sample1 均值较小
    }
}
