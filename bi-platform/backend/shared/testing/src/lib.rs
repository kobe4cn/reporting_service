//! # InsightFlow 测试工具库
//!
//! 提供统一的测试工具、fixtures、mock 和辅助函数
//!
//! ## 功能模块
//!
//! - **fixtures**: 测试数据生成器
//! - **mocks**: 常用服务的 mock 实现
//! - **helpers**: 测试辅助函数
//! - **assertions**: 自定义断言宏
//! - **setup**: 测试环境配置

pub mod assertions;
pub mod fixtures;
pub mod helpers;
pub mod mocks;
pub mod setup;

pub use assertions::*;
pub use fixtures::*;
pub use helpers::*;
pub use mocks::*;
pub use setup::*;

/// 重导出常用测试依赖
pub mod prelude {
    pub use super::assertions::*;
    pub use super::fixtures::*;
    pub use super::helpers::*;
    pub use super::mocks::*;
    pub use super::setup::*;

    pub use fake::{Fake, Faker};
    pub use mockall::predicate::*;
    pub use mockall::*;
    pub use pretty_assertions::{assert_eq, assert_ne};
    pub use wiremock::{Mock, MockServer, ResponseTemplate};
}
