//! Kafka 消费者管理模块
//!
//! 提供完整的 Kafka 消费者管理功能，包括：
//! - 消费者组管理
//! - 偏移量提交与恢复
//! - 背压控制
//! - 健康检查

use crate::models::*;
use async_trait::async_trait;
use dashmap::DashMap;
use rdkafka::{
    config::ClientConfig,
    consumer::{CommitMode, Consumer, ConsumerContext, Rebalance, StreamConsumer},
    error::KafkaError,
    message::{BorrowedMessage, Headers},
    producer::{FutureProducer, FutureRecord},
    util::Timeout,
    ClientContext, Message, TopicPartitionList,
};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use thiserror::Error;
use tokio::sync::{mpsc, RwLock};
use tracing::{debug, error, info, warn};

/// Kafka 消费者错误
#[derive(Debug, Error)]
pub enum KafkaConsumerError {
    #[error("Kafka 错误: {0}")]
    KafkaError(#[from] KafkaError),

    #[error("配置错误: {0}")]
    ConfigError(String),

    #[error("消费者未启动")]
    NotStarted,

    #[error("消费者已停止")]
    Stopped,

    #[error("反序列化错误: {0}")]
    DeserializationError(String),

    #[error("通道已关闭")]
    ChannelClosed,

    #[error("超时")]
    Timeout,
}

/// 消费者上下文实现，用于处理再平衡事件
pub struct StreamingConsumerContext {
    /// 再平衡回调
    rebalance_callback: Option<Box<dyn Fn(&Rebalance) + Send + Sync>>,
}

impl StreamingConsumerContext {
    pub fn new() -> Self {
        Self {
            rebalance_callback: None,
        }
    }

    pub fn with_rebalance_callback<F>(callback: F) -> Self
    where
        F: Fn(&Rebalance) + Send + Sync + 'static,
    {
        Self {
            rebalance_callback: Some(Box::new(callback)),
        }
    }
}

impl ClientContext for StreamingConsumerContext {}

impl ConsumerContext for StreamingConsumerContext {
    fn pre_rebalance(&self, rebalance: &Rebalance) {
        info!("Kafka 再平衡开始: {:?}", rebalance);
        if let Some(callback) = &self.rebalance_callback {
            callback(rebalance);
        }
    }

    fn post_rebalance(&self, rebalance: &Rebalance) {
        info!("Kafka 再平衡完成: {:?}", rebalance);
    }

    fn commit_callback(&self, result: rdkafka::error::KafkaResult<()>, offsets: &TopicPartitionList) {
        match result {
            Ok(()) => debug!("偏移量提交成功: {:?}", offsets),
            Err(e) => error!("偏移量提交失败: {}", e),
        }
    }
}

/// Kafka 消费者配置
#[derive(Debug, Clone)]
pub struct KafkaConsumerConfig {
    pub brokers: Vec<String>,
    pub topic: String,
    pub group_id: String,
    pub offset_reset: OffsetReset,
    pub security_protocol: Option<String>,
    pub sasl_mechanism: Option<String>,
    pub sasl_username: Option<String>,
    pub sasl_password: Option<String>,
    pub max_poll_records: i32,
    pub poll_timeout_ms: i64,
    pub session_timeout_ms: i32,
    pub heartbeat_interval_ms: i32,
    pub auto_commit: bool,
    pub auto_commit_interval_ms: i32,
    pub fetch_min_bytes: i32,
    pub fetch_max_wait_ms: i32,
}

impl From<KafkaSourceConfig> for KafkaConsumerConfig {
    fn from(config: KafkaSourceConfig) -> Self {
        Self {
            brokers: config.brokers,
            topic: config.topic,
            group_id: config.group_id,
            offset_reset: config.offset_reset,
            security_protocol: config.security_protocol,
            sasl_mechanism: config.sasl_mechanism,
            sasl_username: config.sasl_username,
            sasl_password: config.sasl_password,
            max_poll_records: config.max_batch_size.unwrap_or(500),
            poll_timeout_ms: config.poll_timeout_ms.unwrap_or(1000),
            session_timeout_ms: 30000,
            heartbeat_interval_ms: 3000,
            auto_commit: false, // 手动提交以支持 exactly-once
            auto_commit_interval_ms: 5000,
            fetch_min_bytes: 1,
            fetch_max_wait_ms: 500,
        }
    }
}

/// Kafka 消费者统计信息
#[derive(Debug, Clone)]
pub struct ConsumerStats {
    pub stream_id: String,
    pub topic: String,
    pub group_id: String,
    pub messages_consumed: AtomicI64,
    pub messages_failed: AtomicI64,
    pub bytes_consumed: AtomicU64,
    pub lag: AtomicI64,
    pub last_poll_time: RwLock<Option<chrono::DateTime<chrono::Utc>>>,
    pub last_commit_time: RwLock<Option<chrono::DateTime<chrono::Utc>>>,
    pub partition_offsets: DashMap<i32, i64>,
}

impl ConsumerStats {
    pub fn new(stream_id: String, topic: String, group_id: String) -> Self {
        Self {
            stream_id,
            topic,
            group_id,
            messages_consumed: AtomicI64::new(0),
            messages_failed: AtomicI64::new(0),
            bytes_consumed: AtomicU64::new(0),
            lag: AtomicI64::new(0),
            last_poll_time: RwLock::new(None),
            last_commit_time: RwLock::new(None),
            partition_offsets: DashMap::new(),
        }
    }

    pub fn record_message(&self, partition: i32, offset: i64, bytes: usize) {
        self.messages_consumed.fetch_add(1, Ordering::Relaxed);
        self.bytes_consumed.fetch_add(bytes as u64, Ordering::Relaxed);
        self.partition_offsets.insert(partition, offset);
    }

    pub fn record_failure(&self) {
        self.messages_failed.fetch_add(1, Ordering::Relaxed);
    }

    pub async fn update_poll_time(&self) {
        let mut guard = self.last_poll_time.write().await;
        *guard = Some(chrono::Utc::now());
    }

    pub async fn update_commit_time(&self) {
        let mut guard = self.last_commit_time.write().await;
        *guard = Some(chrono::Utc::now());
    }
}

/// Kafka 消费者句柄
pub struct KafkaConsumerHandle {
    pub stream_id: String,
    pub config: KafkaConsumerConfig,
    consumer: Arc<StreamConsumer<StreamingConsumerContext>>,
    running: Arc<AtomicBool>,
    stats: Arc<ConsumerStats>,
    event_tx: mpsc::Sender<StreamEvent>,
    /// 待提交的偏移量（分区 -> 偏移量）
    pending_offsets: Arc<DashMap<i32, i64>>,
}

impl KafkaConsumerHandle {
    /// 创建新的 Kafka 消费者
    pub fn new(
        stream_id: String,
        config: KafkaConsumerConfig,
        event_tx: mpsc::Sender<StreamEvent>,
    ) -> Result<Self, KafkaConsumerError> {
        let context = StreamingConsumerContext::new();

        let mut client_config = ClientConfig::new();
        client_config
            .set("bootstrap.servers", config.brokers.join(","))
            .set("group.id", &config.group_id)
            .set("enable.auto.commit", config.auto_commit.to_string())
            .set("auto.commit.interval.ms", config.auto_commit_interval_ms.to_string())
            .set("session.timeout.ms", config.session_timeout_ms.to_string())
            .set("heartbeat.interval.ms", config.heartbeat_interval_ms.to_string())
            .set("fetch.min.bytes", config.fetch_min_bytes.to_string())
            .set("fetch.wait.max.ms", config.fetch_max_wait_ms.to_string())
            .set("max.poll.records", config.max_poll_records.to_string())
            .set(
                "auto.offset.reset",
                match config.offset_reset {
                    OffsetReset::Earliest => "earliest",
                    OffsetReset::Latest => "latest",
                    OffsetReset::None => "none",
                },
            );

        // 配置安全协议
        if let Some(protocol) = &config.security_protocol {
            client_config.set("security.protocol", protocol);
        }

        if let Some(mechanism) = &config.sasl_mechanism {
            client_config.set("sasl.mechanism", mechanism);
        }

        if let Some(username) = &config.sasl_username {
            client_config.set("sasl.username", username);
        }

        if let Some(password) = &config.sasl_password {
            client_config.set("sasl.password", password);
        }

        let consumer: StreamConsumer<StreamingConsumerContext> = client_config
            .create_with_context(context)
            .map_err(KafkaConsumerError::KafkaError)?;

        let stats = Arc::new(ConsumerStats::new(
            stream_id.clone(),
            config.topic.clone(),
            config.group_id.clone(),
        ));

        Ok(Self {
            stream_id,
            config,
            consumer: Arc::new(consumer),
            running: Arc::new(AtomicBool::new(false)),
            stats,
            event_tx,
            pending_offsets: Arc::new(DashMap::new()),
        })
    }

    /// 启动消费者
    pub async fn start(&self) -> Result<(), KafkaConsumerError> {
        // 订阅主题
        self.consumer
            .subscribe(&[&self.config.topic])
            .map_err(KafkaConsumerError::KafkaError)?;

        self.running.store(true, Ordering::SeqCst);

        info!(
            stream_id = %self.stream_id,
            topic = %self.config.topic,
            group_id = %self.config.group_id,
            "Kafka 消费者已启动"
        );

        Ok(())
    }

    /// 停止消费者
    pub async fn stop(&self) -> Result<(), KafkaConsumerError> {
        self.running.store(false, Ordering::SeqCst);

        // 提交所有待处理的偏移量
        self.commit_pending_offsets().await?;

        info!(
            stream_id = %self.stream_id,
            "Kafka 消费者已停止"
        );

        Ok(())
    }

    /// 轮询消息
    pub async fn poll(&self) -> Result<Vec<StreamEvent>, KafkaConsumerError> {
        if !self.running.load(Ordering::SeqCst) {
            return Err(KafkaConsumerError::Stopped);
        }

        let timeout = Duration::from_millis(self.config.poll_timeout_ms as u64);
        let mut events = Vec::new();
        let mut poll_count = 0;

        // 批量拉取消息
        while poll_count < self.config.max_poll_records {
            match self.consumer.poll(Timeout::After(timeout)) {
                Some(Ok(message)) => {
                    match self.message_to_event(&message) {
                        Ok(event) => {
                            // 记录待提交的偏移量
                            self.pending_offsets
                                .insert(message.partition(), message.offset() + 1);

                            self.stats.record_message(
                                message.partition(),
                                message.offset(),
                                message.payload().map(|p| p.len()).unwrap_or(0),
                            );

                            events.push(event);
                        }
                        Err(e) => {
                            self.stats.record_failure();
                            warn!("消息解析失败: {}", e);
                        }
                    }
                    poll_count += 1;
                }
                Some(Err(e)) => {
                    error!("Kafka 轮询错误: {}", e);
                    return Err(KafkaConsumerError::KafkaError(e));
                }
                None => break, // 没有更多消息
            }
        }

        self.stats.update_poll_time().await;

        Ok(events)
    }

    /// 将 Kafka 消息转换为流事件
    fn message_to_event(&self, message: &BorrowedMessage) -> Result<StreamEvent, KafkaConsumerError> {
        let payload = message
            .payload()
            .ok_or_else(|| KafkaConsumerError::DeserializationError("空消息体".to_string()))?;

        let payload_value: serde_json::Value = serde_json::from_slice(payload)
            .map_err(|e| KafkaConsumerError::DeserializationError(e.to_string()))?;

        let key = message
            .key()
            .map(|k| String::from_utf8_lossy(k).to_string());

        // 提取消息头
        let mut headers_map = HashMap::new();
        if let Some(headers) = message.headers() {
            for header in headers.iter() {
                if let Some(value) = header.value {
                    headers_map.insert(
                        header.key.to_string(),
                        String::from_utf8_lossy(value).to_string(),
                    );
                }
            }
        }

        Ok(StreamEvent {
            id: uuid::Uuid::new_v4().to_string(),
            stream_id: self.stream_id.clone(),
            timestamp: chrono::Utc::now(),
            key,
            payload: payload_value,
            metadata: EventMetadata {
                source_partition: Some(message.partition()),
                source_offset: Some(message.offset()),
                processing_time: None,
                headers: headers_map,
            },
        })
    }

    /// 提交特定分区的偏移量
    pub async fn commit_offset(&self, partition: i32, offset: i64) -> Result<(), KafkaConsumerError> {
        let mut tpl = TopicPartitionList::new();
        tpl.add_partition_offset(&self.config.topic, partition, rdkafka::Offset::Offset(offset))
            .map_err(KafkaConsumerError::KafkaError)?;

        self.consumer
            .commit(&tpl, CommitMode::Async)
            .map_err(KafkaConsumerError::KafkaError)?;

        self.stats.update_commit_time().await;

        Ok(())
    }

    /// 提交所有待处理的偏移量
    pub async fn commit_pending_offsets(&self) -> Result<(), KafkaConsumerError> {
        if self.pending_offsets.is_empty() {
            return Ok(());
        }

        let mut tpl = TopicPartitionList::new();

        for entry in self.pending_offsets.iter() {
            let partition = *entry.key();
            let offset = *entry.value();
            tpl.add_partition_offset(&self.config.topic, partition, rdkafka::Offset::Offset(offset))
                .map_err(KafkaConsumerError::KafkaError)?;
        }

        self.consumer
            .commit(&tpl, CommitMode::Sync)
            .map_err(KafkaConsumerError::KafkaError)?;

        self.pending_offsets.clear();
        self.stats.update_commit_time().await;

        debug!("已提交所有待处理偏移量");

        Ok(())
    }

    /// 从指定偏移量恢复消费
    pub async fn seek_to_offset(&self, partition: i32, offset: i64) -> Result<(), KafkaConsumerError> {
        let mut tpl = TopicPartitionList::new();
        tpl.add_partition_offset(&self.config.topic, partition, rdkafka::Offset::Offset(offset))
            .map_err(KafkaConsumerError::KafkaError)?;

        self.consumer
            .seek(&self.config.topic, partition, rdkafka::Offset::Offset(offset), Duration::from_secs(10))
            .map_err(KafkaConsumerError::KafkaError)?;

        info!(
            stream_id = %self.stream_id,
            partition = partition,
            offset = offset,
            "已跳转到指定偏移量"
        );

        Ok(())
    }

    /// 获取消费者统计信息
    pub fn stats(&self) -> Arc<ConsumerStats> {
        Arc::clone(&self.stats)
    }

    /// 检查消费者是否健康
    pub fn is_healthy(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    /// 暂停消费
    pub fn pause(&self) -> Result<(), KafkaConsumerError> {
        let assignment = self.consumer
            .assignment()
            .map_err(KafkaConsumerError::KafkaError)?;

        self.consumer
            .pause(&assignment)
            .map_err(KafkaConsumerError::KafkaError)?;

        info!(stream_id = %self.stream_id, "消费者已暂停");
        Ok(())
    }

    /// 恢复消费
    pub fn resume(&self) -> Result<(), KafkaConsumerError> {
        let assignment = self.consumer
            .assignment()
            .map_err(KafkaConsumerError::KafkaError)?;

        self.consumer
            .resume(&assignment)
            .map_err(KafkaConsumerError::KafkaError)?;

        info!(stream_id = %self.stream_id, "消费者已恢复");
        Ok(())
    }
}

/// Kafka 消费者管理器
pub struct KafkaConsumerManager {
    consumers: Arc<DashMap<String, Arc<KafkaConsumerHandle>>>,
}

impl KafkaConsumerManager {
    pub fn new() -> Self {
        Self {
            consumers: Arc::new(DashMap::new()),
        }
    }

    /// 创建并注册消费者
    pub fn register(
        &self,
        stream_id: String,
        config: KafkaConsumerConfig,
        event_tx: mpsc::Sender<StreamEvent>,
    ) -> Result<Arc<KafkaConsumerHandle>, KafkaConsumerError> {
        let handle = Arc::new(KafkaConsumerHandle::new(stream_id.clone(), config, event_tx)?);
        self.consumers.insert(stream_id, Arc::clone(&handle));
        Ok(handle)
    }

    /// 获取消费者
    pub fn get(&self, stream_id: &str) -> Option<Arc<KafkaConsumerHandle>> {
        self.consumers.get(stream_id).map(|h| Arc::clone(&h))
    }

    /// 移除消费者
    pub async fn remove(&self, stream_id: &str) -> Result<(), KafkaConsumerError> {
        if let Some((_, handle)) = self.consumers.remove(stream_id) {
            handle.stop().await?;
        }
        Ok(())
    }

    /// 列出所有消费者
    pub fn list(&self) -> Vec<String> {
        self.consumers.iter().map(|e| e.key().clone()).collect()
    }

    /// 停止所有消费者
    pub async fn stop_all(&self) -> Result<(), KafkaConsumerError> {
        for entry in self.consumers.iter() {
            entry.value().stop().await?;
        }
        self.consumers.clear();
        Ok(())
    }

    /// 获取所有消费者的统计信息
    pub fn all_stats(&self) -> Vec<Arc<ConsumerStats>> {
        self.consumers
            .iter()
            .map(|e| e.value().stats())
            .collect()
    }
}

impl Default for KafkaConsumerManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Kafka 生产者句柄（用于发送处理结果）
pub struct KafkaProducerHandle {
    producer: FutureProducer,
    topic: String,
}

impl KafkaProducerHandle {
    pub fn new(brokers: &[String], topic: String) -> Result<Self, KafkaConsumerError> {
        let producer: FutureProducer = ClientConfig::new()
            .set("bootstrap.servers", brokers.join(","))
            .set("message.timeout.ms", "5000")
            .set("acks", "all") // 确保所有副本都确认
            .set("enable.idempotence", "true") // 幂等性生产
            .create()
            .map_err(KafkaConsumerError::KafkaError)?;

        Ok(Self { producer, topic })
    }

    pub async fn send(&self, key: Option<&str>, payload: &[u8]) -> Result<(), KafkaConsumerError> {
        let record = match key {
            Some(k) => FutureRecord::to(&self.topic).key(k).payload(payload),
            None => FutureRecord::to(&self.topic).payload(payload),
        };

        self.producer
            .send(record, Duration::from_secs(5))
            .await
            .map_err(|(e, _)| KafkaConsumerError::KafkaError(e))?;

        Ok(())
    }

    pub async fn send_event(&self, event: &StreamEvent) -> Result<(), KafkaConsumerError> {
        let payload = serde_json::to_vec(&event.payload)
            .map_err(|e| KafkaConsumerError::DeserializationError(e.to_string()))?;

        self.send(event.key.as_deref(), &payload).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_consumer_config_from_source_config() {
        let source_config = KafkaSourceConfig {
            brokers: vec!["localhost:9092".to_string()],
            topic: "test-topic".to_string(),
            group_id: "test-group".to_string(),
            offset_reset: OffsetReset::Latest,
            security_protocol: None,
            sasl_mechanism: None,
            sasl_username: None,
            sasl_password: None,
            max_batch_size: Some(100),
            poll_timeout_ms: Some(500),
        };

        let consumer_config: KafkaConsumerConfig = source_config.into();

        assert_eq!(consumer_config.topic, "test-topic");
        assert_eq!(consumer_config.group_id, "test-group");
        assert_eq!(consumer_config.max_poll_records, 100);
        assert_eq!(consumer_config.poll_timeout_ms, 500);
        assert!(!consumer_config.auto_commit);
    }

    #[test]
    fn test_consumer_stats() {
        let stats = ConsumerStats::new(
            "stream-1".to_string(),
            "topic-1".to_string(),
            "group-1".to_string(),
        );

        stats.record_message(0, 100, 1024);
        assert_eq!(stats.messages_consumed.load(Ordering::Relaxed), 1);
        assert_eq!(stats.bytes_consumed.load(Ordering::Relaxed), 1024);

        let offset = stats.partition_offsets.get(&0).map(|v| *v);
        assert_eq!(offset, Some(100));
    }
}
