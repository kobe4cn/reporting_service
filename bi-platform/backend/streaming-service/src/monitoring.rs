//! 流健康监控和指标收集模块
//!
//! 提供完整的流处理监控能力：
//! - 实时指标收集
//! - 健康检查
//! - 告警触发
//! - 性能分析
//! - 诊断信息

use crate::backpressure::BackpressureStats;
use crate::checkpoint::CheckpointStats;
use crate::models::*;
use crate::windowing::WindowStats;
use dashmap::DashMap;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use thiserror::Error;
use tokio::sync::{mpsc, RwLock};
use tokio::time::interval;
use tracing::{debug, error, info, warn};

/// 监控错误
#[derive(Debug, Error)]
pub enum MonitoringError {
    #[error("流未找到: {0}")]
    StreamNotFound(String),

    #[error("指标采集失败: {0}")]
    CollectionFailed(String),

    #[error("告警发送失败: {0}")]
    AlertFailed(String),
}

/// 健康状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HealthStatus {
    /// 健康
    Healthy,
    /// 降级（性能下降但仍可用）
    Degraded,
    /// 不健康
    Unhealthy,
    /// 未知
    Unknown,
}

/// 流健康检查结果
#[derive(Debug, Clone, Serialize)]
pub struct StreamHealth {
    pub stream_id: String,
    pub status: HealthStatus,
    pub checks: Vec<HealthCheck>,
    pub last_check_time: chrono::DateTime<chrono::Utc>,
    pub uptime_seconds: i64,
    pub error_count: i64,
    pub warning_count: i64,
}

/// 单项健康检查
#[derive(Debug, Clone, Serialize)]
pub struct HealthCheck {
    pub name: String,
    pub status: HealthStatus,
    pub message: Option<String>,
    pub value: Option<f64>,
    pub threshold: Option<f64>,
}

impl HealthCheck {
    pub fn ok(name: &str) -> Self {
        Self {
            name: name.to_string(),
            status: HealthStatus::Healthy,
            message: None,
            value: None,
            threshold: None,
        }
    }

    pub fn degraded(name: &str, message: &str) -> Self {
        Self {
            name: name.to_string(),
            status: HealthStatus::Degraded,
            message: Some(message.to_string()),
            value: None,
            threshold: None,
        }
    }

    pub fn unhealthy(name: &str, message: &str) -> Self {
        Self {
            name: name.to_string(),
            status: HealthStatus::Unhealthy,
            message: Some(message.to_string()),
            value: None,
            threshold: None,
        }
    }

    pub fn with_value(mut self, value: f64, threshold: f64) -> Self {
        self.value = Some(value);
        self.threshold = Some(threshold);
        self
    }
}

/// 实时指标
#[derive(Debug, Clone, Serialize)]
pub struct StreamMetricsSnapshot {
    pub stream_id: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    /// 吞吐量指标
    pub throughput: ThroughputMetrics,
    /// 延迟指标
    pub latency: LatencyMetrics,
    /// 资源指标
    pub resources: ResourceMetrics,
    /// 错误指标
    pub errors: ErrorMetrics,
    /// 检查点指标
    pub checkpoint: Option<CheckpointStats>,
    /// 背压指标
    pub backpressure: Option<BackpressureStats>,
    /// 窗口指标
    pub window: Option<WindowStats>,
}

/// 吞吐量指标
#[derive(Debug, Clone, Serialize, Default)]
pub struct ThroughputMetrics {
    /// 每秒事件数
    pub events_per_second: f64,
    /// 每秒字节数
    pub bytes_per_second: f64,
    /// 总处理事件数
    pub total_events: i64,
    /// 总处理字节数
    pub total_bytes: i64,
    /// 1分钟平均吞吐量
    pub avg_1min: f64,
    /// 5分钟平均吞吐量
    pub avg_5min: f64,
    /// 15分钟平均吞吐量
    pub avg_15min: f64,
}

/// 延迟指标
#[derive(Debug, Clone, Serialize, Default)]
pub struct LatencyMetrics {
    /// 平均延迟（毫秒）
    pub avg_ms: f64,
    /// P50 延迟
    pub p50_ms: f64,
    /// P90 延迟
    pub p90_ms: f64,
    /// P95 延迟
    pub p95_ms: f64,
    /// P99 延迟
    pub p99_ms: f64,
    /// 最大延迟
    pub max_ms: f64,
    /// 最小延迟
    pub min_ms: f64,
}

/// 资源指标
#[derive(Debug, Clone, Serialize, Default)]
pub struct ResourceMetrics {
    /// 内存使用（字节）
    pub memory_bytes: i64,
    /// 缓冲区使用率
    pub buffer_usage: f64,
    /// 活跃窗口数
    pub active_windows: i64,
    /// 待处理事件数
    pub pending_events: i64,
    /// CPU 使用率（如果可用）
    pub cpu_usage: Option<f64>,
}

/// 错误指标
#[derive(Debug, Clone, Serialize, Default)]
pub struct ErrorMetrics {
    /// 总错误数
    pub total_errors: i64,
    /// 每秒错误数
    pub errors_per_second: f64,
    /// 错误率
    pub error_rate: f64,
    /// 最后错误时间
    pub last_error_time: Option<chrono::DateTime<chrono::Utc>>,
    /// 最后错误消息
    pub last_error_message: Option<String>,
    /// 按类型统计的错误
    pub errors_by_type: HashMap<String, i64>,
}

/// 指标收集器
pub struct MetricsCollector {
    stream_id: String,
    /// 事件计数
    event_count: AtomicI64,
    /// 字节计数
    byte_count: AtomicI64,
    /// 错误计数
    error_count: AtomicI64,
    /// 延迟样本
    latency_samples: RwLock<Vec<f64>>,
    /// 吞吐量历史（用于计算移动平均）
    throughput_history: RwLock<Vec<(Instant, i64)>>,
    /// 错误历史
    error_history: RwLock<Vec<(chrono::DateTime<chrono::Utc>, String)>>,
    /// 启动时间
    start_time: Instant,
    /// 最后采样时间
    last_sample_time: RwLock<Instant>,
    /// 最后采样事件数
    last_sample_count: AtomicI64,
}

impl MetricsCollector {
    pub fn new(stream_id: String) -> Self {
        let now = Instant::now();
        Self {
            stream_id,
            event_count: AtomicI64::new(0),
            byte_count: AtomicI64::new(0),
            error_count: AtomicI64::new(0),
            latency_samples: RwLock::new(Vec::new()),
            throughput_history: RwLock::new(Vec::new()),
            error_history: RwLock::new(Vec::new()),
            start_time: now,
            last_sample_time: RwLock::new(now),
            last_sample_count: AtomicI64::new(0),
        }
    }

    /// 记录事件处理
    pub fn record_event(&self, bytes: i64, latency_ms: f64) {
        self.event_count.fetch_add(1, Ordering::Relaxed);
        self.byte_count.fetch_add(bytes, Ordering::Relaxed);

        // 记录延迟样本（限制大小）
        if let Ok(mut samples) = self.latency_samples.try_write() {
            if samples.len() >= 10000 {
                samples.remove(0);
            }
            samples.push(latency_ms);
        }
    }

    /// 记录错误
    pub fn record_error(&self, error_type: &str, message: &str) {
        self.error_count.fetch_add(1, Ordering::Relaxed);

        if let Ok(mut history) = self.error_history.try_write() {
            if history.len() >= 1000 {
                history.remove(0);
            }
            history.push((
                chrono::Utc::now(),
                format!("{}: {}", error_type, message),
            ));
        }
    }

    /// 计算吞吐量
    pub async fn calculate_throughput(&self) -> ThroughputMetrics {
        let now = Instant::now();
        let current_count = self.event_count.load(Ordering::Relaxed);
        let current_bytes = self.byte_count.load(Ordering::Relaxed);

        let mut last_time = self.last_sample_time.write().await;
        let elapsed = now.duration_since(*last_time).as_secs_f64();

        let last_count = self.last_sample_count.swap(current_count, Ordering::Relaxed);
        let events_diff = current_count - last_count;

        let events_per_second = if elapsed > 0.0 {
            events_diff as f64 / elapsed
        } else {
            0.0
        };

        // 记录吞吐量历史
        {
            let mut history = self.throughput_history.write().await;
            history.push((now, current_count));

            // 保留15分钟的数据
            let cutoff = now - Duration::from_secs(900);
            history.retain(|(t, _)| *t > cutoff);
        }

        // 计算移动平均
        let history = self.throughput_history.read().await;
        let (avg_1min, avg_5min, avg_15min) = self.calculate_moving_averages(&history, now);

        *last_time = now;

        ThroughputMetrics {
            events_per_second,
            bytes_per_second: (current_bytes as f64 / elapsed),
            total_events: current_count,
            total_bytes: current_bytes,
            avg_1min,
            avg_5min,
            avg_15min,
        }
    }

    /// 计算移动平均
    fn calculate_moving_averages(
        &self,
        history: &[(Instant, i64)],
        now: Instant,
    ) -> (f64, f64, f64) {
        if history.len() < 2 {
            return (0.0, 0.0, 0.0);
        }

        let calculate_avg = |duration: Duration| -> f64 {
            let cutoff = now - duration;
            let points: Vec<_> = history.iter().filter(|(t, _)| *t > cutoff).collect();
            if points.len() < 2 {
                return 0.0;
            }
            let first = points.first().unwrap();
            let last = points.last().unwrap();
            let count_diff = last.1 - first.1;
            let time_diff = last.0.duration_since(first.0).as_secs_f64();
            if time_diff > 0.0 {
                count_diff as f64 / time_diff
            } else {
                0.0
            }
        };

        (
            calculate_avg(Duration::from_secs(60)),
            calculate_avg(Duration::from_secs(300)),
            calculate_avg(Duration::from_secs(900)),
        )
    }

    /// 计算延迟指标
    pub async fn calculate_latency(&self) -> LatencyMetrics {
        let samples = self.latency_samples.read().await;

        if samples.is_empty() {
            return LatencyMetrics::default();
        }

        let mut sorted: Vec<f64> = samples.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let len = sorted.len();
        let sum: f64 = sorted.iter().sum();

        LatencyMetrics {
            avg_ms: sum / len as f64,
            p50_ms: sorted[len * 50 / 100],
            p90_ms: sorted[len * 90 / 100],
            p95_ms: sorted[len * 95 / 100],
            p99_ms: sorted[std::cmp::min(len * 99 / 100, len - 1)],
            max_ms: sorted[len - 1],
            min_ms: sorted[0],
        }
    }

    /// 计算错误指标
    pub async fn calculate_errors(&self) -> ErrorMetrics {
        let total_errors = self.error_count.load(Ordering::Relaxed);
        let total_events = self.event_count.load(Ordering::Relaxed);

        let error_rate = if total_events > 0 {
            total_errors as f64 / total_events as f64
        } else {
            0.0
        };

        let history = self.error_history.read().await;

        let (last_error_time, last_error_message) = history
            .last()
            .map(|(t, m)| (Some(*t), Some(m.clone())))
            .unwrap_or((None, None));

        // 计算每秒错误数
        let elapsed = self.start_time.elapsed().as_secs_f64();
        let errors_per_second = if elapsed > 0.0 {
            total_errors as f64 / elapsed
        } else {
            0.0
        };

        ErrorMetrics {
            total_errors,
            errors_per_second,
            error_rate,
            last_error_time,
            last_error_message,
            errors_by_type: HashMap::new(),
        }
    }

    /// 获取完整指标快照
    pub async fn snapshot(&self) -> StreamMetricsSnapshot {
        StreamMetricsSnapshot {
            stream_id: self.stream_id.clone(),
            timestamp: chrono::Utc::now(),
            throughput: self.calculate_throughput().await,
            latency: self.calculate_latency().await,
            resources: ResourceMetrics::default(),
            errors: self.calculate_errors().await,
            checkpoint: None,
            backpressure: None,
            window: None,
        }
    }

    /// 重置指标
    pub async fn reset(&self) {
        self.event_count.store(0, Ordering::Relaxed);
        self.byte_count.store(0, Ordering::Relaxed);
        self.error_count.store(0, Ordering::Relaxed);

        let mut samples = self.latency_samples.write().await;
        samples.clear();

        let mut history = self.throughput_history.write().await;
        history.clear();

        let mut errors = self.error_history.write().await;
        errors.clear();
    }
}

/// 健康检查配置
#[derive(Debug, Clone)]
pub struct HealthCheckConfig {
    /// 最大延迟阈值（毫秒）
    pub max_latency_ms: f64,
    /// 警告延迟阈值（毫秒）
    pub warn_latency_ms: f64,
    /// 最大错误率
    pub max_error_rate: f64,
    /// 警告错误率
    pub warn_error_rate: f64,
    /// 最大消费延迟
    pub max_lag: i64,
    /// 警告消费延迟
    pub warn_lag: i64,
    /// 心跳超时（毫秒）
    pub heartbeat_timeout_ms: i64,
    /// 检查间隔（毫秒）
    pub check_interval_ms: u64,
}

impl Default for HealthCheckConfig {
    fn default() -> Self {
        Self {
            max_latency_ms: 5000.0,
            warn_latency_ms: 1000.0,
            max_error_rate: 0.1,
            warn_error_rate: 0.01,
            max_lag: 100000,
            warn_lag: 10000,
            heartbeat_timeout_ms: 60000,
            check_interval_ms: 10000,
        }
    }
}

/// 健康检查器
pub struct HealthChecker {
    stream_id: String,
    config: HealthCheckConfig,
    metrics_collector: Arc<MetricsCollector>,
    /// 最后心跳时间
    last_heartbeat: RwLock<chrono::DateTime<chrono::Utc>>,
    /// 当前消费延迟
    current_lag: AtomicI64,
    /// 是否运行中
    running: AtomicBool,
    /// 启动时间
    start_time: chrono::DateTime<chrono::Utc>,
}

impl HealthChecker {
    pub fn new(
        stream_id: String,
        config: HealthCheckConfig,
        metrics_collector: Arc<MetricsCollector>,
    ) -> Self {
        Self {
            stream_id,
            config,
            metrics_collector,
            last_heartbeat: RwLock::new(chrono::Utc::now()),
            current_lag: AtomicI64::new(0),
            running: AtomicBool::new(true),
            start_time: chrono::Utc::now(),
        }
    }

    /// 更新心跳
    pub async fn heartbeat(&self) {
        let mut last = self.last_heartbeat.write().await;
        *last = chrono::Utc::now();
    }

    /// 更新消费延迟
    pub fn update_lag(&self, lag: i64) {
        self.current_lag.store(lag, Ordering::Relaxed);
    }

    /// 执行健康检查
    pub async fn check(&self) -> StreamHealth {
        let mut checks = Vec::new();
        let mut error_count = 0i64;
        let mut warning_count = 0i64;

        // 1. 检查延迟
        let latency = self.metrics_collector.calculate_latency().await;
        let latency_check = if latency.p99_ms >= self.config.max_latency_ms {
            error_count += 1;
            HealthCheck::unhealthy("latency", &format!("P99 延迟 {} ms 超过阈值", latency.p99_ms))
                .with_value(latency.p99_ms, self.config.max_latency_ms)
        } else if latency.p99_ms >= self.config.warn_latency_ms {
            warning_count += 1;
            HealthCheck::degraded("latency", &format!("P99 延迟 {} ms 接近阈值", latency.p99_ms))
                .with_value(latency.p99_ms, self.config.warn_latency_ms)
        } else {
            HealthCheck::ok("latency").with_value(latency.p99_ms, self.config.warn_latency_ms)
        };
        checks.push(latency_check);

        // 2. 检查错误率
        let errors = self.metrics_collector.calculate_errors().await;
        let error_check = if errors.error_rate >= self.config.max_error_rate {
            error_count += 1;
            HealthCheck::unhealthy(
                "error_rate",
                &format!("错误率 {:.2}% 超过阈值", errors.error_rate * 100.0),
            )
            .with_value(errors.error_rate, self.config.max_error_rate)
        } else if errors.error_rate >= self.config.warn_error_rate {
            warning_count += 1;
            HealthCheck::degraded(
                "error_rate",
                &format!("错误率 {:.2}% 接近阈值", errors.error_rate * 100.0),
            )
            .with_value(errors.error_rate, self.config.warn_error_rate)
        } else {
            HealthCheck::ok("error_rate").with_value(errors.error_rate, self.config.warn_error_rate)
        };
        checks.push(error_check);

        // 3. 检查消费延迟
        let lag = self.current_lag.load(Ordering::Relaxed);
        let lag_check = if lag >= self.config.max_lag {
            error_count += 1;
            HealthCheck::unhealthy("lag", &format!("消费延迟 {} 超过阈值", lag))
                .with_value(lag as f64, self.config.max_lag as f64)
        } else if lag >= self.config.warn_lag {
            warning_count += 1;
            HealthCheck::degraded("lag", &format!("消费延迟 {} 接近阈值", lag))
                .with_value(lag as f64, self.config.warn_lag as f64)
        } else {
            HealthCheck::ok("lag").with_value(lag as f64, self.config.warn_lag as f64)
        };
        checks.push(lag_check);

        // 4. 检查心跳
        let last_heartbeat = *self.last_heartbeat.read().await;
        let heartbeat_elapsed = (chrono::Utc::now() - last_heartbeat).num_milliseconds();
        let heartbeat_check = if heartbeat_elapsed >= self.config.heartbeat_timeout_ms {
            error_count += 1;
            HealthCheck::unhealthy(
                "heartbeat",
                &format!("心跳超时 {} ms", heartbeat_elapsed),
            )
        } else {
            HealthCheck::ok("heartbeat")
        };
        checks.push(heartbeat_check);

        // 5. 检查运行状态
        let running_check = if self.running.load(Ordering::Relaxed) {
            HealthCheck::ok("running")
        } else {
            error_count += 1;
            HealthCheck::unhealthy("running", "流已停止运行")
        };
        checks.push(running_check);

        // 确定总体状态
        let status = if error_count > 0 {
            HealthStatus::Unhealthy
        } else if warning_count > 0 {
            HealthStatus::Degraded
        } else {
            HealthStatus::Healthy
        };

        let uptime = (chrono::Utc::now() - self.start_time).num_seconds();

        StreamHealth {
            stream_id: self.stream_id.clone(),
            status,
            checks,
            last_check_time: chrono::Utc::now(),
            uptime_seconds: uptime,
            error_count,
            warning_count,
        }
    }

    /// 标记为停止
    pub fn mark_stopped(&self) {
        self.running.store(false, Ordering::SeqCst);
    }
}

/// 告警级别
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AlertLevel {
    Info,
    Warning,
    Error,
    Critical,
}

/// 告警
#[derive(Debug, Clone, Serialize)]
pub struct Alert {
    pub id: String,
    pub stream_id: String,
    pub level: AlertLevel,
    pub title: String,
    pub message: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub metadata: HashMap<String, String>,
}

/// 告警规则
#[derive(Debug, Clone)]
pub struct AlertRule {
    pub id: String,
    pub name: String,
    pub condition: AlertCondition,
    pub level: AlertLevel,
    pub cooldown_ms: u64,
}

/// 告警条件
#[derive(Debug, Clone)]
pub enum AlertCondition {
    /// 延迟超过阈值
    LatencyThreshold { threshold_ms: f64 },
    /// 错误率超过阈值
    ErrorRateThreshold { threshold: f64 },
    /// 消费延迟超过阈值
    LagThreshold { threshold: i64 },
    /// 吞吐量低于阈值
    ThroughputBelow { threshold: f64 },
    /// 健康状态变化
    HealthStatusChange { from: HealthStatus, to: HealthStatus },
}

/// 告警管理器
pub struct AlertManager {
    rules: RwLock<Vec<AlertRule>>,
    /// 告警历史
    history: RwLock<Vec<Alert>>,
    /// 告警通道
    alert_tx: mpsc::Sender<Alert>,
    /// 规则冷却时间跟踪
    cooldowns: DashMap<String, chrono::DateTime<chrono::Utc>>,
    /// 最大历史记录数
    max_history: usize,
}

impl AlertManager {
    pub fn new(alert_tx: mpsc::Sender<Alert>) -> Self {
        Self {
            rules: RwLock::new(Vec::new()),
            history: RwLock::new(Vec::new()),
            alert_tx,
            cooldowns: DashMap::new(),
            max_history: 1000,
        }
    }

    /// 添加告警规则
    pub async fn add_rule(&self, rule: AlertRule) {
        let mut rules = self.rules.write().await;
        rules.push(rule);
    }

    /// 评估指标并触发告警
    pub async fn evaluate(
        &self,
        stream_id: &str,
        metrics: &StreamMetricsSnapshot,
        health: &StreamHealth,
    ) {
        let rules = self.rules.read().await;

        for rule in rules.iter() {
            // 检查冷却时间
            if let Some(last_alert) = self.cooldowns.get(&rule.id) {
                let elapsed = (chrono::Utc::now() - *last_alert).num_milliseconds() as u64;
                if elapsed < rule.cooldown_ms {
                    continue;
                }
            }

            // 评估条件
            let should_alert = match &rule.condition {
                AlertCondition::LatencyThreshold { threshold_ms } => {
                    metrics.latency.p99_ms >= *threshold_ms
                }
                AlertCondition::ErrorRateThreshold { threshold } => {
                    metrics.errors.error_rate >= *threshold
                }
                AlertCondition::LagThreshold { threshold } => {
                    metrics.resources.pending_events >= *threshold
                }
                AlertCondition::ThroughputBelow { threshold } => {
                    metrics.throughput.events_per_second < *threshold
                }
                AlertCondition::HealthStatusChange { from, to } => {
                    // 需要跟踪历史状态
                    health.status == *to
                }
            };

            if should_alert {
                let alert = Alert {
                    id: uuid::Uuid::new_v4().to_string(),
                    stream_id: stream_id.to_string(),
                    level: rule.level,
                    title: rule.name.clone(),
                    message: self.format_alert_message(&rule.condition, metrics),
                    timestamp: chrono::Utc::now(),
                    metadata: HashMap::new(),
                };

                self.trigger_alert(alert, &rule.id).await;
            }
        }
    }

    /// 触发告警
    async fn trigger_alert(&self, alert: Alert, rule_id: &str) {
        // 更新冷却时间
        self.cooldowns.insert(rule_id.to_string(), alert.timestamp);

        // 添加到历史
        {
            let mut history = self.history.write().await;
            if history.len() >= self.max_history {
                history.remove(0);
            }
            history.push(alert.clone());
        }

        // 发送告警
        if let Err(e) = self.alert_tx.send(alert.clone()).await {
            error!("发送告警失败: {}", e);
        }

        info!(
            alert_id = %alert.id,
            stream_id = %alert.stream_id,
            level = ?alert.level,
            title = %alert.title,
            "告警触发"
        );
    }

    /// 格式化告警消息
    fn format_alert_message(
        &self,
        condition: &AlertCondition,
        metrics: &StreamMetricsSnapshot,
    ) -> String {
        match condition {
            AlertCondition::LatencyThreshold { threshold_ms } => {
                format!(
                    "P99 延迟 {:.2} ms 超过阈值 {:.2} ms",
                    metrics.latency.p99_ms, threshold_ms
                )
            }
            AlertCondition::ErrorRateThreshold { threshold } => {
                format!(
                    "错误率 {:.2}% 超过阈值 {:.2}%",
                    metrics.errors.error_rate * 100.0,
                    threshold * 100.0
                )
            }
            AlertCondition::LagThreshold { threshold } => {
                format!(
                    "待处理事件 {} 超过阈值 {}",
                    metrics.resources.pending_events, threshold
                )
            }
            AlertCondition::ThroughputBelow { threshold } => {
                format!(
                    "吞吐量 {:.2} events/s 低于阈值 {:.2} events/s",
                    metrics.throughput.events_per_second, threshold
                )
            }
            AlertCondition::HealthStatusChange { from, to } => {
                format!("健康状态从 {:?} 变为 {:?}", from, to)
            }
        }
    }

    /// 获取告警历史
    pub async fn get_history(&self, limit: usize) -> Vec<Alert> {
        let history = self.history.read().await;
        history.iter().rev().take(limit).cloned().collect()
    }
}

/// 监控服务
pub struct MonitoringService {
    /// 流指标收集器
    collectors: DashMap<String, Arc<MetricsCollector>>,
    /// 健康检查器
    health_checkers: DashMap<String, Arc<HealthChecker>>,
    /// 告警管理器
    alert_manager: Arc<AlertManager>,
    /// 是否运行中
    running: AtomicBool,
    /// 健康检查间隔
    check_interval_ms: u64,
}

impl MonitoringService {
    pub fn new(alert_tx: mpsc::Sender<Alert>, check_interval_ms: u64) -> Self {
        Self {
            collectors: DashMap::new(),
            health_checkers: DashMap::new(),
            alert_manager: Arc::new(AlertManager::new(alert_tx)),
            running: AtomicBool::new(false),
            check_interval_ms,
        }
    }

    /// 注册流
    pub fn register_stream(&self, stream_id: &str, config: HealthCheckConfig) {
        let collector = Arc::new(MetricsCollector::new(stream_id.to_string()));
        let checker = Arc::new(HealthChecker::new(
            stream_id.to_string(),
            config,
            Arc::clone(&collector),
        ));

        self.collectors.insert(stream_id.to_string(), collector);
        self.health_checkers.insert(stream_id.to_string(), checker);
    }

    /// 取消注册流
    pub fn unregister_stream(&self, stream_id: &str) {
        self.collectors.remove(stream_id);
        self.health_checkers.remove(stream_id);
    }

    /// 获取指标收集器
    pub fn get_collector(&self, stream_id: &str) -> Option<Arc<MetricsCollector>> {
        self.collectors.get(stream_id).map(|c| Arc::clone(&c))
    }

    /// 获取健康检查器
    pub fn get_health_checker(&self, stream_id: &str) -> Option<Arc<HealthChecker>> {
        self.health_checkers.get(stream_id).map(|c| Arc::clone(&c))
    }

    /// 启动监控服务
    pub async fn start(self: Arc<Self>) {
        if self.running.swap(true, Ordering::SeqCst) {
            return;
        }

        info!("监控服务启动");

        let service = Arc::clone(&self);
        tokio::spawn(async move {
            let mut check_interval = interval(Duration::from_millis(service.check_interval_ms));

            while service.running.load(Ordering::Relaxed) {
                check_interval.tick().await;

                for entry in service.health_checkers.iter() {
                    let stream_id = entry.key();
                    let checker = entry.value();

                    // 执行健康检查
                    let health = checker.check().await;

                    // 获取指标
                    if let Some(collector) = service.collectors.get(stream_id) {
                        let metrics = collector.snapshot().await;

                        // 评估告警
                        service
                            .alert_manager
                            .evaluate(stream_id, &metrics, &health)
                            .await;
                    }

                    debug!(
                        stream_id = %stream_id,
                        status = ?health.status,
                        "健康检查完成"
                    );
                }
            }
        });
    }

    /// 停止监控服务
    pub fn stop(&self) {
        self.running.store(false, Ordering::SeqCst);
        info!("监控服务已停止");
    }

    /// 获取所有流的健康状态
    pub async fn get_all_health(&self) -> HashMap<String, StreamHealth> {
        let mut result = HashMap::new();
        for entry in self.health_checkers.iter() {
            let health = entry.value().check().await;
            result.insert(entry.key().clone(), health);
        }
        result
    }

    /// 获取所有流的指标快照
    pub async fn get_all_metrics(&self) -> HashMap<String, StreamMetricsSnapshot> {
        let mut result = HashMap::new();
        for entry in self.collectors.iter() {
            let metrics = entry.value().snapshot().await;
            result.insert(entry.key().clone(), metrics);
        }
        result
    }

    /// 获取告警管理器
    pub fn alert_manager(&self) -> Arc<AlertManager> {
        Arc::clone(&self.alert_manager)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_metrics_collector() {
        let collector = MetricsCollector::new("test-stream".to_string());

        collector.record_event(100, 5.0);
        collector.record_event(200, 10.0);
        collector.record_event(150, 7.5);

        let latency = collector.calculate_latency().await;
        assert_eq!(latency.avg_ms, 7.5);
    }

    #[tokio::test]
    async fn test_health_checker() {
        let collector = Arc::new(MetricsCollector::new("test-stream".to_string()));
        let config = HealthCheckConfig::default();
        let checker = HealthChecker::new("test-stream".to_string(), config, collector);

        // 更新心跳
        checker.heartbeat().await;

        let health = checker.check().await;
        assert_eq!(health.status, HealthStatus::Healthy);
    }

    #[test]
    fn test_health_check_creation() {
        let check = HealthCheck::ok("test")
            .with_value(50.0, 100.0);

        assert_eq!(check.status, HealthStatus::Healthy);
        assert_eq!(check.value, Some(50.0));
        assert_eq!(check.threshold, Some(100.0));
    }
}
