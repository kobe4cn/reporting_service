//! 流处理服务数据模型
//!
//! 定义流处理相关的数据结构

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ==================== 流定义 ====================

/// 流定义
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamDefinition {
    pub id: String,
    pub tenant_id: String,
    pub name: String,
    pub description: Option<String>,
    pub source: SourceConfig,
    pub processing: ProcessingPipeline,
    pub sinks: Vec<SinkConfig>,
    pub status: StreamStatus,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub created_by: String,
}

/// 流状态
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StreamStatus {
    Created,
    Starting,
    Running,
    Paused,
    Stopping,
    Stopped,
    Failed,
}

// ==================== 数据源配置 ====================

/// 数据源配置
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SourceConfig {
    Kafka(KafkaSourceConfig),
    Websocket(WebsocketSourceConfig),
    Http(HttpSourceConfig),
    Database(DatabaseSourceConfig),
    File(FileSourceConfig),
    Custom(CustomSourceConfig),
}

/// Kafka 数据源配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KafkaSourceConfig {
    pub brokers: Vec<String>,
    pub topic: String,
    pub group_id: String,
    pub offset_reset: OffsetReset,
    pub security_protocol: Option<String>,
    pub sasl_mechanism: Option<String>,
    pub sasl_username: Option<String>,
    pub sasl_password: Option<String>,
    pub max_batch_size: Option<i32>,
    pub poll_timeout_ms: Option<i64>,
}

/// 偏移重置策略
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OffsetReset {
    Earliest,
    Latest,
    None,
}

/// WebSocket 数据源配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebsocketSourceConfig {
    pub url: String,
    pub headers: HashMap<String, String>,
    pub reconnect_interval_ms: Option<i64>,
    pub ping_interval_ms: Option<i64>,
    pub message_format: MessageFormat,
}

/// HTTP 数据源配置（轮询）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HttpSourceConfig {
    pub url: String,
    pub method: String,
    pub headers: HashMap<String, String>,
    pub body: Option<String>,
    pub poll_interval_ms: i64,
    pub timeout_ms: Option<i64>,
    pub message_format: MessageFormat,
}

/// 数据库 CDC 数据源配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseSourceConfig {
    pub connection_string: String,
    pub database_type: DatabaseType,
    pub table: String,
    pub columns: Vec<String>,
    pub incremental_column: Option<String>,
    pub poll_interval_ms: i64,
}

/// 数据库类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DatabaseType {
    PostgreSql,
    MySql,
    SqlServer,
    Oracle,
}

/// 文件数据源配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileSourceConfig {
    pub path: String,
    pub format: FileFormat,
    pub watch_mode: bool,
    pub batch_size: Option<i32>,
}

/// 文件格式
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FileFormat {
    Json,
    Csv,
    Parquet,
    Avro,
    Text,
}

/// 自定义数据源配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomSourceConfig {
    pub plugin_id: String,
    pub config: serde_json::Value,
}

/// 消息格式
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MessageFormat {
    Json,
    Avro,
    Protobuf,
    Text,
    Binary,
}

// ==================== 处理管道 ====================

/// 处理管道
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessingPipeline {
    pub steps: Vec<ProcessingStep>,
    pub error_handling: ErrorHandling,
    pub parallelism: Option<i32>,
}

/// 处理步骤
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ProcessingStep {
    Transform(TransformStep),
    Filter(FilterStep),
    Aggregate(AggregateStep),
    Window(WindowStep),
    Join(JoinStep),
    Enrich(EnrichStep),
    Deduplicate(DeduplicateStep),
    Custom(CustomStep),
}

/// 转换步骤
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransformStep {
    pub name: String,
    pub expression: String,
    pub output_field: String,
}

/// 过滤步骤
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilterStep {
    pub name: String,
    pub condition: String,
}

/// 聚合步骤
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AggregateStep {
    pub name: String,
    pub group_by: Vec<String>,
    pub aggregations: Vec<AggregationDef>,
}

/// 聚合定义
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AggregationDef {
    pub field: String,
    pub function: AggregationFunc,
    pub output_field: String,
}

/// 聚合函数
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AggregationFunc {
    Sum,
    Avg,
    Min,
    Max,
    Count,
    CountDistinct,
    First,
    Last,
}

/// 窗口步骤
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowStep {
    pub name: String,
    pub window_type: WindowType,
    pub aggregations: Vec<AggregationDef>,
    pub group_by: Option<Vec<String>>,
}

/// 窗口类型
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WindowType {
    /// 滚动窗口
    Tumbling { duration_ms: i64 },
    /// 滑动窗口
    Sliding { duration_ms: i64, slide_ms: i64 },
    /// 会话窗口
    Session { gap_ms: i64 },
    /// 计数窗口
    Count { size: i64 },
}

/// Join 步骤
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JoinStep {
    pub name: String,
    pub right_stream: String,
    pub join_type: JoinType,
    pub left_key: String,
    pub right_key: String,
    pub window_ms: Option<i64>,
}

/// Join 类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum JoinType {
    Inner,
    Left,
    Right,
    Full,
}

/// 数据丰富步骤
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnrichStep {
    pub name: String,
    pub lookup_source: LookupSource,
    pub lookup_key: String,
    pub fields_to_add: Vec<String>,
}

/// 查找源
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum LookupSource {
    Cache { cache_name: String },
    Database { query: String },
    Http { url: String },
}

/// 去重步骤
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeduplicateStep {
    pub name: String,
    pub key_fields: Vec<String>,
    pub window_ms: i64,
}

/// 自定义步骤
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomStep {
    pub name: String,
    pub plugin_id: String,
    pub config: serde_json::Value,
}

/// 错误处理策略
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorHandling {
    pub strategy: ErrorStrategy,
    pub dead_letter_sink: Option<String>,
    pub max_retries: Option<i32>,
    pub retry_delay_ms: Option<i64>,
}

/// 错误策略
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ErrorStrategy {
    Skip,
    Retry,
    DeadLetter,
    Fail,
}

// ==================== 输出配置 ====================

/// Sink 配置
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SinkConfig {
    Kafka(KafkaSinkConfig),
    Websocket(WebsocketSinkConfig),
    Database(DatabaseSinkConfig),
    Http(HttpSinkConfig),
    File(FileSinkConfig),
    Dashboard(DashboardSinkConfig),
    Alert(AlertSinkConfig),
    Custom(CustomSinkConfig),
}

/// Kafka Sink 配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KafkaSinkConfig {
    pub brokers: Vec<String>,
    pub topic: String,
    pub key_field: Option<String>,
    pub compression: Option<String>,
    pub batch_size: Option<i32>,
    pub linger_ms: Option<i64>,
}

/// WebSocket Sink 配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebsocketSinkConfig {
    pub channel_id: String,
    pub broadcast: bool,
    pub filter_expression: Option<String>,
}

/// 数据库 Sink 配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseSinkConfig {
    pub connection_string: String,
    pub table: String,
    pub upsert_key: Option<Vec<String>>,
    pub batch_size: Option<i32>,
    pub flush_interval_ms: Option<i64>,
}

/// HTTP Sink 配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HttpSinkConfig {
    pub url: String,
    pub method: String,
    pub headers: HashMap<String, String>,
    pub batch_size: Option<i32>,
    pub timeout_ms: Option<i64>,
}

/// 文件 Sink 配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileSinkConfig {
    pub path: String,
    pub format: FileFormat,
    pub rotation: Option<FileRotation>,
}

/// 文件轮转配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileRotation {
    pub max_size_mb: i64,
    pub max_age_hours: i64,
    pub max_files: i32,
}

/// Dashboard Sink 配置（实时推送到仪表盘）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardSinkConfig {
    pub dashboard_id: String,
    pub widget_id: String,
    pub update_mode: UpdateMode,
}

/// 更新模式
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UpdateMode {
    Replace,
    Append,
    Merge,
}

/// Alert Sink 配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertSinkConfig {
    pub alert_rule_id: String,
    pub severity: AlertSeverity,
    pub channels: Vec<String>,
}

/// 告警严重程度
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AlertSeverity {
    Info,
    Warning,
    Error,
    Critical,
}

/// 自定义 Sink 配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomSinkConfig {
    pub plugin_id: String,
    pub config: serde_json::Value,
}

// ==================== 运行时模型 ====================

/// 流事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamEvent {
    pub id: String,
    pub stream_id: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub key: Option<String>,
    pub payload: serde_json::Value,
    pub metadata: EventMetadata,
}

/// 事件元数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventMetadata {
    pub source_partition: Option<i32>,
    pub source_offset: Option<i64>,
    pub processing_time: Option<chrono::DateTime<chrono::Utc>>,
    pub headers: HashMap<String, String>,
}

/// 流指标
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamMetrics {
    pub stream_id: String,
    pub events_processed: i64,
    pub events_failed: i64,
    pub events_per_second: f64,
    pub processing_latency_ms: f64,
    pub backpressure: f64,
    pub memory_usage_bytes: i64,
    pub last_event_time: Option<chrono::DateTime<chrono::Utc>>,
    pub lag: Option<i64>,
}

/// 检查点
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Checkpoint {
    pub stream_id: String,
    pub partition: i32,
    pub offset: i64,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub metadata: HashMap<String, String>,
}

/// 流运行状态
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamRuntimeState {
    pub stream_id: String,
    pub status: StreamStatus,
    pub started_at: Option<chrono::DateTime<chrono::Utc>>,
    pub stopped_at: Option<chrono::DateTime<chrono::Utc>>,
    pub last_error: Option<String>,
    pub metrics: StreamMetrics,
    pub checkpoints: Vec<Checkpoint>,
}

// ==================== API 请求/响应 ====================

/// 创建流请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateStreamRequest {
    pub name: String,
    pub description: Option<String>,
    pub source: SourceConfig,
    pub processing: ProcessingPipeline,
    pub sinks: Vec<SinkConfig>,
}

/// 更新流请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateStreamRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub processing: Option<ProcessingPipeline>,
    pub sinks: Option<Vec<SinkConfig>>,
}

/// 流操作
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StreamAction {
    Start,
    Stop,
    Pause,
    Resume,
    Restart,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stream_definition_serialization() {
        let stream = StreamDefinition {
            id: "stream-1".to_string(),
            tenant_id: "tenant-1".to_string(),
            name: "Sales Stream".to_string(),
            description: Some("Real-time sales data".to_string()),
            source: SourceConfig::Kafka(KafkaSourceConfig {
                brokers: vec!["localhost:9092".to_string()],
                topic: "sales".to_string(),
                group_id: "sales-consumer".to_string(),
                offset_reset: OffsetReset::Latest,
                security_protocol: None,
                sasl_mechanism: None,
                sasl_username: None,
                sasl_password: None,
                max_batch_size: Some(100),
                poll_timeout_ms: Some(1000),
            }),
            processing: ProcessingPipeline {
                steps: vec![],
                error_handling: ErrorHandling {
                    strategy: ErrorStrategy::Skip,
                    dead_letter_sink: None,
                    max_retries: None,
                    retry_delay_ms: None,
                },
                parallelism: Some(4),
            },
            sinks: vec![],
            status: StreamStatus::Created,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            created_by: "user-1".to_string(),
        };

        let json = serde_json::to_string(&stream).unwrap();
        assert!(json.contains("Sales Stream"));
    }

    #[test]
    fn test_window_type_serialization() {
        let tumbling = WindowType::Tumbling { duration_ms: 60000 };
        let json = serde_json::to_string(&tumbling).unwrap();
        assert!(json.contains("tumbling"));
        assert!(json.contains("60000"));
    }
}
