//! RBAC (Role-Based Access Control) 模块
//!
//! 提供角色和权限管理功能

pub mod entities;
pub mod handlers;
pub mod repository;
pub mod service;

pub use handlers::*;
pub use service::RbacService;
