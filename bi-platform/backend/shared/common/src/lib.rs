//! InsightFlow Common Library
//!
//! 提供跨服务共享的通用功能，包括错误处理、配置管理、日志追踪等。

pub mod config;
pub mod error;
pub mod telemetry;
pub mod utils;

pub use config::AppConfig;
pub use error::{AppError, AppResult};
