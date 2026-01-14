//! # InsightFlow Modeling Service
//!
//! 语义建模服务，提供数据模型定义、关系管理和计算逻辑抽象。
//!
//! ## 核心功能
//!
//! - **语义层**: 业务友好的数据模型定义（维度、度量、层级）
//! - **关系管理**: 表间关系定义与 Join 路径优化
//! - **计算字段**: 自定义度量与派生字段表达式
//! - **模型版本**: 模型变更历史与版本控制
//! - **ETL 流程**: 可视化数据转换流程设计和执行

pub mod entities;
pub mod expression;
pub mod handlers;
pub mod models;
pub mod repositories;
pub mod semantic;
pub mod services;

use axum::{
    Router,
    routing::{delete, get, post, put},
};

use crate::handlers::dataset::AppState;
use crate::services::etl::{ETLService, ETLServiceError, ETLServiceImpl};

/// 创建数据建模服务路由
pub fn create_router(state: AppState) -> Router {
    // TODO: 注入真实的数据库连接到 ETL service
    // 目前 ETL API 将返回 500 错误，直到实现数据库连接注入

    Router::new()
        // 数据集 CRUD
        .route("/datasets", get(handlers::dataset::list_datasets))
        .route("/datasets", post(handlers::dataset::create_dataset))
        .route("/datasets/{id}", get(handlers::dataset::get_dataset))
        .route("/datasets/{id}", put(handlers::dataset::update_dataset))
        .route("/datasets/{id}", delete(handlers::dataset::delete_dataset))
        // 数据集发布和版本
        .route(
            "/datasets/{id}/publish",
            post(handlers::dataset::publish_dataset),
        )
        .route(
            "/datasets/{id}/versions",
            get(handlers::dataset::list_versions),
        )
        .route(
            "/datasets/{id}/versions/{version}",
            get(handlers::dataset::get_version),
        )
        // 字段管理
        .route("/datasets/{id}/fields", get(handlers::field::list_fields))
        .route("/datasets/{id}/fields", post(handlers::field::add_field))
        .route(
            "/datasets/{id}/fields/{field_id}",
            put(handlers::field::update_field),
        )
        .route(
            "/datasets/{id}/fields/{field_id}",
            delete(handlers::field::remove_field),
        )
        // 关系管理
        .route(
            "/datasets/{id}/relationships",
            get(handlers::relationship::list_relationships),
        )
        .route(
            "/datasets/{id}/relationships",
            post(handlers::relationship::add_relationship),
        )
        .route(
            "/datasets/{id}/relationships/{rel_id}",
            put(handlers::relationship::update_relationship),
        )
        .route(
            "/datasets/{id}/relationships/{rel_id}",
            delete(handlers::relationship::remove_relationship),
        )
        // 计算字段
        .route(
            "/datasets/{id}/calculated-fields",
            get(handlers::dataset::list_calculated_fields),
        )
        .route(
            "/datasets/{id}/calculated-fields",
            post(handlers::dataset::add_calculated_field),
        )
        .route(
            "/datasets/{id}/calculated-fields/{field_id}",
            put(handlers::dataset::update_calculated_field),
        )
        .route(
            "/datasets/{id}/calculated-fields/{field_id}",
            delete(handlers::dataset::remove_calculated_field),
        )
        .route(
            "/datasets/{id}/calculated-fields/validate",
            post(handlers::dataset::validate_expression),
        )
        // 预览和验证
        .route(
            "/datasets/{id}/preview",
            get(handlers::dataset::preview_data),
        )
        .route(
            "/datasets/{id}/validate",
            post(handlers::dataset::validate_model),
        )
        .with_state(state)
}
