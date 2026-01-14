//! # InsightFlow Query Engine
//!
//! 查询执行引擎，负责查询解析、优化、执行与结果聚合。
//!
//! ## 核心功能
//!
//! - **查询解析**: 将语义查询转换为目标数据源的原生 SQL
//! - **查询优化**: 谓词下推、投影裁剪、Join 重排序
//! - **联邦查询**: 跨多数据源的查询协调与结果合并
//! - **执行管理**: 查询超时控制、资源限制与取消

pub mod executor;
pub mod federation;
pub mod handlers;
pub mod models;
pub mod optimizer;
pub mod parser;
pub mod planner;
pub mod repositories;
pub mod services;

use axum::{
    routing::{get, post},
    Router,
};

/// 创建查询引擎路由
pub fn create_router() -> Router {
    Router::new()
        // 查询执行
        .route("/query/execute", post(handlers::query::execute_query))
        .route("/query/explain", post(handlers::query::explain_query))
        .route("/query/validate", post(handlers::query::validate_query))
        // 查询状态
        .route("/query/{id}/status", get(handlers::query::get_query_status))
        .route("/query/{id}/cancel", post(handlers::query::cancel_query))
        .route("/query/{id}/result", get(handlers::query::get_query_result))
        // 查询历史
        .route("/query/history", get(handlers::history::list_query_history))
        .route("/query/history/{id}", get(handlers::history::get_query_detail))
        // 缓存管理
        .route("/cache/invalidate", post(handlers::cache::invalidate_cache))
        .route("/cache/stats", get(handlers::cache::get_cache_stats))
}
