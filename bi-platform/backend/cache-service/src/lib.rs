//! # InsightFlow Cache Service
//!
//! 分布式缓存服务，提供查询结果缓存、物化视图和缓存失效管理。
//!
//! ## 核心功能
//!
//! - **查询缓存**: 基于查询签名的结果缓存与复用
//! - **物化视图**: 预计算聚合结果的存储与刷新
//! - **缓存失效**: 基于数据变更的智能缓存失效策略
//! - **多级缓存**: 内存、Redis、持久化的多级缓存架构
//!
//! ## 模块结构
//!
//! - `handlers`: HTTP 请求处理器
//! - `services`: 业务逻辑服务层
//! - `models`: 数据传输对象与请求/响应模型
//! - `repositories`: 数据访问层
//! - `stores`: 多级缓存存储实现
//! - `invalidation`: 缓存失效策略与事件处理
//! - `materialization`: 物化视图管理

pub mod handlers;
pub mod services;
pub mod models;
pub mod repositories;
pub mod stores;
pub mod invalidation;
pub mod materialization;

pub use handlers::*;
pub use services::*;
