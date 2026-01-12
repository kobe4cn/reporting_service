//! 流处理服务业务逻辑层

use crate::models::*;
use crate::processing::PipelineExecutor;
use crate::sinks::{create_sink, EventSink, SinkError};
use crate::sources::{create_source, EventSource, SourceError};
use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::RwLock;

/// 流处理服务错误
#[derive(Debug, Error)]
pub enum StreamingError {
    #[error("流未找到: {0}")]
    StreamNotFound(String),

    #[error("流已存在: {0}")]
    StreamExists(String),

    #[error("无效操作: {0}")]
    InvalidOperation(String),

    #[error("源错误: {0}")]
    SourceError(#[from] SourceError),

    #[error("Sink 错误: {0}")]
    SinkError(#[from] SinkError),

    #[error("处理错误: {0}")]
    ProcessingError(String),

    #[error("配置错误: {0}")]
    ConfigError(String),
}

/// 流处理服务
pub struct StreamingService {
    streams: Arc<RwLock<HashMap<String, StreamDefinition>>>,
    runners: Arc<RwLock<HashMap<String, StreamRunner>>>,
    metrics: Arc<RwLock<HashMap<String, StreamMetrics>>>,
}

/// 流运行器
struct StreamRunner {
    source: Box<dyn EventSource>,
    pipeline: PipelineExecutor,
    sinks: Vec<Box<dyn EventSink>>,
    status: StreamStatus,
    handle: Option<tokio::task::JoinHandle<()>>,
}

impl StreamingService {
    pub fn new() -> Self {
        Self {
            streams: Arc::new(RwLock::new(HashMap::new())),
            runners: Arc::new(RwLock::new(HashMap::new())),
            metrics: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// 创建流定义
    pub async fn create_stream(
        &self,
        tenant_id: &str,
        user_id: &str,
        request: CreateStreamRequest,
    ) -> Result<StreamDefinition, StreamingError> {
        let now = chrono::Utc::now();
        let stream = StreamDefinition {
            id: uuid::Uuid::new_v4().to_string(),
            tenant_id: tenant_id.to_string(),
            name: request.name,
            description: request.description,
            source: request.source,
            processing: request.processing,
            sinks: request.sinks,
            status: StreamStatus::Created,
            created_at: now,
            updated_at: now,
            created_by: user_id.to_string(),
        };

        let mut streams = self.streams.write().await;
        streams.insert(stream.id.clone(), stream.clone());

        // 初始化指标
        let mut metrics = self.metrics.write().await;
        metrics.insert(
            stream.id.clone(),
            StreamMetrics {
                stream_id: stream.id.clone(),
                events_processed: 0,
                events_failed: 0,
                events_per_second: 0.0,
                processing_latency_ms: 0.0,
                backpressure: 0.0,
                memory_usage_bytes: 0,
                last_event_time: None,
                lag: None,
            },
        );

        Ok(stream)
    }

    /// 获取流定义
    pub async fn get_stream(&self, id: &str) -> Option<StreamDefinition> {
        let streams = self.streams.read().await;
        streams.get(id).cloned()
    }

    /// 列出流定义
    pub async fn list_streams(&self, tenant_id: &str) -> Vec<StreamDefinition> {
        let streams = self.streams.read().await;
        streams
            .values()
            .filter(|s| s.tenant_id == tenant_id)
            .cloned()
            .collect()
    }

    /// 更新流定义
    pub async fn update_stream(
        &self,
        id: &str,
        request: UpdateStreamRequest,
    ) -> Result<StreamDefinition, StreamingError> {
        let mut streams = self.streams.write().await;
        let stream = streams
            .get_mut(id)
            .ok_or_else(|| StreamingError::StreamNotFound(id.to_string()))?;

        // 检查流是否正在运行
        if stream.status == StreamStatus::Running {
            return Err(StreamingError::InvalidOperation(
                "Cannot update running stream".to_string(),
            ));
        }

        if let Some(name) = request.name {
            stream.name = name;
        }
        if let Some(description) = request.description {
            stream.description = Some(description);
        }
        if let Some(processing) = request.processing {
            stream.processing = processing;
        }
        if let Some(sinks) = request.sinks {
            stream.sinks = sinks;
        }

        stream.updated_at = chrono::Utc::now();

        Ok(stream.clone())
    }

    /// 删除流定义
    pub async fn delete_stream(&self, id: &str) -> Result<(), StreamingError> {
        // 先停止流
        self.stop_stream(id).await.ok();

        let mut streams = self.streams.write().await;
        streams
            .remove(id)
            .ok_or_else(|| StreamingError::StreamNotFound(id.to_string()))?;

        let mut metrics = self.metrics.write().await;
        metrics.remove(id);

        Ok(())
    }

    /// 启动流
    pub async fn start_stream(&self, id: &str) -> Result<(), StreamingError> {
        let mut streams = self.streams.write().await;
        let stream = streams
            .get_mut(id)
            .ok_or_else(|| StreamingError::StreamNotFound(id.to_string()))?;

        if stream.status == StreamStatus::Running {
            return Err(StreamingError::InvalidOperation(
                "Stream is already running".to_string(),
            ));
        }

        // 创建源
        let mut source = create_source(&stream.source)?;
        source.start().await?;

        // 创建处理管道
        let pipeline = PipelineExecutor::new(&stream.processing)
            .map_err(|e| StreamingError::ProcessingError(e.to_string()))?;

        // 创建 Sinks
        let mut sinks: Vec<Box<dyn EventSink>> = Vec::new();
        for sink_config in &stream.sinks {
            let mut sink = create_sink(sink_config)?;
            sink.start().await?;
            sinks.push(sink);
        }

        stream.status = StreamStatus::Running;

        // 创建运行器
        let runner = StreamRunner {
            source,
            pipeline,
            sinks,
            status: StreamStatus::Running,
            handle: None,
        };

        let mut runners = self.runners.write().await;
        runners.insert(id.to_string(), runner);

        // 启动处理循环
        self.start_processing_loop(id.to_string()).await;

        Ok(())
    }

    /// 停止流
    pub async fn stop_stream(&self, id: &str) -> Result<(), StreamingError> {
        let mut streams = self.streams.write().await;
        let stream = streams
            .get_mut(id)
            .ok_or_else(|| StreamingError::StreamNotFound(id.to_string()))?;

        if stream.status != StreamStatus::Running && stream.status != StreamStatus::Paused {
            return Err(StreamingError::InvalidOperation(
                "Stream is not running".to_string(),
            ));
        }

        stream.status = StreamStatus::Stopped;

        // 停止运行器
        let mut runners = self.runners.write().await;
        if let Some(mut runner) = runners.remove(id) {
            runner.status = StreamStatus::Stopped;
            runner.source.stop().await?;
            for sink in &mut runner.sinks {
                sink.stop().await?;
            }
            if let Some(handle) = runner.handle {
                handle.abort();
            }
        }

        Ok(())
    }

    /// 暂停流
    pub async fn pause_stream(&self, id: &str) -> Result<(), StreamingError> {
        let mut streams = self.streams.write().await;
        let stream = streams
            .get_mut(id)
            .ok_or_else(|| StreamingError::StreamNotFound(id.to_string()))?;

        if stream.status != StreamStatus::Running {
            return Err(StreamingError::InvalidOperation(
                "Stream is not running".to_string(),
            ));
        }

        stream.status = StreamStatus::Paused;

        let mut runners = self.runners.write().await;
        if let Some(runner) = runners.get_mut(id) {
            runner.status = StreamStatus::Paused;
        }

        Ok(())
    }

    /// 恢复流
    pub async fn resume_stream(&self, id: &str) -> Result<(), StreamingError> {
        let mut streams = self.streams.write().await;
        let stream = streams
            .get_mut(id)
            .ok_or_else(|| StreamingError::StreamNotFound(id.to_string()))?;

        if stream.status != StreamStatus::Paused {
            return Err(StreamingError::InvalidOperation(
                "Stream is not paused".to_string(),
            ));
        }

        stream.status = StreamStatus::Running;

        let mut runners = self.runners.write().await;
        if let Some(runner) = runners.get_mut(id) {
            runner.status = StreamStatus::Running;
        }

        Ok(())
    }

    /// 执行流操作
    pub async fn execute_action(
        &self,
        id: &str,
        action: StreamAction,
    ) -> Result<(), StreamingError> {
        match action {
            StreamAction::Start => self.start_stream(id).await,
            StreamAction::Stop => self.stop_stream(id).await,
            StreamAction::Pause => self.pause_stream(id).await,
            StreamAction::Resume => self.resume_stream(id).await,
            StreamAction::Restart => {
                self.stop_stream(id).await?;
                self.start_stream(id).await
            }
        }
    }

    /// 获取流指标
    pub async fn get_metrics(&self, id: &str) -> Option<StreamMetrics> {
        let metrics = self.metrics.read().await;
        metrics.get(id).cloned()
    }

    /// 获取流运行状态
    pub async fn get_runtime_state(&self, id: &str) -> Option<StreamRuntimeState> {
        let streams = self.streams.read().await;
        let stream = streams.get(id)?;

        let metrics = self.metrics.read().await;
        let stream_metrics = metrics.get(id)?;

        Some(StreamRuntimeState {
            stream_id: id.to_string(),
            status: stream.status,
            started_at: None, // 需要跟踪
            stopped_at: None,
            last_error: None,
            metrics: stream_metrics.clone(),
            checkpoints: vec![],
        })
    }

    /// 启动处理循环
    async fn start_processing_loop(&self, stream_id: String) {
        let runners = Arc::clone(&self.runners);
        let metrics = Arc::clone(&self.metrics);

        tokio::spawn(async move {
            loop {
                // 获取运行器
                let should_continue = {
                    let runners_guard = runners.read().await;
                    if let Some(runner) = runners_guard.get(&stream_id) {
                        runner.status == StreamStatus::Running
                    } else {
                        false
                    }
                };

                if !should_continue {
                    break;
                }

                // 处理事件（简化实现）
                // 实际应从源读取事件，通过管道处理，写入 sinks

                // 更新指标
                {
                    let mut metrics_guard = metrics.write().await;
                    if let Some(m) = metrics_guard.get_mut(&stream_id) {
                        m.events_processed += 1;
                        m.last_event_time = Some(chrono::Utc::now());
                    }
                }

                tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
            }
        });
    }
}

impl Default for StreamingService {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_create_stream() {
        let service = StreamingService::new();

        let request = CreateStreamRequest {
            name: "Test Stream".to_string(),
            description: Some("A test stream".to_string()),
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
        };

        let stream = service
            .create_stream("tenant-1", "user-1", request)
            .await
            .unwrap();

        assert_eq!(stream.name, "Test Stream");
        assert_eq!(stream.status, StreamStatus::Created);

        let fetched = service.get_stream(&stream.id).await;
        assert!(fetched.is_some());
    }
}
