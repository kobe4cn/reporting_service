//! 预测分析模块
//!
//! 提供时间序列预测、趋势分析、季节性检测等功能

use std::collections::HashMap;

use crate::models::{
    DataPoint, ForecastMethod, ForecastRequest, ForecastResult, ModelMetrics, Prediction,
    SeasonalityInfo, TimeFrequency, TimeSeries, TrendDirection, TrendInfo,
};

/// 预测错误
#[derive(Debug, thiserror::Error)]
pub enum ForecastError {
    #[error("数据不足: 需要至少 {0} 个数据点")]
    InsufficientData(usize),
    #[error("无效的参数: {0}")]
    InvalidParameter(String),
    #[error("计算错误: {0}")]
    ComputationError(String),
    #[error("不支持的方法: {0}")]
    UnsupportedMethod(String),
}

/// 预测引擎
pub struct ForecastEngine;

impl ForecastEngine {
    pub fn new() -> Self {
        Self
    }

    /// 执行预测
    pub fn forecast(&self, request: &ForecastRequest) -> Result<ForecastResult, ForecastError> {
        let values: Vec<f64> = request.series.points.iter().map(|p| p.value).collect();

        if values.len() < 3 {
            return Err(ForecastError::InsufficientData(3));
        }

        match request.method {
            ForecastMethod::MovingAverage => {
                self.moving_average_forecast(&request.series, request.horizon, request.confidence_level, &request.parameters)
            }
            ForecastMethod::ExponentialSmoothing => {
                self.exponential_smoothing_forecast(&request.series, request.horizon, request.confidence_level, &request.parameters)
            }
            ForecastMethod::HoltWinters => {
                self.holt_winters_forecast(&request.series, request.horizon, request.confidence_level, &request.parameters)
            }
            ForecastMethod::LinearRegression => {
                self.linear_regression_forecast(&request.series, request.horizon, request.confidence_level)
            }
            _ => Err(ForecastError::UnsupportedMethod(format!(
                "{:?} 暂未实现",
                request.method
            ))),
        }
    }

    /// 移动平均预测
    fn moving_average_forecast(
        &self,
        series: &TimeSeries,
        horizon: usize,
        confidence_level: f64,
        parameters: &HashMap<String, serde_json::Value>,
    ) -> Result<ForecastResult, ForecastError> {
        let values: Vec<f64> = series.points.iter().map(|p| p.value).collect();
        let n = values.len();

        // 获取窗口大小，默认为 3
        let window = parameters
            .get("window")
            .and_then(|v| v.as_u64())
            .unwrap_or(3) as usize;

        if n < window {
            return Err(ForecastError::InsufficientData(window));
        }

        // 计算移动平均
        let mut ma_values = Vec::new();
        for i in (window - 1)..n {
            let sum: f64 = values[(i + 1 - window)..=i].iter().sum();
            ma_values.push(sum / window as f64);
        }

        // 预测值使用最后一个移动平均
        let forecast_value = ma_values.last().copied().unwrap_or(0.0);

        // 计算历史误差用于置信区间
        let errors: Vec<f64> = values[(window - 1)..]
            .iter()
            .zip(&ma_values)
            .map(|(actual, predicted)| actual - predicted)
            .collect();

        let std_error = if errors.is_empty() {
            0.0
        } else {
            let variance: f64 =
                errors.iter().map(|e| e * e).sum::<f64>() / errors.len() as f64;
            variance.sqrt()
        };

        // 生成预测
        let z_score = confidence_to_z(confidence_level);
        let last_timestamp = series
            .points
            .last()
            .and_then(|p| p.timestamp)
            .unwrap_or_else(chrono::Utc::now);

        let predictions: Vec<Prediction> = (1..=horizon)
            .map(|i| {
                let timestamp = advance_timestamp(last_timestamp, series.frequency, i);
                Prediction {
                    timestamp,
                    value: forecast_value,
                    lower_bound: forecast_value - z_score * std_error * (i as f64).sqrt(),
                    upper_bound: forecast_value + z_score * std_error * (i as f64).sqrt(),
                }
            })
            .collect();

        // 计算模型指标
        let metrics = calculate_metrics(&values[(window - 1)..], &ma_values);

        // 检测趋势
        let trend = detect_trend(&values);

        Ok(ForecastResult {
            method: ForecastMethod::MovingAverage,
            predictions,
            model_metrics: metrics,
            seasonality: None,
            trend: Some(trend),
        })
    }

    /// 指数平滑预测
    fn exponential_smoothing_forecast(
        &self,
        series: &TimeSeries,
        horizon: usize,
        confidence_level: f64,
        parameters: &HashMap<String, serde_json::Value>,
    ) -> Result<ForecastResult, ForecastError> {
        let values: Vec<f64> = series.points.iter().map(|p| p.value).collect();
        let n = values.len();

        if n < 2 {
            return Err(ForecastError::InsufficientData(2));
        }

        // 获取平滑参数 alpha，默认为 0.3
        let alpha = parameters
            .get("alpha")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.3);

        if !(0.0..=1.0).contains(&alpha) {
            return Err(ForecastError::InvalidParameter(
                "alpha 必须在 0 到 1 之间".to_string(),
            ));
        }

        // 简单指数平滑
        let mut smoothed = vec![values[0]];
        for i in 1..n {
            let s = alpha * values[i] + (1.0 - alpha) * smoothed[i - 1];
            smoothed.push(s);
        }

        let forecast_value = smoothed.last().copied().unwrap_or(0.0);

        // 计算误差
        let errors: Vec<f64> = values
            .iter()
            .zip(&smoothed)
            .map(|(actual, predicted)| actual - predicted)
            .collect();

        let mse: f64 = errors.iter().map(|e| e * e).sum::<f64>() / n as f64;
        let std_error = mse.sqrt();

        // 生成预测
        let z_score = confidence_to_z(confidence_level);
        let last_timestamp = series
            .points
            .last()
            .and_then(|p| p.timestamp)
            .unwrap_or_else(chrono::Utc::now);

        let predictions: Vec<Prediction> = (1..=horizon)
            .map(|i| {
                let timestamp = advance_timestamp(last_timestamp, series.frequency, i);
                let error_growth = (i as f64).sqrt();
                Prediction {
                    timestamp,
                    value: forecast_value,
                    lower_bound: forecast_value - z_score * std_error * error_growth,
                    upper_bound: forecast_value + z_score * std_error * error_growth,
                }
            })
            .collect();

        let metrics = calculate_metrics(&values, &smoothed);
        let trend = detect_trend(&values);

        Ok(ForecastResult {
            method: ForecastMethod::ExponentialSmoothing,
            predictions,
            model_metrics: metrics,
            seasonality: None,
            trend: Some(trend),
        })
    }

    /// Holt-Winters 预测（双指数平滑）
    fn holt_winters_forecast(
        &self,
        series: &TimeSeries,
        horizon: usize,
        confidence_level: f64,
        parameters: &HashMap<String, serde_json::Value>,
    ) -> Result<ForecastResult, ForecastError> {
        let values: Vec<f64> = series.points.iter().map(|p| p.value).collect();
        let n = values.len();

        if n < 3 {
            return Err(ForecastError::InsufficientData(3));
        }

        // 获取参数
        let alpha = parameters
            .get("alpha")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.3);
        let beta = parameters
            .get("beta")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.1);

        // 初始化
        let mut level = values[0];
        let mut trend = values[1] - values[0];

        let mut fitted = vec![level];

        // 双指数平滑
        for i in 1..n {
            let prev_level = level;
            level = alpha * values[i] + (1.0 - alpha) * (prev_level + trend);
            trend = beta * (level - prev_level) + (1.0 - beta) * trend;
            fitted.push(prev_level + trend);
        }

        // 计算误差
        let errors: Vec<f64> = values
            .iter()
            .zip(&fitted)
            .map(|(actual, predicted)| actual - predicted)
            .collect();

        let mse: f64 = errors.iter().map(|e| e * e).sum::<f64>() / n as f64;
        let std_error = mse.sqrt();

        // 生成预测
        let z_score = confidence_to_z(confidence_level);
        let last_timestamp = series
            .points
            .last()
            .and_then(|p| p.timestamp)
            .unwrap_or_else(chrono::Utc::now);

        let predictions: Vec<Prediction> = (1..=horizon)
            .map(|i| {
                let forecast_value = level + trend * i as f64;
                let timestamp = advance_timestamp(last_timestamp, series.frequency, i);
                let error_growth = (i as f64).sqrt();
                Prediction {
                    timestamp,
                    value: forecast_value,
                    lower_bound: forecast_value - z_score * std_error * error_growth,
                    upper_bound: forecast_value + z_score * std_error * error_growth,
                }
            })
            .collect();

        let metrics = calculate_metrics(&values, &fitted);
        let trend_info = TrendInfo {
            direction: if trend > 0.01 {
                TrendDirection::Increasing
            } else if trend < -0.01 {
                TrendDirection::Decreasing
            } else {
                TrendDirection::Stable
            },
            slope: trend,
            strength: (trend.abs() / values.iter().sum::<f64>() * n as f64).min(1.0),
        };

        Ok(ForecastResult {
            method: ForecastMethod::HoltWinters,
            predictions,
            model_metrics: metrics,
            seasonality: None,
            trend: Some(trend_info),
        })
    }

    /// 线性回归预测
    fn linear_regression_forecast(
        &self,
        series: &TimeSeries,
        horizon: usize,
        confidence_level: f64,
    ) -> Result<ForecastResult, ForecastError> {
        let values: Vec<f64> = series.points.iter().map(|p| p.value).collect();
        let n = values.len();

        if n < 2 {
            return Err(ForecastError::InsufficientData(2));
        }

        // 使用时间索引作为自变量
        let x: Vec<f64> = (0..n).map(|i| i as f64).collect();

        // 计算回归系数
        let x_mean: f64 = x.iter().sum::<f64>() / n as f64;
        let y_mean: f64 = values.iter().sum::<f64>() / n as f64;

        let mut numerator = 0.0;
        let mut denominator = 0.0;

        for i in 0..n {
            numerator += (x[i] - x_mean) * (values[i] - y_mean);
            denominator += (x[i] - x_mean).powi(2);
        }

        let slope = if denominator.abs() > 1e-10 {
            numerator / denominator
        } else {
            0.0
        };
        let intercept = y_mean - slope * x_mean;

        // 计算拟合值
        let fitted: Vec<f64> = x.iter().map(|xi| slope * xi + intercept).collect();

        // 计算误差
        let errors: Vec<f64> = values
            .iter()
            .zip(&fitted)
            .map(|(actual, predicted)| actual - predicted)
            .collect();

        let mse: f64 = errors.iter().map(|e| e * e).sum::<f64>() / n as f64;
        let std_error = mse.sqrt();

        // 生成预测
        let z_score = confidence_to_z(confidence_level);
        let last_timestamp = series
            .points
            .last()
            .and_then(|p| p.timestamp)
            .unwrap_or_else(chrono::Utc::now);

        let predictions: Vec<Prediction> = (1..=horizon)
            .map(|i| {
                let x_new = n as f64 + i as f64 - 1.0;
                let forecast_value = slope * x_new + intercept;
                let timestamp = advance_timestamp(last_timestamp, series.frequency, i);

                // 预测误差随距离增大
                let prediction_var = std_error.powi(2)
                    * (1.0 + 1.0 / n as f64 + (x_new - x_mean).powi(2) / denominator);
                let prediction_std = prediction_var.sqrt();

                Prediction {
                    timestamp,
                    value: forecast_value,
                    lower_bound: forecast_value - z_score * prediction_std,
                    upper_bound: forecast_value + z_score * prediction_std,
                }
            })
            .collect();

        let metrics = calculate_metrics(&values, &fitted);
        let trend_info = TrendInfo {
            direction: if slope > 0.01 {
                TrendDirection::Increasing
            } else if slope < -0.01 {
                TrendDirection::Decreasing
            } else {
                TrendDirection::Stable
            },
            slope,
            strength: metrics.r_squared,
        };

        Ok(ForecastResult {
            method: ForecastMethod::LinearRegression,
            predictions,
            model_metrics: metrics,
            seasonality: None,
            trend: Some(trend_info),
        })
    }

    /// 检测季节性
    pub fn detect_seasonality(&self, series: &TimeSeries) -> Option<SeasonalityInfo> {
        let values: Vec<f64> = series.points.iter().map(|p| p.value).collect();
        let n = values.len();

        if n < 4 {
            return None;
        }

        // 尝试不同的周期长度
        let mut best_period = 0;
        let mut best_strength = 0.0;

        for period in 2..=(n / 2).min(52) {
            let strength = calculate_seasonality_strength(&values, period);
            if strength > best_strength {
                best_strength = strength;
                best_period = period;
            }
        }

        if best_strength < 0.3 {
            return None;
        }

        // 计算季节性模式
        let mut pattern = vec![0.0; best_period];
        let mut counts = vec![0usize; best_period];

        for (i, &value) in values.iter().enumerate() {
            let idx = i % best_period;
            pattern[idx] += value;
            counts[idx] += 1;
        }

        for i in 0..best_period {
            if counts[i] > 0 {
                pattern[i] /= counts[i] as f64;
            }
        }

        // 归一化模式
        let mean: f64 = pattern.iter().sum::<f64>() / best_period as f64;
        for p in &mut pattern {
            *p -= mean;
        }

        Some(SeasonalityInfo {
            period: best_period,
            strength: best_strength,
            pattern,
        })
    }
}

impl Default for ForecastEngine {
    fn default() -> Self {
        Self::new()
    }
}

// ==================== 辅助函数 ====================

/// 计算模型评估指标
fn calculate_metrics(actual: &[f64], predicted: &[f64]) -> ModelMetrics {
    let n = actual.len().min(predicted.len());
    if n == 0 {
        return ModelMetrics {
            mse: 0.0,
            rmse: 0.0,
            mae: 0.0,
            mape: 0.0,
            r_squared: 0.0,
            aic: None,
            bic: None,
        };
    }

    let mut sum_sq_error = 0.0;
    let mut sum_abs_error = 0.0;
    let mut sum_pct_error = 0.0;
    let mut valid_pct_count = 0;

    for i in 0..n {
        let error = actual[i] - predicted[i];
        sum_sq_error += error * error;
        sum_abs_error += error.abs();

        if actual[i].abs() > 1e-10 {
            sum_pct_error += (error / actual[i]).abs();
            valid_pct_count += 1;
        }
    }

    let mse = sum_sq_error / n as f64;
    let rmse = mse.sqrt();
    let mae = sum_abs_error / n as f64;
    let mape = if valid_pct_count > 0 {
        sum_pct_error / valid_pct_count as f64 * 100.0
    } else {
        0.0
    };

    // 计算 R²
    let mean_actual: f64 = actual.iter().sum::<f64>() / n as f64;
    let ss_tot: f64 = actual.iter().map(|y| (y - mean_actual).powi(2)).sum();
    let r_squared = if ss_tot > 1e-10 {
        1.0 - (sum_sq_error / ss_tot)
    } else {
        0.0
    };

    ModelMetrics {
        mse,
        rmse,
        mae,
        mape,
        r_squared,
        aic: None,
        bic: None,
    }
}

/// 检测趋势
fn detect_trend(values: &[f64]) -> TrendInfo {
    let n = values.len();
    if n < 2 {
        return TrendInfo {
            direction: TrendDirection::Stable,
            slope: 0.0,
            strength: 0.0,
        };
    }

    // 简单线性回归计算斜率
    let x: Vec<f64> = (0..n).map(|i| i as f64).collect();
    let x_mean: f64 = x.iter().sum::<f64>() / n as f64;
    let y_mean: f64 = values.iter().sum::<f64>() / n as f64;

    let mut numerator = 0.0;
    let mut denominator = 0.0;
    let mut ss_tot = 0.0;

    for i in 0..n {
        numerator += (x[i] - x_mean) * (values[i] - y_mean);
        denominator += (x[i] - x_mean).powi(2);
        ss_tot += (values[i] - y_mean).powi(2);
    }

    let slope = if denominator.abs() > 1e-10 {
        numerator / denominator
    } else {
        0.0
    };

    // R² 作为趋势强度
    let ss_res: f64 = values
        .iter()
        .enumerate()
        .map(|(i, y)| (y - (slope * x[i] + (y_mean - slope * x_mean))).powi(2))
        .sum();

    let strength = if ss_tot > 1e-10 {
        (1.0 - ss_res / ss_tot).max(0.0)
    } else {
        0.0
    };

    let direction = if slope > 0.01 * y_mean.abs() / n as f64 {
        TrendDirection::Increasing
    } else if slope < -0.01 * y_mean.abs() / n as f64 {
        TrendDirection::Decreasing
    } else {
        TrendDirection::Stable
    };

    TrendInfo {
        direction,
        slope,
        strength,
    }
}

/// 计算季节性强度
fn calculate_seasonality_strength(values: &[f64], period: usize) -> f64 {
    let n = values.len();
    if n < period * 2 {
        return 0.0;
    }

    // 计算自相关
    let mean: f64 = values.iter().sum::<f64>() / n as f64;
    let variance: f64 = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n as f64;

    if variance < 1e-10 {
        return 0.0;
    }

    let mut autocorr = 0.0;
    let mut count = 0;

    for i in 0..(n - period) {
        autocorr += (values[i] - mean) * (values[i + period] - mean);
        count += 1;
    }

    if count == 0 {
        return 0.0;
    }

    (autocorr / (count as f64 * variance)).abs()
}

/// 置信水平转换为 Z 分数
fn confidence_to_z(confidence: f64) -> f64 {
    match confidence {
        c if c >= 0.99 => 2.576,
        c if c >= 0.95 => 1.96,
        c if c >= 0.90 => 1.645,
        c if c >= 0.80 => 1.28,
        _ => 1.96,
    }
}

/// 推进时间戳
fn advance_timestamp(
    base: chrono::DateTime<chrono::Utc>,
    frequency: Option<TimeFrequency>,
    steps: usize,
) -> chrono::DateTime<chrono::Utc> {
    let duration = match frequency {
        Some(TimeFrequency::Minutely) => chrono::Duration::minutes(steps as i64),
        Some(TimeFrequency::Hourly) => chrono::Duration::hours(steps as i64),
        Some(TimeFrequency::Daily) => chrono::Duration::days(steps as i64),
        Some(TimeFrequency::Weekly) => chrono::Duration::weeks(steps as i64),
        Some(TimeFrequency::Monthly) => chrono::Duration::days(30 * steps as i64),
        Some(TimeFrequency::Quarterly) => chrono::Duration::days(91 * steps as i64),
        Some(TimeFrequency::Yearly) => chrono::Duration::days(365 * steps as i64),
        None => chrono::Duration::days(steps as i64),
    };

    base + duration
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_series(values: Vec<f64>) -> TimeSeries {
        let points: Vec<DataPoint> = values
            .into_iter()
            .enumerate()
            .map(|(i, v)| DataPoint {
                timestamp: Some(
                    chrono::Utc::now() + chrono::Duration::days(i as i64),
                ),
                value: v,
                label: None,
                metadata: HashMap::new(),
            })
            .collect();

        TimeSeries {
            name: "test".to_string(),
            points,
            frequency: Some(TimeFrequency::Daily),
        }
    }

    #[test]
    fn test_moving_average() {
        let engine = ForecastEngine::new();
        let series = create_test_series(vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0]);

        let request = ForecastRequest {
            series,
            method: ForecastMethod::MovingAverage,
            horizon: 3,
            confidence_level: 0.95,
            parameters: HashMap::new(),
        };

        let result = engine.forecast(&request).unwrap();
        assert_eq!(result.predictions.len(), 3);
    }

    #[test]
    fn test_exponential_smoothing() {
        let engine = ForecastEngine::new();
        let series = create_test_series(vec![10.0, 12.0, 11.0, 13.0, 14.0, 15.0]);

        let request = ForecastRequest {
            series,
            method: ForecastMethod::ExponentialSmoothing,
            horizon: 3,
            confidence_level: 0.95,
            parameters: HashMap::new(),
        };

        let result = engine.forecast(&request).unwrap();
        assert_eq!(result.predictions.len(), 3);
    }

    #[test]
    fn test_linear_regression_forecast() {
        let engine = ForecastEngine::new();
        let series = create_test_series(vec![1.0, 2.0, 3.0, 4.0, 5.0]);

        let request = ForecastRequest {
            series,
            method: ForecastMethod::LinearRegression,
            horizon: 3,
            confidence_level: 0.95,
            parameters: HashMap::new(),
        };

        let result = engine.forecast(&request).unwrap();
        assert_eq!(result.predictions.len(), 3);

        // 线性数据应该有很高的 R²
        assert!(result.model_metrics.r_squared > 0.99);
    }

    #[test]
    fn test_trend_detection() {
        let values = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
        let trend = detect_trend(&values);

        assert!(matches!(trend.direction, TrendDirection::Increasing));
        assert!(trend.slope > 0.0);
    }
}
