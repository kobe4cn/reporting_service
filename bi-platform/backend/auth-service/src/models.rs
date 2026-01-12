//! 认证模块数据模型
//!
//! 定义认证相关的请求、响应和数据传输对象。

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use validator::Validate;

// ============================================================================
// 登录相关
// ============================================================================

/// 登录请求
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct LoginRequest {
    #[validate(email(message = "无效的邮箱格式"))]
    pub email: String,

    #[validate(length(min = 8, message = "密码至少 8 个字符"))]
    pub password: String,

    /// 记住登录状态（延长 token 有效期）
    #[serde(default)]
    pub remember_me: bool,
}

/// 登录响应
#[derive(Debug, Clone, Serialize)]
pub struct LoginResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: String,
    pub expires_in: i64,
    pub user: UserInfo,
}

// ============================================================================
// 注册相关
// ============================================================================

/// 注册请求
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct RegisterRequest {
    #[validate(email(message = "无效的邮箱格式"))]
    pub email: String,

    #[validate(length(min = 8, message = "密码至少 8 个字符"))]
    pub password: String,

    #[validate(length(min = 2, max = 100, message = "姓名长度在 2-100 个字符之间"))]
    pub name: String,

    /// 租户 ID（可选，用于加入现有租户）
    pub tenant_id: Option<String>,

    /// 邀请码（可选）
    pub invite_code: Option<String>,
}

/// 注册响应
#[derive(Debug, Clone, Serialize)]
pub struct RegisterResponse {
    pub user: UserInfo,
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: i64,
}

// ============================================================================
// Token 相关
// ============================================================================

/// Token 刷新请求
#[derive(Debug, Clone, Deserialize)]
pub struct RefreshTokenRequest {
    pub refresh_token: String,
}

/// Token 刷新响应
#[derive(Debug, Clone, Serialize)]
pub struct RefreshTokenResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: String,
    pub expires_in: i64,
}

/// Token 验证请求
#[derive(Debug, Clone, Deserialize)]
pub struct VerifyTokenRequest {
    pub token: String,
}

/// Token 验证响应
#[derive(Debug, Clone, Serialize)]
pub struct VerifyTokenResponse {
    pub valid: bool,
    pub user: Option<UserInfo>,
    pub expires_at: Option<DateTime<Utc>>,
}

// ============================================================================
// 密码相关
// ============================================================================

/// 修改密码请求
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct ChangePasswordRequest {
    pub current_password: String,

    #[validate(length(min = 8, message = "新密码至少 8 个字符"))]
    pub new_password: String,

    #[validate(must_match(other = "new_password", message = "两次密码不一致"))]
    pub confirm_password: String,
}

/// 忘记密码请求
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct ForgotPasswordRequest {
    #[validate(email(message = "无效的邮箱格式"))]
    pub email: String,
}

/// 重置密码请求
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct ResetPasswordRequest {
    pub token: String,

    #[validate(length(min = 8, message = "密码至少 8 个字符"))]
    pub new_password: String,

    #[validate(must_match(other = "new_password", message = "两次密码不一致"))]
    pub confirm_password: String,
}

// ============================================================================
// 用户信息
// ============================================================================

/// 用户信息（用于响应）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserInfo {
    pub id: String,
    pub email: String,
    pub name: String,
    pub role: String,
    pub tenant_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar_url: Option<String>,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_login_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

/// 用户更新请求
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct UpdateUserRequest {
    #[validate(length(min = 2, max = 100, message = "姓名长度在 2-100 个字符之间"))]
    pub name: Option<String>,

    pub avatar_url: Option<String>,

    pub preferences: Option<UserPreferences>,
}

/// 用户偏好设置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserPreferences {
    pub locale: Option<String>,
    pub timezone: Option<String>,
    pub theme: Option<String>,
    pub notifications: Option<NotificationSettings>,
}

/// 通知设置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationSettings {
    pub email_enabled: bool,
    pub alert_enabled: bool,
    pub subscription_enabled: bool,
}

// ============================================================================
// 会话相关
// ============================================================================

/// 会话信息（存储在 Redis 中）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionInfo {
    pub user_id: String,
    pub tenant_id: String,
    pub refresh_token: String,
    pub device_info: Option<DeviceInfo>,
    pub ip_address: Option<String>,
    pub created_at: DateTime<Utc>,
    pub last_activity: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

/// 设备信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub user_agent: Option<String>,
    pub device_type: Option<String>,
    pub os: Option<String>,
    pub browser: Option<String>,
}

// ============================================================================
// 审计日志
// ============================================================================

/// 认证事件类型
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthEventType {
    Login,
    Logout,
    TokenRefresh,
    PasswordChange,
    PasswordReset,
    PasswordResetRequest,
    Register,
    AccountLocked,
    FailedLogin,
}

/// 认证审计日志
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthAuditLog {
    pub id: String,
    pub user_id: Option<String>,
    pub tenant_id: Option<String>,
    pub event_type: AuthEventType,
    pub email: Option<String>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub success: bool,
    pub failure_reason: Option<String>,
    pub metadata: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
}

// ============================================================================
// JWT Claims
// ============================================================================

/// JWT Claims
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    /// 用户 ID
    pub sub: String,
    /// 租户 ID
    pub tenant_id: String,
    /// 邮箱
    pub email: String,
    /// 角色
    pub role: String,
    /// 权限列表
    #[serde(default)]
    pub permissions: Vec<String>,
    /// 过期时间
    pub exp: i64,
    /// 签发时间
    pub iat: i64,
    /// 签发者
    pub iss: String,
    /// Token 类型（access/refresh）
    #[serde(default = "default_token_type")]
    pub token_type: String,
    /// 会话 ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
}

fn default_token_type() -> String {
    "access".to_string()
}

impl Claims {
    /// 检查是否有指定权限
    pub fn has_permission(&self, permission: &str) -> bool {
        self.permissions.contains(&permission.to_string()) || self.role == "admin"
    }

    /// 检查是否为管理员
    pub fn is_admin(&self) -> bool {
        self.role == "admin"
    }

    /// 检查 token 是否过期
    pub fn is_expired(&self) -> bool {
        let now = Utc::now().timestamp();
        self.exp < now
    }
}

// ============================================================================
// API 响应包装
// ============================================================================

/// 通用 API 响应
#[derive(Debug, Clone, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

impl<T> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            message: None,
        }
    }

    pub fn success_with_message(data: T, message: impl Into<String>) -> Self {
        Self {
            success: true,
            data: Some(data),
            message: Some(message.into()),
        }
    }
}

impl ApiResponse<()> {
    pub fn ok() -> Self {
        Self {
            success: true,
            data: None,
            message: None,
        }
    }

    pub fn ok_with_message(message: impl Into<String>) -> Self {
        Self {
            success: true,
            data: None,
            message: Some(message.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_claims_permission_check() {
        let claims = Claims {
            sub: "user-1".to_string(),
            tenant_id: "tenant-1".to_string(),
            email: "test@example.com".to_string(),
            role: "developer".to_string(),
            permissions: vec!["read".to_string(), "write".to_string()],
            exp: Utc::now().timestamp() + 3600,
            iat: Utc::now().timestamp(),
            iss: "insightflow".to_string(),
            token_type: "access".to_string(),
            session_id: None,
        };

        assert!(claims.has_permission("read"));
        assert!(!claims.has_permission("admin"));
        assert!(!claims.is_admin());
    }

    #[test]
    fn test_admin_has_all_permissions() {
        let claims = Claims {
            sub: "admin-1".to_string(),
            tenant_id: "tenant-1".to_string(),
            email: "admin@example.com".to_string(),
            role: "admin".to_string(),
            permissions: vec![],
            exp: Utc::now().timestamp() + 3600,
            iat: Utc::now().timestamp(),
            iss: "insightflow".to_string(),
            token_type: "access".to_string(),
            session_id: None,
        };

        assert!(claims.has_permission("any_permission"));
        assert!(claims.is_admin());
    }
}
