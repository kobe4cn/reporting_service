//! # InsightFlow 协作服务
//!
//! 提供企业级 BI 平台的协作功能，包括：
//!
//! - **工作空间管理**: 创建、管理团队工作空间，支持成员邀请和权限控制
//! - **分享功能**: 生成分享链接，支持密码保护、过期时间、访问次数限制
//! - **评论系统**: 资源评论、回复、@提及、表情反应
//! - **通知系统**: 多类型通知、用户偏好设置、消息摘要
//! - **数据告警**: 条件触发告警、定时检查、多渠道通知
//!
//! ## 架构设计
//!
//! ```text
//! ┌─────────────────────────────────────────────────────────────────┐
//! │                     HTTP API Layer (handlers)                    │
//! ├─────────────────────────────────────────────────────────────────┤
//! │                    Business Logic (services)                     │
//! ├───────────┬───────────┬───────────┬───────────┬────────────────┤
//! │ Workspace │   Share   │  Comment  │  Notify   │     Alert      │
//! │   Repo    │   Repo    │   Repo    │   Repo    │     Repo       │
//! ├───────────┴───────────┴───────────┴───────────┴────────────────┤
//! │                    Data Storage Layer                           │
//! └─────────────────────────────────────────────────────────────────┘
//! ```
//!
//! ## API 端点
//!
//! ### 工作空间
//! - `POST /workspaces` - 创建工作空间
//! - `GET /workspaces/{id}` - 获取工作空间
//! - `PATCH /workspaces/{id}` - 更新工作空间
//! - `DELETE /workspaces/{id}` - 删除工作空间
//! - `GET /workspaces/user/{user_id}` - 列出用户工作空间
//! - `GET /workspaces/{id}/members` - 获取成员列表
//! - `POST /workspaces/{id}/members` - 邀请成员
//! - `DELETE /workspaces/{id}/members/{user_id}` - 移除成员
//!
//! ### 分享
//! - `POST /shares` - 创建分享链接
//! - `GET /shares/{id}` - 获取分享链接
//! - `POST /shares/{id}/access` - 访问分享链接
//! - `DELETE /shares/{id}` - 删除分享链接
//! - `GET /shares/resource/{resource_id}` - 列出资源分享
//!
//! ### 评论
//! - `POST /comments` - 添加评论
//! - `GET /comments/{id}` - 获取评论
//! - `PATCH /comments/{id}` - 更新评论
//! - `DELETE /comments/{id}` - 删除评论
//! - `POST /comments/{id}/resolve` - 解决评论
//! - `POST /comments/{id}/reactions` - 添加反应
//! - `GET /comments/resource/{resource_id}/{type}` - 列出资源评论
//!
//! ### 通知
//! - `GET /notifications` - 获取用户通知
//! - `POST /notifications/{id}/read` - 标记已读
//! - `POST /notifications/read-all` - 全部标记已读
//! - `GET /notifications/unread-count` - 获取未读数
//!
//! ### 告警
//! - `POST /alerts` - 创建告警
//! - `GET /alerts/{id}` - 获取告警
//! - `PUT /alerts/{id}` - 更新告警
//! - `DELETE /alerts/{id}` - 删除告警
//! - `POST /alerts/{id}/trigger` - 触发告警
//! - `GET /alerts/{id}/history` - 获取告警历史
//!
//! ## 使用示例
//!
//! ```rust,no_run
//! use insightflow_collaboration_service::{
//!     activity::ActivityRepository,
//!     alerts::AlertRepository,
//!     comments::CommentRepository,
//!     handlers::{create_router, AppState},
//!     notifications::NotificationRepository,
//!     repositories::Repositories,
//!     services::CollaborationService,
//!     sharing::SharingRepository,
//!     websocket::WsConnectionManager,
//!     SharingService, CommentService, NotificationService, AlertService, ActivityService,
//! };
//! use std::sync::Arc;
//!
//! #[tokio::main]
//! async fn main() {
//!     // 初始化仓储
//!     let repositories = Repositories::new();
//!
//!     // 创建服务
//!     let service = CollaborationService::new(&repositories);
//!     let sharing_service = SharingService::new(Arc::new(SharingRepository::new()));
//!     let comment_service = CommentService::new(Arc::new(CommentRepository::new()));
//!     let notification_service = NotificationService::new(Arc::new(NotificationRepository::new()));
//!     let alert_service = AlertService::new(Arc::new(AlertRepository::new()));
//!     let activity_service = ActivityService::new(Arc::new(ActivityRepository::new()));
//!     let ws_manager = Arc::new(WsConnectionManager::new());
//!
//!     // 创建应用状态
//!     let state = Arc::new(AppState {
//!         service,
//!         sharing_service,
//!         comment_service,
//!         notification_service,
//!         alert_service,
//!         activity_service,
//!         ws_manager,
//!     });
//!
//!     // 创建路由
//!     let app = create_router(state);
//!
//!     // 启动服务器
//!     let listener = tokio::net::TcpListener::bind("0.0.0.0:8084").await.unwrap();
//!     axum::serve(listener, app).await.unwrap();
//! }
//! ```
//!
//! ## 分享链接类型
//!
//! | 类型 | 描述 | 安全级别 |
//! |------|------|----------|
//! | Private | 需要登录访问 | 高 |
//! | Public | 任何人可访问 | 低 |
//! | PasswordProtected | 需要密码 | 中 |
//! | DomainOnly | 仅限域内用户 | 高 |
//!
//! ## 通知类型
//!
//! - **Share**: 资源被分享给用户
//! - **Mention**: 在评论中被@提及
//! - **CommentReply**: 评论收到回复
//! - **Subscription**: 订阅内容更新
//! - **Alert**: 数据告警触发
//! - **System**: 系统通知
//! - **PermissionChange**: 权限变更
//! - **WorkspaceInvite**: 工作空间邀请

pub mod activity;
pub mod alerts;
pub mod comments;
pub mod handlers;
pub mod models;
pub mod notifications;
pub mod repositories;
pub mod services;
pub mod sharing;
pub mod websocket;

pub use handlers::{create_router, AppState};
pub use models::*;
pub use repositories::Repositories;
pub use services::{CollaborationError, CollaborationService};

// 导出新模块的主要类型
pub use activity::{ActivityRepository, ActivityService};
pub use alerts::{AlertRepository, AlertRule, AlertService};
pub use comments::{CommentRepository as EnhancedCommentRepository, CommentService};
pub use notifications::{NotificationRepository as EnhancedNotificationRepository, NotificationService};
pub use sharing::{SharingRepository, SharingService};
pub use websocket::{EventPublisher, WsConnectionManager, WsEvent, WsState};

/// 服务版本
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// 服务名称
pub const SERVICE_NAME: &str = "collaboration-service";
