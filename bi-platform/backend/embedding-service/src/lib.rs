//! # InsightFlow 嵌入式分析服务
//!
//! 提供企业级 BI 平台的嵌入式分析功能，支持将报表、仪表板等内容
//! 嵌入到第三方应用程序中。
//!
//! ## 核心功能
//!
//! - **嵌入配置管理**: 创建和管理可嵌入资源的配置
//! - **令牌认证**: JWT 令牌生成、验证、刷新、撤销
//! - **SDK 应用管理**: 多平台 SDK 应用注册和认证
//! - **白标支持**: 自定义域名、品牌、样式
//! - **事件追踪**: 嵌入内容使用情况监控
//!
//! ## 架构设计
//!
//! ```text
//! ┌─────────────────────────────────────────────────────────────────┐
//! │                     HTTP API Layer (handlers)                    │
//! ├─────────────────────────────────────────────────────────────────┤
//! │                    Business Logic (services)                     │
//! │  ┌──────────┬──────────┬──────────┬──────────┬──────────────┐  │
//! │  │  Embed   │  Token   │   SDK    │  Event   │  WhiteLabel  │  │
//! │  │  Config  │  Mgmt    │   App    │  Track   │    Config    │  │
//! │  └──────────┴──────────┴──────────┴──────────┴──────────────┘  │
//! ├─────────────────────────────────────────────────────────────────┤
//! │                    Repository Layer                              │
//! └─────────────────────────────────────────────────────────────────┘
//! ```
//!
//! ## API 端点
//!
//! ### 嵌入配置
//! - `POST /embeds` - 创建嵌入配置
//! - `GET /embeds/{id}` - 获取嵌入配置
//! - `PUT /embeds/{id}` - 更新嵌入配置
//! - `DELETE /embeds/{id}` - 删除嵌入配置
//! - `GET /embeds/tenant/{tenant_id}` - 列出租户嵌入配置
//! - `GET /embeds/{id}/code/iframe` - 获取 iframe 嵌入代码
//! - `GET /embeds/{id}/code/sdk` - 获取 SDK 嵌入代码
//!
//! ### 令牌
//! - `POST /tokens` - 生成令牌
//! - `POST /tokens/verify` - 验证令牌
//! - `POST /tokens/refresh` - 刷新令牌
//! - `POST /tokens/{id}/revoke` - 撤销令牌
//!
//! ### SDK 应用
//! - `POST /apps` - 创建 SDK 应用
//! - `GET /apps/{id}` - 获取应用信息
//! - `PUT /apps/{id}` - 更新应用
//! - `DELETE /apps/{id}` - 删除应用
//! - `POST /apps/{id}/regenerate-secret` - 重新生成密钥
//! - `POST /apps/authenticate` - 验证应用凭据
//!
//! ### 事件
//! - `POST /events` - 记录事件
//! - `GET /events/stats` - 获取使用统计
//!
//! ### 白标
//! - `POST /white-labels` - 创建白标配置
//! - `GET /white-labels/{id}` - 获取白标配置
//! - `PUT /white-labels/{id}` - 更新白标配置
//! - `GET /white-labels/domain/{domain}` - 根据域名获取配置
//!
//! ## 使用示例
//!
//! ```rust,no_run
//! use insightflow_embedding_service::{
//!     handlers::{create_router, AppState},
//!     repositories::Repositories,
//!     services::{EmbeddingService, JwtConfig},
//! };
//! use std::sync::Arc;
//!
//! #[tokio::main]
//! async fn main() {
//!     // 初始化仓储
//!     let repositories = Repositories::new();
//!
//!     // 创建服务
//!     let jwt_config = JwtConfig {
//!         secret: "your-secret-key".to_string(),
//!         issuer: "insightflow".to_string(),
//!         audience: "embed".to_string(),
//!     };
//!     let service = EmbeddingService::new(&repositories, jwt_config);
//!
//!     // 创建应用状态
//!     let state = Arc::new(AppState {
//!         service,
//!         base_url: "https://embed.example.com".to_string(),
//!     });
//!
//!     // 创建路由
//!     let app = create_router(state);
//!
//!     // 启动服务器
//!     let listener = tokio::net::TcpListener::bind("0.0.0.0:8085").await.unwrap();
//!     axum::serve(listener, app).await.unwrap();
//! }
//! ```
//!
//! ## 嵌入类型
//!
//! | 类型 | 描述 | 适用场景 |
//! |------|------|----------|
//! | Iframe | 通过 iframe 嵌入 | 简单集成、隔离环境 |
//! | SDK | JavaScript SDK 嵌入 | 深度集成、交互控制 |
//! | StaticHtml | 静态 HTML 导出 | 邮件、PDF 生成 |
//! | Api | 纯数据 API | 自定义渲染 |
//!
//! ## 令牌类型
//!
//! | 类型 | 有效期 | 用途 |
//! |------|--------|------|
//! | SingleUse | 5 分钟 | 一次性访问 |
//! | Session | 1 小时 | 用户会话 |
//! | Permanent | 1 年 | 服务端集成 |
//! | Refresh | 30 天 | 令牌刷新 |
//!
//! ## SDK 平台支持
//!
//! - JavaScript (浏览器)
//! - React
//! - Vue
//! - Angular
//! - Flutter
//! - React Native
//! - iOS (Swift)
//! - Android (Kotlin)
//!
//! ## 安全特性
//!
//! - JWT 令牌认证
//! - 域名白名单
//! - IP 范围限制
//! - 签名 URL
//! - 速率限制
//! - CORS 控制

pub mod handlers;
pub mod models;
pub mod repositories;
pub mod services;

pub use handlers::{create_router, AppState};
pub use models::*;
pub use repositories::Repositories;
pub use services::{EmbeddingError, EmbeddingService, JwtConfig};

/// 服务版本
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// 服务名称
pub const SERVICE_NAME: &str = "embedding-service";
