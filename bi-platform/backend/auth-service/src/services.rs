//! 认证服务层
//!
//! 提供用户认证、密码管理、JWT Token 处理和会话管理的核心业务逻辑。

use crate::models::{
    AuthAuditLog, AuthEventType, Claims, DeviceInfo, LoginRequest, LoginResponse,
    RefreshTokenRequest, RefreshTokenResponse, RegisterRequest, RegisterResponse, SessionInfo,
    UserInfo, VerifyTokenResponse,
};
use crate::repositories::UserRepository;
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use async_trait::async_trait;
use chrono::{Duration, Utc};
use insightflow_common::{AppError, AppResult};
use insightflow_domain::entities::user::{Model as UserModel, UserRole, UserStatus};
use insightflow_domain::enums::permission::role_permissions;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use redis::AsyncCommands;
use serde_json;
use std::sync::Arc;
use tracing::{error, info, warn};
use uuid::Uuid;

// ============================================================================
// 配置常量
// ============================================================================

/// Access Token 默认有效期（秒）
const ACCESS_TOKEN_EXPIRY: i64 = 3600; // 1 小时

/// Access Token 记住我有效期（秒）
const ACCESS_TOKEN_EXPIRY_REMEMBER: i64 = 86400 * 7; // 7 天

/// Refresh Token 有效期（秒）
const REFRESH_TOKEN_EXPIRY: i64 = 86400 * 30; // 30 天

/// 最大登录失败次数
const MAX_LOGIN_ATTEMPTS: u32 = 5;

/// 登录锁定时间（秒）
const LOCKOUT_DURATION: i64 = 900; // 15 分钟

/// Token 签发者
const TOKEN_ISSUER: &str = "insightflow";

// ============================================================================
// 密码服务
// ============================================================================

/// 密码服务 - 处理密码哈希和验证
pub struct PasswordService {
    argon2: Argon2<'static>,
}

impl Default for PasswordService {
    fn default() -> Self {
        Self::new()
    }
}

impl PasswordService {
    pub fn new() -> Self {
        Self {
            argon2: Argon2::default(),
        }
    }

    /// 对密码进行哈希
    pub fn hash_password(&self, password: &str) -> AppResult<String> {
        let salt = SaltString::generate(&mut OsRng);
        self.argon2
            .hash_password(password.as_bytes(), &salt)
            .map(|hash| hash.to_string())
            .map_err(|e| AppError::InternalError {
                message: format!("密码哈希失败: {}", e),
            })
    }

    /// 验证密码
    pub fn verify_password(&self, password: &str, hash: &str) -> AppResult<bool> {
        let parsed_hash = PasswordHash::new(hash).map_err(|e| AppError::InternalError {
            message: format!("无效的密码哈希格式: {}", e),
        })?;

        Ok(self
            .argon2
            .verify_password(password.as_bytes(), &parsed_hash)
            .is_ok())
    }

    /// 验证密码强度
    pub fn validate_password_strength(&self, password: &str) -> AppResult<()> {
        if password.len() < 8 {
            return Err(AppError::ValidationError {
                message: "密码至少 8 个字符".to_string(),
            });
        }

        let has_uppercase = password.chars().any(|c| c.is_uppercase());
        let has_lowercase = password.chars().any(|c| c.is_lowercase());
        let has_digit = password.chars().any(|c| c.is_ascii_digit());

        if !has_uppercase || !has_lowercase || !has_digit {
            return Err(AppError::ValidationError {
                message: "密码必须包含大小写字母和数字".to_string(),
            });
        }

        Ok(())
    }
}

// ============================================================================
// JWT 服务
// ============================================================================

/// JWT 服务 - 处理 Token 的生成和验证
pub struct JwtService {
    secret: String,
    issuer: String,
}

impl JwtService {
    pub fn new(secret: String) -> Self {
        Self {
            secret,
            issuer: TOKEN_ISSUER.to_string(),
        }
    }

    /// 从环境变量创建
    pub fn from_env() -> Self {
        let secret = std::env::var("JWT_SECRET").unwrap_or_else(|_| {
            warn!("JWT_SECRET 环境变量未设置，使用默认值（仅用于开发）");
            "insightflow-dev-secret-key".to_string()
        });
        Self::new(secret)
    }

    /// 生成 Access Token
    pub fn generate_access_token(
        &self,
        user: &UserModel,
        permissions: Vec<String>,
        remember_me: bool,
        session_id: Option<String>,
    ) -> AppResult<(String, i64)> {
        let expiry = if remember_me {
            ACCESS_TOKEN_EXPIRY_REMEMBER
        } else {
            ACCESS_TOKEN_EXPIRY
        };

        let now = Utc::now();
        let claims = Claims {
            sub: user.id.to_string(),
            tenant_id: user.tenant_id.to_string(),
            email: user.email.clone(),
            role: format!("{:?}", user.role).to_lowercase(),
            permissions,
            exp: (now + Duration::seconds(expiry)).timestamp(),
            iat: now.timestamp(),
            iss: self.issuer.clone(),
            token_type: "access".to_string(),
            session_id,
        };

        let token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.secret.as_bytes()),
        )
        .map_err(|e| AppError::InternalError {
            message: format!("Token 生成失败: {}", e),
        })?;

        Ok((token, expiry))
    }

    /// 生成 Refresh Token
    pub fn generate_refresh_token(
        &self,
        user: &UserModel,
        session_id: &str,
    ) -> AppResult<(String, i64)> {
        let now = Utc::now();
        let claims = Claims {
            sub: user.id.to_string(),
            tenant_id: user.tenant_id.to_string(),
            email: user.email.clone(),
            role: format!("{:?}", user.role).to_lowercase(),
            permissions: vec![],
            exp: (now + Duration::seconds(REFRESH_TOKEN_EXPIRY)).timestamp(),
            iat: now.timestamp(),
            iss: self.issuer.clone(),
            token_type: "refresh".to_string(),
            session_id: Some(session_id.to_string()),
        };

        let token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.secret.as_bytes()),
        )
        .map_err(|e| AppError::InternalError {
            message: format!("Refresh Token 生成失败: {}", e),
        })?;

        Ok((token, REFRESH_TOKEN_EXPIRY))
    }

    /// 验证并解析 Token
    pub fn verify_token(&self, token: &str) -> AppResult<Claims> {
        let validation = Validation::default();
        decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.secret.as_bytes()),
            &validation,
        )
        .map(|data| data.claims)
        .map_err(|e| {
            warn!("Token 验证失败: {}", e);
            AppError::InvalidToken
        })
    }

    /// 验证 Refresh Token
    pub fn verify_refresh_token(&self, token: &str) -> AppResult<Claims> {
        let claims = self.verify_token(token)?;
        if claims.token_type != "refresh" {
            return Err(AppError::InvalidToken);
        }
        Ok(claims)
    }
}

// ============================================================================
// 会话服务
// ============================================================================

/// 会话服务 - 管理用户会话（存储在 Redis 中）
pub struct SessionService {
    redis: redis::aio::MultiplexedConnection,
}

impl SessionService {
    pub fn new(redis: redis::aio::MultiplexedConnection) -> Self {
        Self { redis }
    }

    /// 创建新会话
    pub async fn create_session(
        &mut self,
        user_id: &str,
        tenant_id: &str,
        refresh_token: &str,
        device_info: Option<DeviceInfo>,
        ip_address: Option<String>,
    ) -> AppResult<String> {
        let session_id = Uuid::new_v4().to_string();
        let now = Utc::now();

        let session = SessionInfo {
            user_id: user_id.to_string(),
            tenant_id: tenant_id.to_string(),
            refresh_token: refresh_token.to_string(),
            device_info,
            ip_address,
            created_at: now,
            last_activity: now,
            expires_at: now + Duration::seconds(REFRESH_TOKEN_EXPIRY),
        };

        let key = format!("session:{}", session_id);
        let value = serde_json::to_string(&session)?;

        self.redis
            .set_ex::<_, _, ()>(&key, &value, REFRESH_TOKEN_EXPIRY as u64)
            .await
            .map_err(|e| AppError::CacheError(format!("创建会话失败: {}", e)))?;

        // 添加到用户的会话列表
        let user_sessions_key = format!("user_sessions:{}", user_id);
        self.redis
            .sadd::<_, _, ()>(&user_sessions_key, &session_id)
            .await
            .map_err(|e| AppError::CacheError(format!("更新用户会话列表失败: {}", e)))?;

        info!(
            session_id = %session_id,
            user_id = %user_id,
            "新会话已创建"
        );

        Ok(session_id)
    }

    /// 获取会话
    pub async fn get_session(&mut self, session_id: &str) -> AppResult<Option<SessionInfo>> {
        let key = format!("session:{}", session_id);
        let value: Option<String> = self
            .redis
            .get(&key)
            .await
            .map_err(|e| AppError::CacheError(format!("获取会话失败: {}", e)))?;

        match value {
            Some(v) => {
                let session: SessionInfo = serde_json::from_str(&v)?;
                Ok(Some(session))
            }
            None => Ok(None),
        }
    }

    /// 更新会话活动时间
    pub async fn update_session_activity(&mut self, session_id: &str) -> AppResult<()> {
        let key = format!("session:{}", session_id);
        if let Some(mut session) = self.get_session(session_id).await? {
            session.last_activity = Utc::now();
            let value = serde_json::to_string(&session)?;
            let ttl = (session.expires_at - Utc::now()).num_seconds().max(0) as u64;
            self.redis
                .set_ex::<_, _, ()>(&key, &value, ttl)
                .await
                .map_err(|e| AppError::CacheError(format!("更新会话失败: {}", e)))?;
        }
        Ok(())
    }

    /// 删除会话
    pub async fn delete_session(&mut self, session_id: &str) -> AppResult<()> {
        let key = format!("session:{}", session_id);

        // 获取会话信息以清理用户会话列表
        if let Some(session) = self.get_session(session_id).await? {
            let user_sessions_key = format!("user_sessions:{}", session.user_id);
            self.redis
                .srem::<_, _, ()>(&user_sessions_key, session_id)
                .await
                .map_err(|e| AppError::CacheError(format!("从用户会话列表删除失败: {}", e)))?;
        }

        self.redis
            .del::<_, ()>(&key)
            .await
            .map_err(|e| AppError::CacheError(format!("删除会话失败: {}", e)))?;

        info!(session_id = %session_id, "会话已删除");
        Ok(())
    }

    /// 删除用户所有会话
    pub async fn delete_all_user_sessions(&mut self, user_id: &str) -> AppResult<u32> {
        let user_sessions_key = format!("user_sessions:{}", user_id);
        let session_ids: Vec<String> = self
            .redis
            .smembers(&user_sessions_key)
            .await
            .map_err(|e| AppError::CacheError(format!("获取用户会话列表失败: {}", e)))?;

        let count = session_ids.len() as u32;
        for session_id in session_ids {
            let key = format!("session:{}", session_id);
            self.redis
                .del::<_, ()>(&key)
                .await
                .map_err(|e| AppError::CacheError(format!("删除会话失败: {}", e)))?;
        }

        self.redis
            .del::<_, ()>(&user_sessions_key)
            .await
            .map_err(|e| AppError::CacheError(format!("清空用户会话列表失败: {}", e)))?;

        info!(user_id = %user_id, count = %count, "已删除用户所有会话");
        Ok(count)
    }
}

// ============================================================================
// 登录限制服务
// ============================================================================

/// 登录限制服务 - 防止暴力破解
pub struct LoginLimiter {
    redis: redis::aio::MultiplexedConnection,
}

impl LoginLimiter {
    pub fn new(redis: redis::aio::MultiplexedConnection) -> Self {
        Self { redis }
    }

    /// 检查是否被锁定
    pub async fn is_locked(&mut self, email: &str) -> AppResult<bool> {
        let key = format!("login_locked:{}", email);
        let locked: bool = self
            .redis
            .exists(&key)
            .await
            .map_err(|e| AppError::CacheError(format!("检查锁定状态失败: {}", e)))?;
        Ok(locked)
    }

    /// 记录失败登录
    pub async fn record_failure(&mut self, email: &str) -> AppResult<u32> {
        let key = format!("login_attempts:{}", email);
        let attempts: u32 = self
            .redis
            .incr(&key, 1)
            .await
            .map_err(|e| AppError::CacheError(format!("记录登录失败次数失败: {}", e)))?;

        // 设置过期时间
        self.redis
            .expire::<_, ()>(&key, LOCKOUT_DURATION)
            .await
            .map_err(|e| AppError::CacheError(format!("设置过期时间失败: {}", e)))?;

        // 如果超过最大尝试次数，锁定账户
        if attempts >= MAX_LOGIN_ATTEMPTS {
            let lock_key = format!("login_locked:{}", email);
            self.redis
                .set_ex::<_, _, ()>(&lock_key, "1", LOCKOUT_DURATION as u64)
                .await
                .map_err(|e| AppError::CacheError(format!("锁定账户失败: {}", e)))?;

            warn!(email = %email, "账户已被锁定，登录失败次数过多");
        }

        Ok(attempts)
    }

    /// 重置登录失败计数
    pub async fn reset(&mut self, email: &str) -> AppResult<()> {
        let key = format!("login_attempts:{}", email);
        self.redis
            .del::<_, ()>(&key)
            .await
            .map_err(|e| AppError::CacheError(format!("重置登录失败计数失败: {}", e)))?;
        Ok(())
    }
}

// ============================================================================
// 认证服务
// ============================================================================

/// 认证服务 - 协调所有认证相关操作
pub struct AuthService {
    user_repo: Arc<dyn UserRepository>,
    password_service: PasswordService,
    jwt_service: JwtService,
    session_service: SessionService,
    login_limiter: LoginLimiter,
}

impl AuthService {
    pub fn new(
        user_repo: Arc<dyn UserRepository>,
        redis: redis::aio::MultiplexedConnection,
    ) -> Self {
        Self {
            user_repo,
            password_service: PasswordService::new(),
            jwt_service: JwtService::from_env(),
            session_service: SessionService::new(redis.clone()),
            login_limiter: LoginLimiter::new(redis),
        }
    }

    /// 用户登录
    pub async fn login(
        &mut self,
        request: LoginRequest,
        ip_address: Option<String>,
        user_agent: Option<String>,
    ) -> AppResult<LoginResponse> {
        let email = request.email.trim().to_lowercase();

        // 检查账户是否被锁定
        if self.login_limiter.is_locked(&email).await? {
            return Err(AppError::AuthenticationFailed {
                code: 101002,
                message: "账户已被锁定，请稍后重试".to_string(),
            });
        }

        // 查找用户
        let user = self
            .user_repo
            .find_by_email(&email)
            .await?
            .ok_or_else(|| AppError::AuthenticationFailed {
                code: 101001,
                message: "用户名或密码错误".to_string(),
            })?;

        // 检查用户状态
        if user.status == UserStatus::Locked {
            return Err(AppError::AuthenticationFailed {
                code: 101003,
                message: "账户已被禁用".to_string(),
            });
        }

        if user.status == UserStatus::Pending {
            return Err(AppError::AuthenticationFailed {
                code: 101004,
                message: "账户待激活".to_string(),
            });
        }

        // 验证密码
        let password_hash = user.password_hash.as_ref().ok_or_else(|| {
            AppError::AuthenticationFailed {
                code: 101005,
                message: "该账户未设置密码，请使用 SSO 登录".to_string(),
            }
        })?;

        let password_valid = self
            .password_service
            .verify_password(&request.password, password_hash)?;

        if !password_valid {
            // 记录失败尝试
            let attempts = self.login_limiter.record_failure(&email).await?;
            let remaining = MAX_LOGIN_ATTEMPTS.saturating_sub(attempts);

            if remaining == 0 {
                return Err(AppError::AuthenticationFailed {
                    code: 101002,
                    message: "登录失败次数过多，账户已被锁定".to_string(),
                });
            }

            return Err(AppError::AuthenticationFailed {
                code: 101001,
                message: format!("用户名或密码错误，还剩 {} 次尝试", remaining),
            });
        }

        // 登录成功，重置失败计数
        self.login_limiter.reset(&email).await?;

        // 生成权限列表
        let permissions = self.get_user_permissions(&user.role);

        // 生成 session 和 tokens
        let session_id = Uuid::new_v4().to_string();
        let (access_token, expires_in) = self.jwt_service.generate_access_token(
            &user,
            permissions,
            request.remember_me,
            Some(session_id.clone()),
        )?;
        let (refresh_token, _) = self
            .jwt_service
            .generate_refresh_token(&user, &session_id)?;

        // 创建会话
        let device_info = user_agent.map(|ua| DeviceInfo {
            user_agent: Some(ua),
            device_type: None,
            os: None,
            browser: None,
        });

        self.session_service
            .create_session(
                &user.id.to_string(),
                &user.tenant_id.to_string(),
                &refresh_token,
                device_info,
                ip_address,
            )
            .await?;

        // 更新最后登录时间
        self.user_repo.update_last_login(&user.id.to_string()).await?;

        info!(
            user_id = %user.id,
            email = %email,
            "用户登录成功"
        );

        Ok(LoginResponse {
            access_token,
            refresh_token,
            token_type: "Bearer".to_string(),
            expires_in,
            user: self.user_to_info(&user),
        })
    }

    /// 用户注册
    pub async fn register(&mut self, request: RegisterRequest) -> AppResult<RegisterResponse> {
        let email = request.email.trim().to_lowercase();

        // 验证密码强度
        self.password_service
            .validate_password_strength(&request.password)?;

        // 检查邮箱是否已注册
        if self.user_repo.find_by_email(&email).await?.is_some() {
            return Err(AppError::AlreadyExists {
                resource_type: "user".to_string(),
                resource_id: email.clone(),
            });
        }

        // 哈希密码
        let password_hash = self.password_service.hash_password(&request.password)?;

        // 确定租户 ID
        let tenant_id = request
            .tenant_id
            .map(|id| Uuid::parse_str(&id).unwrap_or_else(|_| Uuid::new_v4()))
            .unwrap_or_else(Uuid::new_v4);

        // 创建用户
        let user_id = Uuid::new_v4();
        let now = Utc::now();

        let user = UserModel {
            id: user_id,
            tenant_id,
            email: email.clone(),
            password_hash: Some(password_hash),
            name: request.name,
            avatar_url: None,
            status: UserStatus::Active,
            role: UserRole::Viewer, // 默认角色
            preferences: None,
            last_login_at: Some(now),
            created_at: now,
            updated_at: now,
            deleted_at: None,
        };

        self.user_repo.create(&user).await?;

        // 生成 tokens
        let session_id = Uuid::new_v4().to_string();
        let permissions = self.get_user_permissions(&user.role);
        let (access_token, expires_in) = self.jwt_service.generate_access_token(
            &user,
            permissions,
            false,
            Some(session_id.clone()),
        )?;
        let (refresh_token, _) = self
            .jwt_service
            .generate_refresh_token(&user, &session_id)?;

        // 创建会话
        self.session_service
            .create_session(&user.id.to_string(), &user.tenant_id.to_string(), &refresh_token, None, None)
            .await?;

        info!(
            user_id = %user.id,
            email = %email,
            "用户注册成功"
        );

        Ok(RegisterResponse {
            user: self.user_to_info(&user),
            access_token,
            refresh_token,
            expires_in,
        })
    }

    /// 刷新 Token
    pub async fn refresh_token(
        &mut self,
        request: RefreshTokenRequest,
    ) -> AppResult<RefreshTokenResponse> {
        // 验证 refresh token
        let claims = self
            .jwt_service
            .verify_refresh_token(&request.refresh_token)?;

        // 检查会话是否存在
        let session_id = claims.session_id.ok_or(AppError::InvalidToken)?;
        let session = self
            .session_service
            .get_session(&session_id)
            .await?
            .ok_or(AppError::InvalidToken)?;

        // 验证 refresh token 匹配
        if session.refresh_token != request.refresh_token {
            return Err(AppError::InvalidToken);
        }

        // 获取用户
        let user = self
            .user_repo
            .find_by_id(&claims.sub)
            .await?
            .ok_or(AppError::InvalidToken)?;

        // 生成新的 tokens
        let new_session_id = Uuid::new_v4().to_string();
        let permissions = self.get_user_permissions(&user.role);
        let (access_token, expires_in) = self.jwt_service.generate_access_token(
            &user,
            permissions,
            false,
            Some(new_session_id.clone()),
        )?;
        let (refresh_token, _) = self
            .jwt_service
            .generate_refresh_token(&user, &new_session_id)?;

        // 删除旧会话，创建新会话
        self.session_service.delete_session(&session_id).await?;
        self.session_service
            .create_session(
                &user.id.to_string(),
                &user.tenant_id.to_string(),
                &refresh_token,
                session.device_info,
                session.ip_address,
            )
            .await?;

        Ok(RefreshTokenResponse {
            access_token,
            refresh_token,
            token_type: "Bearer".to_string(),
            expires_in,
        })
    }

    /// 登出
    pub async fn logout(&mut self, access_token: &str) -> AppResult<()> {
        let claims = self.jwt_service.verify_token(access_token)?;
        if let Some(session_id) = claims.session_id {
            self.session_service.delete_session(&session_id).await?;
        }
        info!(user_id = %claims.sub, "用户登出成功");
        Ok(())
    }

    /// 登出所有设备
    pub async fn logout_all(&mut self, user_id: &str) -> AppResult<u32> {
        let count = self
            .session_service
            .delete_all_user_sessions(user_id)
            .await?;
        info!(user_id = %user_id, count = %count, "已登出所有设备");
        Ok(count)
    }

    /// 验证 Token
    pub async fn verify_token(&self, token: &str) -> AppResult<VerifyTokenResponse> {
        match self.jwt_service.verify_token(token) {
            Ok(claims) => {
                let user = self.user_repo.find_by_id(&claims.sub).await?;
                let expires_at =
                    chrono::DateTime::from_timestamp(claims.exp, 0).map(|dt| dt.with_timezone(&Utc));

                Ok(VerifyTokenResponse {
                    valid: true,
                    user: user.map(|u| self.user_to_info(&u)),
                    expires_at,
                })
            }
            Err(_) => Ok(VerifyTokenResponse {
                valid: false,
                user: None,
                expires_at: None,
            }),
        }
    }

    /// 获取当前用户
    pub async fn get_current_user(&self, claims: &Claims) -> AppResult<UserInfo> {
        let user = self
            .user_repo
            .find_by_id(&claims.sub)
            .await?
            .ok_or_else(|| AppError::NotFound {
                resource_type: "user".to_string(),
                resource_id: claims.sub.clone(),
            })?;

        Ok(self.user_to_info(&user))
    }

    /// 修改密码
    pub async fn change_password(
        &mut self,
        user_id: &str,
        current_password: &str,
        new_password: &str,
    ) -> AppResult<()> {
        // 验证密码强度
        self.password_service
            .validate_password_strength(new_password)?;

        // 获取用户
        let user = self
            .user_repo
            .find_by_id(user_id)
            .await?
            .ok_or_else(|| AppError::NotFound {
                resource_type: "user".to_string(),
                resource_id: user_id.to_string(),
            })?;

        // 验证当前密码
        let password_hash = user.password_hash.as_ref().ok_or_else(|| {
            AppError::ValidationError {
                message: "该账户未设置密码".to_string(),
            }
        })?;

        if !self
            .password_service
            .verify_password(current_password, password_hash)?
        {
            return Err(AppError::AuthenticationFailed {
                code: 101006,
                message: "当前密码错误".to_string(),
            });
        }

        // 哈希新密码并更新
        let new_hash = self.password_service.hash_password(new_password)?;
        self.user_repo.update_password(user_id, &new_hash).await?;

        // 登出所有会话
        self.session_service.delete_all_user_sessions(user_id).await?;

        info!(user_id = %user_id, "密码修改成功");
        Ok(())
    }

    // ============================================================================
    // 私有辅助方法
    // ============================================================================

    /// 获取用户权限列表
    fn get_user_permissions(&self, role: &UserRole) -> Vec<String> {
        let permissions = match role {
            UserRole::Admin => role_permissions::admin_permissions(),
            UserRole::Developer => role_permissions::developer_permissions(),
            UserRole::Analyst => role_permissions::analyst_permissions(),
            UserRole::Viewer => role_permissions::viewer_permissions(),
        };

        permissions
            .into_iter()
            .map(|p| format!("{}:{:?}", format!("{:?}", p.resource_type).to_lowercase(), p.action).to_lowercase())
            .collect()
    }

    /// 将用户模型转换为用户信息
    fn user_to_info(&self, user: &UserModel) -> UserInfo {
        UserInfo {
            id: user.id.to_string(),
            email: user.email.clone(),
            name: user.name.clone(),
            role: format!("{:?}", user.role).to_lowercase(),
            tenant_id: user.tenant_id.to_string(),
            avatar_url: user.avatar_url.clone(),
            status: format!("{:?}", user.status).to_lowercase(),
            last_login_at: user.last_login_at,
            created_at: user.created_at,
        }
    }

    // ============================================================================
    // 用户资料更新
    // ============================================================================

    /// 更新用户名字
    pub async fn update_user_name(&self, user_id: &str, name: &str) -> AppResult<()> {
        self.user_repo.update_name(user_id, name).await
    }

    /// 更新用户偏好设置
    pub async fn update_user_preferences(&self, user_id: &str, preferences: serde_json::Value) -> AppResult<()> {
        self.user_repo.update_preferences(user_id, preferences).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_password_hashing() {
        let service = PasswordService::new();
        let password = "SecurePassword123";

        let hash = service.hash_password(password).unwrap();
        assert!(service.verify_password(password, &hash).unwrap());
        assert!(!service.verify_password("WrongPassword", &hash).unwrap());
    }

    #[test]
    fn test_password_validation() {
        let service = PasswordService::new();

        assert!(service.validate_password_strength("Short1").is_err());
        assert!(service.validate_password_strength("alllowercase1").is_err());
        assert!(service.validate_password_strength("ALLUPPERCASE1").is_err());
        assert!(service.validate_password_strength("NoDigitsHere").is_err());
        assert!(service.validate_password_strength("ValidPass123").is_ok());
    }

    #[test]
    fn test_jwt_generation() {
        let service = JwtService::new("test-secret".to_string());
        let user_id = Uuid::new_v4();
        let tenant_id = Uuid::new_v4();
        let user = UserModel {
            id: user_id,
            tenant_id,
            email: "test@example.com".to_string(),
            password_hash: None,
            name: "Test User".to_string(),
            avatar_url: None,
            status: UserStatus::Active,
            role: UserRole::Developer,
            preferences: None,
            last_login_at: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            deleted_at: None,
        };

        let (token, _) = service
            .generate_access_token(&user, vec!["read".to_string()], false, None)
            .unwrap();
        let claims = service.verify_token(&token).unwrap();

        assert_eq!(claims.sub, user_id.to_string());
        assert_eq!(claims.tenant_id, tenant_id.to_string());
        assert_eq!(claims.role, "developer");
    }
}
