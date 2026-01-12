//! # InsightFlow Streaming Service
//!
//! 实时数据流处理服务，提供事件流接入、处理和实时推送能力。
//!
//! ## 核心功能
//!
//! - **事件接入**: Kafka、WebSocket、HTTP、数据库 CDC、文件等多源事件接入
//! - **流处理**: 转换、过滤、聚合、窗口、Join、去重等流处理操作
//! - **实时输出**: Kafka、WebSocket、数据库、HTTP、文件、仪表盘、告警等输出目标
//! - **生命周期管理**: 流的创建、启动、停止、暂停、恢复和删除
//!
//! ## 模块结构
//!
//! - `handlers`: HTTP API 处理器，提供 RESTful 接口
//! - `services`: 业务逻辑服务层，管理流的生命周期
//! - `models`: 数据模型，定义流、源、处理管道、输出等结构
//! - `repositories`: 数据访问层，提供流定义、检查点、指标的持久化
//! - `sources`: 事件源实现，支持多种数据源连接
//! - `processing`: 流处理管道，实现各种数据转换和聚合操作
//! - `sinks`: 输出目标实现，支持多种数据输出方式
//!
//! ## 使用示例
//!
//! ```rust,ignore
//! use streaming_service::{
//!     handlers::{create_router, AppState},
//!     services::StreamingService,
//!     models::{CreateStreamRequest, SourceConfig, HttpSourceConfig},
//! };
//! use std::sync::Arc;
//!
//! // 创建服务
//! let streaming_service = Arc::new(StreamingService::new());
//!
//! // 创建应用状态
//! let state = AppState {
//!     streaming_service: streaming_service.clone(),
//! };
//!
//! // 创建路由
//! let router = create_router(state);
//! ```
//!
//! ## API 端点
//!
//! ### 流管理
//! - `POST /api/v1/streams` - 创建流定义
//! - `GET /api/v1/streams` - 列出流定义
//! - `GET /api/v1/streams/:id` - 获取流定义
//! - `PUT /api/v1/streams/:id` - 更新流定义
//! - `DELETE /api/v1/streams/:id` - 删除流定义
//!
//! ### 流控制
//! - `POST /api/v1/streams/:id/start` - 启动流
//! - `POST /api/v1/streams/:id/stop` - 停止流
//! - `POST /api/v1/streams/:id/pause` - 暂停流
//! - `POST /api/v1/streams/:id/resume` - 恢复流
//! - `POST /api/v1/streams/:id/actions` - 执行流操作
//!
//! ### 监控
//! - `GET /api/v1/streams/:id/metrics` - 获取流指标
//! - `GET /api/v1/streams/:id/state` - 获取运行状态
//!
//! ### 批量操作
//! - `POST /api/v1/streams/batch/start` - 批量启动流
//! - `POST /api/v1/streams/batch/stop` - 批量停止流

pub mod handlers;
pub mod models;
pub mod processing;
pub mod repositories;
pub mod services;
pub mod sinks;
pub mod sources;

// 重新导出常用类型
pub use handlers::{create_router, AppState};
pub use models::*;
pub use processing::{create_processor, PipelineExecutor, Processor};
pub use repositories::{
    AggregatedMetrics, CheckpointRepository, InMemoryCheckpointRepository,
    InMemoryMetricsRepository, InMemoryRuntimeStateRepository, InMemoryStreamRepository,
    MetricsInterval, MetricsRepository, Repositories, RepositoryError, RuntimeStateRepository,
    StreamRepository, StreamSearchQuery,
};
pub use services::{StreamingError, StreamingService};
pub use sinks::{create_sink, EventSink, SinkError};
pub use sources::{create_source, EventSource, SourceError, SourceManager, SourceStatus};
