//! 输出 Sink 实现
//!
//! 提供各种数据输出目标的写入能力

use crate::models::*;
use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::{mpsc, RwLock};

/// Sink 错误
#[derive(Debug, Error)]
pub enum SinkError {
    #[error("连接失败: {0}")]
    ConnectionError(String),

    #[error("写入错误: {0}")]
    WriteError(String),

    #[error("配置错误: {0}")]
    ConfigError(String),

    #[error("序列化错误: {0}")]
    SerializationError(String),

    #[error("超时")]
    Timeout,

    #[error("Sink 已关闭")]
    Closed,
}

/// 事件 Sink trait
#[async_trait]
pub trait EventSink: Send + Sync {
    /// 启动 Sink
    async fn start(&mut self) -> Result<(), SinkError>;

    /// 停止 Sink
    async fn stop(&mut self) -> Result<(), SinkError>;

    /// 写入单个事件
    async fn write(&mut self, event: StreamEvent) -> Result<(), SinkError>;

    /// 批量写入事件
    async fn write_batch(&mut self, events: Vec<StreamEvent>) -> Result<(), SinkError> {
        for event in events {
            self.write(event).await?;
        }
        Ok(())
    }

    /// 刷新缓冲区
    async fn flush(&mut self) -> Result<(), SinkError>;

    /// 获取当前状态
    fn status(&self) -> SinkStatus;
}

/// Sink 状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SinkStatus {
    Created,
    Running,
    Paused,
    Stopped,
    Failed,
}

/// 创建 Sink
pub fn create_sink(config: &SinkConfig) -> Result<Box<dyn EventSink>, SinkError> {
    match config {
        SinkConfig::Kafka(cfg) => Ok(Box::new(KafkaSink::new(cfg.clone())?)),
        SinkConfig::Websocket(cfg) => Ok(Box::new(WebsocketSink::new(cfg.clone())?)),
        SinkConfig::Database(cfg) => Ok(Box::new(DatabaseSink::new(cfg.clone())?)),
        SinkConfig::Http(cfg) => Ok(Box::new(HttpSink::new(cfg.clone())?)),
        SinkConfig::File(cfg) => Ok(Box::new(FileSink::new(cfg.clone())?)),
        SinkConfig::Dashboard(cfg) => Ok(Box::new(DashboardSink::new(cfg.clone())?)),
        SinkConfig::Alert(cfg) => Ok(Box::new(AlertSink::new(cfg.clone())?)),
        SinkConfig::Custom(cfg) => Err(SinkError::ConfigError(format!(
            "Custom sink {} not implemented",
            cfg.plugin_id
        ))),
    }
}

// ==================== Kafka Sink ====================

/// Kafka Sink
pub struct KafkaSink {
    config: KafkaSinkConfig,
    status: SinkStatus,
    buffer: Vec<StreamEvent>,
}

impl KafkaSink {
    pub fn new(config: KafkaSinkConfig) -> Result<Self, SinkError> {
        Ok(Self {
            config,
            status: SinkStatus::Created,
            buffer: Vec::new(),
        })
    }
}

#[async_trait]
impl EventSink for KafkaSink {
    async fn start(&mut self) -> Result<(), SinkError> {
        self.status = SinkStatus::Running;
        Ok(())
    }

    async fn stop(&mut self) -> Result<(), SinkError> {
        self.flush().await?;
        self.status = SinkStatus::Stopped;
        Ok(())
    }

    async fn write(&mut self, event: StreamEvent) -> Result<(), SinkError> {
        if self.status != SinkStatus::Running {
            return Err(SinkError::Closed);
        }

        self.buffer.push(event);

        // 检查批量大小
        let batch_size = self.config.batch_size.unwrap_or(100) as usize;
        if self.buffer.len() >= batch_size {
            self.flush().await?;
        }

        Ok(())
    }

    async fn flush(&mut self) -> Result<(), SinkError> {
        if self.buffer.is_empty() {
            return Ok(());
        }

        // 实际应使用 rdkafka 发送到 Kafka
        // 模拟发送
        let _events = std::mem::take(&mut self.buffer);

        Ok(())
    }

    fn status(&self) -> SinkStatus {
        self.status
    }
}

// ==================== WebSocket Sink ====================

/// WebSocket Sink（用于实时推送）
pub struct WebsocketSink {
    config: WebsocketSinkConfig,
    status: SinkStatus,
    sender: Option<mpsc::Sender<StreamEvent>>,
}

impl WebsocketSink {
    pub fn new(config: WebsocketSinkConfig) -> Result<Self, SinkError> {
        Ok(Self {
            config,
            status: SinkStatus::Created,
            sender: None,
        })
    }
}

#[async_trait]
impl EventSink for WebsocketSink {
    async fn start(&mut self) -> Result<(), SinkError> {
        let (tx, _rx) = mpsc::channel(1000);
        self.sender = Some(tx);
        self.status = SinkStatus::Running;
        Ok(())
    }

    async fn stop(&mut self) -> Result<(), SinkError> {
        self.sender = None;
        self.status = SinkStatus::Stopped;
        Ok(())
    }

    async fn write(&mut self, event: StreamEvent) -> Result<(), SinkError> {
        if let Some(sender) = &self.sender {
            // 检查过滤条件
            if let Some(filter) = &self.config.filter_expression {
                // 简化的过滤逻辑
                if !filter.is_empty() {
                    // 实际应评估过滤表达式
                }
            }

            sender
                .send(event)
                .await
                .map_err(|e| SinkError::WriteError(e.to_string()))?;
        }
        Ok(())
    }

    async fn flush(&mut self) -> Result<(), SinkError> {
        Ok(())
    }

    fn status(&self) -> SinkStatus {
        self.status
    }
}

// ==================== Database Sink ====================

/// Database Sink
pub struct DatabaseSink {
    config: DatabaseSinkConfig,
    status: SinkStatus,
    buffer: Vec<StreamEvent>,
    last_flush: Option<chrono::DateTime<chrono::Utc>>,
}

impl DatabaseSink {
    pub fn new(config: DatabaseSinkConfig) -> Result<Self, SinkError> {
        Ok(Self {
            config,
            status: SinkStatus::Created,
            buffer: Vec::new(),
            last_flush: None,
        })
    }
}

#[async_trait]
impl EventSink for DatabaseSink {
    async fn start(&mut self) -> Result<(), SinkError> {
        // 实际应建立数据库连接池
        self.status = SinkStatus::Running;
        Ok(())
    }

    async fn stop(&mut self) -> Result<(), SinkError> {
        self.flush().await?;
        self.status = SinkStatus::Stopped;
        Ok(())
    }

    async fn write(&mut self, event: StreamEvent) -> Result<(), SinkError> {
        if self.status != SinkStatus::Running {
            return Err(SinkError::Closed);
        }

        self.buffer.push(event);

        let batch_size = self.config.batch_size.unwrap_or(100) as usize;
        let flush_interval = self.config.flush_interval_ms.unwrap_or(1000);

        let should_flush = self.buffer.len() >= batch_size
            || self.last_flush.map_or(true, |last| {
                (chrono::Utc::now() - last).num_milliseconds() >= flush_interval
            });

        if should_flush {
            self.flush().await?;
        }

        Ok(())
    }

    async fn flush(&mut self) -> Result<(), SinkError> {
        if self.buffer.is_empty() {
            return Ok(());
        }

        // 实际应执行批量 INSERT 或 UPSERT
        let _events = std::mem::take(&mut self.buffer);
        self.last_flush = Some(chrono::Utc::now());

        Ok(())
    }

    fn status(&self) -> SinkStatus {
        self.status
    }
}

// ==================== HTTP Sink ====================

/// HTTP Sink（Webhook）
pub struct HttpSink {
    config: HttpSinkConfig,
    status: SinkStatus,
    http_client: reqwest::Client,
    buffer: Vec<StreamEvent>,
}

impl HttpSink {
    pub fn new(config: HttpSinkConfig) -> Result<Self, SinkError> {
        let timeout = config.timeout_ms.unwrap_or(30000) as u64;
        let http_client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_millis(timeout))
            .build()
            .map_err(|e| SinkError::ConfigError(e.to_string()))?;

        Ok(Self {
            config,
            status: SinkStatus::Created,
            http_client,
            buffer: Vec::new(),
        })
    }
}

#[async_trait]
impl EventSink for HttpSink {
    async fn start(&mut self) -> Result<(), SinkError> {
        self.status = SinkStatus::Running;
        Ok(())
    }

    async fn stop(&mut self) -> Result<(), SinkError> {
        self.flush().await?;
        self.status = SinkStatus::Stopped;
        Ok(())
    }

    async fn write(&mut self, event: StreamEvent) -> Result<(), SinkError> {
        if self.status != SinkStatus::Running {
            return Err(SinkError::Closed);
        }

        self.buffer.push(event);

        let batch_size = self.config.batch_size.unwrap_or(1) as usize;
        if self.buffer.len() >= batch_size {
            self.flush().await?;
        }

        Ok(())
    }

    async fn flush(&mut self) -> Result<(), SinkError> {
        if self.buffer.is_empty() {
            return Ok(());
        }

        let events = std::mem::take(&mut self.buffer);
        let payload: Vec<serde_json::Value> = events.iter().map(|e| e.payload.clone()).collect();

        let mut request = match self.config.method.to_uppercase().as_str() {
            "POST" => self.http_client.post(&self.config.url),
            "PUT" => self.http_client.put(&self.config.url),
            _ => return Err(SinkError::ConfigError("Invalid HTTP method".to_string())),
        };

        for (key, value) in &self.config.headers {
            request = request.header(key, value);
        }

        let response = request
            .json(&payload)
            .send()
            .await
            .map_err(|e| SinkError::WriteError(e.to_string()))?;

        if !response.status().is_success() {
            return Err(SinkError::WriteError(format!(
                "HTTP error: {}",
                response.status()
            )));
        }

        Ok(())
    }

    fn status(&self) -> SinkStatus {
        self.status
    }
}

// ==================== File Sink ====================

/// File Sink
pub struct FileSink {
    config: FileSinkConfig,
    status: SinkStatus,
    buffer: Vec<StreamEvent>,
    current_file_size: u64,
}

impl FileSink {
    pub fn new(config: FileSinkConfig) -> Result<Self, SinkError> {
        Ok(Self {
            config,
            status: SinkStatus::Created,
            buffer: Vec::new(),
            current_file_size: 0,
        })
    }
}

#[async_trait]
impl EventSink for FileSink {
    async fn start(&mut self) -> Result<(), SinkError> {
        self.status = SinkStatus::Running;
        Ok(())
    }

    async fn stop(&mut self) -> Result<(), SinkError> {
        self.flush().await?;
        self.status = SinkStatus::Stopped;
        Ok(())
    }

    async fn write(&mut self, event: StreamEvent) -> Result<(), SinkError> {
        if self.status != SinkStatus::Running {
            return Err(SinkError::Closed);
        }

        self.buffer.push(event);

        if self.buffer.len() >= 100 {
            self.flush().await?;
        }

        Ok(())
    }

    async fn flush(&mut self) -> Result<(), SinkError> {
        if self.buffer.is_empty() {
            return Ok(());
        }

        let events = std::mem::take(&mut self.buffer);

        // 序列化事件
        let content = match self.config.format {
            FileFormat::Json => {
                let payloads: Vec<&serde_json::Value> = events.iter().map(|e| &e.payload).collect();
                serde_json::to_string_pretty(&payloads)
                    .map_err(|e| SinkError::SerializationError(e.to_string()))?
            }
            FileFormat::Text => events
                .iter()
                .map(|e| e.payload.to_string())
                .collect::<Vec<_>>()
                .join("\n"),
            _ => {
                return Err(SinkError::ConfigError(
                    "Unsupported file format".to_string(),
                ))
            }
        };

        // 写入文件
        tokio::fs::write(&self.config.path, &content)
            .await
            .map_err(|e| SinkError::WriteError(e.to_string()))?;

        self.current_file_size += content.len() as u64;

        // 检查轮转
        if let Some(rotation) = &self.config.rotation {
            if self.current_file_size >= (rotation.max_size_mb as u64 * 1024 * 1024) {
                // 执行文件轮转
                self.current_file_size = 0;
            }
        }

        Ok(())
    }

    fn status(&self) -> SinkStatus {
        self.status
    }
}

// ==================== Dashboard Sink ====================

/// Dashboard Sink（实时推送到仪表盘）
pub struct DashboardSink {
    config: DashboardSinkConfig,
    status: SinkStatus,
    sender: Option<mpsc::Sender<StreamEvent>>,
}

impl DashboardSink {
    pub fn new(config: DashboardSinkConfig) -> Result<Self, SinkError> {
        Ok(Self {
            config,
            status: SinkStatus::Created,
            sender: None,
        })
    }
}

#[async_trait]
impl EventSink for DashboardSink {
    async fn start(&mut self) -> Result<(), SinkError> {
        let (tx, _rx) = mpsc::channel(1000);
        self.sender = Some(tx);
        self.status = SinkStatus::Running;
        Ok(())
    }

    async fn stop(&mut self) -> Result<(), SinkError> {
        self.sender = None;
        self.status = SinkStatus::Stopped;
        Ok(())
    }

    async fn write(&mut self, event: StreamEvent) -> Result<(), SinkError> {
        if let Some(sender) = &self.sender {
            // 包装事件用于仪表盘更新
            let dashboard_event = StreamEvent {
                id: event.id,
                stream_id: event.stream_id,
                timestamp: event.timestamp,
                key: Some(format!(
                    "{}:{}",
                    self.config.dashboard_id, self.config.widget_id
                )),
                payload: serde_json::json!({
                    "dashboard_id": self.config.dashboard_id,
                    "widget_id": self.config.widget_id,
                    "update_mode": format!("{:?}", self.config.update_mode),
                    "data": event.payload,
                }),
                metadata: event.metadata,
            };

            sender
                .send(dashboard_event)
                .await
                .map_err(|e| SinkError::WriteError(e.to_string()))?;
        }
        Ok(())
    }

    async fn flush(&mut self) -> Result<(), SinkError> {
        Ok(())
    }

    fn status(&self) -> SinkStatus {
        self.status
    }
}

// ==================== Alert Sink ====================

/// Alert Sink（告警触发）
pub struct AlertSink {
    config: AlertSinkConfig,
    status: SinkStatus,
}

impl AlertSink {
    pub fn new(config: AlertSinkConfig) -> Result<Self, SinkError> {
        Ok(Self {
            config,
            status: SinkStatus::Created,
        })
    }
}

#[async_trait]
impl EventSink for AlertSink {
    async fn start(&mut self) -> Result<(), SinkError> {
        self.status = SinkStatus::Running;
        Ok(())
    }

    async fn stop(&mut self) -> Result<(), SinkError> {
        self.status = SinkStatus::Stopped;
        Ok(())
    }

    async fn write(&mut self, event: StreamEvent) -> Result<(), SinkError> {
        if self.status != SinkStatus::Running {
            return Err(SinkError::Closed);
        }

        // 构建告警
        let _alert = serde_json::json!({
            "rule_id": self.config.alert_rule_id,
            "severity": format!("{:?}", self.config.severity),
            "channels": self.config.channels,
            "event_id": event.id,
            "timestamp": event.timestamp.to_rfc3339(),
            "payload": event.payload,
        });

        // 实际应发送到告警服务
        // alert_service.send_alert(alert).await?;

        Ok(())
    }

    async fn flush(&mut self) -> Result<(), SinkError> {
        Ok(())
    }

    fn status(&self) -> SinkStatus {
        self.status
    }
}

// ==================== Sink 管理器 ====================

/// Sink 管理器
pub struct SinkManager {
    sinks: HashMap<String, Arc<RwLock<Box<dyn EventSink>>>>,
}

impl SinkManager {
    pub fn new() -> Self {
        Self {
            sinks: HashMap::new(),
        }
    }

    /// 注册 Sink
    pub fn register(&mut self, id: &str, config: &SinkConfig) -> Result<(), SinkError> {
        let sink = create_sink(config)?;
        self.sinks
            .insert(id.to_string(), Arc::new(RwLock::new(sink)));
        Ok(())
    }

    /// 获取 Sink
    pub fn get(&self, id: &str) -> Option<Arc<RwLock<Box<dyn EventSink>>>> {
        self.sinks.get(id).cloned()
    }

    /// 写入到所有 Sink
    pub async fn write_all(&self, event: StreamEvent) -> Result<(), SinkError> {
        for sink in self.sinks.values() {
            let mut sink = sink.write().await;
            sink.write(event.clone()).await?;
        }
        Ok(())
    }

    /// 刷新所有 Sink
    pub async fn flush_all(&self) -> Result<(), SinkError> {
        for sink in self.sinks.values() {
            let mut sink = sink.write().await;
            sink.flush().await?;
        }
        Ok(())
    }

    /// 停止所有 Sink
    pub async fn stop_all(&self) -> Result<(), SinkError> {
        for sink in self.sinks.values() {
            let mut sink = sink.write().await;
            sink.stop().await?;
        }
        Ok(())
    }
}

impl Default for SinkManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_http_sink() {
        let config = HttpSinkConfig {
            url: "https://webhook.example.com".to_string(),
            method: "POST".to_string(),
            headers: HashMap::new(),
            batch_size: Some(1),
            timeout_ms: Some(5000),
        };

        let sink = HttpSink::new(config);
        assert!(sink.is_ok());

        let sink = sink.unwrap();
        assert_eq!(sink.status(), SinkStatus::Created);
    }

    #[tokio::test]
    async fn test_sink_manager() {
        let mut manager = SinkManager::new();

        let config = SinkConfig::File(FileSinkConfig {
            path: "/tmp/test.json".to_string(),
            format: FileFormat::Json,
            rotation: None,
        });

        assert!(manager.register("test-sink", &config).is_ok());
        assert!(manager.get("test-sink").is_some());
    }
}
