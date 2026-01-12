//! JWT 认证模块

use axum::{
    extract::FromRequestParts,
    http::{header::AUTHORIZATION, request::Parts, StatusCode},
    RequestPartsExt,
};
use axum_extra::{
    headers::{authorization::Bearer, Authorization},
    TypedHeader,
};
use chrono::{Duration, Utc};
use insightflow_common::error::AppError;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

/// JWT Claims
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String,           // 用户 ID
    pub tenant_id: String,     // 租户 ID
    pub email: String,         // 邮箱
    pub role: String,          // 角色
    pub exp: i64,              // 过期时间
    pub iat: i64,              // 签发时间
    pub iss: String,           // 签发者
    #[serde(default)]
    pub permissions: Vec<String>, // 权限列表
}

impl Claims {
    pub fn new(
        user_id: String,
        tenant_id: String,
        email: String,
        role: String,
        permissions: Vec<String>,
        issuer: String,
        expiry_secs: i64,
    ) -> Self {
        let now = Utc::now();
        Self {
            sub: user_id,
            tenant_id,
            email,
            role,
            exp: (now + Duration::seconds(expiry_secs)).timestamp(),
            iat: now.timestamp(),
            iss: issuer,
            permissions,
        }
    }

    /// 检查是否有指定权限
    pub fn has_permission(&self, permission: &str) -> bool {
        self.permissions.contains(&permission.to_string()) || self.role == "admin"
    }

    /// 检查是否为管理员
    pub fn is_admin(&self) -> bool {
        self.role == "admin"
    }
}

/// JWT 编码
pub fn encode_token(claims: &Claims, secret: &str) -> Result<String, AppError> {
    encode(
        &Header::default(),
        claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|_| AppError::InternalError {
        message: "Failed to encode token".to_string(),
    })
}

/// JWT 解码
pub fn decode_token(token: &str, secret: &str) -> Result<Claims, AppError> {
    let validation = Validation::default();
    decode::<Claims>(token, &DecodingKey::from_secret(secret.as_bytes()), &validation)
        .map(|data| data.claims)
        .map_err(|_| AppError::InvalidToken)
}

/// 认证用户提取器
#[derive(Debug, Clone)]
pub struct AuthUser(pub Claims);

impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
{
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        // 从 Authorization header 提取 Bearer token
        let TypedHeader(Authorization(bearer)) = parts
            .extract::<TypedHeader<Authorization<Bearer>>>()
            .await
            .map_err(|_| (StatusCode::UNAUTHORIZED, "Missing authorization header"))?;

        // TODO: 从配置获取 secret，这里暂时硬编码
        let secret = std::env::var("JWT_SECRET").unwrap_or_else(|_| "secret".to_string());

        // 解码 token
        let claims = decode_token(bearer.token(), &secret)
            .map_err(|_| (StatusCode::UNAUTHORIZED, "Invalid token"))?;

        Ok(AuthUser(claims))
    }
}

/// 可选认证用户提取器
#[derive(Debug, Clone)]
pub struct OptionalAuthUser(pub Option<Claims>);

impl<S> FromRequestParts<S> for OptionalAuthUser
where
    S: Send + Sync,
{
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        match AuthUser::from_request_parts(parts, state).await {
            Ok(AuthUser(claims)) => Ok(OptionalAuthUser(Some(claims))),
            Err(_) => Ok(OptionalAuthUser(None)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_claims_creation() {
        let claims = Claims::new(
            "user-1".to_string(),
            "tenant-1".to_string(),
            "test@example.com".to_string(),
            "admin".to_string(),
            vec!["read".to_string(), "write".to_string()],
            "insightflow".to_string(),
            3600,
        );

        assert_eq!(claims.sub, "user-1");
        assert!(claims.is_admin());
        assert!(claims.has_permission("read"));
    }

    #[test]
    fn test_encode_decode_token() {
        let claims = Claims::new(
            "user-1".to_string(),
            "tenant-1".to_string(),
            "test@example.com".to_string(),
            "developer".to_string(),
            vec!["read".to_string()],
            "insightflow".to_string(),
            3600,
        );

        let secret = "test-secret";
        let token = encode_token(&claims, secret).unwrap();
        let decoded = decode_token(&token, secret).unwrap();

        assert_eq!(decoded.sub, claims.sub);
        assert_eq!(decoded.tenant_id, claims.tenant_id);
    }
}
