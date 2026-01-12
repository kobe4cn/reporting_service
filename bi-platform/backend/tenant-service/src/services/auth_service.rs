//! 认证服务
//!
//! 处理用户认证、令牌管理等核心认证逻辑

use std::sync::Arc;

use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

/// JWT Claims
#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    /// Subject (用户 ID)
    pub sub: String,
    /// 租户 ID
    pub tenant_id: String,
    /// 用户邮箱
    pub email: String,
    /// 用户角色
    pub role: String,
    /// 过期时间
    pub exp: i64,
    /// 签发时间
    pub iat: i64,
    /// 签发者
    pub iss: String,
    /// 权限列表
    pub permissions: Vec<String>,
}

/// 认证服务
pub struct AuthService {
    jwt_secret: String,
    jwt_expiry_hours: i64,
    refresh_expiry_days: i64,
}

impl AuthService {
    /// 创建新的认证服务实例
    pub fn new(jwt_secret: String, jwt_expiry_hours: i64, refresh_expiry_days: i64) -> Self {
        Self {
            jwt_secret,
            jwt_expiry_hours,
            refresh_expiry_days,
        }
    }

    /// 生成访问令牌
    pub fn generate_access_token(
        &self,
        user_id: &str,
        tenant_id: &str,
        email: &str,
        role: &str,
        permissions: Vec<String>,
    ) -> Result<String, jsonwebtoken::errors::Error> {
        let now = Utc::now();
        let exp = now + Duration::hours(self.jwt_expiry_hours);

        let claims = Claims {
            sub: user_id.to_string(),
            tenant_id: tenant_id.to_string(),
            email: email.to_string(),
            role: role.to_string(),
            exp: exp.timestamp(),
            iat: now.timestamp(),
            iss: "insightflow".to_string(),
            permissions,
        };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.jwt_secret.as_bytes()),
        )
    }

    /// 生成刷新令牌
    pub fn generate_refresh_token(&self, user_id: &str) -> Result<String, jsonwebtoken::errors::Error> {
        let now = Utc::now();
        let exp = now + Duration::days(self.refresh_expiry_days);

        #[derive(Serialize)]
        struct RefreshClaims {
            sub: String,
            exp: i64,
            iat: i64,
            token_type: String,
        }

        let claims = RefreshClaims {
            sub: user_id.to_string(),
            exp: exp.timestamp(),
            iat: now.timestamp(),
            token_type: "refresh".to_string(),
        };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.jwt_secret.as_bytes()),
        )
    }

    /// 验证访问令牌
    pub fn verify_access_token(&self, token: &str) -> Result<Claims, jsonwebtoken::errors::Error> {
        let token_data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.jwt_secret.as_bytes()),
            &Validation::default(),
        )?;

        Ok(token_data.claims)
    }

    /// 验证刷新令牌
    pub fn verify_refresh_token(&self, token: &str) -> Result<String, jsonwebtoken::errors::Error> {
        #[derive(Deserialize)]
        struct RefreshClaims {
            sub: String,
            token_type: String,
        }

        let token_data = decode::<RefreshClaims>(
            token,
            &DecodingKey::from_secret(self.jwt_secret.as_bytes()),
            &Validation::default(),
        )?;

        if token_data.claims.token_type != "refresh" {
            return Err(jsonwebtoken::errors::Error::from(
                jsonwebtoken::errors::ErrorKind::InvalidToken,
            ));
        }

        Ok(token_data.claims.sub)
    }

    /// 哈希密码
    pub fn hash_password(password: &str) -> Result<String, argon2::password_hash::Error> {
        use argon2::{
            password_hash::{rand_core::OsRng, PasswordHasher, SaltString},
            Argon2,
        };

        let salt = SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();
        let password_hash = argon2
            .hash_password(password.as_bytes(), &salt)?
            .to_string();

        Ok(password_hash)
    }

    /// 验证密码
    pub fn verify_password(password: &str, password_hash: &str) -> Result<bool, argon2::password_hash::Error> {
        use argon2::{
            password_hash::{PasswordHash, PasswordVerifier},
            Argon2,
        };

        let parsed_hash = PasswordHash::new(password_hash)?;
        Ok(Argon2::default()
            .verify_password(password.as_bytes(), &parsed_hash)
            .is_ok())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_password_hash_and_verify() {
        let password = "test_password_123";
        let hash = AuthService::hash_password(password).unwrap();

        assert!(AuthService::verify_password(password, &hash).unwrap());
        assert!(!AuthService::verify_password("wrong_password", &hash).unwrap());
    }

    #[test]
    fn test_jwt_token_generation_and_verification() {
        let service = AuthService::new(
            "test_secret_key".to_string(),
            24,
            7,
        );

        let token = service
            .generate_access_token(
                "user_123",
                "tenant_456",
                "test@example.com",
                "admin",
                vec!["read".to_string(), "write".to_string()],
            )
            .unwrap();

        let claims = service.verify_access_token(&token).unwrap();

        assert_eq!(claims.sub, "user_123");
        assert_eq!(claims.tenant_id, "tenant_456");
        assert_eq!(claims.email, "test@example.com");
        assert_eq!(claims.role, "admin");
    }
}
