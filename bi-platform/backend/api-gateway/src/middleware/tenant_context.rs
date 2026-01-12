//! 租户上下文中间件

use axum::{
    body::Body,
    http::{Request, StatusCode},
    middleware::Next,
    response::Response,
};
use crate::auth::Claims;

/// 租户上下文
#[derive(Clone, Debug)]
pub struct TenantContext {
    pub tenant_id: String,
    pub user_id: String,
    pub role: String,
}

impl TenantContext {
    pub fn from_claims(claims: &Claims) -> Self {
        Self {
            tenant_id: claims.tenant_id.clone(),
            user_id: claims.sub.clone(),
            role: claims.role.clone(),
        }
    }
}

/// 租户上下文中间件
/// 确保已认证请求包含有效的租户信息
pub async fn tenant_context_middleware(
    request: Request<Body>,
    next: Next,
) -> Result<Response, StatusCode> {
    // 从请求扩展中获取已认证的 claims
    let extensions = request.extensions();

    if let Some(claims) = extensions.get::<Claims>() {
        // 验证租户 ID 存在
        if claims.tenant_id.is_empty() {
            return Err(StatusCode::FORBIDDEN);
        }

        // 可以在这里添加租户状态检查（是否被禁用等）
        // TODO: 查询租户状态

        Ok(next.run(request).await)
    } else {
        // 未认证的请求直接通过（由认证中间件处理）
        Ok(next.run(request).await)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tenant_context() {
        let claims = Claims {
            sub: "user-1".to_string(),
            tenant_id: "tenant-1".to_string(),
            email: "test@example.com".to_string(),
            role: "admin".to_string(),
            exp: 0,
            iat: 0,
            iss: "test".to_string(),
            permissions: vec![],
        };

        let ctx = TenantContext::from_claims(&claims);
        assert_eq!(ctx.tenant_id, "tenant-1");
        assert_eq!(ctx.user_id, "user-1");
    }
}
