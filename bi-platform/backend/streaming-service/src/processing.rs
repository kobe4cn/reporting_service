//! 流处理引擎
//!
//! 提供事件处理管道，支持转换、过滤、聚合、窗口等操作

use crate::models::*;
use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::RwLock;

/// 处理错误
#[derive(Debug, Error)]
pub enum ProcessingError {
    #[error("转换错误: {0}")]
    TransformError(String),

    #[error("过滤错误: {0}")]
    FilterError(String),

    #[error("聚合错误: {0}")]
    AggregationError(String),

    #[error("窗口错误: {0}")]
    WindowError(String),

    #[error("表达式错误: {0}")]
    ExpressionError(String),

    #[error("配置错误: {0}")]
    ConfigError(String),
}

/// 处理器 trait
#[async_trait]
pub trait Processor: Send + Sync {
    /// 处理单个事件
    async fn process(&self, event: StreamEvent) -> Result<Vec<StreamEvent>, ProcessingError>;

    /// 处理批量事件
    async fn process_batch(
        &self,
        events: Vec<StreamEvent>,
    ) -> Result<Vec<StreamEvent>, ProcessingError> {
        let mut results = Vec::new();
        for event in events {
            results.extend(self.process(event).await?);
        }
        Ok(results)
    }

    /// 获取处理器名称
    fn name(&self) -> &str;
}

/// 创建处理器
pub fn create_processor(step: &ProcessingStep) -> Result<Box<dyn Processor>, ProcessingError> {
    match step {
        ProcessingStep::Transform(cfg) => Ok(Box::new(TransformProcessor::new(cfg.clone())?)),
        ProcessingStep::Filter(cfg) => Ok(Box::new(FilterProcessor::new(cfg.clone())?)),
        ProcessingStep::Aggregate(cfg) => Ok(Box::new(AggregateProcessor::new(cfg.clone())?)),
        ProcessingStep::Window(cfg) => Ok(Box::new(WindowProcessor::new(cfg.clone())?)),
        ProcessingStep::Join(cfg) => Ok(Box::new(JoinProcessor::new(cfg.clone())?)),
        ProcessingStep::Enrich(cfg) => Ok(Box::new(EnrichProcessor::new(cfg.clone())?)),
        ProcessingStep::Deduplicate(cfg) => Ok(Box::new(DeduplicateProcessor::new(cfg.clone())?)),
        ProcessingStep::Custom(_) => Err(ProcessingError::ConfigError(
            "Custom processor not implemented".to_string(),
        )),
    }
}

// ==================== 转换处理器 ====================

/// 转换处理器
pub struct TransformProcessor {
    config: TransformStep,
}

impl TransformProcessor {
    pub fn new(config: TransformStep) -> Result<Self, ProcessingError> {
        Ok(Self { config })
    }

    fn evaluate_expression(
        &self,
        payload: &serde_json::Value,
    ) -> Result<serde_json::Value, ProcessingError> {
        // 简化的表达式求值
        // 实际应支持更复杂的表达式语言（如 JSONPath、JMESPath）
        let expr = &self.config.expression;

        // 支持简单的字段引用
        if expr.starts_with("$.") {
            let path = &expr[2..];
            if let Some(value) = payload.get(path) {
                return Ok(value.clone());
            }
        }

        // 支持简单的字符串连接
        if expr.contains("+ ") {
            let parts: Vec<&str> = expr.split(" + ").collect();
            let mut result = String::new();
            for part in parts {
                if part.starts_with("$.") {
                    let path = &part[2..];
                    if let Some(value) = payload.get(path) {
                        result.push_str(&value.to_string().trim_matches('"'));
                    }
                } else {
                    result.push_str(part.trim_matches('"'));
                }
            }
            return Ok(serde_json::json!(result));
        }

        // 直接返回表达式作为字符串
        Ok(serde_json::json!(expr))
    }
}

#[async_trait]
impl Processor for TransformProcessor {
    async fn process(&self, mut event: StreamEvent) -> Result<Vec<StreamEvent>, ProcessingError> {
        let result = self.evaluate_expression(&event.payload)?;

        if let Some(obj) = event.payload.as_object_mut() {
            obj.insert(self.config.output_field.clone(), result);
        }

        Ok(vec![event])
    }

    fn name(&self) -> &str {
        &self.config.name
    }
}

// ==================== 过滤处理器 ====================

/// 过滤处理器
pub struct FilterProcessor {
    config: FilterStep,
}

impl FilterProcessor {
    pub fn new(config: FilterStep) -> Result<Self, ProcessingError> {
        Ok(Self { config })
    }

    fn evaluate_condition(&self, payload: &serde_json::Value) -> bool {
        // 简化的条件求值
        let condition = &self.config.condition;

        // 支持简单的比较：field == value
        if condition.contains(" == ") {
            let parts: Vec<&str> = condition.split(" == ").collect();
            if parts.len() == 2 {
                let field = parts[0].trim().trim_start_matches("$.");
                let expected = parts[1].trim().trim_matches('"');

                if let Some(actual) = payload.get(field) {
                    return actual.as_str().map(|s| s == expected).unwrap_or(false)
                        || actual.to_string().trim_matches('"') == expected;
                }
            }
        }

        // 支持简单的数值比较：field > value
        if condition.contains(" > ") {
            let parts: Vec<&str> = condition.split(" > ").collect();
            if parts.len() == 2 {
                let field = parts[0].trim().trim_start_matches("$.");
                if let Ok(threshold) = parts[1].trim().parse::<f64>() {
                    if let Some(actual) = payload.get(field) {
                        return actual.as_f64().map(|v| v > threshold).unwrap_or(false);
                    }
                }
            }
        }

        // 支持简单的数值比较：field < value
        if condition.contains(" < ") {
            let parts: Vec<&str> = condition.split(" < ").collect();
            if parts.len() == 2 {
                let field = parts[0].trim().trim_start_matches("$.");
                if let Ok(threshold) = parts[1].trim().parse::<f64>() {
                    if let Some(actual) = payload.get(field) {
                        return actual.as_f64().map(|v| v < threshold).unwrap_or(false);
                    }
                }
            }
        }

        // 默认通过
        true
    }
}

#[async_trait]
impl Processor for FilterProcessor {
    async fn process(&self, event: StreamEvent) -> Result<Vec<StreamEvent>, ProcessingError> {
        if self.evaluate_condition(&event.payload) {
            Ok(vec![event])
        } else {
            Ok(vec![])
        }
    }

    fn name(&self) -> &str {
        &self.config.name
    }
}

// ==================== 聚合处理器 ====================

/// 聚合处理器
pub struct AggregateProcessor {
    config: AggregateStep,
    state: Arc<RwLock<HashMap<String, AggregationState>>>,
}

/// 聚合状态
#[derive(Debug, Clone, Default)]
struct AggregationState {
    sum: f64,
    count: i64,
    min: Option<f64>,
    max: Option<f64>,
    values: Vec<f64>,
}

impl AggregateProcessor {
    pub fn new(config: AggregateStep) -> Result<Self, ProcessingError> {
        Ok(Self {
            config,
            state: Arc::new(RwLock::new(HashMap::new())),
        })
    }

    fn compute_group_key(&self, payload: &serde_json::Value) -> String {
        let mut key_parts = Vec::new();
        for field in &self.config.group_by {
            if let Some(value) = payload.get(field) {
                key_parts.push(value.to_string());
            }
        }
        key_parts.join(":")
    }

    fn apply_aggregation(state: &mut AggregationState, value: f64, func: AggregationFunc) {
        match func {
            AggregationFunc::Sum => state.sum += value,
            AggregationFunc::Avg => {
                state.sum += value;
                state.count += 1;
            }
            AggregationFunc::Min => {
                state.min = Some(state.min.map(|m| m.min(value)).unwrap_or(value));
            }
            AggregationFunc::Max => {
                state.max = Some(state.max.map(|m| m.max(value)).unwrap_or(value));
            }
            AggregationFunc::Count => state.count += 1,
            AggregationFunc::CountDistinct => state.values.push(value),
            AggregationFunc::First => {
                if state.values.is_empty() {
                    state.values.push(value);
                }
            }
            AggregationFunc::Last => {
                state.values.clear();
                state.values.push(value);
            }
        }
    }

    fn get_aggregation_result(state: &AggregationState, func: AggregationFunc) -> f64 {
        match func {
            AggregationFunc::Sum => state.sum,
            AggregationFunc::Avg => {
                if state.count > 0 {
                    state.sum / state.count as f64
                } else {
                    0.0
                }
            }
            AggregationFunc::Min => state.min.unwrap_or(0.0),
            AggregationFunc::Max => state.max.unwrap_or(0.0),
            AggregationFunc::Count => state.count as f64,
            AggregationFunc::CountDistinct => {
                let mut unique: Vec<_> = state.values.clone();
                unique.sort_by(|a, b| a.partial_cmp(b).unwrap());
                unique.dedup();
                unique.len() as f64
            }
            AggregationFunc::First => state.values.first().copied().unwrap_or(0.0),
            AggregationFunc::Last => state.values.last().copied().unwrap_or(0.0),
        }
    }
}

#[async_trait]
impl Processor for AggregateProcessor {
    async fn process(&self, event: StreamEvent) -> Result<Vec<StreamEvent>, ProcessingError> {
        let group_key = self.compute_group_key(&event.payload);
        let mut state = self.state.write().await;
        let group_state = state.entry(group_key.clone()).or_default();

        // 更新聚合状态
        for agg in &self.config.aggregations {
            if let Some(value) = event.payload.get(&agg.field).and_then(|v| v.as_f64()) {
                Self::apply_aggregation(group_state, value, agg.function);
            }
        }

        // 构建聚合结果事件
        let mut result_payload = serde_json::Map::new();

        // 添加分组键
        for field in &self.config.group_by {
            if let Some(value) = event.payload.get(field) {
                result_payload.insert(field.clone(), value.clone());
            }
        }

        // 添加聚合结果
        for agg in &self.config.aggregations {
            let result = Self::get_aggregation_result(group_state, agg.function);
            result_payload.insert(agg.output_field.clone(), serde_json::json!(result));
        }

        let result_event = StreamEvent {
            id: uuid::Uuid::new_v4().to_string(),
            stream_id: event.stream_id,
            timestamp: chrono::Utc::now(),
            key: Some(group_key),
            payload: serde_json::Value::Object(result_payload),
            metadata: event.metadata,
        };

        Ok(vec![result_event])
    }

    fn name(&self) -> &str {
        &self.config.name
    }
}

// ==================== 窗口处理器 ====================

/// 窗口处理器
pub struct WindowProcessor {
    config: WindowStep,
    windows: Arc<RwLock<HashMap<String, WindowState>>>,
}

/// 窗口状态
struct WindowState {
    events: Vec<StreamEvent>,
    start_time: chrono::DateTime<chrono::Utc>,
    aggregation_state: HashMap<String, AggregationState>,
}

impl WindowProcessor {
    pub fn new(config: WindowStep) -> Result<Self, ProcessingError> {
        Ok(Self {
            config,
            windows: Arc::new(RwLock::new(HashMap::new())),
        })
    }

    fn get_window_key(&self, event: &StreamEvent) -> String {
        let mut key_parts = Vec::new();

        // 添加分组键
        if let Some(group_by) = &self.config.group_by {
            for field in group_by {
                if let Some(value) = event.payload.get(field) {
                    key_parts.push(value.to_string());
                }
            }
        }

        // 添加窗口时间
        let window_time = match &self.config.window_type {
            WindowType::Tumbling { duration_ms } => {
                let ts = event.timestamp.timestamp_millis();
                ts - (ts % duration_ms)
            }
            WindowType::Sliding { duration_ms, slide_ms } => {
                let ts = event.timestamp.timestamp_millis();
                ts - (ts % slide_ms)
            }
            WindowType::Session { .. } => event.timestamp.timestamp_millis(),
            WindowType::Count { .. } => 0,
        };

        key_parts.push(window_time.to_string());
        key_parts.join(":")
    }

    fn is_window_complete(&self, state: &WindowState) -> bool {
        match &self.config.window_type {
            WindowType::Tumbling { duration_ms } => {
                let elapsed = chrono::Utc::now() - state.start_time;
                elapsed.num_milliseconds() >= *duration_ms
            }
            WindowType::Sliding { duration_ms, .. } => {
                let elapsed = chrono::Utc::now() - state.start_time;
                elapsed.num_milliseconds() >= *duration_ms
            }
            WindowType::Session { gap_ms } => {
                if let Some(last_event) = state.events.last() {
                    let elapsed = chrono::Utc::now() - last_event.timestamp;
                    elapsed.num_milliseconds() >= *gap_ms
                } else {
                    false
                }
            }
            WindowType::Count { size } => state.events.len() as i64 >= *size,
        }
    }
}

#[async_trait]
impl Processor for WindowProcessor {
    async fn process(&self, event: StreamEvent) -> Result<Vec<StreamEvent>, ProcessingError> {
        let window_key = self.get_window_key(&event);
        let mut windows = self.windows.write().await;

        let window = windows.entry(window_key.clone()).or_insert_with(|| WindowState {
            events: Vec::new(),
            start_time: event.timestamp,
            aggregation_state: HashMap::new(),
        });

        window.events.push(event.clone());

        // 更新聚合状态
        for agg in &self.config.aggregations {
            if let Some(value) = event.payload.get(&agg.field).and_then(|v| v.as_f64()) {
                let agg_state = window
                    .aggregation_state
                    .entry(agg.output_field.clone())
                    .or_default();
                AggregateProcessor::apply_aggregation(agg_state, value, agg.function);
            }
        }

        // 检查窗口是否完成
        if self.is_window_complete(window) {
            // 生成窗口结果
            let mut result_payload = serde_json::Map::new();

            // 添加窗口元数据
            result_payload.insert(
                "window_start".to_string(),
                serde_json::json!(window.start_time.to_rfc3339()),
            );
            result_payload.insert(
                "window_end".to_string(),
                serde_json::json!(chrono::Utc::now().to_rfc3339()),
            );
            result_payload.insert(
                "event_count".to_string(),
                serde_json::json!(window.events.len()),
            );

            // 添加聚合结果
            for agg in &self.config.aggregations {
                if let Some(agg_state) = window.aggregation_state.get(&agg.output_field) {
                    let result = AggregateProcessor::get_aggregation_result(agg_state, agg.function);
                    result_payload.insert(agg.output_field.clone(), serde_json::json!(result));
                }
            }

            let result_event = StreamEvent {
                id: uuid::Uuid::new_v4().to_string(),
                stream_id: event.stream_id,
                timestamp: chrono::Utc::now(),
                key: Some(window_key.clone()),
                payload: serde_json::Value::Object(result_payload),
                metadata: EventMetadata {
                    source_partition: None,
                    source_offset: None,
                    processing_time: Some(chrono::Utc::now()),
                    headers: HashMap::new(),
                },
            };

            // 清理窗口
            windows.remove(&window_key);

            return Ok(vec![result_event]);
        }

        Ok(vec![])
    }

    fn name(&self) -> &str {
        &self.config.name
    }
}

// ==================== Join 处理器 ====================

/// Join 处理器
pub struct JoinProcessor {
    config: JoinStep,
    left_buffer: Arc<RwLock<HashMap<String, Vec<StreamEvent>>>>,
    right_buffer: Arc<RwLock<HashMap<String, Vec<StreamEvent>>>>,
}

impl JoinProcessor {
    pub fn new(config: JoinStep) -> Result<Self, ProcessingError> {
        Ok(Self {
            config,
            left_buffer: Arc::new(RwLock::new(HashMap::new())),
            right_buffer: Arc::new(RwLock::new(HashMap::new())),
        })
    }
}

#[async_trait]
impl Processor for JoinProcessor {
    async fn process(&self, event: StreamEvent) -> Result<Vec<StreamEvent>, ProcessingError> {
        // 简化的 Join 实现
        // 实际应支持时间窗口和不同的 Join 类型
        let key = event
            .payload
            .get(&self.config.left_key)
            .map(|v| v.to_string())
            .unwrap_or_default();

        let mut left_buffer = self.left_buffer.write().await;
        let right_buffer = self.right_buffer.read().await;

        // 将事件添加到左缓冲区
        left_buffer
            .entry(key.clone())
            .or_default()
            .push(event.clone());

        // 检查是否有匹配的右侧事件
        let mut results = Vec::new();
        if let Some(right_events) = right_buffer.get(&key) {
            for right_event in right_events {
                // 合并两个事件
                let mut merged_payload = event.payload.clone();
                if let Some(right_obj) = right_event.payload.as_object() {
                    if let Some(left_obj) = merged_payload.as_object_mut() {
                        for (k, v) in right_obj {
                            left_obj.insert(format!("right_{}", k), v.clone());
                        }
                    }
                }

                results.push(StreamEvent {
                    id: uuid::Uuid::new_v4().to_string(),
                    stream_id: event.stream_id.clone(),
                    timestamp: chrono::Utc::now(),
                    key: Some(key.clone()),
                    payload: merged_payload,
                    metadata: event.metadata.clone(),
                });
            }
        }

        Ok(results)
    }

    fn name(&self) -> &str {
        &self.config.name
    }
}

// ==================== 数据丰富处理器 ====================

/// 数据丰富处理器
pub struct EnrichProcessor {
    config: EnrichStep,
}

impl EnrichProcessor {
    pub fn new(config: EnrichStep) -> Result<Self, ProcessingError> {
        Ok(Self { config })
    }
}

#[async_trait]
impl Processor for EnrichProcessor {
    async fn process(&self, mut event: StreamEvent) -> Result<Vec<StreamEvent>, ProcessingError> {
        // 简化的数据丰富实现
        // 实际应根据 lookup_source 查询数据
        let lookup_key = event
            .payload
            .get(&self.config.lookup_key)
            .map(|v| v.to_string())
            .unwrap_or_default();

        // 模拟查找结果
        let enrichment_data = serde_json::json!({
            "lookup_key": lookup_key,
            "enriched": true,
        });

        if let Some(obj) = event.payload.as_object_mut() {
            obj.insert("enrichment".to_string(), enrichment_data);
        }

        Ok(vec![event])
    }

    fn name(&self) -> &str {
        &self.config.name
    }
}

// ==================== 去重处理器 ====================

/// 去重处理器
pub struct DeduplicateProcessor {
    config: DeduplicateStep,
    seen: Arc<RwLock<HashMap<String, chrono::DateTime<chrono::Utc>>>>,
}

impl DeduplicateProcessor {
    pub fn new(config: DeduplicateStep) -> Result<Self, ProcessingError> {
        Ok(Self {
            config,
            seen: Arc::new(RwLock::new(HashMap::new())),
        })
    }

    fn compute_dedup_key(&self, payload: &serde_json::Value) -> String {
        let mut key_parts = Vec::new();
        for field in &self.config.key_fields {
            if let Some(value) = payload.get(field) {
                key_parts.push(value.to_string());
            }
        }
        key_parts.join(":")
    }
}

#[async_trait]
impl Processor for DeduplicateProcessor {
    async fn process(&self, event: StreamEvent) -> Result<Vec<StreamEvent>, ProcessingError> {
        let dedup_key = self.compute_dedup_key(&event.payload);
        let now = chrono::Utc::now();
        let window_cutoff = now - chrono::Duration::milliseconds(self.config.window_ms);

        let mut seen = self.seen.write().await;

        // 清理过期的键
        seen.retain(|_, ts| *ts > window_cutoff);

        // 检查是否是重复
        if let Some(last_seen) = seen.get(&dedup_key) {
            if *last_seen > window_cutoff {
                return Ok(vec![]); // 重复，过滤掉
            }
        }

        // 记录这个键
        seen.insert(dedup_key, now);

        Ok(vec![event])
    }

    fn name(&self) -> &str {
        &self.config.name
    }
}

// ==================== 处理管道 ====================

/// 处理管道执行器
pub struct PipelineExecutor {
    processors: Vec<Box<dyn Processor>>,
    error_handling: ErrorHandling,
}

impl PipelineExecutor {
    pub fn new(pipeline: &ProcessingPipeline) -> Result<Self, ProcessingError> {
        let mut processors = Vec::new();
        for step in &pipeline.steps {
            processors.push(create_processor(step)?);
        }

        Ok(Self {
            processors,
            error_handling: pipeline.error_handling.clone(),
        })
    }

    /// 执行管道
    pub async fn execute(&self, event: StreamEvent) -> Result<Vec<StreamEvent>, ProcessingError> {
        let mut events = vec![event];

        for processor in &self.processors {
            let mut next_events = Vec::new();

            for event in events {
                match processor.process(event.clone()).await {
                    Ok(results) => next_events.extend(results),
                    Err(e) => match self.error_handling.strategy {
                        ErrorStrategy::Skip => continue,
                        ErrorStrategy::Retry => {
                            // 简化重试逻辑
                            let mut retries = 0;
                            let max_retries = self.error_handling.max_retries.unwrap_or(3);
                            while retries < max_retries {
                                match processor.process(event.clone()).await {
                                    Ok(results) => {
                                        next_events.extend(results);
                                        break;
                                    }
                                    Err(_) => retries += 1,
                                }
                            }
                        }
                        ErrorStrategy::DeadLetter => {
                            // 发送到死信队列
                            // 实际应发送到配置的死信 sink
                            continue;
                        }
                        ErrorStrategy::Fail => return Err(e),
                    },
                }
            }

            events = next_events;
        }

        Ok(events)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_filter_processor() {
        let config = FilterStep {
            name: "test_filter".to_string(),
            condition: "$.status == active".to_string(),
        };

        let processor = FilterProcessor::new(config).unwrap();

        let event = StreamEvent {
            id: "1".to_string(),
            stream_id: "test".to_string(),
            timestamp: chrono::Utc::now(),
            key: None,
            payload: serde_json::json!({"status": "active", "value": 100}),
            metadata: EventMetadata {
                source_partition: None,
                source_offset: None,
                processing_time: None,
                headers: HashMap::new(),
            },
        };

        let result = processor.process(event).await.unwrap();
        assert_eq!(result.len(), 1);

        let inactive_event = StreamEvent {
            id: "2".to_string(),
            stream_id: "test".to_string(),
            timestamp: chrono::Utc::now(),
            key: None,
            payload: serde_json::json!({"status": "inactive", "value": 50}),
            metadata: EventMetadata {
                source_partition: None,
                source_offset: None,
                processing_time: None,
                headers: HashMap::new(),
            },
        };

        let result = processor.process(inactive_event).await.unwrap();
        assert_eq!(result.len(), 0);
    }

    #[tokio::test]
    async fn test_transform_processor() {
        let config = TransformStep {
            name: "test_transform".to_string(),
            expression: "$.name".to_string(),
            output_field: "extracted_name".to_string(),
        };

        let processor = TransformProcessor::new(config).unwrap();

        let event = StreamEvent {
            id: "1".to_string(),
            stream_id: "test".to_string(),
            timestamp: chrono::Utc::now(),
            key: None,
            payload: serde_json::json!({"name": "John", "age": 30}),
            metadata: EventMetadata {
                source_partition: None,
                source_offset: None,
                processing_time: None,
                headers: HashMap::new(),
            },
        };

        let result = processor.process(event).await.unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].payload["extracted_name"], "John");
    }
}
