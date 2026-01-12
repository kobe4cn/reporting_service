//! HTTP 请求处理器
//!
//! 定义认证相关的 API 端点处理器。

use crate::models::{
    ApiResponse, ChangePasswordRequest, Claims, ForgotPasswordRequest, LoginRequest,
    LoginResponse, RefreshTokenRequest, RefreshTokenResponse, RegisterRequest, RegisterResponse,
    ResetPasswordRequest, UpdateUserRequest, UserInfo, VerifyTokenRequest, VerifyTokenResponse,
};
use crate::services::AuthService;
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    Json,
};
use insightflow_common::{AppError, AppResult};
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{error, info};
use validator::Validate;

// ============================================================================
// 应用状态
// ============================================================================

/// 应用状态
#[derive(Clone)]
pub struct AppState {
    pub auth_service: Arc<RwLock<AuthService>>,
}

impl AppState {
    pub fn new(auth_service: AuthService) -> Self {
        Self {
            auth_service: Arc::new(RwLock::new(auth_service)),
        }
    }
}

// ============================================================================
// 辅助函数
// ============================================================================

/// 从请求头中提取 IP 地址
fn extract_ip_from_headers(headers: &HeaderMap) -> Option<String> {
    // 优先使用 X-Forwarded-For 头
    if let Some(forwarded) = headers.get("x-forwarded-for") {
        if let Ok(value) = forwarded.to_str() {
            return Some(value.split(',').next().unwrap_or(value).trim().to_string());
        }
    }

    // 其次使用 X-Real-IP 头
    if let Some(real_ip) = headers.get("x-real-ip") {
        if let Ok(value) = real_ip.to_str() {
            return Some(value.to_string());
        }
    }

    None
}

/// 从请求头中提取 User-Agent
fn extract_user_agent(headers: &HeaderMap) -> Option<String> {
    headers
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
}

/// 从请求头中提取 Bearer Token
fn extract_bearer_token(headers: &HeaderMap) -> Option<String> {
    headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
        .map(|s| s.to_string())
}

/// 验证请求体
fn validate_request<T: Validate>(request: &T) -> AppResult<()> {
    request.validate().map_err(|e| AppError::ValidationError {
        message: e.to_string(),
    })
}

/// 将 AppError 转换为 HTTP 响应
fn error_to_response(err: AppError) -> (StatusCode, Json<serde_json::Value>) {
    let status = StatusCode::from_u16(err.http_status()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    let body = serde_json::json!({
        "success": false,
        "error": {
            "code": err.error_code(),
            "message": err.to_string()
        }
    });
    (status, Json(body))
}

// ============================================================================
// 登录相关处理器
// ============================================================================

/// POST /auth/login - 用户登录
pub async fn login(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<LoginRequest>,
) -> Result<Json<ApiResponse<LoginResponse>>, (StatusCode, Json<serde_json::Value>)> {
    // 验证请求
    validate_request(&request).map_err(error_to_response)?;

    let ip_address = extract_ip_from_headers(&headers);
    let user_agent = extract_user_agent(&headers);

    let mut auth_service = state.auth_service.write().await;
    let response = auth_service
        .login(request, ip_address, user_agent)
        .await
        .map_err(error_to_response)?;

    Ok(Json(ApiResponse::success(response)))
}

/// POST /auth/register - 用户注册
pub async fn register(
    State(state): State<AppState>,
    Json(request): Json<RegisterRequest>,
) -> Result<Json<ApiResponse<RegisterResponse>>, (StatusCode, Json<serde_json::Value>)> {
    // 验证请求
    validate_request(&request).map_err(error_to_response)?;

    let mut auth_service = state.auth_service.write().await;
    let response = auth_service
        .register(request)
        .await
        .map_err(error_to_response)?;

    Ok(Json(ApiResponse::success(response)))
}

/// POST /auth/refresh - 刷新 Token
pub async fn refresh_token(
    State(state): State<AppState>,
    Json(request): Json<RefreshTokenRequest>,
) -> Result<Json<ApiResponse<RefreshTokenResponse>>, (StatusCode, Json<serde_json::Value>)> {
    let mut auth_service = state.auth_service.write().await;
    let response = auth_service
        .refresh_token(request)
        .await
        .map_err(error_to_response)?;

    Ok(Json(ApiResponse::success(response)))
}

/// POST /auth/logout - 用户登出
pub async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<ApiResponse<()>>, (StatusCode, Json<serde_json::Value>)> {
    let token = extract_bearer_token(&headers).ok_or_else(|| {
        error_to_response(AppError::InvalidToken)
    })?;

    let mut auth_service = state.auth_service.write().await;
    auth_service
        .logout(&token)
        .await
        .map_err(error_to_response)?;

    Ok(Json(ApiResponse::ok_with_message("登出成功")))
}

/// POST /auth/verify - 验证 Token
pub async fn verify_token(
    State(state): State<AppState>,
    Json(request): Json<VerifyTokenRequest>,
) -> Result<Json<ApiResponse<VerifyTokenResponse>>, (StatusCode, Json<serde_json::Value>)> {
    let auth_service = state.auth_service.read().await;
    let response = auth_service
        .verify_token(&request.token)
        .await
        .map_err(error_to_response)?;

    Ok(Json(ApiResponse::success(response)))
}

// ============================================================================
// 用户相关处理器
// ============================================================================

/// GET /auth/me - 获取当前用户信息
pub async fn get_current_user(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<ApiResponse<UserInfo>>, (StatusCode, Json<serde_json::Value>)> {
    let token = extract_bearer_token(&headers).ok_or_else(|| {
        error_to_response(AppError::InvalidToken)
    })?;

    let auth_service = state.auth_service.read().await;
    let verify_result = auth_service
        .verify_token(&token)
        .await
        .map_err(error_to_response)?;

    if !verify_result.valid {
        return Err(error_to_response(AppError::InvalidToken));
    }

    let user = verify_result.user.ok_or_else(|| {
        error_to_response(AppError::InvalidToken)
    })?;

    Ok(Json(ApiResponse::success(user)))
}

/// PUT /auth/me - 更新当前用户信息
pub async fn update_current_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<UpdateUserRequest>,
) -> Result<Json<ApiResponse<UserInfo>>, (StatusCode, Json<serde_json::Value>)> {
    // 验证请求
    validate_request(&request).map_err(error_to_response)?;

    let token = extract_bearer_token(&headers).ok_or_else(|| {
        error_to_response(AppError::InvalidToken)
    })?;

    let auth_service = state.auth_service.read().await;
    let verify_result = auth_service
        .verify_token(&token)
        .await
        .map_err(error_to_response)?;

    if !verify_result.valid {
        return Err(error_to_response(AppError::InvalidToken));
    }

    // TODO: 实现用户信息更新逻辑
    // 目前先返回现有用户信息
    let user = verify_result.user.ok_or_else(|| {
        error_to_response(AppError::InvalidToken)
    })?;

    Ok(Json(ApiResponse::success(user)))
}

// ============================================================================
// 密码相关处理器
// ============================================================================

/// POST /auth/change-password - 修改密码
pub async fn change_password(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<ChangePasswordRequest>,
) -> Result<Json<ApiResponse<()>>, (StatusCode, Json<serde_json::Value>)> {
    // 验证请求
    validate_request(&request).map_err(error_to_response)?;

    let token = extract_bearer_token(&headers).ok_or_else(|| {
        error_to_response(AppError::InvalidToken)
    })?;

    let auth_service = state.auth_service.read().await;
    let verify_result = auth_service
        .verify_token(&token)
        .await
        .map_err(error_to_response)?;

    if !verify_result.valid {
        return Err(error_to_response(AppError::InvalidToken));
    }

    let user = verify_result.user.ok_or_else(|| {
        error_to_response(AppError::InvalidToken)
    })?;

    drop(auth_service);

    let mut auth_service = state.auth_service.write().await;
    auth_service
        .change_password(&user.id, &request.current_password, &request.new_password)
        .await
        .map_err(error_to_response)?;

    Ok(Json(ApiResponse::ok_with_message("密码修改成功")))
}

/// POST /auth/forgot-password - 忘记密码（发送重置邮件）
pub async fn forgot_password(
    State(_state): State<AppState>,
    Json(request): Json<ForgotPasswordRequest>,
) -> Result<Json<ApiResponse<()>>, (StatusCode, Json<serde_json::Value>)> {
    // 验证请求
    validate_request(&request).map_err(error_to_response)?;

    // TODO: 实现发送密码重置邮件逻辑
    // 1. 检查邮箱是否存在
    // 2. 生成重置 token
    // 3. 发送邮件

    info!(email = %request.email, "密码重置请求已发送");

    // 无论邮箱是否存在，都返回成功（防止邮箱枚举攻击）
    Ok(Json(ApiResponse::ok_with_message(
        "如果该邮箱已注册，您将收到密码重置邮件"
    )))
}

/// POST /auth/reset-password - 重置密码
pub async fn reset_password(
    State(_state): State<AppState>,
    Json(request): Json<ResetPasswordRequest>,
) -> Result<Json<ApiResponse<()>>, (StatusCode, Json<serde_json::Value>)> {
    // 验证请求
    validate_request(&request).map_err(error_to_response)?;

    // TODO: 实现密码重置逻辑
    // 1. 验证重置 token
    // 2. 更新密码
    // 3. 使 token 失效

    Ok(Json(ApiResponse::ok_with_message("密码重置成功")))
}

// ============================================================================
// 路由配置
// ============================================================================

use axum::{routing::{get, post, put}, Router};

/// 创建认证路由
pub fn create_auth_router(state: AppState) -> Router {
    Router::new()
        .route("/login", post(login))
        .route("/register", post(register))
        .route("/refresh", post(refresh_token))
        .route("/logout", post(logout))
        .route("/verify", post(verify_token))
        .route("/me", get(get_current_user).put(update_current_user))
        .route("/change-password", post(change_password))
        .route("/forgot-password", post(forgot_password))
        .route("/reset-password", post(reset_password))
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::header;

    #[test]
    fn test_extract_bearer_token() {
        let mut headers = HeaderMap::new();
        headers.insert(
            header::AUTHORIZATION,
            "Bearer test-token-123".parse().unwrap(),
        );

        let token = extract_bearer_token(&headers);
        assert_eq!(token, Some("test-token-123".to_string()));
    }

    #[test]
    fn test_extract_user_agent() {
        let mut headers = HeaderMap::new();
        headers.insert(
            header::USER_AGENT,
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64)".parse().unwrap(),
        );

        let user_agent = extract_user_agent(&headers);
        assert!(user_agent.is_some());
        assert!(user_agent.unwrap().contains("Mozilla"));
    }

    #[test]
    fn test_extract_ip_from_forwarded_header() {
        let mut headers = HeaderMap::new();
        headers.insert(
            "x-forwarded-for",
            "192.168.1.1, 10.0.0.1".parse().unwrap(),
        );

        let ip = extract_ip_from_headers(&headers);
        assert_eq!(ip, Some("192.168.1.1".to_string()));
    }
}
