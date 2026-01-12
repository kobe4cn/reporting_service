//! 背压处理模块
//!
//! 提供完整的背压（Backpressure）管理能力：
//! - 速率限制
//! - 缓冲区管理
//! - 动态流量控制
//! - 负载均衡
//! - 熔断机制

use crate::models::StreamEvent;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use thiserror::Error;
use tokio::sync::{mpsc, Semaphore, RwLock};
use tokio::time::sleep;
use tracing::{debug, error, info, warn};

/// 背压错误
#[derive(Debug, Error)]
pub enum BackpressureError {
    #[error("缓冲区已满")]
    BufferFull,

    #[error("速率限制")]
    RateLimited,

    #[error("熔断器开启")]
    CircuitOpen,

    #[error("超时")]
    Timeout,

    #[error("通道已关闭")]
    ChannelClosed,
}

/// 背压策略
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackpressureStrategy {
    /// 阻塞等待
    Block,
    /// 丢弃最新
    DropNewest,
    /// 丢弃最旧
    DropOldest,
    /// 缓冲并批处理
    Buffer,
    /// 节流（降低采样率）
    Throttle,
}

/// 背压配置
#[derive(Debug, Clone)]
pub struct BackpressureConfig {
    /// 最大缓冲区大小
    pub max_buffer_size: usize,
    /// 背压策略
    pub strategy: BackpressureStrategy,
    /// 高水位线（触发背压的阈值）
    pub high_watermark: f64,
    /// 低水位线（恢复正常的阈值）
    pub low_watermark: f64,
    /// 最大等待时间（毫秒）
    pub max_wait_ms: u64,
    /// 节流采样率（0.0-1.0）
    pub throttle_rate: f64,
    /// 是否启用速率限制
    pub rate_limit_enabled: bool,
    /// 每秒最大事件数
    pub max_events_per_second: u64,
    /// 是否启用熔断器
    pub circuit_breaker_enabled: bool,
    /// 熔断器错误阈值
    pub circuit_breaker_threshold: u32,
    /// 熔断器恢复时间（毫秒）
    pub circuit_breaker_recovery_ms: u64,
}

impl Default for BackpressureConfig {
    fn default() -> Self {
        Self {
            max_buffer_size: 10000,
            strategy: BackpressureStrategy::Block,
            high_watermark: 0.8,
            low_watermark: 0.5,
            max_wait_ms: 5000,
            throttle_rate: 0.5,
            rate_limit_enabled: false,
            max_events_per_second: 10000,
            circuit_breaker_enabled: false,
            circuit_breaker_threshold: 5,
            circuit_breaker_recovery_ms: 30000,
        }
    }
}

/// 背压状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackpressureState {
    /// 正常状态
    Normal,
    /// 警告状态（接近高水位）
    Warning,
    /// 背压状态（已触发背压）
    Pressured,
    /// 熔断状态
    CircuitOpen,
}

/// 背压统计
#[derive(Debug, Clone)]
pub struct BackpressureStats {
    pub stream_id: String,
    pub state: BackpressureState,
    pub buffer_usage: f64,
    pub events_received: i64,
    pub events_processed: i64,
    pub events_dropped: i64,
    pub current_rate: f64,
    pub avg_latency_ms: f64,
    pub pressure_percentage: f64,
    pub circuit_breaker_state: CircuitBreakerState,
}

/// 速率限制器
pub struct RateLimiter {
    /// 每秒最大请求数
    max_per_second: u64,
    /// 当前时间窗口开始时间
    window_start: RwLock<Instant>,
    /// 当前窗口内的请求数
    current_count: AtomicU64,
    /// 令牌桶
    tokens: AtomicU64,
    /// 上次补充令牌的时间
    last_refill: RwLock<Instant>,
}

impl RateLimiter {
    pub fn new(max_per_second: u64) -> Self {
        let now = Instant::now();
        Self {
            max_per_second,
            window_start: RwLock::new(now),
            current_count: AtomicU64::new(0),
            tokens: AtomicU64::new(max_per_second),
            last_refill: RwLock::new(now),
        }
    }

    /// 尝试获取许可
    pub async fn try_acquire(&self) -> bool {
        // 补充令牌
        self.refill_tokens().await;

        // 尝试消耗一个令牌
        loop {
            let current = self.tokens.load(Ordering::Relaxed);
            if current == 0 {
                return false;
            }
            if self
                .tokens
                .compare_exchange(current, current - 1, Ordering::SeqCst, Ordering::Relaxed)
                .is_ok()
            {
                return true;
            }
        }
    }

    /// 等待获取许可
    pub async fn acquire(&self) {
        while !self.try_acquire().await {
            sleep(Duration::from_micros(100)).await;
        }
    }

    /// 补充令牌
    async fn refill_tokens(&self) {
        let now = Instant::now();
        let mut last_refill = self.last_refill.write().await;
        let elapsed = now.duration_since(*last_refill);

        if elapsed >= Duration::from_millis(1) {
            let new_tokens = (elapsed.as_secs_f64() * self.max_per_second as f64) as u64;
            if new_tokens > 0 {
                let current = self.tokens.load(Ordering::Relaxed);
                let updated = std::cmp::min(current + new_tokens, self.max_per_second);
                self.tokens.store(updated, Ordering::Relaxed);
                *last_refill = now;
            }
        }
    }

    /// 获取当前速率
    pub fn current_rate(&self) -> f64 {
        let used = self.max_per_second - self.tokens.load(Ordering::Relaxed);
        used as f64
    }
}

/// 熔断器状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CircuitBreakerState {
    /// 关闭状态（正常工作）
    Closed,
    /// 开启状态（拒绝请求）
    Open,
    /// 半开状态（试探性允许）
    HalfOpen,
}

/// 熔断器
pub struct CircuitBreaker {
    /// 错误计数
    failure_count: AtomicU64,
    /// 成功计数（半开状态）
    success_count: AtomicU64,
    /// 错误阈值
    threshold: u32,
    /// 恢复时间（毫秒）
    recovery_ms: u64,
    /// 当前状态
    state: RwLock<CircuitBreakerState>,
    /// 开启时间
    opened_at: RwLock<Option<Instant>>,
    /// 半开状态允许的最大请求数
    half_open_max_calls: u32,
}

impl CircuitBreaker {
    pub fn new(threshold: u32, recovery_ms: u64) -> Self {
        Self {
            failure_count: AtomicU64::new(0),
            success_count: AtomicU64::new(0),
            threshold,
            recovery_ms,
            state: RwLock::new(CircuitBreakerState::Closed),
            opened_at: RwLock::new(None),
            half_open_max_calls: 3,
        }
    }

    /// 检查是否允许请求
    pub async fn is_allowed(&self) -> bool {
        let state = *self.state.read().await;

        match state {
            CircuitBreakerState::Closed => true,
            CircuitBreakerState::Open => {
                // 检查是否可以转入半开状态
                if self.should_try_reset().await {
                    let mut state = self.state.write().await;
                    *state = CircuitBreakerState::HalfOpen;
                    self.success_count.store(0, Ordering::Relaxed);
                    info!("熔断器进入半开状态");
                    true
                } else {
                    false
                }
            }
            CircuitBreakerState::HalfOpen => {
                // 半开状态下限制请求数
                self.success_count.load(Ordering::Relaxed) < self.half_open_max_calls as u64
            }
        }
    }

    /// 记录成功
    pub async fn record_success(&self) {
        let state = *self.state.read().await;

        match state {
            CircuitBreakerState::HalfOpen => {
                let count = self.success_count.fetch_add(1, Ordering::Relaxed) + 1;
                if count >= self.half_open_max_calls as u64 {
                    // 恢复到关闭状态
                    let mut state = self.state.write().await;
                    *state = CircuitBreakerState::Closed;
                    self.failure_count.store(0, Ordering::Relaxed);
                    info!("熔断器恢复关闭状态");
                }
            }
            CircuitBreakerState::Closed => {
                // 重置错误计数
                self.failure_count.store(0, Ordering::Relaxed);
            }
            _ => {}
        }
    }

    /// 记录失败
    pub async fn record_failure(&self) {
        let count = self.failure_count.fetch_add(1, Ordering::Relaxed) + 1;

        let state = *self.state.read().await;

        match state {
            CircuitBreakerState::Closed => {
                if count >= self.threshold as u64 {
                    // 触发熔断
                    let mut state = self.state.write().await;
                    *state = CircuitBreakerState::Open;
                    let mut opened = self.opened_at.write().await;
                    *opened = Some(Instant::now());
                    warn!("熔断器开启，错误次数: {}", count);
                }
            }
            CircuitBreakerState::HalfOpen => {
                // 重新开启熔断器
                let mut state = self.state.write().await;
                *state = CircuitBreakerState::Open;
                let mut opened = self.opened_at.write().await;
                *opened = Some(Instant::now());
                warn!("熔断器重新开启");
            }
            _ => {}
        }
    }

    /// 检查是否应该尝试重置
    async fn should_try_reset(&self) -> bool {
        if let Some(opened) = *self.opened_at.read().await {
            opened.elapsed() >= Duration::from_millis(self.recovery_ms)
        } else {
            false
        }
    }

    /// 获取当前状态
    pub async fn get_state(&self) -> CircuitBreakerState {
        *self.state.read().await
    }

    /// 强制重置
    pub async fn reset(&self) {
        let mut state = self.state.write().await;
        *state = CircuitBreakerState::Closed;
        self.failure_count.store(0, Ordering::Relaxed);
        self.success_count.store(0, Ordering::Relaxed);
    }
}

/// 背压控制器
pub struct BackpressureController {
    stream_id: String,
    config: BackpressureConfig,
    /// 当前缓冲区使用量
    buffer_size: AtomicU64,
    /// 接收的事件数
    events_received: AtomicI64,
    /// 处理的事件数
    events_processed: AtomicI64,
    /// 丢弃的事件数
    events_dropped: AtomicI64,
    /// 当前状态
    state: RwLock<BackpressureState>,
    /// 速率限制器
    rate_limiter: Option<RateLimiter>,
    /// 熔断器
    circuit_breaker: Option<CircuitBreaker>,
    /// 信号量（用于并发控制）
    semaphore: Arc<Semaphore>,
    /// 延迟追踪
    latency_tracker: LatencyTracker,
    /// 是否暂停
    paused: AtomicBool,
}

impl BackpressureController {
    pub fn new(stream_id: String, config: BackpressureConfig) -> Self {
        let rate_limiter = if config.rate_limit_enabled {
            Some(RateLimiter::new(config.max_events_per_second))
        } else {
            None
        };

        let circuit_breaker = if config.circuit_breaker_enabled {
            Some(CircuitBreaker::new(
                config.circuit_breaker_threshold,
                config.circuit_breaker_recovery_ms,
            ))
        } else {
            None
        };

        Self {
            stream_id,
            semaphore: Arc::new(Semaphore::new(config.max_buffer_size)),
            config,
            buffer_size: AtomicU64::new(0),
            events_received: AtomicI64::new(0),
            events_processed: AtomicI64::new(0),
            events_dropped: AtomicI64::new(0),
            state: RwLock::new(BackpressureState::Normal),
            rate_limiter,
            circuit_breaker,
            latency_tracker: LatencyTracker::new(),
            paused: AtomicBool::new(false),
        }
    }

    /// 尝试接收事件
    pub async fn try_accept(&self, event: &StreamEvent) -> Result<(), BackpressureError> {
        // 检查是否暂停
        if self.paused.load(Ordering::Relaxed) {
            return Err(BackpressureError::RateLimited);
        }

        // 检查熔断器
        if let Some(cb) = &self.circuit_breaker {
            if !cb.is_allowed().await {
                return Err(BackpressureError::CircuitOpen);
            }
        }

        // 检查速率限制
        if let Some(rl) = &self.rate_limiter {
            if !rl.try_acquire().await {
                return Err(BackpressureError::RateLimited);
            }
        }

        // 检查缓冲区
        let current_size = self.buffer_size.load(Ordering::Relaxed) as usize;
        let usage = current_size as f64 / self.config.max_buffer_size as f64;

        // 更新状态
        self.update_state(usage).await;

        match self.config.strategy {
            BackpressureStrategy::Block => {
                if current_size >= self.config.max_buffer_size {
                    // 等待空间
                    match tokio::time::timeout(
                        Duration::from_millis(self.config.max_wait_ms),
                        self.semaphore.acquire(),
                    )
                    .await
                    {
                        Ok(Ok(_permit)) => {
                            self.buffer_size.fetch_add(1, Ordering::Relaxed);
                            self.events_received.fetch_add(1, Ordering::Relaxed);
                            Ok(())
                        }
                        Ok(Err(_)) => Err(BackpressureError::ChannelClosed),
                        Err(_) => Err(BackpressureError::Timeout),
                    }
                } else {
                    self.buffer_size.fetch_add(1, Ordering::Relaxed);
                    self.events_received.fetch_add(1, Ordering::Relaxed);
                    Ok(())
                }
            }
            BackpressureStrategy::DropNewest => {
                if current_size >= self.config.max_buffer_size {
                    self.events_dropped.fetch_add(1, Ordering::Relaxed);
                    Err(BackpressureError::BufferFull)
                } else {
                    self.buffer_size.fetch_add(1, Ordering::Relaxed);
                    self.events_received.fetch_add(1, Ordering::Relaxed);
                    Ok(())
                }
            }
            BackpressureStrategy::DropOldest => {
                // 丢弃最旧的逻辑需要与缓冲区配合
                self.buffer_size.fetch_add(1, Ordering::Relaxed);
                self.events_received.fetch_add(1, Ordering::Relaxed);
                Ok(())
            }
            BackpressureStrategy::Buffer => {
                self.buffer_size.fetch_add(1, Ordering::Relaxed);
                self.events_received.fetch_add(1, Ordering::Relaxed);
                Ok(())
            }
            BackpressureStrategy::Throttle => {
                // 根据节流率决定是否接受
                if usage > self.config.high_watermark {
                    let rand: f64 = rand::random();
                    if rand > self.config.throttle_rate {
                        self.events_dropped.fetch_add(1, Ordering::Relaxed);
                        return Err(BackpressureError::RateLimited);
                    }
                }
                self.buffer_size.fetch_add(1, Ordering::Relaxed);
                self.events_received.fetch_add(1, Ordering::Relaxed);
                Ok(())
            }
        }
    }

    /// 标记事件处理完成
    pub async fn complete(&self, success: bool) {
        self.buffer_size.fetch_sub(1, Ordering::Relaxed);
        self.events_processed.fetch_add(1, Ordering::Relaxed);

        // 更新熔断器
        if let Some(cb) = &self.circuit_breaker {
            if success {
                cb.record_success().await;
            } else {
                cb.record_failure().await;
            }
        }

        // 更新状态
        let current_size = self.buffer_size.load(Ordering::Relaxed) as usize;
        let usage = current_size as f64 / self.config.max_buffer_size as f64;
        self.update_state(usage).await;
    }

    /// 记录处理延迟
    pub fn record_latency(&self, latency_ms: f64) {
        self.latency_tracker.record(latency_ms);
    }

    /// 更新背压状态
    async fn update_state(&self, usage: f64) {
        let mut state = self.state.write().await;

        // 检查熔断器状态
        if let Some(cb) = &self.circuit_breaker {
            if cb.get_state().await == CircuitBreakerState::Open {
                *state = BackpressureState::CircuitOpen;
                return;
            }
        }

        if usage >= self.config.high_watermark {
            if *state != BackpressureState::Pressured {
                *state = BackpressureState::Pressured;
                warn!(
                    stream_id = %self.stream_id,
                    usage = usage,
                    "触发背压"
                );
            }
        } else if usage >= self.config.low_watermark {
            if *state == BackpressureState::Normal {
                *state = BackpressureState::Warning;
            }
        } else if *state != BackpressureState::Normal {
            *state = BackpressureState::Normal;
            debug!(
                stream_id = %self.stream_id,
                usage = usage,
                "背压解除"
            );
        }
    }

    /// 暂停接收
    pub fn pause(&self) {
        self.paused.store(true, Ordering::SeqCst);
        info!(stream_id = %self.stream_id, "背压控制器已暂停");
    }

    /// 恢复接收
    pub fn resume(&self) {
        self.paused.store(false, Ordering::SeqCst);
        info!(stream_id = %self.stream_id, "背压控制器已恢复");
    }

    /// 获取当前状态
    pub async fn get_state(&self) -> BackpressureState {
        *self.state.read().await
    }

    /// 获取缓冲区使用率
    pub fn buffer_usage(&self) -> f64 {
        let current = self.buffer_size.load(Ordering::Relaxed) as f64;
        current / self.config.max_buffer_size as f64
    }

    /// 获取压力百分比
    pub async fn pressure_percentage(&self) -> f64 {
        let usage = self.buffer_usage();
        let state = self.get_state().await;

        match state {
            BackpressureState::Normal => usage * 100.0,
            BackpressureState::Warning => usage * 100.0,
            BackpressureState::Pressured => 100.0,
            BackpressureState::CircuitOpen => 100.0,
        }
    }

    /// 获取统计信息
    pub async fn get_stats(&self) -> BackpressureStats {
        let current_rate = self
            .rate_limiter
            .as_ref()
            .map(|rl| rl.current_rate())
            .unwrap_or(0.0);

        let circuit_breaker_state = if let Some(cb) = &self.circuit_breaker {
            cb.get_state().await
        } else {
            CircuitBreakerState::Closed
        };

        BackpressureStats {
            stream_id: self.stream_id.clone(),
            state: *self.state.read().await,
            buffer_usage: self.buffer_usage(),
            events_received: self.events_received.load(Ordering::Relaxed),
            events_processed: self.events_processed.load(Ordering::Relaxed),
            events_dropped: self.events_dropped.load(Ordering::Relaxed),
            current_rate,
            avg_latency_ms: self.latency_tracker.average(),
            pressure_percentage: self.pressure_percentage().await,
            circuit_breaker_state,
        }
    }

    /// 重置统计
    pub fn reset_stats(&self) {
        self.events_received.store(0, Ordering::Relaxed);
        self.events_processed.store(0, Ordering::Relaxed);
        self.events_dropped.store(0, Ordering::Relaxed);
        self.latency_tracker.reset();
    }
}

/// 延迟追踪器
pub struct LatencyTracker {
    samples: RwLock<Vec<f64>>,
    max_samples: usize,
}

impl LatencyTracker {
    pub fn new() -> Self {
        Self {
            samples: RwLock::new(Vec::new()),
            max_samples: 1000,
        }
    }

    pub fn record(&self, latency_ms: f64) {
        // 使用 try_write 避免阻塞
        if let Ok(mut samples) = self.samples.try_write() {
            if samples.len() >= self.max_samples {
                samples.remove(0);
            }
            samples.push(latency_ms);
        }
    }

    pub fn average(&self) -> f64 {
        if let Ok(samples) = self.samples.try_read() {
            if samples.is_empty() {
                0.0
            } else {
                samples.iter().sum::<f64>() / samples.len() as f64
            }
        } else {
            0.0
        }
    }

    pub fn percentile(&self, p: f64) -> f64 {
        if let Ok(mut samples) = self.samples.try_write() {
            if samples.is_empty() {
                return 0.0;
            }
            samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let idx = ((p / 100.0) * samples.len() as f64) as usize;
            let idx = std::cmp::min(idx, samples.len() - 1);
            samples[idx]
        } else {
            0.0
        }
    }

    pub fn reset(&self) {
        if let Ok(mut samples) = self.samples.try_write() {
            samples.clear();
        }
    }
}

impl Default for LatencyTracker {
    fn default() -> Self {
        Self::new()
    }
}

/// 带背压的事件通道
pub struct BackpressuredChannel<T> {
    sender: mpsc::Sender<T>,
    receiver: RwLock<mpsc::Receiver<T>>,
    controller: Arc<BackpressureController>,
}

impl BackpressuredChannel<StreamEvent> {
    pub fn new(stream_id: String, config: BackpressureConfig) -> Self {
        let buffer_size = config.max_buffer_size;
        let (sender, receiver) = mpsc::channel(buffer_size);

        Self {
            sender,
            receiver: RwLock::new(receiver),
            controller: Arc::new(BackpressureController::new(stream_id, config)),
        }
    }

    /// 发送事件（带背压控制）
    pub async fn send(&self, event: StreamEvent) -> Result<(), BackpressureError> {
        // 检查背压
        self.controller.try_accept(&event).await?;

        // 发送到通道
        self.sender
            .send(event)
            .await
            .map_err(|_| BackpressureError::ChannelClosed)?;

        Ok(())
    }

    /// 接收事件
    pub async fn recv(&self) -> Option<StreamEvent> {
        let mut receiver = self.receiver.write().await;
        let result = receiver.recv().await;

        if result.is_some() {
            self.controller.complete(true).await;
        }

        result
    }

    /// 尝试接收事件
    pub async fn try_recv(&self) -> Option<StreamEvent> {
        let mut receiver = self.receiver.write().await;
        match receiver.try_recv() {
            Ok(event) => {
                self.controller.complete(true).await;
                Some(event)
            }
            Err(_) => None,
        }
    }

    /// 获取背压控制器
    pub fn controller(&self) -> Arc<BackpressureController> {
        Arc::clone(&self.controller)
    }

    /// 获取统计信息
    pub async fn get_stats(&self) -> BackpressureStats {
        self.controller.get_stats().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_rate_limiter() {
        let limiter = RateLimiter::new(100);

        // 应该可以获取许可
        assert!(limiter.try_acquire().await);

        // 消耗一些令牌
        for _ in 0..50 {
            limiter.try_acquire().await;
        }
    }

    #[tokio::test]
    async fn test_circuit_breaker() {
        let cb = CircuitBreaker::new(3, 1000);

        // 初始状态应该是关闭的
        assert_eq!(cb.get_state().await, CircuitBreakerState::Closed);
        assert!(cb.is_allowed().await);

        // 记录错误
        cb.record_failure().await;
        cb.record_failure().await;
        cb.record_failure().await;

        // 应该触发熔断
        assert_eq!(cb.get_state().await, CircuitBreakerState::Open);
        assert!(!cb.is_allowed().await);
    }

    #[tokio::test]
    async fn test_backpressure_controller() {
        let config = BackpressureConfig {
            max_buffer_size: 10,
            strategy: BackpressureStrategy::DropNewest,
            high_watermark: 0.8,
            low_watermark: 0.5,
            ..Default::default()
        };

        let controller = BackpressureController::new("test-stream".to_string(), config);

        // 创建测试事件
        let event = StreamEvent {
            id: "1".to_string(),
            stream_id: "test-stream".to_string(),
            timestamp: chrono::Utc::now(),
            key: None,
            payload: serde_json::json!({}),
            metadata: crate::models::EventMetadata {
                source_partition: None,
                source_offset: None,
                processing_time: None,
                headers: std::collections::HashMap::new(),
            },
        };

        // 应该可以接受事件
        assert!(controller.try_accept(&event).await.is_ok());

        // 检查状态
        assert_eq!(controller.get_state().await, BackpressureState::Normal);
    }

    #[tokio::test]
    async fn test_latency_tracker() {
        let tracker = LatencyTracker::new();

        tracker.record(10.0);
        tracker.record(20.0);
        tracker.record(30.0);

        assert_eq!(tracker.average(), 20.0);
    }
}
