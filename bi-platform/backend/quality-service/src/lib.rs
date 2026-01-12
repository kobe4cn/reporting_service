//! # InsightFlow Quality Service
//!
//! 数据质量监控服务，提供全面的数据验证、质量评估和异常检测功能。
//!
//! ## 核心功能
//!
//! ### 规则验证
//! - **NotNull**: 非空检查
//! - **Unique**: 唯一性检查
//! - **Range**: 数值范围验证
//! - **Regex**: 正则表达式匹配
//! - **Enum**: 枚举值验证
//! - **Length**: 字符串长度验证
//! - **DateRange**: 日期范围验证
//! - **ForeignKey**: 外键引用验证
//! - **Custom**: 自定义 SQL 规则
//!
//! ### 质量评分
//! 基于六个维度进行数据质量评估：
//! - **Completeness**: 数据完整性
//! - **Uniqueness**: 数据唯一性
//! - **Validity**: 数据有效性
//! - **Consistency**: 数据一致性
//! - **Timeliness**: 数据时效性
//! - **Accuracy**: 数据准确性
//!
//! ### 数据剖析
//! 自动分析数据特征：
//! - 列统计（空值率、唯一值、分布）
//! - 模式检测（邮箱、电话、URL、日期等）
//! - 数据类型推断
//! - 分布分析（频率、百分位数）
//!
//! ### 问题追踪
//! - 问题检测与记录
//! - 严重程度分级
//! - 分配与解决流程
//! - 历史追踪
//!
//! ## 模块结构
//!
//! - [`handlers`]: HTTP 请求处理器，REST API 端点
//! - [`services`]: 业务逻辑服务层，协调规则执行、评分和剖析
//! - [`models`]: 数据传输对象与领域模型
//! - [`repositories`]: 数据访问层，支持多种存储后端
//! - [`rules`]: 质量规则定义与执行引擎
//! - [`profiling`]: 数据剖析与统计分析
//! - [`scoring`]: 多维度质量评分模型
//!
//! ## 使用示例
//!
//! ```rust,ignore
//! use quality_service::{QualityService, AppState, create_router};
//! use std::sync::Arc;
//!
//! // 创建服务实例
//! let quality_service = Arc::new(QualityService::new());
//!
//! // 创建应用状态
//! let state = AppState { quality_service };
//!
//! // 创建路由器
//! let router = create_router(state);
//! ```
//!
//! ## API 端点
//!
//! ### 规则管理
//! - `GET /api/v1/rules` - 列出规则
//! - `POST /api/v1/rules` - 创建规则
//! - `GET /api/v1/rules/:id` - 获取规则详情
//! - `PUT /api/v1/rules/:id` - 更新规则
//! - `DELETE /api/v1/rules/:id` - 删除规则
//! - `POST /api/v1/rules/:id/enable` - 启用规则
//! - `POST /api/v1/rules/:id/disable` - 禁用规则
//! - `POST /api/v1/rules/execute` - 执行规则
//!
//! ### 作业管理
//! - `GET /api/v1/jobs` - 列出作业
//! - `POST /api/v1/jobs` - 创建作业
//! - `POST /api/v1/jobs/:id/run` - 运行作业
//!
//! ### 问题管理
//! - `GET /api/v1/issues` - 列出问题
//! - `POST /api/v1/issues/:id/acknowledge` - 确认问题
//! - `POST /api/v1/issues/:id/resolve` - 解决问题
//!
//! ### 评分与剖析
//! - `GET /api/v1/scores` - 列出评分
//! - `POST /api/v1/scores/calculate` - 计算评分
//! - `GET /api/v1/profiles` - 列出剖析结果
//! - `POST /api/v1/profiles/analyze` - 执行数据剖析
//!
//! ### 报告
//! - `POST /api/v1/reports/generate` - 生成质量报告

pub mod handlers;
pub mod models;
pub mod profiling;
pub mod repositories;
pub mod rules;
pub mod scoring;
pub mod services;

// Re-export commonly used types
pub use handlers::{create_router, AppState};
pub use models::{
    ColumnProfile, IssuePriority, IssueStatus, JobStatus, QualityDimension, QualityIssue,
    QualityJob, QualityReport, QualityRule, QualityScore, RuleConfig, RuleExecutionResult,
    RuleType, ScoreTargetType, Severity, TableProfile,
};
pub use profiling::{DataProfiler, ProfilerConfig, ProfilingError};
pub use repositories::{
    InMemoryIssueRepository, InMemoryJobRepository, InMemoryProfileRepository,
    InMemoryRuleRepository, InMemoryScoreRepository, IssueRepository, JobRepository,
    ProfileRepository, RepositoryError, RepositoryFactory, RuleRepository, ScoreRepository,
};
pub use rules::{RuleEngine, RuleError, RuleExecutor};
pub use scoring::{QualityScorer, ScoringError};
pub use models::ScoringConfig;
pub use services::{QualityService, QualityError};
