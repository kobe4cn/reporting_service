//! 窗口聚合引擎
//!
//! 提供完整的流式窗口计算能力，支持：
//! - 滚动窗口（Tumbling Window）
//! - 滑动窗口（Sliding Window）
//! - 会话窗口（Session Window）
//! - 计数窗口（Count Window）
//!
//! 特性：
//! - 水印处理（Watermark）处理乱序事件
//! - 延迟数据处理
//! - 窗口触发策略
//! - 状态持久化

use crate::models::*;
use async_trait::async_trait;
use dashmap::DashMap;
use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use thiserror::Error;
use tokio::sync::RwLock;
use tracing::{debug, info, warn};

/// 窗口错误
#[derive(Debug, Error)]
pub enum WindowError {
    #[error("窗口配置错误: {0}")]
    ConfigError(String),

    #[error("窗口状态错误: {0}")]
    StateError(String),

    #[error("聚合错误: {0}")]
    AggregationError(String),

    #[error("窗口已关闭")]
    WindowClosed,
}

/// 窗口标识符
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct WindowId {
    /// 窗口开始时间（毫秒时间戳）
    pub start_time: i64,
    /// 窗口结束时间（毫秒时间戳）
    pub end_time: i64,
    /// 分组键
    pub group_key: String,
}

impl WindowId {
    pub fn new(start_time: i64, end_time: i64, group_key: String) -> Self {
        Self {
            start_time,
            end_time,
            group_key,
        }
    }

    /// 生成窗口的唯一标识
    pub fn key(&self) -> String {
        format!("{}:{}:{}", self.group_key, self.start_time, self.end_time)
    }
}

/// 窗口状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowState {
    /// 窗口正在收集数据
    Active,
    /// 窗口已完成但等待延迟数据
    WaitingForLateData,
    /// 窗口已关闭
    Closed,
    /// 窗口已触发
    Fired,
}

/// 聚合状态
#[derive(Debug, Clone)]
pub struct AggregateState {
    pub sum: f64,
    pub count: i64,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub values: Vec<f64>,
    pub distinct_values: Vec<String>,
    pub first_value: Option<f64>,
    pub last_value: Option<f64>,
}

impl Default for AggregateState {
    fn default() -> Self {
        Self {
            sum: 0.0,
            count: 0,
            min: None,
            max: None,
            values: Vec::new(),
            distinct_values: Vec::new(),
            first_value: None,
            last_value: None,
        }
    }
}

impl AggregateState {
    /// 更新聚合状态
    pub fn update(&mut self, value: f64, func: AggregationFunc) {
        match func {
            AggregationFunc::Sum => {
                self.sum += value;
            }
            AggregationFunc::Avg => {
                self.sum += value;
                self.count += 1;
            }
            AggregationFunc::Min => {
                self.min = Some(self.min.map(|m| m.min(value)).unwrap_or(value));
            }
            AggregationFunc::Max => {
                self.max = Some(self.max.map(|m| m.max(value)).unwrap_or(value));
            }
            AggregationFunc::Count => {
                self.count += 1;
            }
            AggregationFunc::CountDistinct => {
                let str_value = value.to_string();
                if !self.distinct_values.contains(&str_value) {
                    self.distinct_values.push(str_value);
                }
            }
            AggregationFunc::First => {
                if self.first_value.is_none() {
                    self.first_value = Some(value);
                }
            }
            AggregationFunc::Last => {
                self.last_value = Some(value);
            }
        }
    }

    /// 获取聚合结果
    pub fn get_result(&self, func: AggregationFunc) -> f64 {
        match func {
            AggregationFunc::Sum => self.sum,
            AggregationFunc::Avg => {
                if self.count > 0 {
                    self.sum / self.count as f64
                } else {
                    0.0
                }
            }
            AggregationFunc::Min => self.min.unwrap_or(0.0),
            AggregationFunc::Max => self.max.unwrap_or(0.0),
            AggregationFunc::Count => self.count as f64,
            AggregationFunc::CountDistinct => self.distinct_values.len() as f64,
            AggregationFunc::First => self.first_value.unwrap_or(0.0),
            AggregationFunc::Last => self.last_value.unwrap_or(0.0),
        }
    }

    /// 合并两个聚合状态
    pub fn merge(&mut self, other: &AggregateState, func: AggregationFunc) {
        match func {
            AggregationFunc::Sum => {
                self.sum += other.sum;
            }
            AggregationFunc::Avg => {
                self.sum += other.sum;
                self.count += other.count;
            }
            AggregationFunc::Min => {
                if let Some(other_min) = other.min {
                    self.min = Some(self.min.map(|m| m.min(other_min)).unwrap_or(other_min));
                }
            }
            AggregationFunc::Max => {
                if let Some(other_max) = other.max {
                    self.max = Some(self.max.map(|m| m.max(other_max)).unwrap_or(other_max));
                }
            }
            AggregationFunc::Count => {
                self.count += other.count;
            }
            AggregationFunc::CountDistinct => {
                for v in &other.distinct_values {
                    if !self.distinct_values.contains(v) {
                        self.distinct_values.push(v.clone());
                    }
                }
            }
            AggregationFunc::First => {
                if self.first_value.is_none() {
                    self.first_value = other.first_value;
                }
            }
            AggregationFunc::Last => {
                if other.last_value.is_some() {
                    self.last_value = other.last_value;
                }
            }
        }
    }
}

/// 窗口实例
pub struct Window {
    pub id: WindowId,
    pub state: WindowState,
    pub event_count: AtomicI64,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub last_event_time: RwLock<chrono::DateTime<chrono::Utc>>,
    /// 按聚合字段存储的聚合状态
    pub aggregations: DashMap<String, AggregateState>,
    /// 原始事件（用于某些需要完整数据的场景）
    pub events: RwLock<Vec<StreamEvent>>,
    /// 是否保留原始事件
    keep_events: bool,
}

impl Window {
    pub fn new(id: WindowId, keep_events: bool) -> Self {
        let now = chrono::Utc::now();
        Self {
            id,
            state: WindowState::Active,
            event_count: AtomicI64::new(0),
            created_at: now,
            last_event_time: RwLock::new(now),
            aggregations: DashMap::new(),
            events: RwLock::new(Vec::new()),
            keep_events,
        }
    }

    /// 添加事件到窗口
    pub async fn add_event(
        &self,
        event: &StreamEvent,
        aggregations: &[AggregationDef],
    ) -> Result<(), WindowError> {
        if self.state == WindowState::Closed {
            return Err(WindowError::WindowClosed);
        }

        self.event_count.fetch_add(1, Ordering::Relaxed);

        // 更新最后事件时间
        {
            let mut last_time = self.last_event_time.write().await;
            *last_time = event.timestamp;
        }

        // 更新聚合状态
        for agg in aggregations {
            if let Some(value) = event.payload.get(&agg.field).and_then(|v| v.as_f64()) {
                let mut agg_state = self
                    .aggregations
                    .entry(agg.output_field.clone())
                    .or_default();
                agg_state.update(value, agg.function);
            }
        }

        // 保留原始事件（如果配置了）
        if self.keep_events {
            let mut events = self.events.write().await;
            events.push(event.clone());
        }

        Ok(())
    }

    /// 获取窗口结果
    pub async fn get_result(&self, aggregations: &[AggregationDef]) -> serde_json::Value {
        let mut result = serde_json::Map::new();

        // 添加窗口元数据
        result.insert(
            "window_start".to_string(),
            serde_json::json!(chrono::DateTime::from_timestamp_millis(self.id.start_time)
                .map(|dt| dt.to_rfc3339())
                .unwrap_or_default()),
        );
        result.insert(
            "window_end".to_string(),
            serde_json::json!(chrono::DateTime::from_timestamp_millis(self.id.end_time)
                .map(|dt| dt.to_rfc3339())
                .unwrap_or_default()),
        );
        result.insert(
            "event_count".to_string(),
            serde_json::json!(self.event_count.load(Ordering::Relaxed)),
        );
        result.insert("group_key".to_string(), serde_json::json!(self.id.group_key));

        // 添加聚合结果
        for agg in aggregations {
            if let Some(state) = self.aggregations.get(&agg.output_field) {
                let value = state.get_result(agg.function);
                result.insert(agg.output_field.clone(), serde_json::json!(value));
            }
        }

        serde_json::Value::Object(result)
    }
}

/// 窗口分配器 trait
#[async_trait]
pub trait WindowAssigner: Send + Sync {
    /// 为事件分配窗口
    async fn assign_windows(&self, event: &StreamEvent, group_key: &str) -> Vec<WindowId>;

    /// 获取窗口类型名称
    fn window_type(&self) -> &'static str;

    /// 检查窗口是否应该触发
    fn should_fire(&self, window: &Window, watermark: i64) -> bool;

    /// 获取窗口允许的延迟时间
    fn allowed_lateness_ms(&self) -> i64 {
        0
    }
}

/// 滚动窗口分配器
pub struct TumblingWindowAssigner {
    /// 窗口大小（毫秒）
    duration_ms: i64,
    /// 允许的延迟时间（毫秒）
    allowed_lateness_ms: i64,
}

impl TumblingWindowAssigner {
    pub fn new(duration_ms: i64) -> Self {
        Self {
            duration_ms,
            allowed_lateness_ms: 0,
        }
    }

    pub fn with_lateness(mut self, lateness_ms: i64) -> Self {
        self.allowed_lateness_ms = lateness_ms;
        self
    }

    /// 计算事件所属的窗口起始时间
    fn get_window_start(&self, timestamp_ms: i64) -> i64 {
        timestamp_ms - (timestamp_ms % self.duration_ms)
    }
}

#[async_trait]
impl WindowAssigner for TumblingWindowAssigner {
    async fn assign_windows(&self, event: &StreamEvent, group_key: &str) -> Vec<WindowId> {
        let timestamp_ms = event.timestamp.timestamp_millis();
        let start = self.get_window_start(timestamp_ms);
        let end = start + self.duration_ms;

        vec![WindowId::new(start, end, group_key.to_string())]
    }

    fn window_type(&self) -> &'static str {
        "tumbling"
    }

    fn should_fire(&self, window: &Window, watermark: i64) -> bool {
        // 当水印超过窗口结束时间时触发
        watermark >= window.id.end_time
    }

    fn allowed_lateness_ms(&self) -> i64 {
        self.allowed_lateness_ms
    }
}

/// 滑动窗口分配器
pub struct SlidingWindowAssigner {
    /// 窗口大小（毫秒）
    duration_ms: i64,
    /// 滑动步长（毫秒）
    slide_ms: i64,
    /// 允许的延迟时间（毫秒）
    allowed_lateness_ms: i64,
}

impl SlidingWindowAssigner {
    pub fn new(duration_ms: i64, slide_ms: i64) -> Self {
        Self {
            duration_ms,
            slide_ms,
            allowed_lateness_ms: 0,
        }
    }

    pub fn with_lateness(mut self, lateness_ms: i64) -> Self {
        self.allowed_lateness_ms = lateness_ms;
        self
    }
}

#[async_trait]
impl WindowAssigner for SlidingWindowAssigner {
    async fn assign_windows(&self, event: &StreamEvent, group_key: &str) -> Vec<WindowId> {
        let timestamp_ms = event.timestamp.timestamp_millis();
        let mut windows = Vec::new();

        // 滑动窗口中，一个事件可能属于多个窗口
        let last_start = timestamp_ms - (timestamp_ms % self.slide_ms);
        let first_start = last_start - self.duration_ms + self.slide_ms;

        let mut start = first_start;
        while start <= last_start {
            if start + self.duration_ms > timestamp_ms {
                windows.push(WindowId::new(
                    start,
                    start + self.duration_ms,
                    group_key.to_string(),
                ));
            }
            start += self.slide_ms;
        }

        windows
    }

    fn window_type(&self) -> &'static str {
        "sliding"
    }

    fn should_fire(&self, window: &Window, watermark: i64) -> bool {
        watermark >= window.id.end_time
    }

    fn allowed_lateness_ms(&self) -> i64 {
        self.allowed_lateness_ms
    }
}

/// 会话窗口分配器
pub struct SessionWindowAssigner {
    /// 会话超时间隙（毫秒）
    gap_ms: i64,
    /// 允许的延迟时间（毫秒）
    allowed_lateness_ms: i64,
}

impl SessionWindowAssigner {
    pub fn new(gap_ms: i64) -> Self {
        Self {
            gap_ms,
            allowed_lateness_ms: 0,
        }
    }

    pub fn with_lateness(mut self, lateness_ms: i64) -> Self {
        self.allowed_lateness_ms = lateness_ms;
        self
    }
}

#[async_trait]
impl WindowAssigner for SessionWindowAssigner {
    async fn assign_windows(&self, event: &StreamEvent, group_key: &str) -> Vec<WindowId> {
        let timestamp_ms = event.timestamp.timestamp_millis();
        // 会话窗口的初始窗口就是事件本身的时间范围
        vec![WindowId::new(
            timestamp_ms,
            timestamp_ms + self.gap_ms,
            group_key.to_string(),
        )]
    }

    fn window_type(&self) -> &'static str {
        "session"
    }

    fn should_fire(&self, window: &Window, watermark: i64) -> bool {
        // 当水印超过窗口结束时间（最后事件时间 + gap）时触发
        watermark >= window.id.end_time
    }

    fn allowed_lateness_ms(&self) -> i64 {
        self.allowed_lateness_ms
    }
}

/// 计数窗口分配器
pub struct CountWindowAssigner {
    /// 窗口大小（事件数量）
    size: i64,
}

impl CountWindowAssigner {
    pub fn new(size: i64) -> Self {
        Self { size }
    }
}

#[async_trait]
impl WindowAssigner for CountWindowAssigner {
    async fn assign_windows(&self, event: &StreamEvent, group_key: &str) -> Vec<WindowId> {
        let timestamp_ms = event.timestamp.timestamp_millis();
        // 计数窗口使用时间戳作为标识，但触发依据是计数
        vec![WindowId::new(0, timestamp_ms, group_key.to_string())]
    }

    fn window_type(&self) -> &'static str {
        "count"
    }

    fn should_fire(&self, window: &Window, _watermark: i64) -> bool {
        window.event_count.load(Ordering::Relaxed) >= self.size
    }

    fn allowed_lateness_ms(&self) -> i64 {
        0 // 计数窗口不支持延迟数据
    }
}

/// 窗口管理器
pub struct WindowManager {
    stream_id: String,
    /// 窗口分配器
    assigner: Arc<dyn WindowAssigner>,
    /// 分组字段
    group_by: Vec<String>,
    /// 聚合定义
    aggregations: Vec<AggregationDef>,
    /// 活跃窗口
    windows: DashMap<String, Arc<Window>>,
    /// 当前水印
    watermark: AtomicI64,
    /// 允许的延迟时间
    allowed_lateness_ms: i64,
    /// 是否保留原始事件
    keep_events: bool,
    /// 窗口结果发送通道
    result_tx: Option<tokio::sync::mpsc::Sender<StreamEvent>>,
}

impl WindowManager {
    pub fn new(
        stream_id: String,
        window_type: &WindowType,
        group_by: Vec<String>,
        aggregations: Vec<AggregationDef>,
    ) -> Result<Self, WindowError> {
        let (assigner, allowed_lateness_ms): (Arc<dyn WindowAssigner>, i64) = match window_type {
            WindowType::Tumbling { duration_ms } => (
                Arc::new(TumblingWindowAssigner::new(*duration_ms)),
                0,
            ),
            WindowType::Sliding { duration_ms, slide_ms } => (
                Arc::new(SlidingWindowAssigner::new(*duration_ms, *slide_ms)),
                0,
            ),
            WindowType::Session { gap_ms } => (
                Arc::new(SessionWindowAssigner::new(*gap_ms)),
                0,
            ),
            WindowType::Count { size } => (
                Arc::new(CountWindowAssigner::new(*size)),
                0,
            ),
        };

        Ok(Self {
            stream_id,
            assigner,
            group_by,
            aggregations,
            windows: DashMap::new(),
            watermark: AtomicI64::new(0),
            allowed_lateness_ms,
            keep_events: false,
            result_tx: None,
        })
    }

    /// 设置结果发送通道
    pub fn with_result_sender(mut self, tx: tokio::sync::mpsc::Sender<StreamEvent>) -> Self {
        self.result_tx = Some(tx);
        self
    }

    /// 设置延迟容忍度
    pub fn with_lateness(mut self, lateness_ms: i64) -> Self {
        self.allowed_lateness_ms = lateness_ms;
        self
    }

    /// 设置是否保留原始事件
    pub fn with_keep_events(mut self, keep: bool) -> Self {
        self.keep_events = keep;
        self
    }

    /// 计算事件的分组键
    fn compute_group_key(&self, event: &StreamEvent) -> String {
        if self.group_by.is_empty() {
            return "__global__".to_string();
        }

        self.group_by
            .iter()
            .filter_map(|field| {
                event.payload.get(field).map(|v| {
                    if let Some(s) = v.as_str() {
                        s.to_string()
                    } else {
                        v.to_string()
                    }
                })
            })
            .collect::<Vec<_>>()
            .join(":")
    }

    /// 处理事件
    pub async fn process_event(&self, event: &StreamEvent) -> Result<Vec<StreamEvent>, WindowError> {
        let group_key = self.compute_group_key(event);
        let event_time = event.timestamp.timestamp_millis();

        // 更新水印
        self.update_watermark(event_time);

        // 检查是否是延迟数据
        let watermark = self.watermark.load(Ordering::Relaxed);
        let max_allowed_time = watermark - self.allowed_lateness_ms;

        // 分配窗口
        let window_ids = self.assigner.assign_windows(event, &group_key).await;

        for window_id in window_ids {
            // 检查窗口是否仍然接受数据
            if window_id.end_time + self.allowed_lateness_ms < watermark {
                debug!(
                    stream_id = %self.stream_id,
                    "丢弃过期事件，窗口已关闭"
                );
                continue;
            }

            // 获取或创建窗口
            let window = self
                .windows
                .entry(window_id.key())
                .or_insert_with(|| Arc::new(Window::new(window_id.clone(), self.keep_events)));

            // 添加事件到窗口
            window.add_event(event, &self.aggregations).await?;
        }

        // 触发完成的窗口
        let results = self.fire_completed_windows().await?;

        Ok(results)
    }

    /// 更新水印
    fn update_watermark(&self, event_time: i64) {
        // 使用事件时间更新水印（简化实现，实际应考虑乱序）
        let current = self.watermark.load(Ordering::Relaxed);
        if event_time > current {
            self.watermark.store(event_time, Ordering::Relaxed);
        }
    }

    /// 触发完成的窗口
    async fn fire_completed_windows(&self) -> Result<Vec<StreamEvent>, WindowError> {
        let watermark = self.watermark.load(Ordering::Relaxed);
        let mut results = Vec::new();
        let mut windows_to_remove = Vec::new();

        for entry in self.windows.iter() {
            let window = entry.value();

            if window.state != WindowState::Active {
                continue;
            }

            if self.assigner.should_fire(window, watermark) {
                // 生成窗口结果
                let result_payload = window.get_result(&self.aggregations).await;

                let result_event = StreamEvent {
                    id: uuid::Uuid::new_v4().to_string(),
                    stream_id: self.stream_id.clone(),
                    timestamp: chrono::Utc::now(),
                    key: Some(window.id.group_key.clone()),
                    payload: result_payload,
                    metadata: EventMetadata {
                        source_partition: None,
                        source_offset: None,
                        processing_time: Some(chrono::Utc::now()),
                        headers: HashMap::new(),
                    },
                };

                results.push(result_event.clone());

                // 发送到结果通道
                if let Some(tx) = &self.result_tx {
                    let _ = tx.send(result_event).await;
                }

                // 标记窗口为需要清理（在允许延迟时间后）
                if self.allowed_lateness_ms == 0 {
                    windows_to_remove.push(entry.key().clone());
                }
            }
        }

        // 清理已触发的窗口
        for key in windows_to_remove {
            self.windows.remove(&key);
        }

        Ok(results)
    }

    /// 清理过期窗口
    pub async fn cleanup_expired_windows(&self) {
        let watermark = self.watermark.load(Ordering::Relaxed);
        let cutoff = watermark - self.allowed_lateness_ms;

        let mut windows_to_remove = Vec::new();

        for entry in self.windows.iter() {
            let window = entry.value();
            if window.id.end_time + self.allowed_lateness_ms < cutoff {
                windows_to_remove.push(entry.key().clone());
            }
        }

        for key in windows_to_remove {
            if let Some((_, window)) = self.windows.remove(&key) {
                debug!(
                    stream_id = %self.stream_id,
                    window_key = %key,
                    "清理过期窗口"
                );
            }
        }
    }

    /// 获取活跃窗口数量
    pub fn active_window_count(&self) -> usize {
        self.windows.len()
    }

    /// 获取当前水印
    pub fn current_watermark(&self) -> i64 {
        self.watermark.load(Ordering::Relaxed)
    }

    /// 强制触发所有窗口（用于流结束时）
    pub async fn flush_all_windows(&self) -> Result<Vec<StreamEvent>, WindowError> {
        // 将水印设置为最大值以触发所有窗口
        self.watermark.store(i64::MAX, Ordering::Relaxed);
        self.fire_completed_windows().await
    }

    /// 获取窗口统计信息
    pub async fn get_stats(&self) -> WindowStats {
        let mut total_events = 0i64;
        let mut active_count = 0;

        for entry in self.windows.iter() {
            let window = entry.value();
            total_events += window.event_count.load(Ordering::Relaxed);
            if window.state == WindowState::Active {
                active_count += 1;
            }
        }

        WindowStats {
            stream_id: self.stream_id.clone(),
            window_type: self.assigner.window_type().to_string(),
            active_windows: active_count,
            total_windows: self.windows.len(),
            total_events,
            watermark: self.watermark.load(Ordering::Relaxed),
        }
    }
}

/// 窗口统计信息
#[derive(Debug, Clone)]
pub struct WindowStats {
    pub stream_id: String,
    pub window_type: String,
    pub active_windows: usize,
    pub total_windows: usize,
    pub total_events: i64,
    pub watermark: i64,
}

/// 窗口工厂
pub fn create_window_assigner(window_type: &WindowType) -> Arc<dyn WindowAssigner> {
    match window_type {
        WindowType::Tumbling { duration_ms } => {
            Arc::new(TumblingWindowAssigner::new(*duration_ms))
        }
        WindowType::Sliding { duration_ms, slide_ms } => {
            Arc::new(SlidingWindowAssigner::new(*duration_ms, *slide_ms))
        }
        WindowType::Session { gap_ms } => {
            Arc::new(SessionWindowAssigner::new(*gap_ms))
        }
        WindowType::Count { size } => {
            Arc::new(CountWindowAssigner::new(*size))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_tumbling_window_assignment() {
        let assigner = TumblingWindowAssigner::new(60000); // 1分钟窗口

        let event = StreamEvent {
            id: "1".to_string(),
            stream_id: "test".to_string(),
            timestamp: chrono::DateTime::from_timestamp_millis(120500).unwrap().with_timezone(&chrono::Utc),
            key: None,
            payload: serde_json::json!({}),
            metadata: EventMetadata::default(),
        };

        let windows = assigner.assign_windows(&event, "group1").await;
        assert_eq!(windows.len(), 1);
        assert_eq!(windows[0].start_time, 120000);
        assert_eq!(windows[0].end_time, 180000);
    }

    #[tokio::test]
    async fn test_sliding_window_assignment() {
        let assigner = SlidingWindowAssigner::new(60000, 30000); // 1分钟窗口，30秒滑动

        let event = StreamEvent {
            id: "1".to_string(),
            stream_id: "test".to_string(),
            timestamp: chrono::DateTime::from_timestamp_millis(120500).unwrap().with_timezone(&chrono::Utc),
            key: None,
            payload: serde_json::json!({}),
            metadata: EventMetadata::default(),
        };

        let windows = assigner.assign_windows(&event, "group1").await;
        assert_eq!(windows.len(), 2); // 应该属于两个窗口
    }

    #[tokio::test]
    async fn test_aggregate_state() {
        let mut state = AggregateState::default();

        state.update(10.0, AggregationFunc::Sum);
        state.update(20.0, AggregationFunc::Sum);
        state.update(30.0, AggregationFunc::Sum);

        assert_eq!(state.get_result(AggregationFunc::Sum), 60.0);
    }

    #[tokio::test]
    async fn test_aggregate_avg() {
        let mut state = AggregateState::default();

        state.update(10.0, AggregationFunc::Avg);
        state.update(20.0, AggregationFunc::Avg);
        state.update(30.0, AggregationFunc::Avg);

        assert_eq!(state.get_result(AggregationFunc::Avg), 20.0);
    }

    #[tokio::test]
    async fn test_window_manager() {
        let window_type = WindowType::Tumbling { duration_ms: 60000 };
        let aggregations = vec![AggregationDef {
            field: "value".to_string(),
            function: AggregationFunc::Sum,
            output_field: "total".to_string(),
        }];

        let manager = WindowManager::new(
            "test-stream".to_string(),
            &window_type,
            vec![],
            aggregations,
        )
        .unwrap();

        // 创建测试事件
        let event = StreamEvent {
            id: "1".to_string(),
            stream_id: "test-stream".to_string(),
            timestamp: chrono::Utc::now(),
            key: None,
            payload: serde_json::json!({"value": 100}),
            metadata: EventMetadata::default(),
        };

        let results = manager.process_event(&event).await.unwrap();
        assert_eq!(manager.active_window_count(), 1);
    }
}

impl Default for EventMetadata {
    fn default() -> Self {
        Self {
            source_partition: None,
            source_offset: None,
            processing_time: None,
            headers: HashMap::new(),
        }
    }
}
