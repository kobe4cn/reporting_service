//! # InsightFlow Performance Service
//!
//! 性能监控与优化服务，提供全面的系统性能可观测性和优化建议。
//!
//! ## 核心功能
//!
//! ### 指标收集
//! - 查询延迟和吞吐量监控
//! - 系统资源使用率（CPU、内存、磁盘、网络）
//! - 连接池和缓存性能
//! - 自定义业务指标
//!
//! ### 告警管理
//! - 灵活的告警规则配置
//! - 多级别告警（Critical、Warning、Info）
//! - 多渠道通知（Email、Webhook、Slack）
//! - 告警生命周期管理（触发、确认、解决）
//!
//! ### 基准测试
//! - 查询性能基准测试
//! - 并发负载测试
//! - 压力测试
//! - 结果比较和回归检测
//!
//! ### 优化建议
//! - 查询优化建议
//! - 索引优化建议
//! - 缓存策略建议
//! - 资源配置建议
//!
//! ### 容量规划
//! - 资源使用趋势分析
//! - 容量预测
//! - 扩容建议
//!
//! ## 模块结构
//!
//! - [`handlers`]: HTTP 请求处理器
//! - [`services`]: 核心业务逻辑
//! - [`models`]: 数据模型定义
//! - [`metrics`]: 指标收集与聚合
//! - [`alerts`]: 告警规则与通知
//! - [`benchmarks`]: 基准测试执行
//!
//! ## 使用示例
//!
//! ```rust,ignore
//! use performance_service::{PerformanceService, AppState, create_router};
//! use std::sync::Arc;
//!
//! // 创建服务实例
//! let performance_service = Arc::new(PerformanceService::new());
//!
//! // 创建应用状态
//! let state = AppState { performance_service };
//!
//! // 创建路由器
//! let router = create_router(state);
//! ```
//!
//! ## API 端点
//!
//! ### 指标
//! - `POST /api/v1/metrics` - 记录指标
//! - `POST /api/v1/metrics/batch` - 批量记录指标
//! - `POST /api/v1/metrics/query` - 查询指标时间序列
//!
//! ### 查询性能
//! - `POST /api/v1/queries/record` - 记录查询执行
//! - `GET /api/v1/queries/stats` - 获取查询统计
//! - `GET /api/v1/queries/slow` - 获取慢查询列表
//!
//! ### 告警
//! - `GET /api/v1/alerts/rules` - 列出告警规则
//! - `POST /api/v1/alerts/rules` - 创建告警规则
//! - `GET /api/v1/alerts/active` - 列出活动告警
//! - `POST /api/v1/alerts/:id/acknowledge` - 确认告警
//! - `POST /api/v1/alerts/:id/resolve` - 解决告警
//!
//! ### 基准测试
//! - `GET /api/v1/benchmarks` - 列出基准测试
//! - `POST /api/v1/benchmarks` - 创建基准测试
//! - `POST /api/v1/benchmarks/:id/run` - 运行基准测试
//! - `POST /api/v1/benchmarks/compare` - 比较测试结果
//!
//! ### 优化建议
//! - `GET /api/v1/recommendations` - 列出优化建议
//! - `POST /api/v1/recommendations/generate` - 生成优化建议
//!
//! ### 资源监控
//! - `POST /api/v1/resources/usage` - 记录资源使用
//! - `GET /api/v1/resources/summary` - 获取资源摘要
//! - `POST /api/v1/resources/capacity-report` - 生成容量报告
//!
//! ### 仪表板
//! - `GET /api/v1/dashboard` - 获取性能仪表板数据

pub mod alerts;
pub mod benchmarks;
pub mod handlers;
pub mod metrics;
pub mod models;
pub mod services;

// Re-export commonly used types
pub use handlers::{create_router, AppState};
pub use models::{
    AggregationType, AlertCondition, AlertInstance, AlertRule, AlertSeverity, AlertStatus,
    BenchmarkComparison, BenchmarkConfig, BenchmarkDefinition, BenchmarkResult, BenchmarkStatus,
    BenchmarkType, CapacityPlanningReport, CapacityRecommendation, CapacityReportType,
    EffortLevel, HealthStatus, IssueSeverity, MetricDataPoint, MetricDefinition, MetricSummary,
    MetricTimeSeries, MetricType, OptimizationCategory, OptimizationPriority,
    OptimizationRecommendation, PerformanceDashboard, QueryAnalysisType, QueryExecutionStats,
    QueryIssueType, QueryPerformanceAnalysis, QueryPerformanceIssue, RecommendationStatus,
    ResourceUsage, ResourceUsageSummary, SlowQueryRecord, TimeGranularity, TimeRange,
};
pub use alerts::{AlertError, AlertEvaluator, AlertManager, AlertNotifier, LogNotifier};
pub use benchmarks::{BenchmarkError, BenchmarkManager, BenchmarkRunner, BenchmarkTemplates};
pub use metrics::{
    InMemoryMetricsCollector, MetricsAggregator, MetricsCollector, MetricsError, MetricsQuery,
    MetricsQueryBuilder,
};
pub use services::{PerformanceService, ServiceError};
