//! 租户服务 - 多租户管理和认证
//!
//! 提供租户管理、用户认证、角色权限管理等核心功能

pub mod handlers;
pub mod repositories;
pub mod services;

use axum::{
    Router, middleware,
    routing::{delete, get, post, put},
};

/// 创建租户服务路由
pub fn create_router() -> Router {
    Router::new()
        // 认证路由 (公开)
        .route("/auth/login", post(handlers::auth::login))
        .route("/auth/register", post(handlers::auth::register))
        .route("/auth/refresh", post(handlers::auth::refresh_token))
        .route(
            "/auth/forgot-password",
            post(handlers::auth::forgot_password),
        )
        .route("/auth/reset-password", post(handlers::auth::reset_password))
        // 租户路由 (需要认证)
        .route("/tenants", get(handlers::tenant::list_tenants))
        .route("/tenants", post(handlers::tenant::create_tenant))
        .route("/tenants/{id}", get(handlers::tenant::get_tenant))
        .route("/tenants/{id}", put(handlers::tenant::update_tenant))
        .route("/tenants/{id}", delete(handlers::tenant::delete_tenant))
        .route(
            "/tenants/{id}/settings",
            get(handlers::tenant::get_settings),
        )
        .route(
            "/tenants/{id}/settings",
            put(handlers::tenant::update_settings),
        )
        .route("/tenants/{id}/quotas", get(handlers::tenant::get_quotas))
        // 用户路由 (需要认证)
        .route("/users", get(handlers::user::list_users))
        .route("/users", post(handlers::user::create_user))
        .route("/users/{id}", get(handlers::user::get_user))
        .route("/users/{id}", put(handlers::user::update_user))
        .route("/users/{id}", delete(handlers::user::delete_user))
        .route("/users/me", get(handlers::user::get_current_user))
        .route("/users/me", put(handlers::user::update_current_user))
        .route("/users/me/password", put(handlers::user::change_password))
        // 角色和权限
        .route("/roles", get(handlers::role::list_roles))
        .route(
            "/roles/{id}/permissions",
            get(handlers::role::get_permissions),
        )
}
