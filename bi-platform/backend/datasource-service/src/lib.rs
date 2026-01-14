//! # InsightFlow DataSource Service
//!
//! 数据源连接与元数据管理服务，支持多种数据库和 API 的统一接入。
//!
//! ## 核心功能
//!
//! - **连接管理**: 数据库连接池创建、健康检查与生命周期管理
//! - **元数据发现**: 自动发现表结构、字段类型与关系
//! - **凭证加密**: 安全存储数据库连接凭证
//! - **驱动抽象**: 统一的多数据源访问接口
//!
//! ## 支持的数据源类型
//!
//! - PostgreSQL, MySQL, SQL Server, Oracle
//! - ClickHouse, Snowflake, BigQuery
//! - REST API, GraphQL
//!
//! ## 模块结构
//!
//! - `handlers`: HTTP 请求处理器
//! - `services`: 业务逻辑服务层
//! - `connectors`: 各数据源连接器实现
//! - `models`: SeaORM 数据库实体
//! - `repositories`: 数据库仓库层
//! - `metadata`: 元数据同步服务

pub mod connectors;
pub mod handlers;
pub mod metadata;
pub mod models;
pub mod repositories;
pub mod services;

use axum::{
    routing::{delete, get, post, put},
    Router,
};

/// 创建数据源服务路由
pub fn create_router() -> Router {
    Router::new()
        // 数据源 CRUD
        .route("/datasources", get(handlers::datasource::list_datasources))
        .route("/datasources", post(handlers::datasource::create_datasource))
        .route("/datasources/{id}", get(handlers::datasource::get_datasource))
        .route("/datasources/{id}", put(handlers::datasource::update_datasource))
        .route("/datasources/{id}", delete(handlers::datasource::delete_datasource))
        // 连接测试和同步
        .route("/datasources/{id}/test", post(handlers::datasource::test_connection))
        .route("/datasources/{id}/sync", post(handlers::datasource::sync_metadata))
        // 元数据查询
        .route("/datasources/{id}/schema", get(handlers::metadata::get_schema))  // 完整 schema（包含表和列）
        .route("/datasources/{id}/schemas", get(handlers::metadata::list_schemas))
        .route("/datasources/{id}/tables", get(handlers::metadata::list_tables))
        .route("/datasources/{id}/tables/{table}/columns", get(handlers::metadata::get_columns))
        .route("/datasources/{id}/tables/{table}/preview", get(handlers::metadata::preview_data))
        // 查询执行
        .route("/datasources/{id}/query", post(handlers::query::execute_query))
        .route("/datasources/{id}/query/validate", post(handlers::query::validate_query))
}
