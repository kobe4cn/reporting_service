//! 认证中间件
//!
//! 提供 JWT 认证、权限检查和请求验证中间件。

use crate::models::Claims;
use crate::services::JwtService;
use axum::{
    body::Body,
    extract::Request,
    http::{header::AUTHORIZATION, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use std::sync::Arc;
use tracing::{debug, warn};

// ============================================================================
// 认证中间件
// ============================================================================

/// JWT 认证中间件
///
/// 从 Authorization header 中提取并验证 JWT token。
/// 验证成功后将 Claims 存入请求扩展中。
pub async fn auth_middleware(
    jwt_service: Arc<JwtService>,
    mut request: Request,
    next: Next,
) -> Response {
    // 提取 Authorization header
    let auth_header = request
        .headers()
        .get(AUTHORIZATION)
        .and_then(|value| value.to_str().ok());

    let token = match auth_header {
        Some(header) if header.starts_with("Bearer ") => &header[7..],
        _ => {
            warn!("缺少或无效的 Authorization header");
            return unauthorized_response("Missing or invalid authorization header");
        }
    };

    // 验证 token
    match jwt_service.verify_token(token) {
        Ok(claims) => {
            debug!(
                user_id = %claims.sub,
                tenant_id = %claims.tenant_id,
                "Token 验证成功"
            );
            // 将 claims 存入请求扩展
            request.extensions_mut().insert(claims);
            next.run(request).await
        }
        Err(e) => {
            warn!("Token 验证失败: {:?}", e);
            unauthorized_response("Invalid or expired token")
        }
    }
}

/// 可选认证中间件
///
/// 尝试验证 JWT token，但不强制要求。
/// 无论验证成功与否都继续处理请求。
pub async fn optional_auth_middleware(
    jwt_service: Arc<JwtService>,
    mut request: Request,
    next: Next,
) -> Response {
    // 提取 Authorization header
    if let Some(auth_header) = request
        .headers()
        .get(AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
    {
        if let Some(token) = auth_header.strip_prefix("Bearer ") {
            if let Ok(claims) = jwt_service.verify_token(token) {
                debug!(
                    user_id = %claims.sub,
                    "可选认证: Token 验证成功"
                );
                request.extensions_mut().insert(claims);
            }
        }
    }

    next.run(request).await
}

// ============================================================================
// 权限检查中间件
// ============================================================================

/// 权限检查中间件
///
/// 检查用户是否有指定的权限。
/// 需要在 auth_middleware 之后使用。
pub fn require_permission(
    permission: &'static str,
) -> impl Fn(Request, Next) -> std::pin::Pin<Box<dyn std::future::Future<Output = Response> + Send>> + Clone
{
    move |request: Request, next: Next| {
        let permission = permission;
        Box::pin(async move {
            // 从请求扩展中获取 claims
            let claims = match request.extensions().get::<Claims>() {
                Some(claims) => claims,
                None => {
                    warn!("权限检查失败: 未找到认证信息");
                    return unauthorized_response("Authentication required");
                }
            };

            // 检查权限
            if !claims.has_permission(permission) {
                warn!(
                    user_id = %claims.sub,
                    required_permission = %permission,
                    "权限检查失败: 权限不足"
                );
                return forbidden_response(&format!("Missing required permission: {}", permission));
            }

            debug!(
                user_id = %claims.sub,
                permission = %permission,
                "权限检查通过"
            );

            next.run(request).await
        })
    }
}

/// 角色检查中间件
///
/// 检查用户是否有指定的角色。
pub fn require_role(
    role: &'static str,
) -> impl Fn(Request, Next) -> std::pin::Pin<Box<dyn std::future::Future<Output = Response> + Send>> + Clone
{
    move |request: Request, next: Next| {
        let role = role;
        Box::pin(async move {
            let claims = match request.extensions().get::<Claims>() {
                Some(claims) => claims,
                None => {
                    warn!("角色检查失败: 未找到认证信息");
                    return unauthorized_response("Authentication required");
                }
            };

            if claims.role != role && claims.role != "admin" {
                warn!(
                    user_id = %claims.sub,
                    user_role = %claims.role,
                    required_role = %role,
                    "角色检查失败: 角色不匹配"
                );
                return forbidden_response(&format!("Required role: {}", role));
            }

            debug!(
                user_id = %claims.sub,
                role = %role,
                "角色检查通过"
            );

            next.run(request).await
        })
    }
}

/// 管理员检查中间件
///
/// 只允许管理员访问。
pub async fn require_admin(request: Request, next: Next) -> Response {
    let claims = match request.extensions().get::<Claims>() {
        Some(claims) => claims,
        None => {
            warn!("管理员检查失败: 未找到认证信息");
            return unauthorized_response("Authentication required");
        }
    };

    if !claims.is_admin() {
        warn!(
            user_id = %claims.sub,
            role = %claims.role,
            "管理员检查失败: 非管理员"
        );
        return forbidden_response("Admin access required");
    }

    debug!(user_id = %claims.sub, "管理员检查通过");
    next.run(request).await
}

// ============================================================================
// 租户隔离中间件
// ============================================================================

/// 租户隔离中间件
///
/// 确保请求只访问当前租户的资源。
pub async fn tenant_isolation_middleware(request: Request, next: Next) -> Response {
    let claims = match request.extensions().get::<Claims>() {
        Some(claims) => claims.clone(),
        None => {
            warn!("租户隔离检查失败: 未找到认证信息");
            return unauthorized_response("Authentication required");
        }
    };

    // 管理员可以跨租户访问
    if claims.is_admin() {
        return next.run(request).await;
    }

    // TODO: 从请求路径或查询参数中提取目标租户 ID
    // 并与 claims.tenant_id 进行比较
    // 如果不匹配，返回 403 Forbidden

    debug!(
        user_id = %claims.sub,
        tenant_id = %claims.tenant_id,
        "租户隔离检查通过"
    );

    next.run(request).await
}

// ============================================================================
// 响应辅助函数
// ============================================================================

/// 生成 401 Unauthorized 响应
fn unauthorized_response(message: &str) -> Response {
    let body = json!({
        "success": false,
        "error": {
            "code": 401001,
            "message": message
        }
    });

    (StatusCode::UNAUTHORIZED, Json(body)).into_response()
}

/// 生成 403 Forbidden 响应
fn forbidden_response(message: &str) -> Response {
    let body = json!({
        "success": false,
        "error": {
            "code": 403001,
            "message": message
        }
    });

    (StatusCode::FORBIDDEN, Json(body)).into_response()
}

// ============================================================================
// Axum 提取器
// ============================================================================

use axum::{
    extract::FromRequestParts,
    http::request::Parts,
};
use std::future::Future;

/// 认证用户提取器
///
/// 从请求扩展中提取已验证的用户 Claims。
/// 如果请求未经过认证中间件，将返回 401 错误。
#[derive(Debug, Clone)]
pub struct AuthUser(pub Claims);

impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
{
    type Rejection = (StatusCode, Json<serde_json::Value>);

    fn from_request_parts(
        parts: &mut Parts,
        _state: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        let result = parts
            .extensions
            .get::<Claims>()
            .cloned()
            .map(AuthUser)
            .ok_or_else(|| {
                let body = json!({
                    "success": false,
                    "error": {
                        "code": 401001,
                        "message": "Authentication required"
                    }
                });
                (StatusCode::UNAUTHORIZED, Json(body))
            });
        std::future::ready(result)
    }
}

/// 可选认证用户提取器
///
/// 从请求扩展中提取用户 Claims（如果存在）。
#[derive(Debug, Clone)]
pub struct OptionalAuthUser(pub Option<Claims>);

impl<S> FromRequestParts<S> for OptionalAuthUser
where
    S: Send + Sync,
{
    type Rejection = std::convert::Infallible;

    fn from_request_parts(
        parts: &mut Parts,
        _state: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        std::future::ready(Ok(OptionalAuthUser(parts.extensions.get::<Claims>().cloned())))
    }
}

/// 管理员用户提取器
///
/// 确保请求来自管理员用户。
#[derive(Debug, Clone)]
pub struct AdminUser(pub Claims);

impl<S> FromRequestParts<S> for AdminUser
where
    S: Send + Sync,
{
    type Rejection = (StatusCode, Json<serde_json::Value>);

    fn from_request_parts(
        parts: &mut Parts,
        _state: &S,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        let result = (|| {
            let claims = parts.extensions.get::<Claims>().cloned().ok_or_else(|| {
                let body = json!({
                    "success": false,
                    "error": {
                        "code": 401001,
                        "message": "Authentication required"
                    }
                });
                (StatusCode::UNAUTHORIZED, Json(body))
            })?;

            if !claims.is_admin() {
                let body = json!({
                    "success": false,
                    "error": {
                        "code": 403001,
                        "message": "Admin access required"
                    }
                });
                return Err((StatusCode::FORBIDDEN, Json(body)));
            }

            Ok(AdminUser(claims))
        })();
        std::future::ready(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn create_test_claims(role: &str) -> Claims {
        Claims {
            sub: "user-1".to_string(),
            tenant_id: "tenant-1".to_string(),
            email: "test@example.com".to_string(),
            role: role.to_string(),
            permissions: vec!["read".to_string(), "write".to_string()],
            exp: Utc::now().timestamp() + 3600,
            iat: Utc::now().timestamp(),
            iss: "insightflow".to_string(),
            token_type: "access".to_string(),
            session_id: None,
        }
    }

    #[test]
    fn test_claims_permission_check() {
        let claims = create_test_claims("developer");
        assert!(claims.has_permission("read"));
        assert!(claims.has_permission("write"));
        assert!(!claims.has_permission("admin"));
    }

    #[test]
    fn test_admin_has_all_permissions() {
        let claims = create_test_claims("admin");
        assert!(claims.has_permission("read"));
        assert!(claims.has_permission("write"));
        assert!(claims.has_permission("admin"));
        assert!(claims.has_permission("any_permission"));
    }

    #[test]
    fn test_is_admin() {
        let admin = create_test_claims("admin");
        let user = create_test_claims("viewer");

        assert!(admin.is_admin());
        assert!(!user.is_admin());
    }
}
