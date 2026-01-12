//! # InsightFlow Auth Service
//!
//! 认证与授权服务，提供用户身份验证、会话管理和权限控制功能。
//!
//! ## 核心功能
//!
//! - **用户认证**: 支持用户名/密码、OAuth2、SAML 等多种认证方式
//! - **会话管理**: JWT Token 生成、刷新与撤销
//! - **权限控制**: 基于 RBAC 的细粒度权限管理
//! - **安全审计**: 认证事件记录与安全告警
//!
//! ## 模块结构
//!
//! - `handlers`: HTTP 请求处理器和路由配置
//! - `services`: 业务逻辑服务层（认证、密码、JWT、会话）
//! - `models`: 数据传输对象与请求/响应模型
//! - `repositories`: 数据访问层（用户仓储）
//! - `middleware`: 认证中间件和权限检查
//!
//! ## 使用示例
//!
//! ```rust,ignore
//! use insightflow_auth_service::{
//!     handlers::{AppState, create_auth_router},
//!     services::AuthService,
//!     repositories::SeaOrmUserRepository,
//! };
//!
//! // 创建用户仓储
//! let user_repo = Arc::new(SeaOrmUserRepository::new(db.clone()));
//!
//! // 创建认证服务
//! let auth_service = AuthService::new(user_repo, redis_conn);
//!
//! // 创建应用状态
//! let state = AppState::new(auth_service);
//!
//! // 创建路由
//! let router = create_auth_router(state);
//! ```
//!
//! ## API 端点
//!
//! | 端点 | 方法 | 描述 |
//! |------|------|------|
//! | `/auth/login` | POST | 用户登录 |
//! | `/auth/register` | POST | 用户注册 |
//! | `/auth/refresh` | POST | 刷新 Token |
//! | `/auth/logout` | POST | 用户登出 |
//! | `/auth/verify` | POST | 验证 Token |
//! | `/auth/me` | GET | 获取当前用户 |
//! | `/auth/me` | PUT | 更新用户信息 |
//! | `/auth/change-password` | POST | 修改密码 |
//! | `/auth/forgot-password` | POST | 忘记密码 |
//! | `/auth/reset-password` | POST | 重置密码 |

pub mod audit;
pub mod handlers;
pub mod middleware;
pub mod models;
pub mod oauth;
pub mod repositories;
pub mod saml;
pub mod services;

// 重新导出常用类型
pub use handlers::{create_auth_router, AppState};
pub use middleware::{
    auth_middleware, optional_auth_middleware, require_admin, require_permission, require_role,
    tenant_isolation_middleware, AdminUser, AuthUser, OptionalAuthUser,
};
pub use models::{
    ApiResponse, Claims, LoginRequest, LoginResponse, RefreshTokenRequest, RefreshTokenResponse,
    RegisterRequest, RegisterResponse, UserInfo,
};
pub use repositories::{SeaOrmUserRepository, UserRepository};
pub use oauth::{
    GitHubOAuthClient, GoogleOAuthClient, MicrosoftOAuthClient, OAuthClient, OAuthConfig,
    OAuthError, OAuthProvider, OAuthProviderConfig, OAuthService, OAuthUserInfo,
};
pub use services::{AuthService, JwtService, PasswordService, SessionService};
pub use saml::{
    IdpConfig, SamlBinding, SamlError, SamlService, SamlUserInfo, SpConfig,
};
pub use audit::{
    AuditConfig, AuditError, AuditLogBuilder, AuditLogEntry, AuditLogFilter,
    AuditLogStorage, AuditService, AuditStats, AuthEventType, EventCategory,
    EventSeverity, InMemoryAuditStorage, SecurityAlert, SecurityAlertType,
};
