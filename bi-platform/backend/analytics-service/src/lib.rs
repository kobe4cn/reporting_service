//! # InsightFlow Analytics Service
//!
//! 高级分析服务，提供统计计算、预测分析和数据挖掘能力。
//!
//! ## 核心功能
//!
//! - **统计分析**: 描述性统计、相关性分析、假设检验、回归分析
//! - **趋势预测**: 移动平均、指数平滑、Holt-Winters、线性回归预测
//! - **异常检测**: Z-Score、IQR、隔离森林、DBSCAN、LOF 等算法
//! - **聚类分析**: K-Means、层次聚类、DBSCAN、高斯混合模型
//!
//! ## 模块结构
//!
//! - `handlers`: HTTP 请求处理器
//! - `services`: 业务逻辑服务层
//! - `models`: 数据传输对象与请求/响应模型
//! - `repositories`: 数据访问层
//! - `statistics`: 统计计算模块
//! - `forecasting`: 预测分析模块
//! - `anomaly`: 异常检测与聚类分析模块
//!
//! ## 使用示例
//!
//! ```rust,ignore
//! use std::sync::Arc;
//! use analytics_service::{
//!     handlers::{AppState, create_router, create_app_state},
//!     services::AnalyticsService,
//!     repositories::Repositories,
//! };
//!
//! // 创建应用状态
//! let state = create_app_state();
//!
//! // 创建路由
//! let router = create_router(state);
//! ```
//!
//! ## API 端点
//!
//! ### 任务管理
//! - `POST /tasks` - 创建分析任务
//! - `GET /tasks` - 列出分析任务
//! - `POST /tasks/search` - 搜索分析任务
//! - `GET /tasks/:id` - 获取任务详情
//! - `DELETE /tasks/:id` - 删除任务
//! - `POST /tasks/:id/execute` - 执行任务
//! - `POST /tasks/:id/cancel` - 取消任务
//! - `GET /tasks/statistics` - 获取任务统计
//!
//! ### 同步分析
//! - `POST /analyze/stats` - 描述性统计
//! - `POST /analyze/quick-stats` - 快速统计
//! - `POST /analyze/correlation` - 相关性分析
//! - `POST /analyze/regression` - 回归分析
//! - `POST /analyze/hypothesis-test` - 假设检验
//! - `POST /analyze/forecast` - 时间序列预测
//! - `POST /analyze/anomaly` - 异常检测
//! - `POST /analyze/clustering` - 聚类分析
//! - `POST /analyze/trend` - 趋势分析
//! - `POST /analyze/data-quality` - 数据质量评估
//!
//! ### 健康检查
//! - `GET /health` - 服务健康状态

pub mod anomaly;
pub mod forecasting;
pub mod handlers;
pub mod models;
pub mod repositories;
pub mod services;
pub mod statistics;

pub use handlers::{create_app_state, create_router, AppState};
pub use models::*;
pub use repositories::Repositories;
pub use services::{create_analytics_service, AnalyticsError, AnalyticsService};
