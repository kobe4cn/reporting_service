//! 数据访问层
//!
//! 提供流定义、检查点和指标的持久化存储

use crate::models::*;
use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::RwLock;

/// 仓库错误
#[derive(Debug, Error)]
pub enum RepositoryError {
    #[error("未找到: {0}")]
    NotFound(String),

    #[error("已存在: {0}")]
    AlreadyExists(String),

    #[error("数据库错误: {0}")]
    DatabaseError(String),

    #[error("序列化错误: {0}")]
    SerializationError(String),

    #[error("连接错误: {0}")]
    ConnectionError(String),
}

// ==================== 流定义仓库 ====================

/// 流定义仓库 trait
#[async_trait]
pub trait StreamRepository: Send + Sync {
    /// 创建流定义
    async fn create(&self, stream: StreamDefinition) -> Result<StreamDefinition, RepositoryError>;

    /// 获取流定义
    async fn get(&self, id: &str) -> Result<Option<StreamDefinition>, RepositoryError>;

    /// 按租户列出流定义
    async fn list_by_tenant(&self, tenant_id: &str) -> Result<Vec<StreamDefinition>, RepositoryError>;

    /// 更新流定义
    async fn update(&self, stream: StreamDefinition) -> Result<StreamDefinition, RepositoryError>;

    /// 删除流定义
    async fn delete(&self, id: &str) -> Result<(), RepositoryError>;

    /// 按状态列出流定义
    async fn list_by_status(&self, status: StreamStatus) -> Result<Vec<StreamDefinition>, RepositoryError>;

    /// 搜索流定义
    async fn search(
        &self,
        tenant_id: &str,
        query: &StreamSearchQuery,
    ) -> Result<Vec<StreamDefinition>, RepositoryError>;

    /// 统计租户流数量
    async fn count_by_tenant(&self, tenant_id: &str) -> Result<i64, RepositoryError>;
}

/// 流搜索查询
#[derive(Debug, Clone, Default)]
pub struct StreamSearchQuery {
    pub name_contains: Option<String>,
    pub status: Option<StreamStatus>,
    pub source_type: Option<String>,
    pub created_after: Option<chrono::DateTime<chrono::Utc>>,
    pub created_before: Option<chrono::DateTime<chrono::Utc>>,
    pub limit: Option<i32>,
    pub offset: Option<i32>,
}

/// 内存流定义仓库
pub struct InMemoryStreamRepository {
    streams: Arc<RwLock<HashMap<String, StreamDefinition>>>,
}

impl InMemoryStreamRepository {
    pub fn new() -> Self {
        Self {
            streams: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

impl Default for InMemoryStreamRepository {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl StreamRepository for InMemoryStreamRepository {
    async fn create(&self, stream: StreamDefinition) -> Result<StreamDefinition, RepositoryError> {
        let mut streams = self.streams.write().await;
        if streams.contains_key(&stream.id) {
            return Err(RepositoryError::AlreadyExists(stream.id));
        }
        streams.insert(stream.id.clone(), stream.clone());
        Ok(stream)
    }

    async fn get(&self, id: &str) -> Result<Option<StreamDefinition>, RepositoryError> {
        let streams = self.streams.read().await;
        Ok(streams.get(id).cloned())
    }

    async fn list_by_tenant(&self, tenant_id: &str) -> Result<Vec<StreamDefinition>, RepositoryError> {
        let streams = self.streams.read().await;
        Ok(streams
            .values()
            .filter(|s| s.tenant_id == tenant_id)
            .cloned()
            .collect())
    }

    async fn update(&self, stream: StreamDefinition) -> Result<StreamDefinition, RepositoryError> {
        let mut streams = self.streams.write().await;
        if !streams.contains_key(&stream.id) {
            return Err(RepositoryError::NotFound(stream.id));
        }
        streams.insert(stream.id.clone(), stream.clone());
        Ok(stream)
    }

    async fn delete(&self, id: &str) -> Result<(), RepositoryError> {
        let mut streams = self.streams.write().await;
        streams
            .remove(id)
            .ok_or_else(|| RepositoryError::NotFound(id.to_string()))?;
        Ok(())
    }

    async fn list_by_status(&self, status: StreamStatus) -> Result<Vec<StreamDefinition>, RepositoryError> {
        let streams = self.streams.read().await;
        Ok(streams
            .values()
            .filter(|s| s.status == status)
            .cloned()
            .collect())
    }

    async fn search(
        &self,
        tenant_id: &str,
        query: &StreamSearchQuery,
    ) -> Result<Vec<StreamDefinition>, RepositoryError> {
        let streams = self.streams.read().await;
        let mut results: Vec<_> = streams
            .values()
            .filter(|s| s.tenant_id == tenant_id)
            .filter(|s| {
                if let Some(ref name) = query.name_contains {
                    s.name.to_lowercase().contains(&name.to_lowercase())
                } else {
                    true
                }
            })
            .filter(|s| {
                if let Some(status) = query.status {
                    s.status == status
                } else {
                    true
                }
            })
            .filter(|s| {
                if let Some(after) = query.created_after {
                    s.created_at >= after
                } else {
                    true
                }
            })
            .filter(|s| {
                if let Some(before) = query.created_before {
                    s.created_at <= before
                } else {
                    true
                }
            })
            .cloned()
            .collect();

        // 排序（按创建时间降序）
        results.sort_by(|a, b| b.created_at.cmp(&a.created_at));

        // 分页
        let offset = query.offset.unwrap_or(0) as usize;
        let limit = query.limit.unwrap_or(100) as usize;

        Ok(results.into_iter().skip(offset).take(limit).collect())
    }

    async fn count_by_tenant(&self, tenant_id: &str) -> Result<i64, RepositoryError> {
        let streams = self.streams.read().await;
        Ok(streams.values().filter(|s| s.tenant_id == tenant_id).count() as i64)
    }
}

// ==================== 检查点仓库 ====================

/// 检查点仓库 trait
#[async_trait]
pub trait CheckpointRepository: Send + Sync {
    /// 保存检查点
    async fn save(&self, checkpoint: Checkpoint) -> Result<(), RepositoryError>;

    /// 获取最新检查点
    async fn get_latest(
        &self,
        stream_id: &str,
        partition: i32,
    ) -> Result<Option<Checkpoint>, RepositoryError>;

    /// 列出流的所有检查点
    async fn list_by_stream(&self, stream_id: &str) -> Result<Vec<Checkpoint>, RepositoryError>;

    /// 删除流的检查点
    async fn delete_by_stream(&self, stream_id: &str) -> Result<(), RepositoryError>;

    /// 批量保存检查点
    async fn save_batch(&self, checkpoints: Vec<Checkpoint>) -> Result<(), RepositoryError>;
}

/// 内存检查点仓库
pub struct InMemoryCheckpointRepository {
    checkpoints: Arc<RwLock<HashMap<String, Vec<Checkpoint>>>>,
}

impl InMemoryCheckpointRepository {
    pub fn new() -> Self {
        Self {
            checkpoints: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    fn checkpoint_key(stream_id: &str, partition: i32) -> String {
        format!("{}:{}", stream_id, partition)
    }
}

impl Default for InMemoryCheckpointRepository {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl CheckpointRepository for InMemoryCheckpointRepository {
    async fn save(&self, checkpoint: Checkpoint) -> Result<(), RepositoryError> {
        let mut checkpoints = self.checkpoints.write().await;
        let key = Self::checkpoint_key(&checkpoint.stream_id, checkpoint.partition);
        checkpoints
            .entry(key)
            .or_insert_with(Vec::new)
            .push(checkpoint);
        Ok(())
    }

    async fn get_latest(
        &self,
        stream_id: &str,
        partition: i32,
    ) -> Result<Option<Checkpoint>, RepositoryError> {
        let checkpoints = self.checkpoints.read().await;
        let key = Self::checkpoint_key(stream_id, partition);
        Ok(checkpoints
            .get(&key)
            .and_then(|cps| cps.last().cloned()))
    }

    async fn list_by_stream(&self, stream_id: &str) -> Result<Vec<Checkpoint>, RepositoryError> {
        let checkpoints = self.checkpoints.read().await;
        let mut results = Vec::new();
        for (key, cps) in checkpoints.iter() {
            if key.starts_with(&format!("{}:", stream_id)) {
                if let Some(cp) = cps.last() {
                    results.push(cp.clone());
                }
            }
        }
        Ok(results)
    }

    async fn delete_by_stream(&self, stream_id: &str) -> Result<(), RepositoryError> {
        let mut checkpoints = self.checkpoints.write().await;
        let keys_to_remove: Vec<_> = checkpoints
            .keys()
            .filter(|k| k.starts_with(&format!("{}:", stream_id)))
            .cloned()
            .collect();
        for key in keys_to_remove {
            checkpoints.remove(&key);
        }
        Ok(())
    }

    async fn save_batch(&self, batch: Vec<Checkpoint>) -> Result<(), RepositoryError> {
        let mut checkpoints = self.checkpoints.write().await;
        for checkpoint in batch {
            let key = Self::checkpoint_key(&checkpoint.stream_id, checkpoint.partition);
            checkpoints
                .entry(key)
                .or_insert_with(Vec::new)
                .push(checkpoint);
        }
        Ok(())
    }
}

// ==================== 指标仓库 ====================

/// 指标仓库 trait
#[async_trait]
pub trait MetricsRepository: Send + Sync {
    /// 保存指标快照
    async fn save(&self, metrics: StreamMetrics) -> Result<(), RepositoryError>;

    /// 获取最新指标
    async fn get_latest(&self, stream_id: &str) -> Result<Option<StreamMetrics>, RepositoryError>;

    /// 获取指标历史
    async fn get_history(
        &self,
        stream_id: &str,
        from: chrono::DateTime<chrono::Utc>,
        to: chrono::DateTime<chrono::Utc>,
    ) -> Result<Vec<StreamMetrics>, RepositoryError>;

    /// 删除流的指标
    async fn delete_by_stream(&self, stream_id: &str) -> Result<(), RepositoryError>;

    /// 获取聚合指标
    async fn get_aggregated(
        &self,
        stream_id: &str,
        interval: MetricsInterval,
    ) -> Result<AggregatedMetrics, RepositoryError>;
}

/// 指标聚合间隔
#[derive(Debug, Clone, Copy)]
pub enum MetricsInterval {
    Minute,
    Hour,
    Day,
}

/// 聚合指标
#[derive(Debug, Clone, Default)]
pub struct AggregatedMetrics {
    pub stream_id: String,
    pub total_events_processed: i64,
    pub total_events_failed: i64,
    pub avg_events_per_second: f64,
    pub avg_latency_ms: f64,
    pub max_latency_ms: f64,
    pub min_latency_ms: f64,
    pub uptime_percentage: f64,
}

/// 带时间戳的指标
#[derive(Debug, Clone)]
struct TimestampedMetrics {
    metrics: StreamMetrics,
    timestamp: chrono::DateTime<chrono::Utc>,
}

/// 内存指标仓库
pub struct InMemoryMetricsRepository {
    metrics: Arc<RwLock<HashMap<String, Vec<TimestampedMetrics>>>>,
    max_history_size: usize,
}

impl InMemoryMetricsRepository {
    pub fn new() -> Self {
        Self {
            metrics: Arc::new(RwLock::new(HashMap::new())),
            max_history_size: 1000,
        }
    }

    pub fn with_max_history(max_history_size: usize) -> Self {
        Self {
            metrics: Arc::new(RwLock::new(HashMap::new())),
            max_history_size,
        }
    }
}

impl Default for InMemoryMetricsRepository {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl MetricsRepository for InMemoryMetricsRepository {
    async fn save(&self, metrics: StreamMetrics) -> Result<(), RepositoryError> {
        let mut all_metrics = self.metrics.write().await;
        let history = all_metrics
            .entry(metrics.stream_id.clone())
            .or_insert_with(Vec::new);

        history.push(TimestampedMetrics {
            metrics,
            timestamp: chrono::Utc::now(),
        });

        // 限制历史大小
        if history.len() > self.max_history_size {
            history.remove(0);
        }

        Ok(())
    }

    async fn get_latest(&self, stream_id: &str) -> Result<Option<StreamMetrics>, RepositoryError> {
        let all_metrics = self.metrics.read().await;
        Ok(all_metrics
            .get(stream_id)
            .and_then(|h| h.last())
            .map(|tm| tm.metrics.clone()))
    }

    async fn get_history(
        &self,
        stream_id: &str,
        from: chrono::DateTime<chrono::Utc>,
        to: chrono::DateTime<chrono::Utc>,
    ) -> Result<Vec<StreamMetrics>, RepositoryError> {
        let all_metrics = self.metrics.read().await;
        Ok(all_metrics
            .get(stream_id)
            .map(|h| {
                h.iter()
                    .filter(|tm| tm.timestamp >= from && tm.timestamp <= to)
                    .map(|tm| tm.metrics.clone())
                    .collect()
            })
            .unwrap_or_default())
    }

    async fn delete_by_stream(&self, stream_id: &str) -> Result<(), RepositoryError> {
        let mut all_metrics = self.metrics.write().await;
        all_metrics.remove(stream_id);
        Ok(())
    }

    async fn get_aggregated(
        &self,
        stream_id: &str,
        _interval: MetricsInterval,
    ) -> Result<AggregatedMetrics, RepositoryError> {
        let all_metrics = self.metrics.read().await;
        let history = all_metrics.get(stream_id);

        match history {
            Some(h) if !h.is_empty() => {
                let mut aggregated = AggregatedMetrics {
                    stream_id: stream_id.to_string(),
                    ..Default::default()
                };

                let mut total_latency = 0.0;
                let mut max_latency = f64::MIN;
                let mut min_latency = f64::MAX;
                let mut total_eps = 0.0;

                for tm in h {
                    aggregated.total_events_processed += tm.metrics.events_processed;
                    aggregated.total_events_failed += tm.metrics.events_failed;
                    total_latency += tm.metrics.processing_latency_ms;
                    total_eps += tm.metrics.events_per_second;

                    if tm.metrics.processing_latency_ms > max_latency {
                        max_latency = tm.metrics.processing_latency_ms;
                    }
                    if tm.metrics.processing_latency_ms < min_latency {
                        min_latency = tm.metrics.processing_latency_ms;
                    }
                }

                let count = h.len() as f64;
                aggregated.avg_latency_ms = total_latency / count;
                aggregated.avg_events_per_second = total_eps / count;
                aggregated.max_latency_ms = max_latency;
                aggregated.min_latency_ms = if min_latency == f64::MAX { 0.0 } else { min_latency };

                Ok(aggregated)
            }
            _ => Ok(AggregatedMetrics {
                stream_id: stream_id.to_string(),
                ..Default::default()
            }),
        }
    }
}

// ==================== 运行状态仓库 ====================

/// 运行状态仓库 trait
#[async_trait]
pub trait RuntimeStateRepository: Send + Sync {
    /// 保存运行状态
    async fn save(&self, state: StreamRuntimeState) -> Result<(), RepositoryError>;

    /// 获取运行状态
    async fn get(&self, stream_id: &str) -> Result<Option<StreamRuntimeState>, RepositoryError>;

    /// 更新状态字段
    async fn update_status(
        &self,
        stream_id: &str,
        status: StreamStatus,
    ) -> Result<(), RepositoryError>;

    /// 记录错误
    async fn record_error(&self, stream_id: &str, error: String) -> Result<(), RepositoryError>;

    /// 删除运行状态
    async fn delete(&self, stream_id: &str) -> Result<(), RepositoryError>;

    /// 列出所有运行中的流
    async fn list_running(&self) -> Result<Vec<StreamRuntimeState>, RepositoryError>;
}

/// 内存运行状态仓库
pub struct InMemoryRuntimeStateRepository {
    states: Arc<RwLock<HashMap<String, StreamRuntimeState>>>,
}

impl InMemoryRuntimeStateRepository {
    pub fn new() -> Self {
        Self {
            states: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

impl Default for InMemoryRuntimeStateRepository {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl RuntimeStateRepository for InMemoryRuntimeStateRepository {
    async fn save(&self, state: StreamRuntimeState) -> Result<(), RepositoryError> {
        let mut states = self.states.write().await;
        states.insert(state.stream_id.clone(), state);
        Ok(())
    }

    async fn get(&self, stream_id: &str) -> Result<Option<StreamRuntimeState>, RepositoryError> {
        let states = self.states.read().await;
        Ok(states.get(stream_id).cloned())
    }

    async fn update_status(
        &self,
        stream_id: &str,
        status: StreamStatus,
    ) -> Result<(), RepositoryError> {
        let mut states = self.states.write().await;
        if let Some(state) = states.get_mut(stream_id) {
            state.status = status;
            match status {
                StreamStatus::Running => {
                    state.started_at = Some(chrono::Utc::now());
                    state.stopped_at = None;
                }
                StreamStatus::Stopped | StreamStatus::Failed => {
                    state.stopped_at = Some(chrono::Utc::now());
                }
                _ => {}
            }
            Ok(())
        } else {
            Err(RepositoryError::NotFound(stream_id.to_string()))
        }
    }

    async fn record_error(&self, stream_id: &str, error: String) -> Result<(), RepositoryError> {
        let mut states = self.states.write().await;
        if let Some(state) = states.get_mut(stream_id) {
            state.last_error = Some(error);
            state.status = StreamStatus::Failed;
            state.stopped_at = Some(chrono::Utc::now());
            Ok(())
        } else {
            Err(RepositoryError::NotFound(stream_id.to_string()))
        }
    }

    async fn delete(&self, stream_id: &str) -> Result<(), RepositoryError> {
        let mut states = self.states.write().await;
        states.remove(stream_id);
        Ok(())
    }

    async fn list_running(&self) -> Result<Vec<StreamRuntimeState>, RepositoryError> {
        let states = self.states.read().await;
        Ok(states
            .values()
            .filter(|s| s.status == StreamStatus::Running)
            .cloned()
            .collect())
    }
}

// ==================== 仓库工厂 ====================

/// 仓库集合
pub struct Repositories {
    pub streams: Arc<dyn StreamRepository>,
    pub checkpoints: Arc<dyn CheckpointRepository>,
    pub metrics: Arc<dyn MetricsRepository>,
    pub runtime_states: Arc<dyn RuntimeStateRepository>,
}

impl Repositories {
    /// 创建内存仓库集合（用于开发和测试）
    pub fn in_memory() -> Self {
        Self {
            streams: Arc::new(InMemoryStreamRepository::new()),
            checkpoints: Arc::new(InMemoryCheckpointRepository::new()),
            metrics: Arc::new(InMemoryMetricsRepository::new()),
            runtime_states: Arc::new(InMemoryRuntimeStateRepository::new()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_stream_repository_crud() {
        let repo = InMemoryStreamRepository::new();

        let stream = StreamDefinition {
            id: "stream-1".to_string(),
            tenant_id: "tenant-1".to_string(),
            name: "Test Stream".to_string(),
            description: None,
            source: SourceConfig::Http(HttpSourceConfig {
                url: "https://api.example.com".to_string(),
                method: "GET".to_string(),
                headers: HashMap::new(),
                body: None,
                poll_interval_ms: 1000,
                timeout_ms: Some(5000),
                message_format: MessageFormat::Json,
            }),
            processing: ProcessingPipeline {
                steps: vec![],
                error_handling: ErrorHandling {
                    strategy: ErrorStrategy::Skip,
                    dead_letter_sink: None,
                    max_retries: None,
                    retry_delay_ms: None,
                },
                parallelism: None,
            },
            sinks: vec![],
            status: StreamStatus::Created,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            created_by: "user-1".to_string(),
        };

        // Create
        let created = repo.create(stream.clone()).await.unwrap();
        assert_eq!(created.id, "stream-1");

        // Get
        let fetched = repo.get("stream-1").await.unwrap();
        assert!(fetched.is_some());

        // Update
        let mut updated = stream.clone();
        updated.name = "Updated Stream".to_string();
        let result = repo.update(updated).await.unwrap();
        assert_eq!(result.name, "Updated Stream");

        // Delete
        repo.delete("stream-1").await.unwrap();
        let deleted = repo.get("stream-1").await.unwrap();
        assert!(deleted.is_none());
    }

    #[tokio::test]
    async fn test_checkpoint_repository() {
        let repo = InMemoryCheckpointRepository::new();

        let checkpoint = Checkpoint {
            stream_id: "stream-1".to_string(),
            partition: 0,
            offset: 100,
            timestamp: chrono::Utc::now(),
            metadata: HashMap::new(),
        };

        repo.save(checkpoint.clone()).await.unwrap();

        let latest = repo.get_latest("stream-1", 0).await.unwrap();
        assert!(latest.is_some());
        assert_eq!(latest.unwrap().offset, 100);
    }

    #[tokio::test]
    async fn test_metrics_repository() {
        let repo = InMemoryMetricsRepository::new();

        let metrics = StreamMetrics {
            stream_id: "stream-1".to_string(),
            events_processed: 1000,
            events_failed: 10,
            events_per_second: 50.0,
            processing_latency_ms: 5.0,
            backpressure: 0.1,
            memory_usage_bytes: 1024 * 1024,
            last_event_time: Some(chrono::Utc::now()),
            lag: None,
        };

        repo.save(metrics).await.unwrap();

        let latest = repo.get_latest("stream-1").await.unwrap();
        assert!(latest.is_some());
        assert_eq!(latest.unwrap().events_processed, 1000);
    }

    #[tokio::test]
    async fn test_runtime_state_repository() {
        let repo = InMemoryRuntimeStateRepository::new();

        let state = StreamRuntimeState {
            stream_id: "stream-1".to_string(),
            status: StreamStatus::Running,
            started_at: Some(chrono::Utc::now()),
            stopped_at: None,
            last_error: None,
            metrics: StreamMetrics {
                stream_id: "stream-1".to_string(),
                events_processed: 0,
                events_failed: 0,
                events_per_second: 0.0,
                processing_latency_ms: 0.0,
                backpressure: 0.0,
                memory_usage_bytes: 0,
                last_event_time: None,
                lag: None,
            },
            checkpoints: vec![],
        };

        repo.save(state).await.unwrap();

        let running = repo.list_running().await.unwrap();
        assert_eq!(running.len(), 1);

        repo.update_status("stream-1", StreamStatus::Stopped)
            .await
            .unwrap();

        let running_after = repo.list_running().await.unwrap();
        assert_eq!(running_after.len(), 0);
    }
}
