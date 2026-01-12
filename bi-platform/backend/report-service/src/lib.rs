//! # InsightFlow Report Service
//!
//! 报表生成与分发服务，支持定时报表、导出和订阅推送。
//!
//! ## 核心功能
//!
//! - **报表生成**: PDF、Excel、CSV 等多格式导出
//! - **定时调度**: Cron 表达式驱动的定时报表任务
//! - **订阅分发**: 邮件、Webhook、消息推送等多渠道分发
//! - **模板管理**: 可复用的报表模板与参数化配置
//!
//! ## 模块结构
//!
//! - `handlers`: HTTP 请求处理器
//! - `services`: 业务逻辑服务层
//! - `models`: 数据传输对象与请求/响应模型
//! - `repositories`: 数据访问层
//! - `scheduler`: 定时任务调度
//! - `exporters`: 多格式导出器
//! - `distribution`: 报表分发渠道
//!
//! ## 使用示例
//!
//! ```rust,ignore
//! use std::sync::Arc;
//! use report_service::{
//!     handlers::{AppState, create_router},
//!     services::create_report_service,
//! };
//!
//! // 创建服务
//! let service = Arc::new(create_report_service());
//!
//! // 创建应用状态
//! let state = Arc::new(AppState { service });
//!
//! // 创建路由
//! let router = create_router(state);
//! ```
//!
//! ## API 端点
//!
//! ### 报表管理
//! - `POST /reports` - 创建报表
//! - `GET /reports` - 列出报表
//! - `GET /reports/:id` - 获取报表
//! - `PUT /reports/:id` - 更新报表
//! - `DELETE /reports/:id` - 删除报表
//! - `PUT /reports/:id/status` - 更新报表状态
//! - `GET /reports/:id/stats` - 获取报表统计
//!
//! ### 报表执行
//! - `POST /reports/:id/execute` - 执行报表
//! - `GET /reports/:id/executions` - 获取执行历史
//! - `GET /executions` - 获取最近执行
//! - `GET /executions/:id` - 获取执行详情
//! - `POST /executions/:id/cancel` - 取消执行
//!
//! ### 模板管理
//! - `POST /templates` - 创建模板
//! - `GET /templates` - 列出模板
//! - `GET /templates/:id` - 获取模板
//! - `PUT /templates/:id` - 更新模板
//! - `DELETE /templates/:id` - 删除模板
//! - `GET /templates/system` - 获取系统模板
//!
//! ### 订阅管理
//! - `POST /subscriptions` - 创建订阅
//! - `GET /subscriptions/:id` - 获取订阅
//! - `PUT /subscriptions/:id` - 更新订阅
//! - `DELETE /subscriptions/:id` - 删除订阅
//! - `POST /subscriptions/:id/toggle` - 切换订阅状态

pub mod distribution;
pub mod exporters;
pub mod handlers;
pub mod models;
pub mod repositories;
pub mod scheduler;
pub mod services;

pub use handlers::{create_router, AppState};
pub use services::{create_report_service, ReportService};
