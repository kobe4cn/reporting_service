//! 事件源实现
//!
//! 提供各种数据源的事件流读取能力

use crate::models::*;
use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::mpsc;

/// 数据源错误
#[derive(Debug, Error)]
pub enum SourceError {
    #[error("连接失败: {0}")]
    ConnectionError(String),

    #[error("配置错误: {0}")]
    ConfigError(String),

    #[error("读取错误: {0}")]
    ReadError(String),

    #[error("解析错误: {0}")]
    ParseError(String),

    #[error("认证失败: {0}")]
    AuthError(String),

    #[error("超时")]
    Timeout,

    #[error("源已关闭")]
    Closed,
}

/// 事件源 trait
#[async_trait]
pub trait EventSource: Send + Sync {
    /// 启动源
    async fn start(&mut self) -> Result<(), SourceError>;

    /// 停止源
    async fn stop(&mut self) -> Result<(), SourceError>;

    /// 读取下一批事件
    async fn poll(&mut self) -> Result<Vec<StreamEvent>, SourceError>;

    /// 提交偏移量
    async fn commit(&mut self, checkpoint: &Checkpoint) -> Result<(), SourceError>;

    /// 获取当前状态
    fn status(&self) -> SourceStatus;
}

/// 源状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceStatus {
    Created,
    Running,
    Paused,
    Stopped,
    Failed,
}

/// 创建事件源
pub fn create_source(config: &SourceConfig) -> Result<Box<dyn EventSource>, SourceError> {
    match config {
        SourceConfig::Kafka(cfg) => Ok(Box::new(KafkaSource::new(cfg.clone())?)),
        SourceConfig::Websocket(cfg) => Ok(Box::new(WebsocketSource::new(cfg.clone())?)),
        SourceConfig::Http(cfg) => Ok(Box::new(HttpSource::new(cfg.clone())?)),
        SourceConfig::Database(cfg) => Ok(Box::new(DatabaseSource::new(cfg.clone())?)),
        SourceConfig::File(cfg) => Ok(Box::new(FileSource::new(cfg.clone())?)),
        SourceConfig::Custom(cfg) => Err(SourceError::ConfigError(format!(
            "Custom source {} not implemented",
            cfg.plugin_id
        ))),
    }
}

// ==================== Kafka 数据源 ====================

/// Kafka 数据源
pub struct KafkaSource {
    config: KafkaSourceConfig,
    status: SourceStatus,
    current_offset: i64,
}

impl KafkaSource {
    pub fn new(config: KafkaSourceConfig) -> Result<Self, SourceError> {
        Ok(Self {
            config,
            status: SourceStatus::Created,
            current_offset: 0,
        })
    }
}

#[async_trait]
impl EventSource for KafkaSource {
    async fn start(&mut self) -> Result<(), SourceError> {
        // 实际实现应使用 rdkafka
        self.status = SourceStatus::Running;
        Ok(())
    }

    async fn stop(&mut self) -> Result<(), SourceError> {
        self.status = SourceStatus::Stopped;
        Ok(())
    }

    async fn poll(&mut self) -> Result<Vec<StreamEvent>, SourceError> {
        if self.status != SourceStatus::Running {
            return Err(SourceError::Closed);
        }

        // 模拟事件生成（实际应从 Kafka 读取）
        let event = StreamEvent {
            id: uuid::Uuid::new_v4().to_string(),
            stream_id: String::new(),
            timestamp: chrono::Utc::now(),
            key: Some(format!("key-{}", self.current_offset)),
            payload: serde_json::json!({
                "offset": self.current_offset,
                "topic": self.config.topic,
            }),
            metadata: EventMetadata {
                source_partition: Some(0),
                source_offset: Some(self.current_offset),
                processing_time: None,
                headers: HashMap::new(),
            },
        };

        self.current_offset += 1;
        Ok(vec![event])
    }

    async fn commit(&mut self, checkpoint: &Checkpoint) -> Result<(), SourceError> {
        self.current_offset = checkpoint.offset;
        Ok(())
    }

    fn status(&self) -> SourceStatus {
        self.status
    }
}

// ==================== WebSocket 数据源 ====================

/// WebSocket 数据源
pub struct WebsocketSource {
    config: WebsocketSourceConfig,
    status: SourceStatus,
    receiver: Option<mpsc::Receiver<StreamEvent>>,
}

impl WebsocketSource {
    pub fn new(config: WebsocketSourceConfig) -> Result<Self, SourceError> {
        Ok(Self {
            config,
            status: SourceStatus::Created,
            receiver: None,
        })
    }
}

#[async_trait]
impl EventSource for WebsocketSource {
    async fn start(&mut self) -> Result<(), SourceError> {
        // 实际实现应使用 tokio-tungstenite
        let (tx, rx) = mpsc::channel(1000);
        self.receiver = Some(rx);
        self.status = SourceStatus::Running;

        // 模拟 WebSocket 连接
        let url = self.config.url.clone();
        let format = self.config.message_format;
        tokio::spawn(async move {
            // 实际应建立 WebSocket 连接并转发消息
            let _ = (url, format, tx);
        });

        Ok(())
    }

    async fn stop(&mut self) -> Result<(), SourceError> {
        self.receiver = None;
        self.status = SourceStatus::Stopped;
        Ok(())
    }

    async fn poll(&mut self) -> Result<Vec<StreamEvent>, SourceError> {
        if let Some(rx) = &mut self.receiver {
            match rx.try_recv() {
                Ok(event) => Ok(vec![event]),
                Err(mpsc::error::TryRecvError::Empty) => Ok(vec![]),
                Err(mpsc::error::TryRecvError::Disconnected) => Err(SourceError::Closed),
            }
        } else {
            Err(SourceError::Closed)
        }
    }

    async fn commit(&mut self, _checkpoint: &Checkpoint) -> Result<(), SourceError> {
        // WebSocket 源无需提交偏移量
        Ok(())
    }

    fn status(&self) -> SourceStatus {
        self.status
    }
}

// ==================== HTTP 数据源 ====================

/// HTTP 轮询数据源
pub struct HttpSource {
    config: HttpSourceConfig,
    status: SourceStatus,
    http_client: reqwest::Client,
    last_poll: Option<chrono::DateTime<chrono::Utc>>,
}

impl HttpSource {
    pub fn new(config: HttpSourceConfig) -> Result<Self, SourceError> {
        let timeout = config.timeout_ms.unwrap_or(30000) as u64;
        let http_client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_millis(timeout))
            .build()
            .map_err(|e| SourceError::ConfigError(e.to_string()))?;

        Ok(Self {
            config,
            status: SourceStatus::Created,
            http_client,
            last_poll: None,
        })
    }
}

#[async_trait]
impl EventSource for HttpSource {
    async fn start(&mut self) -> Result<(), SourceError> {
        self.status = SourceStatus::Running;
        Ok(())
    }

    async fn stop(&mut self) -> Result<(), SourceError> {
        self.status = SourceStatus::Stopped;
        Ok(())
    }

    async fn poll(&mut self) -> Result<Vec<StreamEvent>, SourceError> {
        if self.status != SourceStatus::Running {
            return Err(SourceError::Closed);
        }

        // 检查轮询间隔
        if let Some(last) = self.last_poll {
            let elapsed = chrono::Utc::now() - last;
            if elapsed.num_milliseconds() < self.config.poll_interval_ms {
                return Ok(vec![]);
            }
        }

        // 构建请求
        let mut request = match self.config.method.to_uppercase().as_str() {
            "GET" => self.http_client.get(&self.config.url),
            "POST" => self.http_client.post(&self.config.url),
            _ => return Err(SourceError::ConfigError("Invalid HTTP method".to_string())),
        };

        for (key, value) in &self.config.headers {
            request = request.header(key, value);
        }

        if let Some(body) = &self.config.body {
            request = request.body(body.clone());
        }

        // 发送请求
        let response = request
            .send()
            .await
            .map_err(|e| SourceError::ReadError(e.to_string()))?;

        if !response.status().is_success() {
            return Err(SourceError::ReadError(format!(
                "HTTP error: {}",
                response.status()
            )));
        }

        let body = response
            .text()
            .await
            .map_err(|e| SourceError::ReadError(e.to_string()))?;

        // 解析响应
        let payload: serde_json::Value = match self.config.message_format {
            MessageFormat::Json => {
                serde_json::from_str(&body).map_err(|e| SourceError::ParseError(e.to_string()))?
            }
            MessageFormat::Text => serde_json::json!({"text": body}),
            _ => serde_json::json!({"raw": body}),
        };

        self.last_poll = Some(chrono::Utc::now());

        let event = StreamEvent {
            id: uuid::Uuid::new_v4().to_string(),
            stream_id: String::new(),
            timestamp: chrono::Utc::now(),
            key: None,
            payload,
            metadata: EventMetadata {
                source_partition: None,
                source_offset: None,
                processing_time: None,
                headers: HashMap::new(),
            },
        };

        Ok(vec![event])
    }

    async fn commit(&mut self, _checkpoint: &Checkpoint) -> Result<(), SourceError> {
        Ok(())
    }

    fn status(&self) -> SourceStatus {
        self.status
    }
}

// ==================== 数据库 CDC 数据源 ====================

/// 数据库 CDC 数据源
pub struct DatabaseSource {
    config: DatabaseSourceConfig,
    status: SourceStatus,
    last_value: Option<serde_json::Value>,
}

impl DatabaseSource {
    pub fn new(config: DatabaseSourceConfig) -> Result<Self, SourceError> {
        Ok(Self {
            config,
            status: SourceStatus::Created,
            last_value: None,
        })
    }
}

#[async_trait]
impl EventSource for DatabaseSource {
    async fn start(&mut self) -> Result<(), SourceError> {
        // 实际应建立数据库连接
        self.status = SourceStatus::Running;
        Ok(())
    }

    async fn stop(&mut self) -> Result<(), SourceError> {
        self.status = SourceStatus::Stopped;
        Ok(())
    }

    async fn poll(&mut self) -> Result<Vec<StreamEvent>, SourceError> {
        if self.status != SourceStatus::Running {
            return Err(SourceError::Closed);
        }

        // 实际应执行增量查询
        // SELECT * FROM table WHERE incremental_column > last_value
        Ok(vec![])
    }

    async fn commit(&mut self, checkpoint: &Checkpoint) -> Result<(), SourceError> {
        if let Some(last_val) = checkpoint.metadata.get("last_value") {
            self.last_value = Some(serde_json::json!(last_val));
        }
        Ok(())
    }

    fn status(&self) -> SourceStatus {
        self.status
    }
}

// ==================== 文件数据源 ====================

/// 文件数据源
pub struct FileSource {
    config: FileSourceConfig,
    status: SourceStatus,
    current_position: u64,
}

impl FileSource {
    pub fn new(config: FileSourceConfig) -> Result<Self, SourceError> {
        Ok(Self {
            config,
            status: SourceStatus::Created,
            current_position: 0,
        })
    }
}

#[async_trait]
impl EventSource for FileSource {
    async fn start(&mut self) -> Result<(), SourceError> {
        // 检查文件是否存在
        if !std::path::Path::new(&self.config.path).exists() {
            return Err(SourceError::ConfigError(format!(
                "File not found: {}",
                self.config.path
            )));
        }
        self.status = SourceStatus::Running;
        Ok(())
    }

    async fn stop(&mut self) -> Result<(), SourceError> {
        self.status = SourceStatus::Stopped;
        Ok(())
    }

    async fn poll(&mut self) -> Result<Vec<StreamEvent>, SourceError> {
        if self.status != SourceStatus::Running {
            return Err(SourceError::Closed);
        }

        // 实际应读取文件内容
        // 支持增量读取（watch_mode）或批量读取
        Ok(vec![])
    }

    async fn commit(&mut self, checkpoint: &Checkpoint) -> Result<(), SourceError> {
        self.current_position = checkpoint.offset as u64;
        Ok(())
    }

    fn status(&self) -> SourceStatus {
        self.status
    }
}

// ==================== 源管理器 ====================

/// 源管理器
pub struct SourceManager {
    sources: HashMap<String, Arc<tokio::sync::RwLock<Box<dyn EventSource>>>>,
}

impl SourceManager {
    pub fn new() -> Self {
        Self {
            sources: HashMap::new(),
        }
    }

    /// 注册源
    pub fn register(
        &mut self,
        stream_id: &str,
        config: &SourceConfig,
    ) -> Result<(), SourceError> {
        let source = create_source(config)?;
        self.sources.insert(
            stream_id.to_string(),
            Arc::new(tokio::sync::RwLock::new(source)),
        );
        Ok(())
    }

    /// 获取源
    pub fn get(
        &self,
        stream_id: &str,
    ) -> Option<Arc<tokio::sync::RwLock<Box<dyn EventSource>>>> {
        self.sources.get(stream_id).cloned()
    }

    /// 移除源
    pub async fn remove(&mut self, stream_id: &str) -> Result<(), SourceError> {
        if let Some(source) = self.sources.remove(stream_id) {
            let mut source = source.write().await;
            source.stop().await?;
        }
        Ok(())
    }

    /// 启动所有源
    pub async fn start_all(&self) -> Result<(), SourceError> {
        for source in self.sources.values() {
            let mut source = source.write().await;
            source.start().await?;
        }
        Ok(())
    }

    /// 停止所有源
    pub async fn stop_all(&self) -> Result<(), SourceError> {
        for source in self.sources.values() {
            let mut source = source.write().await;
            source.stop().await?;
        }
        Ok(())
    }
}

impl Default for SourceManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_http_source_creation() {
        let config = HttpSourceConfig {
            url: "https://api.example.com/data".to_string(),
            method: "GET".to_string(),
            headers: HashMap::new(),
            body: None,
            poll_interval_ms: 1000,
            timeout_ms: Some(5000),
            message_format: MessageFormat::Json,
        };

        let source = HttpSource::new(config);
        assert!(source.is_ok());

        let source = source.unwrap();
        assert_eq!(source.status(), SourceStatus::Created);
    }

    #[tokio::test]
    async fn test_kafka_source_lifecycle() {
        let config = KafkaSourceConfig {
            brokers: vec!["localhost:9092".to_string()],
            topic: "test".to_string(),
            group_id: "test-group".to_string(),
            offset_reset: OffsetReset::Latest,
            security_protocol: None,
            sasl_mechanism: None,
            sasl_username: None,
            sasl_password: None,
            max_batch_size: Some(100),
            poll_timeout_ms: Some(1000),
        };

        let mut source = KafkaSource::new(config).unwrap();
        assert_eq!(source.status(), SourceStatus::Created);

        source.start().await.unwrap();
        assert_eq!(source.status(), SourceStatus::Running);

        source.stop().await.unwrap();
        assert_eq!(source.status(), SourceStatus::Stopped);
    }
}
