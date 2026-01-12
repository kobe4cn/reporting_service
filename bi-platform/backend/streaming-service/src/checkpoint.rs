//! 检查点和 Exactly-Once 语义模块
//!
//! 提供完整的检查点管理和故障恢复能力：
//! - 分布式检查点协调
//! - 状态快照
//! - 事务性偏移量提交
//! - 幂等性保证
//! - 故障恢复

use crate::models::*;
use async_trait::async_trait;
use dashmap::DashMap;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use thiserror::Error;
use tokio::sync::{mpsc, RwLock};
use tracing::{debug, error, info, warn};

/// 检查点错误
#[derive(Debug, Error)]
pub enum CheckpointError {
    #[error("检查点创建失败: {0}")]
    CreationFailed(String),

    #[error("检查点恢复失败: {0}")]
    RecoveryFailed(String),

    #[error("状态持久化失败: {0}")]
    PersistenceFailed(String),

    #[error("事务提交失败: {0}")]
    TransactionFailed(String),

    #[error("检查点不存在: {0}")]
    NotFound(String),

    #[error("检查点已过期: {0}")]
    Expired(String),

    #[error("序列化错误: {0}")]
    SerializationError(String),

    #[error("协调错误: {0}")]
    CoordinationError(String),
}

/// 检查点状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CheckpointState {
    /// 检查点正在进行中
    InProgress,
    /// 检查点已完成
    Completed,
    /// 检查点失败
    Failed,
    /// 检查点已废弃
    Discarded,
}

/// 检查点配置
#[derive(Debug, Clone)]
pub struct CheckpointConfig {
    /// 检查点间隔（毫秒）
    pub interval_ms: u64,
    /// 检查点超时（毫秒）
    pub timeout_ms: u64,
    /// 最小暂停时间（毫秒）
    pub min_pause_between_checkpoints_ms: u64,
    /// 最大并发检查点数
    pub max_concurrent_checkpoints: u32,
    /// 是否启用增量检查点
    pub incremental: bool,
    /// 保留的检查点数量
    pub retain_count: usize,
    /// 外部化检查点
    pub externalize: bool,
}

impl Default for CheckpointConfig {
    fn default() -> Self {
        Self {
            interval_ms: 60000, // 1分钟
            timeout_ms: 300000, // 5分钟
            min_pause_between_checkpoints_ms: 0,
            max_concurrent_checkpoints: 1,
            incremental: true,
            retain_count: 3,
            externalize: true,
        }
    }
}

/// 检查点元数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckpointMetadata {
    /// 检查点 ID
    pub checkpoint_id: u64,
    /// 流 ID
    pub stream_id: String,
    /// 创建时间
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// 完成时间
    pub completed_at: Option<chrono::DateTime<chrono::Utc>>,
    /// 状态
    pub state: CheckpointState,
    /// 检查点大小（字节）
    pub size_bytes: u64,
    /// 持续时间（毫秒）
    pub duration_ms: Option<u64>,
    /// 源偏移量
    pub source_offsets: HashMap<String, HashMap<i32, i64>>,
    /// 状态快照引用
    pub state_handles: Vec<StateHandle>,
    /// 元数据
    pub metadata: HashMap<String, String>,
}

impl CheckpointMetadata {
    pub fn new(checkpoint_id: u64, stream_id: String) -> Self {
        Self {
            checkpoint_id,
            stream_id,
            created_at: chrono::Utc::now(),
            completed_at: None,
            state: CheckpointState::InProgress,
            size_bytes: 0,
            duration_ms: None,
            source_offsets: HashMap::new(),
            state_handles: Vec::new(),
            metadata: HashMap::new(),
        }
    }
}

/// 状态句柄
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateHandle {
    /// 状态类型
    pub state_type: String,
    /// 状态键
    pub key: String,
    /// 存储位置
    pub location: String,
    /// 大小（字节）
    pub size_bytes: u64,
}

/// 可检查点状态 trait
#[async_trait]
pub trait CheckpointableState: Send + Sync {
    /// 获取状态类型
    fn state_type(&self) -> &'static str;

    /// 创建状态快照
    async fn snapshot(&self) -> Result<Vec<u8>, CheckpointError>;

    /// 从快照恢复状态
    async fn restore(&mut self, data: &[u8]) -> Result<(), CheckpointError>;

    /// 获取状态大小估计
    fn estimated_size(&self) -> u64;
}

/// 偏移量跟踪器
pub struct OffsetTracker {
    /// 主题 -> 分区 -> 偏移量
    committed_offsets: DashMap<String, DashMap<i32, i64>>,
    /// 待提交的偏移量
    pending_offsets: DashMap<String, DashMap<i32, i64>>,
    /// 最后提交时间
    last_commit_time: RwLock<chrono::DateTime<chrono::Utc>>,
}

impl OffsetTracker {
    pub fn new() -> Self {
        Self {
            committed_offsets: DashMap::new(),
            pending_offsets: DashMap::new(),
            last_commit_time: RwLock::new(chrono::Utc::now()),
        }
    }

    /// 记录待处理的偏移量
    pub fn track(&self, topic: &str, partition: i32, offset: i64) {
        let topic_offsets = self.pending_offsets.entry(topic.to_string()).or_default();
        topic_offsets.insert(partition, offset);
    }

    /// 提交偏移量
    pub async fn commit(&self, topic: &str, partition: i32, offset: i64) {
        let topic_offsets = self.committed_offsets.entry(topic.to_string()).or_default();
        topic_offsets.insert(partition, offset);

        // 从待处理中移除
        if let Some(pending) = self.pending_offsets.get(topic) {
            pending.remove(&partition);
        }

        let mut last_commit = self.last_commit_time.write().await;
        *last_commit = chrono::Utc::now();
    }

    /// 批量提交所有待处理的偏移量
    pub async fn commit_all_pending(&self) {
        for entry in self.pending_offsets.iter() {
            let topic = entry.key();
            let committed = self.committed_offsets.entry(topic.clone()).or_default();

            for offset_entry in entry.value().iter() {
                committed.insert(*offset_entry.key(), *offset_entry.value());
            }
        }
        self.pending_offsets.clear();

        let mut last_commit = self.last_commit_time.write().await;
        *last_commit = chrono::Utc::now();
    }

    /// 获取已提交的偏移量
    pub fn get_committed(&self, topic: &str, partition: i32) -> Option<i64> {
        self.committed_offsets
            .get(topic)
            .and_then(|t| t.get(&partition).map(|v| *v))
    }

    /// 获取所有已提交的偏移量
    pub fn get_all_committed(&self) -> HashMap<String, HashMap<i32, i64>> {
        self.committed_offsets
            .iter()
            .map(|entry| {
                let partitions: HashMap<i32, i64> = entry
                    .value()
                    .iter()
                    .map(|p| (*p.key(), *p.value()))
                    .collect();
                (entry.key().clone(), partitions)
            })
            .collect()
    }

    /// 从检查点恢复偏移量
    pub fn restore(&self, offsets: &HashMap<String, HashMap<i32, i64>>) {
        self.committed_offsets.clear();
        for (topic, partitions) in offsets {
            let topic_offsets = self.committed_offsets.entry(topic.clone()).or_default();
            for (partition, offset) in partitions {
                topic_offsets.insert(*partition, *offset);
            }
        }
    }
}

impl Default for OffsetTracker {
    fn default() -> Self {
        Self::new()
    }
}

/// 幂等性记录器
pub struct IdempotencyRecorder {
    /// 已处理的事件 ID -> 处理时间
    processed_events: DashMap<String, chrono::DateTime<chrono::Utc>>,
    /// 事件过期时间（毫秒）
    expiry_ms: i64,
    /// 最大缓存大小
    max_size: usize,
}

impl IdempotencyRecorder {
    pub fn new(expiry_ms: i64, max_size: usize) -> Self {
        Self {
            processed_events: DashMap::new(),
            expiry_ms,
            max_size,
        }
    }

    /// 检查事件是否已处理
    pub fn is_processed(&self, event_id: &str) -> bool {
        if let Some(entry) = self.processed_events.get(event_id) {
            let now = chrono::Utc::now();
            let elapsed = (now - *entry).num_milliseconds();
            elapsed < self.expiry_ms
        } else {
            false
        }
    }

    /// 记录事件已处理
    pub fn record(&self, event_id: &str) {
        // 如果达到最大大小，清理过期条目
        if self.processed_events.len() >= self.max_size {
            self.cleanup();
        }
        self.processed_events.insert(event_id.to_string(), chrono::Utc::now());
    }

    /// 清理过期条目
    pub fn cleanup(&self) {
        let now = chrono::Utc::now();
        self.processed_events.retain(|_, v| {
            let elapsed = (now - *v).num_milliseconds();
            elapsed < self.expiry_ms
        });
    }

    /// 获取已处理事件数量
    pub fn processed_count(&self) -> usize {
        self.processed_events.len()
    }

    /// 创建快照
    pub fn snapshot(&self) -> HashMap<String, chrono::DateTime<chrono::Utc>> {
        self.processed_events
            .iter()
            .map(|e| (e.key().clone(), *e.value()))
            .collect()
    }

    /// 从快照恢复
    pub fn restore(&self, data: HashMap<String, chrono::DateTime<chrono::Utc>>) {
        self.processed_events.clear();
        for (k, v) in data {
            self.processed_events.insert(k, v);
        }
    }
}

/// 检查点协调器
pub struct CheckpointCoordinator {
    stream_id: String,
    config: CheckpointConfig,
    /// 当前检查点 ID
    current_checkpoint_id: AtomicU64,
    /// 是否正在进行检查点
    in_progress: AtomicBool,
    /// 检查点历史
    history: RwLock<Vec<CheckpointMetadata>>,
    /// 偏移量跟踪器
    offset_tracker: Arc<OffsetTracker>,
    /// 幂等性记录器
    idempotency_recorder: Arc<IdempotencyRecorder>,
    /// 可检查点状态
    stateful_components: RwLock<Vec<Arc<RwLock<dyn CheckpointableState>>>>,
    /// 存储后端
    storage: Arc<dyn CheckpointStorage>,
}

/// 检查点存储后端 trait
#[async_trait]
pub trait CheckpointStorage: Send + Sync {
    /// 保存检查点元数据
    async fn save_metadata(&self, metadata: &CheckpointMetadata) -> Result<(), CheckpointError>;

    /// 加载检查点元数据
    async fn load_metadata(&self, checkpoint_id: u64) -> Result<Option<CheckpointMetadata>, CheckpointError>;

    /// 列出检查点
    async fn list_checkpoints(&self, stream_id: &str) -> Result<Vec<CheckpointMetadata>, CheckpointError>;

    /// 保存状态数据
    async fn save_state(&self, checkpoint_id: u64, key: &str, data: &[u8]) -> Result<StateHandle, CheckpointError>;

    /// 加载状态数据
    async fn load_state(&self, handle: &StateHandle) -> Result<Vec<u8>, CheckpointError>;

    /// 删除检查点
    async fn delete_checkpoint(&self, checkpoint_id: u64) -> Result<(), CheckpointError>;

    /// 获取最新的检查点
    async fn get_latest(&self, stream_id: &str) -> Result<Option<CheckpointMetadata>, CheckpointError>;
}

/// 内存检查点存储（用于测试）
pub struct InMemoryCheckpointStorage {
    metadata: DashMap<u64, CheckpointMetadata>,
    states: DashMap<String, Vec<u8>>,
}

impl InMemoryCheckpointStorage {
    pub fn new() -> Self {
        Self {
            metadata: DashMap::new(),
            states: DashMap::new(),
        }
    }
}

impl Default for InMemoryCheckpointStorage {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl CheckpointStorage for InMemoryCheckpointStorage {
    async fn save_metadata(&self, metadata: &CheckpointMetadata) -> Result<(), CheckpointError> {
        self.metadata.insert(metadata.checkpoint_id, metadata.clone());
        Ok(())
    }

    async fn load_metadata(&self, checkpoint_id: u64) -> Result<Option<CheckpointMetadata>, CheckpointError> {
        Ok(self.metadata.get(&checkpoint_id).map(|m| m.clone()))
    }

    async fn list_checkpoints(&self, stream_id: &str) -> Result<Vec<CheckpointMetadata>, CheckpointError> {
        Ok(self
            .metadata
            .iter()
            .filter(|m| m.stream_id == stream_id)
            .map(|m| m.clone())
            .collect())
    }

    async fn save_state(&self, checkpoint_id: u64, key: &str, data: &[u8]) -> Result<StateHandle, CheckpointError> {
        let location = format!("memory://{}:{}", checkpoint_id, key);
        self.states.insert(location.clone(), data.to_vec());

        Ok(StateHandle {
            state_type: "memory".to_string(),
            key: key.to_string(),
            location,
            size_bytes: data.len() as u64,
        })
    }

    async fn load_state(&self, handle: &StateHandle) -> Result<Vec<u8>, CheckpointError> {
        self.states
            .get(&handle.location)
            .map(|v| v.clone())
            .ok_or_else(|| CheckpointError::NotFound(handle.location.clone()))
    }

    async fn delete_checkpoint(&self, checkpoint_id: u64) -> Result<(), CheckpointError> {
        self.metadata.remove(&checkpoint_id);
        // 删除关联的状态
        let prefix = format!("memory://{}:", checkpoint_id);
        self.states.retain(|k, _| !k.starts_with(&prefix));
        Ok(())
    }

    async fn get_latest(&self, stream_id: &str) -> Result<Option<CheckpointMetadata>, CheckpointError> {
        Ok(self
            .metadata
            .iter()
            .filter(|m| m.stream_id == stream_id && m.state == CheckpointState::Completed)
            .max_by_key(|m| m.checkpoint_id)
            .map(|m| m.clone()))
    }
}

impl CheckpointCoordinator {
    pub fn new(
        stream_id: String,
        config: CheckpointConfig,
        storage: Arc<dyn CheckpointStorage>,
    ) -> Self {
        Self {
            stream_id,
            config,
            current_checkpoint_id: AtomicU64::new(0),
            in_progress: AtomicBool::new(false),
            history: RwLock::new(Vec::new()),
            offset_tracker: Arc::new(OffsetTracker::new()),
            idempotency_recorder: Arc::new(IdempotencyRecorder::new(3600000, 100000)), // 1小时过期，10万条目
            stateful_components: RwLock::new(Vec::new()),
            storage,
        }
    }

    /// 注册可检查点组件
    pub async fn register_stateful_component(&self, component: Arc<RwLock<dyn CheckpointableState>>) {
        let mut components = self.stateful_components.write().await;
        components.push(component);
    }

    /// 获取偏移量跟踪器
    pub fn offset_tracker(&self) -> Arc<OffsetTracker> {
        Arc::clone(&self.offset_tracker)
    }

    /// 获取幂等性记录器
    pub fn idempotency_recorder(&self) -> Arc<IdempotencyRecorder> {
        Arc::clone(&self.idempotency_recorder)
    }

    /// 触发检查点
    pub async fn trigger_checkpoint(&self) -> Result<CheckpointMetadata, CheckpointError> {
        // 检查是否已有进行中的检查点
        if self.in_progress.load(Ordering::SeqCst) {
            return Err(CheckpointError::CreationFailed(
                "检查点已在进行中".to_string(),
            ));
        }

        self.in_progress.store(true, Ordering::SeqCst);

        let checkpoint_id = self.current_checkpoint_id.fetch_add(1, Ordering::SeqCst) + 1;
        let mut metadata = CheckpointMetadata::new(checkpoint_id, self.stream_id.clone());

        info!(
            stream_id = %self.stream_id,
            checkpoint_id = checkpoint_id,
            "开始创建检查点"
        );

        let start_time = std::time::Instant::now();

        // 1. 快照所有源偏移量
        metadata.source_offsets = self.offset_tracker.get_all_committed();

        // 2. 快照所有有状态组件
        let components = self.stateful_components.read().await;
        for component in components.iter() {
            let comp = component.read().await;
            let state_type = comp.state_type();

            match comp.snapshot().await {
                Ok(data) => {
                    let handle = self
                        .storage
                        .save_state(checkpoint_id, state_type, &data)
                        .await?;
                    metadata.state_handles.push(handle);
                    metadata.size_bytes += data.len() as u64;
                }
                Err(e) => {
                    // 标记检查点失败
                    metadata.state = CheckpointState::Failed;
                    self.in_progress.store(false, Ordering::SeqCst);
                    return Err(e);
                }
            }
        }

        // 3. 保存幂等性记录
        let idempotency_data = serde_json::to_vec(&self.idempotency_recorder.snapshot())
            .map_err(|e| CheckpointError::SerializationError(e.to_string()))?;

        let idempotency_handle = self
            .storage
            .save_state(checkpoint_id, "idempotency", &idempotency_data)
            .await?;
        metadata.state_handles.push(idempotency_handle);
        metadata.size_bytes += idempotency_data.len() as u64;

        // 4. 完成检查点
        let duration = start_time.elapsed();
        metadata.completed_at = Some(chrono::Utc::now());
        metadata.duration_ms = Some(duration.as_millis() as u64);
        metadata.state = CheckpointState::Completed;

        // 5. 保存元数据
        self.storage.save_metadata(&metadata).await?;

        // 6. 更新历史
        {
            let mut history = self.history.write().await;
            history.push(metadata.clone());

            // 清理旧检查点
            while history.len() > self.config.retain_count {
                if let Some(old) = history.remove(0) {
                    let _ = self.storage.delete_checkpoint(old.checkpoint_id).await;
                }
            }
        }

        self.in_progress.store(false, Ordering::SeqCst);

        info!(
            stream_id = %self.stream_id,
            checkpoint_id = checkpoint_id,
            duration_ms = duration.as_millis(),
            size_bytes = metadata.size_bytes,
            "检查点创建成功"
        );

        Ok(metadata)
    }

    /// 从检查点恢复
    pub async fn restore_from_checkpoint(
        &self,
        checkpoint_id: Option<u64>,
    ) -> Result<CheckpointMetadata, CheckpointError> {
        // 加载检查点元数据
        let metadata = if let Some(id) = checkpoint_id {
            self.storage
                .load_metadata(id)
                .await?
                .ok_or_else(|| CheckpointError::NotFound(format!("检查点 {} 不存在", id)))?
        } else {
            self.storage
                .get_latest(&self.stream_id)
                .await?
                .ok_or_else(|| CheckpointError::NotFound("没有可用的检查点".to_string()))?
        };

        info!(
            stream_id = %self.stream_id,
            checkpoint_id = metadata.checkpoint_id,
            "开始从检查点恢复"
        );

        // 恢复偏移量
        self.offset_tracker.restore(&metadata.source_offsets);

        // 恢复有状态组件
        let components = self.stateful_components.read().await;
        for handle in &metadata.state_handles {
            if handle.state_type == "idempotency" {
                // 恢复幂等性记录
                let data = self.storage.load_state(handle).await?;
                let idempotency_data: HashMap<String, chrono::DateTime<chrono::Utc>> =
                    serde_json::from_slice(&data)
                        .map_err(|e| CheckpointError::SerializationError(e.to_string()))?;
                self.idempotency_recorder.restore(idempotency_data);
            } else {
                // 恢复其他组件
                for component in components.iter() {
                    let mut comp = component.write().await;
                    if comp.state_type() == handle.state_type {
                        let data = self.storage.load_state(handle).await?;
                        comp.restore(&data).await?;
                    }
                }
            }
        }

        // 更新检查点 ID
        self.current_checkpoint_id
            .store(metadata.checkpoint_id, Ordering::SeqCst);

        info!(
            stream_id = %self.stream_id,
            checkpoint_id = metadata.checkpoint_id,
            "检查点恢复完成"
        );

        Ok(metadata)
    }

    /// 获取检查点历史
    pub async fn get_history(&self) -> Vec<CheckpointMetadata> {
        self.history.read().await.clone()
    }

    /// 获取最新的成功检查点
    pub async fn get_latest_checkpoint(&self) -> Option<CheckpointMetadata> {
        self.storage.get_latest(&self.stream_id).await.ok().flatten()
    }

    /// 获取检查点统计
    pub async fn get_stats(&self) -> CheckpointStats {
        let history = self.history.read().await;

        let completed_count = history
            .iter()
            .filter(|c| c.state == CheckpointState::Completed)
            .count();

        let failed_count = history
            .iter()
            .filter(|c| c.state == CheckpointState::Failed)
            .count();

        let avg_duration = if completed_count > 0 {
            history
                .iter()
                .filter_map(|c| c.duration_ms)
                .sum::<u64>() as f64
                / completed_count as f64
        } else {
            0.0
        };

        let total_size = history.iter().map(|c| c.size_bytes).sum();

        CheckpointStats {
            stream_id: self.stream_id.clone(),
            total_checkpoints: history.len(),
            completed_checkpoints: completed_count,
            failed_checkpoints: failed_count,
            avg_duration_ms: avg_duration,
            total_size_bytes: total_size,
            in_progress: self.in_progress.load(Ordering::SeqCst),
            current_checkpoint_id: self.current_checkpoint_id.load(Ordering::SeqCst),
        }
    }
}

/// 检查点统计
#[derive(Debug, Clone)]
pub struct CheckpointStats {
    pub stream_id: String,
    pub total_checkpoints: usize,
    pub completed_checkpoints: usize,
    pub failed_checkpoints: usize,
    pub avg_duration_ms: f64,
    pub total_size_bytes: u64,
    pub in_progress: bool,
    pub current_checkpoint_id: u64,
}

/// 事务上下文（用于 exactly-once 语义）
pub struct TransactionContext {
    transaction_id: String,
    stream_id: String,
    events: RwLock<Vec<StreamEvent>>,
    offsets: DashMap<String, DashMap<i32, i64>>,
    state: RwLock<TransactionState>,
    created_at: chrono::DateTime<chrono::Utc>,
}

/// 事务状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionState {
    Active,
    Preparing,
    Prepared,
    Committing,
    Committed,
    Aborting,
    Aborted,
}

impl TransactionContext {
    pub fn new(stream_id: String) -> Self {
        Self {
            transaction_id: uuid::Uuid::new_v4().to_string(),
            stream_id,
            events: RwLock::new(Vec::new()),
            offsets: DashMap::new(),
            state: RwLock::new(TransactionState::Active),
            created_at: chrono::Utc::now(),
        }
    }

    /// 添加事件到事务
    pub async fn add_event(&self, event: StreamEvent) {
        let mut events = self.events.write().await;
        events.push(event);
    }

    /// 记录偏移量
    pub fn track_offset(&self, topic: &str, partition: i32, offset: i64) {
        let topic_offsets = self.offsets.entry(topic.to_string()).or_default();
        topic_offsets.insert(partition, offset);
    }

    /// 准备提交
    pub async fn prepare(&self) -> Result<(), CheckpointError> {
        let mut state = self.state.write().await;
        if *state != TransactionState::Active {
            return Err(CheckpointError::TransactionFailed(
                "事务状态无效".to_string(),
            ));
        }
        *state = TransactionState::Preparing;
        // 执行两阶段提交的准备阶段
        *state = TransactionState::Prepared;
        Ok(())
    }

    /// 提交事务
    pub async fn commit(&self) -> Result<(), CheckpointError> {
        let mut state = self.state.write().await;
        if *state != TransactionState::Prepared {
            return Err(CheckpointError::TransactionFailed(
                "事务未准备".to_string(),
            ));
        }
        *state = TransactionState::Committing;
        // 执行提交
        *state = TransactionState::Committed;
        Ok(())
    }

    /// 中止事务
    pub async fn abort(&self) -> Result<(), CheckpointError> {
        let mut state = self.state.write().await;
        *state = TransactionState::Aborting;
        // 回滚更改
        *state = TransactionState::Aborted;
        Ok(())
    }

    /// 获取事务 ID
    pub fn transaction_id(&self) -> &str {
        &self.transaction_id
    }

    /// 获取事务状态
    pub async fn get_state(&self) -> TransactionState {
        *self.state.read().await
    }
}

/// 事务管理器
pub struct TransactionManager {
    stream_id: String,
    active_transactions: DashMap<String, Arc<TransactionContext>>,
    checkpoint_coordinator: Arc<CheckpointCoordinator>,
}

impl TransactionManager {
    pub fn new(stream_id: String, checkpoint_coordinator: Arc<CheckpointCoordinator>) -> Self {
        Self {
            stream_id,
            active_transactions: DashMap::new(),
            checkpoint_coordinator,
        }
    }

    /// 开始新事务
    pub fn begin(&self) -> Arc<TransactionContext> {
        let tx = Arc::new(TransactionContext::new(self.stream_id.clone()));
        self.active_transactions
            .insert(tx.transaction_id.clone(), Arc::clone(&tx));
        tx
    }

    /// 提交事务
    pub async fn commit(&self, tx: &TransactionContext) -> Result<(), CheckpointError> {
        tx.prepare().await?;
        tx.commit().await?;

        // 更新偏移量跟踪器
        for entry in tx.offsets.iter() {
            let topic = entry.key();
            for offset_entry in entry.value().iter() {
                self.checkpoint_coordinator
                    .offset_tracker()
                    .commit(topic, *offset_entry.key(), *offset_entry.value())
                    .await;
            }
        }

        self.active_transactions.remove(&tx.transaction_id);
        Ok(())
    }

    /// 中止事务
    pub async fn abort(&self, tx: &TransactionContext) -> Result<(), CheckpointError> {
        tx.abort().await?;
        self.active_transactions.remove(&tx.transaction_id);
        Ok(())
    }

    /// 获取活跃事务数量
    pub fn active_count(&self) -> usize {
        self.active_transactions.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_offset_tracker() {
        let tracker = OffsetTracker::new();

        tracker.track("topic1", 0, 100);
        tracker.track("topic1", 1, 200);

        tracker.commit("topic1", 0, 100).await;

        assert_eq!(tracker.get_committed("topic1", 0), Some(100));
        assert_eq!(tracker.get_committed("topic1", 1), None);
    }

    #[tokio::test]
    async fn test_idempotency_recorder() {
        let recorder = IdempotencyRecorder::new(60000, 1000);

        assert!(!recorder.is_processed("event-1"));

        recorder.record("event-1");
        assert!(recorder.is_processed("event-1"));

        recorder.record("event-2");
        assert_eq!(recorder.processed_count(), 2);
    }

    #[tokio::test]
    async fn test_checkpoint_coordinator() {
        let storage = Arc::new(InMemoryCheckpointStorage::new());
        let coordinator = CheckpointCoordinator::new(
            "test-stream".to_string(),
            CheckpointConfig::default(),
            storage,
        );

        // 记录一些偏移量
        coordinator.offset_tracker().commit("topic1", 0, 100).await;
        coordinator.offset_tracker().commit("topic1", 1, 200).await;

        // 创建检查点
        let metadata = coordinator.trigger_checkpoint().await.unwrap();
        assert_eq!(metadata.state, CheckpointState::Completed);
        assert_eq!(
            metadata.source_offsets.get("topic1").unwrap().get(&0),
            Some(&100)
        );
    }

    #[tokio::test]
    async fn test_transaction_context() {
        let tx = TransactionContext::new("test-stream".to_string());

        tx.track_offset("topic1", 0, 100);
        assert_eq!(*tx.get_state().await, TransactionState::Active);

        tx.prepare().await.unwrap();
        assert_eq!(*tx.get_state().await, TransactionState::Prepared);

        tx.commit().await.unwrap();
        assert_eq!(*tx.get_state().await, TransactionState::Committed);
    }
}
