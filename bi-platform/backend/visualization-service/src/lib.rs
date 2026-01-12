//! # InsightFlow Visualization Service
//!
//! 可视化服务，提供图表配置、仪表板布局和交互式数据展示。
//!
//! ## 核心功能
//!
//! - **图表管理**: 支持折线图、柱状图、饼图、地图等多种图表类型
//! - **仪表板**: 拖拽式布局、组件联动与全局筛选器
//! - **主题定制**: 企业品牌色彩与样式配置
//! - **交互配置**: 钻取、联动、筛选等交互行为定义
//!
//! ## 模块结构
//!
//! - `handlers`: HTTP 请求处理器
//! - `services`: 业务逻辑服务层
//! - `models`: 数据传输对象与请求/响应模型
//! - `repositories`: 数据访问层
//! - `charts`: 图表类型定义与渲染配置
//! - `dashboards`: 仪表板布局与组件管理
//!
//! ## 使用示例
//!
//! ```rust,ignore
//! use std::sync::Arc;
//! use visualization_service::{
//!     handlers::{AppState, create_router},
//!     services::VisualizationService,
//!     repositories::DashboardRepository,
//! };
//!
//! // 创建服务
//! let repository = Arc::new(DashboardRepository::new());
//! let service = Arc::new(VisualizationService::new(repository));
//!
//! // 创建应用状态
//! let state = Arc::new(AppState { service });
//!
//! // 创建路由
//! let router = create_router(state);
//! ```

pub mod charts;
pub mod dashboards;
pub mod handlers;
pub mod models;
pub mod repositories;
pub mod services;

pub use handlers::{create_router, AppState};
pub use services::VisualizationService;
