//! 嵌入式分析服务 HTTP API 处理器
//!
//! 提供嵌入配置、令牌、SDK应用等 RESTful API

use crate::models::*;
use crate::services::{DomainValidationResult, EmbeddingError, EmbeddingService, QuotaCheckResult, RlsSqlCondition};
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, post, put},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

/// 应用状态
pub struct AppState {
    pub service: EmbeddingService,
    pub base_url: String,
}

/// API 响应包装
#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    pub fn error(message: impl Into<String>) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(message.into()),
        }
    }
}

impl EmbeddingError {
    fn status_code(&self) -> StatusCode {
        match self {
            EmbeddingError::EmbedConfigNotFound(_) => StatusCode::NOT_FOUND,
            EmbeddingError::TokenNotFound(_) => StatusCode::NOT_FOUND,
            EmbeddingError::SdkAppNotFound(_) => StatusCode::NOT_FOUND,
            EmbeddingError::WhiteLabelNotFound(_) => StatusCode::NOT_FOUND,
            EmbeddingError::RlsContextNotFound(_) => StatusCode::NOT_FOUND,
            EmbeddingError::DomainWhitelistNotFound(_) => StatusCode::NOT_FOUND,
            EmbeddingError::TokenExpired => StatusCode::UNAUTHORIZED,
            EmbeddingError::TokenRevoked => StatusCode::UNAUTHORIZED,
            EmbeddingError::InvalidToken(_) => StatusCode::UNAUTHORIZED,
            EmbeddingError::DomainNotAllowed(_) => StatusCode::FORBIDDEN,
            EmbeddingError::DomainValidationFailed(_) => StatusCode::BAD_REQUEST,
            EmbeddingError::IpNotAllowed(_) => StatusCode::FORBIDDEN,
            EmbeddingError::SignatureVerificationFailed => StatusCode::UNAUTHORIZED,
            EmbeddingError::InvalidAppSecret => StatusCode::UNAUTHORIZED,
            EmbeddingError::RateLimitExceeded => StatusCode::TOO_MANY_REQUESTS,
            EmbeddingError::QuotaExceeded(_) => StatusCode::TOO_MANY_REQUESTS,
            EmbeddingError::InvalidRlsRule(_) => StatusCode::BAD_REQUEST,
            EmbeddingError::RepositoryError(_) => StatusCode::INTERNAL_SERVER_ERROR,
            EmbeddingError::JwtError(_) => StatusCode::INTERNAL_SERVER_ERROR,
            EmbeddingError::RegexError(_) => StatusCode::BAD_REQUEST,
        }
    }
}

/// 创建路由
pub fn create_router(state: Arc<AppState>) -> Router {
    Router::new()
        // 嵌入配置
        .route("/embeds", post(create_embed_config))
        .route("/embeds/{id}", get(get_embed_config))
        .route("/embeds/{id}", put(update_embed_config))
        .route("/embeds/{id}", delete(delete_embed_config))
        .route("/embeds/tenant/{tenant_id}", get(list_embed_configs))
        .route("/embeds/{id}/code/iframe", get(get_iframe_code))
        .route("/embeds/{id}/code/sdk", get(get_sdk_code))
        // 令牌
        .route("/tokens", post(generate_token))
        .route("/tokens/verify", post(verify_token))
        .route("/tokens/refresh", post(refresh_token))
        .route("/tokens/{id}/revoke", post(revoke_token))
        // SDK 应用
        .route("/apps", post(create_sdk_app))
        .route("/apps/{id}", get(get_sdk_app))
        .route("/apps/{id}", put(update_sdk_app))
        .route("/apps/{id}", delete(delete_sdk_app))
        .route("/apps/{id}/regenerate-secret", post(regenerate_sdk_secret))
        .route("/apps/authenticate", post(authenticate_sdk_app))
        // 事件
        .route("/events", post(record_event))
        .route("/events/stats", get(get_usage_stats))
        // 白标
        .route("/white-labels", post(create_white_label))
        .route("/white-labels/{id}", get(get_white_label))
        .route("/white-labels/{id}", put(update_white_label))
        .route("/white-labels/domain/{domain}", get(get_white_label_by_domain))
        // RLS 上下文
        .route("/rls", post(create_rls_context))
        .route("/rls/{id}", get(get_rls_context))
        .route("/rls/{id}", put(update_rls_context))
        .route("/rls/{id}", delete(delete_rls_context))
        .route("/rls/user", get(get_rls_context_by_user))
        .route("/rls/{id}/sql-conditions", get(get_rls_sql_conditions))
        // 域名白名单
        .route("/domain-whitelists", post(create_domain_whitelist))
        .route("/domain-whitelists/{id}", get(get_domain_whitelist))
        .route("/domain-whitelists/{id}", put(update_domain_whitelist))
        .route("/domain-whitelists/{id}", delete(delete_domain_whitelist))
        .route("/domain-whitelists/embed/{embed_config_id}", get(get_domain_whitelist_by_embed))
        .route("/domain-whitelists/validate", post(validate_domain_access))
        // 使用计量
        .route("/usage/record", post(record_usage))
        .route("/usage/check-quota", post(check_quota))
        .route("/usage/summary", get(get_usage_summary))
        .route("/usage/quotas", get(list_quotas))
        .route("/usage/quotas", post(upsert_quota))
        .route("/usage/alerts", get(list_alerts))
        .route("/usage/alerts/{id}/acknowledge", post(acknowledge_alert))
        // 健康检查
        .route("/health", get(health_check))
        .with_state(state)
}

// ==================== 嵌入配置处理器 ====================

#[derive(Debug, Deserialize)]
pub struct CreateEmbedConfigRequest {
    pub tenant_id: String,
    pub name: String,
    pub resource_id: String,
    pub resource_type: EmbedResourceType,
    pub embed_type: EmbedType,
    pub created_by: String,
}

async fn create_embed_config(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreateEmbedConfigRequest>,
) -> impl IntoResponse {
    match state
        .service
        .create_embed_config(
            &req.tenant_id,
            &req.name,
            &req.resource_id,
            req.resource_type,
            req.embed_type,
            &req.created_by,
        )
        .await
    {
        Ok(config) => (StatusCode::CREATED, Json(ApiResponse::success(config))),
        Err(e) => (e.status_code(), Json(ApiResponse::<EmbedConfig>::error(e.to_string()))),
    }
}

async fn get_embed_config(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.get_embed_config(&id).await {
        Ok(config) => (StatusCode::OK, Json(ApiResponse::success(config))),
        Err(e) => (e.status_code(), Json(ApiResponse::<EmbedConfig>::error(e.to_string()))),
    }
}

async fn update_embed_config(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(config): Json<EmbedConfig>,
) -> impl IntoResponse {
    if config.id != id {
        return (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<EmbedConfig>::error("ID 不匹配")),
        );
    }

    match state.service.update_embed_config(config).await {
        Ok(updated) => (StatusCode::OK, Json(ApiResponse::success(updated))),
        Err(e) => (e.status_code(), Json(ApiResponse::<EmbedConfig>::error(e.to_string()))),
    }
}

async fn delete_embed_config(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.delete_embed_config(&id).await {
        Ok(()) => (StatusCode::NO_CONTENT, Json(ApiResponse::success(()))),
        Err(e) => (e.status_code(), Json(ApiResponse::<()>::error(e.to_string()))),
    }
}

async fn list_embed_configs(
    State(state): State<Arc<AppState>>,
    Path(tenant_id): Path<String>,
) -> impl IntoResponse {
    match state.service.list_embed_configs(&tenant_id).await {
        Ok(configs) => (StatusCode::OK, Json(ApiResponse::success(configs))),
        Err(e) => (e.status_code(), Json(ApiResponse::<Vec<EmbedConfig>>::error(e.to_string()))),
    }
}

#[derive(Debug, Deserialize)]
pub struct GetCodeQuery {
    pub token: Option<String>,
    pub app_key: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct EmbedCodeResponse {
    pub code: String,
    pub embed_url: String,
}

async fn get_iframe_code(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Query(query): Query<GetCodeQuery>,
) -> impl IntoResponse {
    let config = match state.service.get_embed_config(&id).await {
        Ok(c) => c,
        Err(e) => return (e.status_code(), Json(ApiResponse::<EmbedCodeResponse>::error(e.to_string()))),
    };

    let token = query.token.unwrap_or_default();
    let code = state.service.generate_iframe_code(&config, &token, &state.base_url);
    let embed_url = format!("{}/embed/{}", state.base_url, id);

    (
        StatusCode::OK,
        Json(ApiResponse::success(EmbedCodeResponse { code, embed_url })),
    )
}

async fn get_sdk_code(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Query(query): Query<GetCodeQuery>,
) -> impl IntoResponse {
    let config = match state.service.get_embed_config(&id).await {
        Ok(c) => c,
        Err(e) => return (e.status_code(), Json(ApiResponse::<EmbedCodeResponse>::error(e.to_string()))),
    };

    let app_key = query.app_key.unwrap_or_default();
    let code = state.service.generate_sdk_code(&config, &app_key, &state.base_url);
    let embed_url = format!("{}/embed/{}", state.base_url, id);

    (
        StatusCode::OK,
        Json(ApiResponse::success(EmbedCodeResponse { code, embed_url })),
    )
}

// ==================== 令牌处理器 ====================

#[derive(Debug, Deserialize)]
pub struct GenerateTokenRequest {
    pub embed_config_id: String,
    pub subject: String,
    pub token_type: TokenType,
    #[serde(default)]
    pub permissions: Vec<EmbedPermission>,
    #[serde(default)]
    pub filters: HashMap<String, serde_json::Value>,
    #[serde(default)]
    pub custom_claims: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct TokenResponse {
    pub token: String,
    pub token_id: String,
    pub expires_at: chrono::DateTime<chrono::Utc>,
}

async fn generate_token(
    State(state): State<Arc<AppState>>,
    Json(req): Json<GenerateTokenRequest>,
) -> impl IntoResponse {
    match state
        .service
        .generate_token(
            &req.embed_config_id,
            &req.subject,
            req.token_type,
            req.permissions,
            req.filters,
            req.custom_claims,
        )
        .await
    {
        Ok((jwt, token)) => (
            StatusCode::CREATED,
            Json(ApiResponse::success(TokenResponse {
                token: jwt,
                token_id: token.id,
                expires_at: token.expires_at,
            })),
        ),
        Err(e) => (e.status_code(), Json(ApiResponse::<TokenResponse>::error(e.to_string()))),
    }
}

#[derive(Debug, Deserialize)]
pub struct VerifyTokenRequest {
    pub token: String,
    pub origin: Option<String>,
    pub ip: Option<String>,
}

async fn verify_token(
    State(state): State<Arc<AppState>>,
    Json(req): Json<VerifyTokenRequest>,
) -> impl IntoResponse {
    match state
        .service
        .verify_token(&req.token, req.origin.as_deref(), req.ip.as_deref())
        .await
    {
        Ok(claims) => (StatusCode::OK, Json(ApiResponse::success(claims))),
        Err(e) => (e.status_code(), Json(ApiResponse::<TokenClaims>::error(e.to_string()))),
    }
}

#[derive(Debug, Deserialize)]
pub struct RefreshTokenRequest {
    pub refresh_token: String,
}

async fn refresh_token(
    State(state): State<Arc<AppState>>,
    Json(req): Json<RefreshTokenRequest>,
) -> impl IntoResponse {
    match state.service.refresh_token(&req.refresh_token).await {
        Ok((jwt, token)) => (
            StatusCode::OK,
            Json(ApiResponse::success(TokenResponse {
                token: jwt,
                token_id: token.id,
                expires_at: token.expires_at,
            })),
        ),
        Err(e) => (e.status_code(), Json(ApiResponse::<TokenResponse>::error(e.to_string()))),
    }
}

async fn revoke_token(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.revoke_token(&id).await {
        Ok(()) => (StatusCode::OK, Json(ApiResponse::success(()))),
        Err(e) => (e.status_code(), Json(ApiResponse::<()>::error(e.to_string()))),
    }
}

// ==================== SDK 应用处理器 ====================

#[derive(Debug, Deserialize)]
pub struct CreateSdkAppRequest {
    pub tenant_id: String,
    pub name: String,
    pub sdk_type: SdkType,
}

#[derive(Debug, Serialize)]
pub struct SdkAppWithSecretResponse {
    pub app: SdkApp,
    /// 密钥仅在创建或重新生成时返回
    pub secret: Option<String>,
}

async fn create_sdk_app(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreateSdkAppRequest>,
) -> impl IntoResponse {
    match state
        .service
        .create_sdk_app(&req.tenant_id, &req.name, req.sdk_type)
        .await
    {
        Ok((app, secret)) => (
            StatusCode::CREATED,
            Json(ApiResponse::success(SdkAppWithSecretResponse {
                app,
                secret: Some(secret),
            })),
        ),
        Err(e) => (
            e.status_code(),
            Json(ApiResponse::<SdkAppWithSecretResponse>::error(e.to_string())),
        ),
    }
}

async fn get_sdk_app(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.get_sdk_app(&id).await {
        Ok(app) => (StatusCode::OK, Json(ApiResponse::success(app))),
        Err(e) => (e.status_code(), Json(ApiResponse::<SdkApp>::error(e.to_string()))),
    }
}

async fn update_sdk_app(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(app): Json<SdkApp>,
) -> impl IntoResponse {
    if app.id != id {
        return (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<SdkApp>::error("ID 不匹配")),
        );
    }

    match state.service.update_sdk_app(app).await {
        Ok(updated) => (StatusCode::OK, Json(ApiResponse::success(updated))),
        Err(e) => (e.status_code(), Json(ApiResponse::<SdkApp>::error(e.to_string()))),
    }
}

async fn delete_sdk_app(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.delete_sdk_app(&id).await {
        Ok(()) => (StatusCode::NO_CONTENT, Json(ApiResponse::success(()))),
        Err(e) => (e.status_code(), Json(ApiResponse::<()>::error(e.to_string()))),
    }
}

async fn regenerate_sdk_secret(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.regenerate_sdk_secret(&id).await {
        Ok((app, secret)) => (
            StatusCode::OK,
            Json(ApiResponse::success(SdkAppWithSecretResponse {
                app,
                secret: Some(secret),
            })),
        ),
        Err(e) => (
            e.status_code(),
            Json(ApiResponse::<SdkAppWithSecretResponse>::error(e.to_string())),
        ),
    }
}

#[derive(Debug, Deserialize)]
pub struct AuthenticateSdkAppRequest {
    pub app_key: String,
    pub app_secret: String,
}

async fn authenticate_sdk_app(
    State(state): State<Arc<AppState>>,
    Json(req): Json<AuthenticateSdkAppRequest>,
) -> impl IntoResponse {
    match state
        .service
        .verify_sdk_credentials(&req.app_key, &req.app_secret)
        .await
    {
        Ok(app) => (StatusCode::OK, Json(ApiResponse::success(app))),
        Err(e) => (e.status_code(), Json(ApiResponse::<SdkApp>::error(e.to_string()))),
    }
}

// ==================== 事件处理器 ====================

#[derive(Debug, Deserialize)]
pub struct RecordEventRequest {
    pub embed_config_id: String,
    pub token_id: Option<String>,
    pub event_type: EmbedEventType,
    #[serde(default)]
    pub event_data: HashMap<String, serde_json::Value>,
    #[serde(default)]
    pub client_info: ClientInfo,
}

async fn record_event(
    State(state): State<Arc<AppState>>,
    Json(req): Json<RecordEventRequest>,
) -> impl IntoResponse {
    match state
        .service
        .record_event(
            &req.embed_config_id,
            req.token_id.as_deref(),
            req.event_type,
            req.event_data,
            req.client_info,
        )
        .await
    {
        Ok(()) => (StatusCode::CREATED, Json(ApiResponse::success(()))),
        Err(e) => (e.status_code(), Json(ApiResponse::<()>::error(e.to_string()))),
    }
}

#[derive(Debug, Deserialize)]
pub struct GetUsageStatsQuery {
    pub embed_config_id: String,
    pub start: chrono::DateTime<chrono::Utc>,
    pub end: chrono::DateTime<chrono::Utc>,
}

async fn get_usage_stats(
    State(state): State<Arc<AppState>>,
    Query(query): Query<GetUsageStatsQuery>,
) -> impl IntoResponse {
    match state
        .service
        .get_usage_stats(&query.embed_config_id, query.start, query.end)
        .await
    {
        Ok(stats) => (StatusCode::OK, Json(ApiResponse::success(stats))),
        Err(e) => (e.status_code(), Json(ApiResponse::<EmbedUsageStats>::error(e.to_string()))),
    }
}

// ==================== 白标处理器 ====================

#[derive(Debug, Deserialize)]
pub struct CreateWhiteLabelRequest {
    pub tenant_id: String,
    pub domain: String,
    pub branding: BrandingConfig,
}

async fn create_white_label(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreateWhiteLabelRequest>,
) -> impl IntoResponse {
    match state
        .service
        .create_white_label(&req.tenant_id, &req.domain, req.branding)
        .await
    {
        Ok(config) => (StatusCode::CREATED, Json(ApiResponse::success(config))),
        Err(e) => (e.status_code(), Json(ApiResponse::<WhiteLabelConfig>::error(e.to_string()))),
    }
}

async fn get_white_label(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.get_white_label(&id).await {
        Ok(config) => (StatusCode::OK, Json(ApiResponse::success(config))),
        Err(e) => (e.status_code(), Json(ApiResponse::<WhiteLabelConfig>::error(e.to_string()))),
    }
}

async fn update_white_label(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(config): Json<WhiteLabelConfig>,
) -> impl IntoResponse {
    if config.id != id {
        return (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<WhiteLabelConfig>::error("ID 不匹配")),
        );
    }

    match state.service.update_white_label(config).await {
        Ok(updated) => (StatusCode::OK, Json(ApiResponse::success(updated))),
        Err(e) => (e.status_code(), Json(ApiResponse::<WhiteLabelConfig>::error(e.to_string()))),
    }
}

async fn get_white_label_by_domain(
    State(state): State<Arc<AppState>>,
    Path(domain): Path<String>,
) -> impl IntoResponse {
    match state.service.get_white_label_by_domain(&domain).await {
        Ok(config) => (StatusCode::OK, Json(ApiResponse::success(config))),
        Err(e) => (e.status_code(), Json(ApiResponse::<WhiteLabelConfig>::error(e.to_string()))),
    }
}

// ==================== RLS 上下文处理器 ====================

#[derive(Debug, Deserialize)]
pub struct CreateRlsContextRequest {
    pub embed_config_id: String,
    pub external_user_id: String,
    pub external_tenant_id: Option<String>,
    #[serde(default)]
    pub rules: Vec<RlsRule>,
    #[serde(default)]
    pub parameters: HashMap<String, serde_json::Value>,
    #[serde(default)]
    pub role_tags: Vec<String>,
    #[serde(default)]
    pub data_scope: DataScope,
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
}

async fn create_rls_context(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreateRlsContextRequest>,
) -> impl IntoResponse {
    match state
        .service
        .create_rls_context(
            &req.embed_config_id,
            &req.external_user_id,
            req.external_tenant_id.as_deref(),
            req.rules,
            req.parameters,
            req.role_tags,
            req.data_scope,
            req.expires_at,
        )
        .await
    {
        Ok(context) => (StatusCode::CREATED, Json(ApiResponse::success(context))),
        Err(e) => (e.status_code(), Json(ApiResponse::<RlsContext>::error(e.to_string()))),
    }
}

async fn get_rls_context(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.get_rls_context(&id).await {
        Ok(context) => (StatusCode::OK, Json(ApiResponse::success(context))),
        Err(e) => (e.status_code(), Json(ApiResponse::<RlsContext>::error(e.to_string()))),
    }
}

#[derive(Debug, Deserialize)]
pub struct GetRlsContextByUserQuery {
    pub embed_config_id: String,
    pub external_user_id: String,
}

async fn get_rls_context_by_user(
    State(state): State<Arc<AppState>>,
    Query(query): Query<GetRlsContextByUserQuery>,
) -> impl IntoResponse {
    match state
        .service
        .get_rls_context_by_user(&query.embed_config_id, &query.external_user_id)
        .await
    {
        Ok(context) => (StatusCode::OK, Json(ApiResponse::success(context))),
        Err(e) => (e.status_code(), Json(ApiResponse::<RlsContext>::error(e.to_string()))),
    }
}

async fn update_rls_context(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(context): Json<RlsContext>,
) -> impl IntoResponse {
    if context.id != id {
        return (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<RlsContext>::error("ID 不匹配")),
        );
    }

    match state.service.update_rls_context(context).await {
        Ok(updated) => (StatusCode::OK, Json(ApiResponse::success(updated))),
        Err(e) => (e.status_code(), Json(ApiResponse::<RlsContext>::error(e.to_string()))),
    }
}

async fn delete_rls_context(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.delete_rls_context(&id).await {
        Ok(()) => (StatusCode::NO_CONTENT, Json(ApiResponse::success(()))),
        Err(e) => (e.status_code(), Json(ApiResponse::<()>::error(e.to_string()))),
    }
}

async fn get_rls_sql_conditions(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let context = match state.service.get_rls_context(&id).await {
        Ok(c) => c,
        Err(e) => return (e.status_code(), Json(ApiResponse::<Vec<RlsSqlCondition>>::error(e.to_string()))),
    };

    match state.service.generate_rls_sql_conditions(&context, None) {
        Ok(conditions) => (StatusCode::OK, Json(ApiResponse::success(conditions))),
        Err(e) => (e.status_code(), Json(ApiResponse::<Vec<RlsSqlCondition>>::error(e.to_string()))),
    }
}

// ==================== 域名白名单处理器 ====================

#[derive(Debug, Deserialize)]
pub struct CreateDomainWhitelistRequest {
    pub embed_config_id: String,
    #[serde(default)]
    pub rules: Vec<DomainRule>,
    #[serde(default)]
    pub strict_mode: bool,
    #[serde(default = "default_true")]
    pub allow_localhost: bool,
    #[serde(default)]
    pub default_policy: DomainPolicy,
}

fn default_true() -> bool {
    true
}

async fn create_domain_whitelist(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreateDomainWhitelistRequest>,
) -> impl IntoResponse {
    match state
        .service
        .create_domain_whitelist(
            &req.embed_config_id,
            req.rules,
            req.strict_mode,
            req.allow_localhost,
            req.default_policy,
        )
        .await
    {
        Ok(whitelist) => (StatusCode::CREATED, Json(ApiResponse::success(whitelist))),
        Err(e) => (e.status_code(), Json(ApiResponse::<DomainWhitelist>::error(e.to_string()))),
    }
}

async fn get_domain_whitelist(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.get_domain_whitelist(&id).await {
        Ok(whitelist) => (StatusCode::OK, Json(ApiResponse::success(whitelist))),
        Err(e) => (e.status_code(), Json(ApiResponse::<DomainWhitelist>::error(e.to_string()))),
    }
}

async fn get_domain_whitelist_by_embed(
    State(state): State<Arc<AppState>>,
    Path(embed_config_id): Path<String>,
) -> impl IntoResponse {
    match state.service.get_domain_whitelist_by_embed(&embed_config_id).await {
        Ok(whitelist) => (StatusCode::OK, Json(ApiResponse::success(whitelist))),
        Err(e) => (e.status_code(), Json(ApiResponse::<DomainWhitelist>::error(e.to_string()))),
    }
}

async fn update_domain_whitelist(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(whitelist): Json<DomainWhitelist>,
) -> impl IntoResponse {
    if whitelist.id != id {
        return (
            StatusCode::BAD_REQUEST,
            Json(ApiResponse::<DomainWhitelist>::error("ID 不匹配")),
        );
    }

    match state.service.update_domain_whitelist(whitelist).await {
        Ok(updated) => (StatusCode::OK, Json(ApiResponse::success(updated))),
        Err(e) => (e.status_code(), Json(ApiResponse::<DomainWhitelist>::error(e.to_string()))),
    }
}

async fn delete_domain_whitelist(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.delete_domain_whitelist(&id).await {
        Ok(()) => (StatusCode::NO_CONTENT, Json(ApiResponse::success(()))),
        Err(e) => (e.status_code(), Json(ApiResponse::<()>::error(e.to_string()))),
    }
}

#[derive(Debug, Deserialize)]
pub struct ValidateDomainAccessRequest {
    pub embed_config_id: String,
    pub origin: String,
    pub path: Option<String>,
}

async fn validate_domain_access(
    State(state): State<Arc<AppState>>,
    Json(req): Json<ValidateDomainAccessRequest>,
) -> impl IntoResponse {
    match state
        .service
        .validate_domain_access(&req.embed_config_id, &req.origin, req.path.as_deref())
        .await
    {
        Ok(result) => (StatusCode::OK, Json(ApiResponse::success(result))),
        Err(e) => (e.status_code(), Json(ApiResponse::<DomainValidationResult>::error(e.to_string()))),
    }
}

// ==================== 使用计量处理器 ====================

#[derive(Debug, Deserialize)]
pub struct RecordUsageRequest {
    pub tenant_id: String,
    pub embed_config_id: Option<String>,
    pub token_id: Option<String>,
    pub operation: UsageOperation,
    #[serde(default = "default_quantity")]
    pub quantity: i64,
    #[serde(default)]
    pub unit: UsageUnit,
    #[serde(default)]
    pub metadata: UsageMetadata,
}

fn default_quantity() -> i64 {
    1
}

impl Default for UsageUnit {
    fn default() -> Self {
        UsageUnit::Count
    }
}

async fn record_usage(
    State(state): State<Arc<AppState>>,
    Json(req): Json<RecordUsageRequest>,
) -> impl IntoResponse {
    match state
        .service
        .record_usage(
            &req.tenant_id,
            req.embed_config_id.as_deref(),
            req.token_id.as_deref(),
            req.operation,
            req.quantity,
            req.unit,
            req.metadata,
        )
        .await
    {
        Ok(()) => (StatusCode::CREATED, Json(ApiResponse::success(()))),
        Err(e) => (e.status_code(), Json(ApiResponse::<()>::error(e.to_string()))),
    }
}

#[derive(Debug, Deserialize)]
pub struct CheckQuotaRequest {
    pub tenant_id: String,
    pub quota_type: QuotaType,
    #[serde(default = "default_quantity")]
    pub requested_quantity: i64,
}

async fn check_quota(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CheckQuotaRequest>,
) -> impl IntoResponse {
    match state
        .service
        .check_quota(&req.tenant_id, req.quota_type, req.requested_quantity)
        .await
    {
        Ok(result) => (StatusCode::OK, Json(ApiResponse::success(result))),
        Err(e) => (e.status_code(), Json(ApiResponse::<QuotaCheckResult>::error(e.to_string()))),
    }
}

#[derive(Debug, Deserialize)]
pub struct GetUsageSummaryQuery {
    pub tenant_id: String,
    pub embed_config_id: Option<String>,
    pub period: QuotaPeriod,
    pub start: chrono::DateTime<chrono::Utc>,
    pub end: chrono::DateTime<chrono::Utc>,
}

async fn get_usage_summary(
    State(state): State<Arc<AppState>>,
    Query(query): Query<GetUsageSummaryQuery>,
) -> impl IntoResponse {
    match state
        .service
        .get_usage_summary(
            &query.tenant_id,
            query.embed_config_id.as_deref(),
            query.period,
            query.start,
            query.end,
        )
        .await
    {
        Ok(summary) => (StatusCode::OK, Json(ApiResponse::success(summary))),
        Err(e) => (e.status_code(), Json(ApiResponse::<UsageSummary>::error(e.to_string()))),
    }
}

#[derive(Debug, Deserialize)]
pub struct ListQuotasQuery {
    pub tenant_id: String,
}

async fn list_quotas(
    State(state): State<Arc<AppState>>,
    Query(query): Query<ListQuotasQuery>,
) -> impl IntoResponse {
    match state.service.list_quotas(&query.tenant_id).await {
        Ok(quotas) => (StatusCode::OK, Json(ApiResponse::success(quotas))),
        Err(e) => (e.status_code(), Json(ApiResponse::<Vec<UsageQuota>>::error(e.to_string()))),
    }
}

async fn upsert_quota(
    State(state): State<Arc<AppState>>,
    Json(quota): Json<UsageQuota>,
) -> impl IntoResponse {
    match state.service.upsert_quota(quota).await {
        Ok(updated) => (StatusCode::OK, Json(ApiResponse::success(updated))),
        Err(e) => (e.status_code(), Json(ApiResponse::<UsageQuota>::error(e.to_string()))),
    }
}

#[derive(Debug, Deserialize)]
pub struct ListAlertsQuery {
    pub tenant_id: String,
    pub acknowledged: Option<bool>,
}

async fn list_alerts(
    State(state): State<Arc<AppState>>,
    Query(query): Query<ListAlertsQuery>,
) -> impl IntoResponse {
    match state
        .service
        .list_alerts(&query.tenant_id, query.acknowledged)
        .await
    {
        Ok(alerts) => (StatusCode::OK, Json(ApiResponse::success(alerts))),
        Err(e) => (e.status_code(), Json(ApiResponse::<Vec<UsageAlert>>::error(e.to_string()))),
    }
}

async fn acknowledge_alert(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.service.acknowledge_alert(&id).await {
        Ok(()) => (StatusCode::OK, Json(ApiResponse::success(()))),
        Err(e) => (e.status_code(), Json(ApiResponse::<()>::error(e.to_string()))),
    }
}

// ==================== 健康检查 ====================

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub service: String,
    pub version: String,
}

async fn health_check() -> impl IntoResponse {
    Json(HealthResponse {
        status: "healthy".to_string(),
        service: "embedding-service".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repositories::Repositories;
    use crate::services::JwtConfig;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    fn create_test_app() -> Router {
        let repositories = Repositories::new();
        let service = EmbeddingService::new(&repositories, JwtConfig::default());
        let state = Arc::new(AppState {
            service,
            base_url: "http://localhost:8085".to_string(),
        });
        create_router(state)
    }

    #[tokio::test]
    async fn test_health_check() {
        let app = create_test_app();

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_create_embed_config() {
        let app = create_test_app();

        let req_body = serde_json::json!({
            "tenant_id": "tenant-1",
            "name": "Test Embed",
            "resource_id": "dashboard-1",
            "resource_type": "dashboard",
            "embed_type": "iframe",
            "created_by": "user-1"
        });

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/embeds")
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_string(&req_body).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::CREATED);
    }
}
