//! 嵌入式分析服务业务逻辑层
//!
//! 提供嵌入配置管理、令牌生成验证、SDK应用管理等功能
//!
//! ## Phase D 增强功能
//!
//! - **RLS 上下文注入**: 动态数据过滤和权限控制
//! - **域名白名单校验**: 细粒度的访问控制
//! - **使用计量**: API 调用统计和配额管理

use crate::models::*;
use crate::repositories::*;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use regex::Regex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;

/// 嵌入服务错误
#[derive(Debug, Error)]
pub enum EmbeddingError {
    #[error("嵌入配置未找到: {0}")]
    EmbedConfigNotFound(String),

    #[error("令牌未找到: {0}")]
    TokenNotFound(String),

    #[error("SDK应用未找到: {0}")]
    SdkAppNotFound(String),

    #[error("白标配置未找到: {0}")]
    WhiteLabelNotFound(String),

    #[error("RLS上下文未找到: {0}")]
    RlsContextNotFound(String),

    #[error("域名白名单未找到: {0}")]
    DomainWhitelistNotFound(String),

    #[error("令牌已过期")]
    TokenExpired,

    #[error("令牌已撤销")]
    TokenRevoked,

    #[error("无效令牌: {0}")]
    InvalidToken(String),

    #[error("域名不允许: {0}")]
    DomainNotAllowed(String),

    #[error("域名验证失败: {0}")]
    DomainValidationFailed(String),

    #[error("IP不允许: {0}")]
    IpNotAllowed(String),

    #[error("签名验证失败")]
    SignatureVerificationFailed,

    #[error("应用密钥错误")]
    InvalidAppSecret,

    #[error("超出速率限制")]
    RateLimitExceeded,

    #[error("超出配额限制: {0}")]
    QuotaExceeded(String),

    #[error("RLS规则无效: {0}")]
    InvalidRlsRule(String),

    #[error("仓储错误: {0}")]
    RepositoryError(String),

    #[error("JWT错误: {0}")]
    JwtError(String),

    #[error("正则表达式错误: {0}")]
    RegexError(String),
}

impl From<RepositoryError> for EmbeddingError {
    fn from(e: RepositoryError) -> Self {
        EmbeddingError::RepositoryError(e.to_string())
    }
}

impl From<jsonwebtoken::errors::Error> for EmbeddingError {
    fn from(e: jsonwebtoken::errors::Error) -> Self {
        EmbeddingError::JwtError(e.to_string())
    }
}

/// JWT 密钥配置
pub struct JwtConfig {
    pub secret: String,
    pub issuer: String,
    pub audience: String,
}

impl Default for JwtConfig {
    fn default() -> Self {
        Self {
            secret: "insightflow-embed-secret-key-change-in-production".to_string(),
            issuer: "insightflow".to_string(),
            audience: "embed".to_string(),
        }
    }
}

/// 嵌入式分析服务
pub struct EmbeddingService {
    embed_repo: Arc<EmbedConfigRepository>,
    token_repo: Arc<EmbedTokenRepository>,
    sdk_app_repo: Arc<SdkAppRepository>,
    event_repo: Arc<EmbedEventRepository>,
    white_label_repo: Arc<WhiteLabelRepository>,
    rls_repo: Arc<RlsContextRepository>,
    domain_whitelist_repo: Arc<DomainWhitelistRepository>,
    usage_repo: Arc<UsageRepository>,
    jwt_config: JwtConfig,
}

impl EmbeddingService {
    pub fn new(repositories: &Repositories, jwt_config: JwtConfig) -> Self {
        Self {
            embed_repo: Arc::clone(&repositories.embeds),
            token_repo: Arc::clone(&repositories.tokens),
            sdk_app_repo: Arc::clone(&repositories.sdk_apps),
            event_repo: Arc::clone(&repositories.events),
            white_label_repo: Arc::clone(&repositories.white_labels),
            rls_repo: Arc::clone(&repositories.rls_contexts),
            domain_whitelist_repo: Arc::clone(&repositories.domain_whitelists),
            usage_repo: Arc::clone(&repositories.usage),
            jwt_config,
        }
    }

    // ==================== 嵌入配置管理 ====================

    /// 创建嵌入配置
    pub async fn create_embed_config(
        &self,
        tenant_id: &str,
        name: &str,
        resource_id: &str,
        resource_type: EmbedResourceType,
        embed_type: EmbedType,
        created_by: &str,
    ) -> Result<EmbedConfig, EmbeddingError> {
        let now = chrono::Utc::now();
        let config = EmbedConfig {
            id: uuid::Uuid::new_v4().to_string(),
            tenant_id: tenant_id.to_string(),
            name: name.to_string(),
            description: None,
            resource_id: resource_id.to_string(),
            resource_type,
            embed_type,
            settings: EmbedSettings::default(),
            security: EmbedSecurity {
                token_expiry_seconds: 3600,
                ..Default::default()
            },
            customization: EmbedCustomization::default(),
            is_active: true,
            created_by: created_by.to_string(),
            created_at: now,
            updated_at: now,
        };

        self.embed_repo.create(config).await.map_err(Into::into)
    }

    /// 获取嵌入配置
    pub async fn get_embed_config(&self, id: &str) -> Result<EmbedConfig, EmbeddingError> {
        self.embed_repo
            .get(id)
            .await
            .map_err(|_| EmbeddingError::EmbedConfigNotFound(id.to_string()))
    }

    /// 更新嵌入配置
    pub async fn update_embed_config(&self, config: EmbedConfig) -> Result<EmbedConfig, EmbeddingError> {
        let mut updated = config;
        updated.updated_at = chrono::Utc::now();
        self.embed_repo.update(updated).await.map_err(Into::into)
    }

    /// 删除嵌入配置
    pub async fn delete_embed_config(&self, id: &str) -> Result<(), EmbeddingError> {
        self.embed_repo
            .delete(id)
            .await
            .map_err(|_| EmbeddingError::EmbedConfigNotFound(id.to_string()))
    }

    /// 列出租户嵌入配置
    pub async fn list_embed_configs(&self, tenant_id: &str) -> Result<Vec<EmbedConfig>, EmbeddingError> {
        self.embed_repo.list_by_tenant(tenant_id).await.map_err(Into::into)
    }

    // ==================== 令牌管理 ====================

    /// 生成嵌入令牌
    pub async fn generate_token(
        &self,
        embed_config_id: &str,
        subject: &str,
        token_type: TokenType,
        permissions: Vec<EmbedPermission>,
        filters: HashMap<String, serde_json::Value>,
        custom_claims: HashMap<String, serde_json::Value>,
    ) -> Result<(String, EmbedToken), EmbeddingError> {
        let config = self.get_embed_config(embed_config_id).await?;

        let now = chrono::Utc::now();
        let expiry_seconds = match token_type {
            TokenType::SingleUse => 300,                              // 5 分钟
            TokenType::Session => config.security.token_expiry_seconds,
            TokenType::Permanent => 365 * 24 * 3600,                  // 1 年
            TokenType::Refresh => 30 * 24 * 3600,                     // 30 天
        };
        let expires_at = now + chrono::Duration::seconds(expiry_seconds as i64);

        let token_id = uuid::Uuid::new_v4().to_string();
        let claims = TokenClaims {
            sub: subject.to_string(),
            iss: self.jwt_config.issuer.clone(),
            aud: self.jwt_config.audience.clone(),
            iat: now.timestamp(),
            exp: expires_at.timestamp(),
            jti: token_id.clone(),
            embed_id: embed_config_id.to_string(),
            resource_id: config.resource_id.clone(),
            resource_type: config.resource_type,
            permissions,
            filters,
            custom_claims,
        };

        // 生成 JWT
        let jwt = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.jwt_config.secret.as_bytes()),
        )?;

        // 计算令牌哈希
        let token_hash = format!("{:x}", Sha256::digest(jwt.as_bytes()));

        let embed_token = EmbedToken {
            id: token_id,
            embed_config_id: embed_config_id.to_string(),
            token_hash,
            token_type,
            claims,
            is_revoked: false,
            created_at: now,
            expires_at,
            last_used_at: None,
            use_count: 0,
        };

        let created = self.token_repo.create(embed_token).await?;

        Ok((jwt, created))
    }

    /// 验证令牌
    pub async fn verify_token(
        &self,
        jwt: &str,
        origin: Option<&str>,
        ip: Option<&str>,
    ) -> Result<TokenClaims, EmbeddingError> {
        // 解码 JWT
        let token_data = decode::<TokenClaims>(
            jwt,
            &DecodingKey::from_secret(self.jwt_config.secret.as_bytes()),
            &Validation::default(),
        )?;

        let claims = token_data.claims;

        // 查找令牌记录
        let token_hash = format!("{:x}", Sha256::digest(jwt.as_bytes()));
        let token = self
            .token_repo
            .get_by_hash(&token_hash)
            .await
            .map_err(|_| EmbeddingError::TokenNotFound(token_hash))?;

        // 检查是否已撤销
        if token.is_revoked {
            return Err(EmbeddingError::TokenRevoked);
        }

        // 检查是否过期
        if token.expires_at < chrono::Utc::now() {
            return Err(EmbeddingError::TokenExpired);
        }

        // 获取嵌入配置检查域名限制
        let config = self.get_embed_config(&claims.embed_id).await?;

        if !config.security.allowed_domains.is_empty() {
            if let Some(origin) = origin {
                let origin_domain = extract_domain(origin);
                if !config
                    .security
                    .allowed_domains
                    .iter()
                    .any(|d| domain_matches(d, &origin_domain))
                {
                    return Err(EmbeddingError::DomainNotAllowed(origin_domain));
                }
            }
        }

        // 检查 IP 限制
        if !config.security.allowed_ip_ranges.is_empty() {
            if let Some(ip) = ip {
                if !ip_in_ranges(ip, &config.security.allowed_ip_ranges) {
                    return Err(EmbeddingError::IpNotAllowed(ip.to_string()));
                }
            }
        }

        // 记录使用
        let _ = self.token_repo.record_usage(&token.id).await;

        // 处理一次性令牌
        if token.token_type == TokenType::SingleUse {
            let _ = self.token_repo.revoke(&token.id).await;
        }

        Ok(claims)
    }

    /// 撤销令牌
    pub async fn revoke_token(&self, token_id: &str) -> Result<(), EmbeddingError> {
        self.token_repo
            .revoke(token_id)
            .await
            .map_err(|_| EmbeddingError::TokenNotFound(token_id.to_string()))
    }

    /// 刷新令牌
    pub async fn refresh_token(&self, refresh_jwt: &str) -> Result<(String, EmbedToken), EmbeddingError> {
        let claims = self.verify_token(refresh_jwt, None, None).await?;

        // 获取原令牌
        let token_hash = format!("{:x}", Sha256::digest(refresh_jwt.as_bytes()));
        let old_token = self.token_repo.get_by_hash(&token_hash).await?;

        if old_token.token_type != TokenType::Refresh {
            return Err(EmbeddingError::InvalidToken("不是刷新令牌".to_string()));
        }

        // 生成新的会话令牌
        self.generate_token(
            &claims.embed_id,
            &claims.sub,
            TokenType::Session,
            claims.permissions,
            claims.filters,
            claims.custom_claims,
        )
        .await
    }

    // ==================== SDK 应用管理 ====================

    /// 创建 SDK 应用
    pub async fn create_sdk_app(
        &self,
        tenant_id: &str,
        name: &str,
        sdk_type: SdkType,
    ) -> Result<(SdkApp, String), EmbeddingError> {
        // 生成应用密钥
        let app_key = generate_app_key();
        let app_secret = generate_app_secret();
        let app_secret_hash = format!("{:x}", Sha256::digest(app_secret.as_bytes()));

        let now = chrono::Utc::now();
        let app = SdkApp {
            id: uuid::Uuid::new_v4().to_string(),
            tenant_id: tenant_id.to_string(),
            name: name.to_string(),
            description: None,
            app_key,
            app_secret_hash,
            sdk_type,
            config: SdkConfig::default(),
            rate_limits: RateLimits::default(),
            is_active: true,
            created_at: now,
            updated_at: now,
        };

        let created = self.sdk_app_repo.create(app).await?;

        // 返回应用和明文密钥（仅在创建时返回）
        Ok((created, app_secret))
    }

    /// 获取 SDK 应用
    pub async fn get_sdk_app(&self, id: &str) -> Result<SdkApp, EmbeddingError> {
        self.sdk_app_repo
            .get(id)
            .await
            .map_err(|_| EmbeddingError::SdkAppNotFound(id.to_string()))
    }

    /// 验证 SDK 应用凭据
    pub async fn verify_sdk_credentials(
        &self,
        app_key: &str,
        app_secret: &str,
    ) -> Result<SdkApp, EmbeddingError> {
        let app = self
            .sdk_app_repo
            .get_by_app_key(app_key)
            .await
            .map_err(|_| EmbeddingError::SdkAppNotFound(app_key.to_string()))?;

        if !app.is_active {
            return Err(EmbeddingError::SdkAppNotFound(app_key.to_string()));
        }

        let secret_hash = format!("{:x}", Sha256::digest(app_secret.as_bytes()));
        if secret_hash != app.app_secret_hash {
            return Err(EmbeddingError::InvalidAppSecret);
        }

        Ok(app)
    }

    /// 重新生成 SDK 密钥
    pub async fn regenerate_sdk_secret(&self, app_id: &str) -> Result<(SdkApp, String), EmbeddingError> {
        let new_secret = generate_app_secret();
        let new_secret_hash = format!("{:x}", Sha256::digest(new_secret.as_bytes()));

        let app = self
            .sdk_app_repo
            .regenerate_secret(app_id, &new_secret_hash)
            .await?;

        Ok((app, new_secret))
    }

    /// 更新 SDK 应用
    pub async fn update_sdk_app(&self, app: SdkApp) -> Result<SdkApp, EmbeddingError> {
        let mut updated = app;
        updated.updated_at = chrono::Utc::now();
        self.sdk_app_repo.update(updated).await.map_err(Into::into)
    }

    /// 删除 SDK 应用
    pub async fn delete_sdk_app(&self, id: &str) -> Result<(), EmbeddingError> {
        self.sdk_app_repo
            .delete(id)
            .await
            .map_err(|_| EmbeddingError::SdkAppNotFound(id.to_string()))
    }

    // ==================== 事件记录 ====================

    /// 记录嵌入事件
    pub async fn record_event(
        &self,
        embed_config_id: &str,
        token_id: Option<&str>,
        event_type: EmbedEventType,
        event_data: HashMap<String, serde_json::Value>,
        client_info: ClientInfo,
    ) -> Result<(), EmbeddingError> {
        let event = EmbedEvent {
            id: uuid::Uuid::new_v4().to_string(),
            embed_config_id: embed_config_id.to_string(),
            token_id: token_id.map(String::from),
            event_type,
            event_data,
            client_info,
            created_at: chrono::Utc::now(),
        };

        self.event_repo.record(event).await.map_err(Into::into)
    }

    /// 获取使用统计
    pub async fn get_usage_stats(
        &self,
        embed_config_id: &str,
        start: chrono::DateTime<chrono::Utc>,
        end: chrono::DateTime<chrono::Utc>,
    ) -> Result<EmbedUsageStats, EmbeddingError> {
        self.event_repo
            .get_stats(embed_config_id, start, end)
            .await
            .map_err(Into::into)
    }

    // ==================== 白标管理 ====================

    /// 创建白标配置
    pub async fn create_white_label(
        &self,
        tenant_id: &str,
        domain: &str,
        branding: BrandingConfig,
    ) -> Result<WhiteLabelConfig, EmbeddingError> {
        let now = chrono::Utc::now();
        let config = WhiteLabelConfig {
            id: uuid::Uuid::new_v4().to_string(),
            tenant_id: tenant_id.to_string(),
            domain: domain.to_string(),
            branding,
            custom_css: None,
            custom_js: None,
            email_templates: HashMap::new(),
            is_active: true,
            ssl_certificate: None,
            created_at: now,
            updated_at: now,
        };

        self.white_label_repo.create(config).await.map_err(Into::into)
    }

    /// 获取白标配置
    pub async fn get_white_label(&self, id: &str) -> Result<WhiteLabelConfig, EmbeddingError> {
        self.white_label_repo
            .get(id)
            .await
            .map_err(|_| EmbeddingError::WhiteLabelNotFound(id.to_string()))
    }

    /// 根据域名获取白标配置
    pub async fn get_white_label_by_domain(&self, domain: &str) -> Result<WhiteLabelConfig, EmbeddingError> {
        self.white_label_repo
            .get_by_domain(domain)
            .await
            .map_err(|_| EmbeddingError::WhiteLabelNotFound(domain.to_string()))
    }

    /// 更新白标配置
    pub async fn update_white_label(&self, config: WhiteLabelConfig) -> Result<WhiteLabelConfig, EmbeddingError> {
        let mut updated = config;
        updated.updated_at = chrono::Utc::now();
        self.white_label_repo.update(updated).await.map_err(Into::into)
    }

    // ==================== 嵌入代码生成 ====================

    /// 生成 iframe 嵌入代码
    pub fn generate_iframe_code(&self, config: &EmbedConfig, token: &str, base_url: &str) -> String {
        let width = config.settings.width.as_deref().unwrap_or("100%");
        let height = config.settings.height.as_deref().unwrap_or("600px");
        let embed_url = format!("{}/embed/{}", base_url, config.id);

        format!(
            r#"<iframe
  src="{}?token={}"
  width="{}"
  height="{}"
  frameborder="0"
  allowfullscreen="{}"
  style="border: none;"
></iframe>"#,
            embed_url,
            token,
            width,
            height,
            config.settings.allow_fullscreen
        )
    }

    /// 生成 SDK 嵌入代码
    pub fn generate_sdk_code(&self, config: &EmbedConfig, app_key: &str, base_url: &str) -> String {
        format!(
            r#"<div id="insightflow-embed-{}"></div>
<script src="{}/sdk/insightflow-embed.js"></script>
<script>
  InsightFlow.embed({{
    container: '#insightflow-embed-{}',
    appKey: '{}',
    embedId: '{}',
    resourceId: '{}',
    theme: '{}',
    responsive: {},
    showToolbar: {},
    showFilters: {},
    onLoad: function() {{ console.log('Embed loaded'); }},
    onError: function(err) {{ console.error('Embed error:', err); }}
  }});
</script>"#,
            config.id,
            base_url,
            config.id,
            app_key,
            config.id,
            config.resource_id,
            format!("{:?}", config.customization.theme).to_lowercase(),
            config.settings.responsive,
            config.settings.show_toolbar,
            config.settings.show_filters
        )
    }

    /// 生成签名 URL
    pub fn generate_signed_url(
        &self,
        config: &EmbedConfig,
        token: &str,
        base_url: &str,
        expires_in_seconds: i64,
    ) -> String {
        let expires = chrono::Utc::now().timestamp() + expires_in_seconds;
        let message = format!("{}:{}:{}", config.id, token, expires);
        let signature = format!("{:x}", Sha256::digest(format!("{}:{}", message, self.jwt_config.secret).as_bytes()));

        format!(
            "{}/embed/{}?token={}&expires={}&sig={}",
            base_url, config.id, token, expires, signature
        )
    }

    // ==================== RLS 上下文管理 ====================

    /// 创建 RLS 上下文
    ///
    /// 为嵌入配置创建行级安全上下文，用于控制用户可访问的数据范围
    pub async fn create_rls_context(
        &self,
        embed_config_id: &str,
        external_user_id: &str,
        external_tenant_id: Option<&str>,
        rules: Vec<RlsRule>,
        parameters: HashMap<String, serde_json::Value>,
        role_tags: Vec<String>,
        data_scope: DataScope,
        expires_at: Option<chrono::DateTime<chrono::Utc>>,
    ) -> Result<RlsContext, EmbeddingError> {
        // 验证嵌入配置存在
        let _ = self.get_embed_config(embed_config_id).await?;

        // 验证规则有效性
        for rule in &rules {
            self.validate_rls_rule(rule)?;
        }

        let now = chrono::Utc::now();
        let context = RlsContext {
            id: uuid::Uuid::new_v4().to_string(),
            embed_config_id: embed_config_id.to_string(),
            external_user_id: external_user_id.to_string(),
            external_tenant_id: external_tenant_id.map(String::from),
            rules,
            parameters,
            role_tags,
            data_scope,
            is_active: true,
            created_at: now,
            expires_at,
        };

        self.rls_repo.create(context).await.map_err(Into::into)
    }

    /// 获取 RLS 上下文
    pub async fn get_rls_context(&self, id: &str) -> Result<RlsContext, EmbeddingError> {
        self.rls_repo
            .get(id)
            .await
            .map_err(|_| EmbeddingError::RlsContextNotFound(id.to_string()))
    }

    /// 根据外部用户 ID 获取 RLS 上下文
    pub async fn get_rls_context_by_user(
        &self,
        embed_config_id: &str,
        external_user_id: &str,
    ) -> Result<RlsContext, EmbeddingError> {
        self.rls_repo
            .get_by_external_user(embed_config_id, external_user_id)
            .await
            .map_err(|_| EmbeddingError::RlsContextNotFound(external_user_id.to_string()))
    }

    /// 更新 RLS 上下文
    pub async fn update_rls_context(&self, context: RlsContext) -> Result<RlsContext, EmbeddingError> {
        // 验证规则有效性
        for rule in &context.rules {
            self.validate_rls_rule(rule)?;
        }
        self.rls_repo.update(context).await.map_err(Into::into)
    }

    /// 删除 RLS 上下文
    pub async fn delete_rls_context(&self, id: &str) -> Result<(), EmbeddingError> {
        self.rls_repo
            .delete(id)
            .await
            .map_err(|_| EmbeddingError::RlsContextNotFound(id.to_string()))
    }

    /// 验证 RLS 规则
    fn validate_rls_rule(&self, rule: &RlsRule) -> Result<(), EmbeddingError> {
        // 验证列名不为空
        if rule.column_name.is_empty() {
            return Err(EmbeddingError::InvalidRlsRule("列名不能为空".to_string()));
        }

        // 验证操作符与值来源的兼容性
        match (&rule.operator, &rule.value_source) {
            (RlsOperator::IsNull | RlsOperator::IsNotNull, _) => {
                // 这些操作符不需要值
            }
            (RlsOperator::In | RlsOperator::NotIn, RlsValueSource::Static { value }) => {
                // IN/NOT IN 操作符需要数组值
                if !value.is_array() {
                    return Err(EmbeddingError::InvalidRlsRule(
                        "IN/NOT IN 操作符需要数组值".to_string(),
                    ));
                }
            }
            (RlsOperator::Between, RlsValueSource::Static { value }) => {
                // BETWEEN 操作符需要包含两个元素的数组
                if let Some(arr) = value.as_array() {
                    if arr.len() != 2 {
                        return Err(EmbeddingError::InvalidRlsRule(
                            "BETWEEN 操作符需要两个边界值".to_string(),
                        ));
                    }
                } else {
                    return Err(EmbeddingError::InvalidRlsRule(
                        "BETWEEN 操作符需要数组值".to_string(),
                    ));
                }
            }
            (RlsOperator::Regex, RlsValueSource::Static { value }) => {
                // 验证正则表达式有效性
                if let Some(pattern) = value.as_str() {
                    Regex::new(pattern).map_err(|e| {
                        EmbeddingError::InvalidRlsRule(format!("无效的正则表达式: {}", e))
                    })?;
                }
            }
            _ => {}
        }

        Ok(())
    }

    /// 解析 RLS 规则值
    ///
    /// 根据值来源获取实际的过滤值
    pub fn resolve_rls_value(
        &self,
        context: &RlsContext,
        rule: &RlsRule,
        jwt_claims: Option<&TokenClaims>,
    ) -> Result<serde_json::Value, EmbeddingError> {
        match &rule.value_source {
            RlsValueSource::Static { value } => Ok(value.clone()),
            RlsValueSource::Parameter { param_name } => {
                context
                    .parameters
                    .get(param_name)
                    .cloned()
                    .ok_or_else(|| {
                        EmbeddingError::InvalidRlsRule(format!("参数 {} 未找到", param_name))
                    })
            }
            RlsValueSource::ExternalUserId => {
                Ok(serde_json::Value::String(context.external_user_id.clone()))
            }
            RlsValueSource::ExternalTenantId => {
                context
                    .external_tenant_id
                    .as_ref()
                    .map(|id| serde_json::Value::String(id.clone()))
                    .ok_or_else(|| {
                        EmbeddingError::InvalidRlsRule("外部租户 ID 未设置".to_string())
                    })
            }
            RlsValueSource::RoleTags => {
                Ok(serde_json::Value::Array(
                    context
                        .role_tags
                        .iter()
                        .map(|t| serde_json::Value::String(t.clone()))
                        .collect(),
                ))
            }
            RlsValueSource::JwtClaim { claim_path } => {
                let claims = jwt_claims.ok_or_else(|| {
                    EmbeddingError::InvalidRlsRule("JWT 声明未提供".to_string())
                })?;

                // 从自定义声明中查找
                claims
                    .custom_claims
                    .get(claim_path)
                    .cloned()
                    .ok_or_else(|| {
                        EmbeddingError::InvalidRlsRule(format!("JWT 声明 {} 未找到", claim_path))
                    })
            }
            RlsValueSource::Expression { expression } => {
                // 简单表达式求值（实际生产环境需要更安全的实现）
                self.evaluate_expression(expression, context)
            }
        }
    }

    /// 求值简单表达式
    fn evaluate_expression(
        &self,
        expression: &str,
        context: &RlsContext,
    ) -> Result<serde_json::Value, EmbeddingError> {
        // 支持简单的变量替换
        let mut result = expression.to_string();

        // 替换 ${external_user_id}
        result = result.replace("${external_user_id}", &context.external_user_id);

        // 替换 ${external_tenant_id}
        if let Some(tenant_id) = &context.external_tenant_id {
            result = result.replace("${external_tenant_id}", tenant_id);
        }

        // 替换参数
        for (key, value) in &context.parameters {
            let placeholder = format!("${{{}}}", key);
            if let Some(str_val) = value.as_str() {
                result = result.replace(&placeholder, str_val);
            }
        }

        Ok(serde_json::Value::String(result))
    }

    /// 生成 RLS SQL 条件
    ///
    /// 将 RLS 规则转换为 SQL WHERE 子句
    pub fn generate_rls_sql_conditions(
        &self,
        context: &RlsContext,
        jwt_claims: Option<&TokenClaims>,
    ) -> Result<Vec<RlsSqlCondition>, EmbeddingError> {
        let mut conditions = Vec::new();

        // 按逻辑组分组规则
        let mut grouped_rules: HashMap<Option<String>, Vec<&RlsRule>> = HashMap::new();
        for rule in &context.rules {
            grouped_rules
                .entry(rule.logic_group.clone())
                .or_default()
                .push(rule);
        }

        for (group, rules) in grouped_rules {
            let mut group_conditions = Vec::new();

            // 确定组内逻辑运算符（取第一个规则的运算符）
            let logic_op = rules.first().map(|r| r.logic_operator).unwrap_or(LogicOperator::And);

            for rule in rules {
                let value = self.resolve_rls_value(context, rule, jwt_claims)?;
                let condition = self.rule_to_sql_condition(rule, &value)?;
                group_conditions.push(condition);
            }

            conditions.push(RlsSqlCondition {
                group_name: group,
                conditions: group_conditions,
                logic_operator: logic_op,
            });
        }

        Ok(conditions)
    }

    /// 将规则转换为 SQL 条件
    fn rule_to_sql_condition(
        &self,
        rule: &RlsRule,
        value: &serde_json::Value,
    ) -> Result<String, EmbeddingError> {
        let column = &rule.column_name;

        let condition = match rule.operator {
            RlsOperator::Equals => {
                format!("{} = {}", column, self.value_to_sql(value))
            }
            RlsOperator::NotEquals => {
                format!("{} != {}", column, self.value_to_sql(value))
            }
            RlsOperator::In => {
                let values = value
                    .as_array()
                    .map(|arr| {
                        arr.iter()
                            .map(|v| self.value_to_sql(v))
                            .collect::<Vec<_>>()
                            .join(", ")
                    })
                    .unwrap_or_default();
                format!("{} IN ({})", column, values)
            }
            RlsOperator::NotIn => {
                let values = value
                    .as_array()
                    .map(|arr| {
                        arr.iter()
                            .map(|v| self.value_to_sql(v))
                            .collect::<Vec<_>>()
                            .join(", ")
                    })
                    .unwrap_or_default();
                format!("{} NOT IN ({})", column, values)
            }
            RlsOperator::GreaterThan => {
                format!("{} > {}", column, self.value_to_sql(value))
            }
            RlsOperator::GreaterThanOrEquals => {
                format!("{} >= {}", column, self.value_to_sql(value))
            }
            RlsOperator::LessThan => {
                format!("{} < {}", column, self.value_to_sql(value))
            }
            RlsOperator::LessThanOrEquals => {
                format!("{} <= {}", column, self.value_to_sql(value))
            }
            RlsOperator::Like => {
                format!("{} LIKE {}", column, self.value_to_sql(value))
            }
            RlsOperator::Regex => {
                format!("{} REGEXP {}", column, self.value_to_sql(value))
            }
            RlsOperator::Between => {
                if let Some(arr) = value.as_array() {
                    if arr.len() == 2 {
                        format!(
                            "{} BETWEEN {} AND {}",
                            column,
                            self.value_to_sql(&arr[0]),
                            self.value_to_sql(&arr[1])
                        )
                    } else {
                        return Err(EmbeddingError::InvalidRlsRule(
                            "BETWEEN 需要两个边界值".to_string(),
                        ));
                    }
                } else {
                    return Err(EmbeddingError::InvalidRlsRule(
                        "BETWEEN 需要数组值".to_string(),
                    ));
                }
            }
            RlsOperator::IsNull => format!("{} IS NULL", column),
            RlsOperator::IsNotNull => format!("{} IS NOT NULL", column),
        };

        Ok(condition)
    }

    /// 将 JSON 值转换为 SQL 字面量
    fn value_to_sql(&self, value: &serde_json::Value) -> String {
        match value {
            serde_json::Value::Null => "NULL".to_string(),
            serde_json::Value::Bool(b) => if *b { "TRUE" } else { "FALSE" }.to_string(),
            serde_json::Value::Number(n) => n.to_string(),
            serde_json::Value::String(s) => format!("'{}'", s.replace('\'', "''")),
            _ => format!("'{}'", value.to_string().replace('\'', "''")),
        }
    }

    // ==================== 域名白名单管理 ====================

    /// 创建域名白名单
    pub async fn create_domain_whitelist(
        &self,
        embed_config_id: &str,
        rules: Vec<DomainRule>,
        strict_mode: bool,
        allow_localhost: bool,
        default_policy: DomainPolicy,
    ) -> Result<DomainWhitelist, EmbeddingError> {
        // 验证嵌入配置存在
        let _ = self.get_embed_config(embed_config_id).await?;

        // 验证规则
        for rule in &rules {
            self.validate_domain_rule(rule)?;
        }

        let now = chrono::Utc::now();
        let whitelist = DomainWhitelist {
            id: uuid::Uuid::new_v4().to_string(),
            embed_config_id: embed_config_id.to_string(),
            rules,
            strict_mode,
            allow_localhost,
            default_policy,
            created_at: now,
            updated_at: now,
        };

        self.domain_whitelist_repo
            .create(whitelist)
            .await
            .map_err(Into::into)
    }

    /// 获取域名白名单
    pub async fn get_domain_whitelist(&self, id: &str) -> Result<DomainWhitelist, EmbeddingError> {
        self.domain_whitelist_repo
            .get(id)
            .await
            .map_err(|_| EmbeddingError::DomainWhitelistNotFound(id.to_string()))
    }

    /// 根据嵌入配置获取域名白名单
    pub async fn get_domain_whitelist_by_embed(
        &self,
        embed_config_id: &str,
    ) -> Result<DomainWhitelist, EmbeddingError> {
        self.domain_whitelist_repo
            .get_by_embed(embed_config_id)
            .await
            .map_err(|_| EmbeddingError::DomainWhitelistNotFound(embed_config_id.to_string()))
    }

    /// 更新域名白名单
    pub async fn update_domain_whitelist(
        &self,
        mut whitelist: DomainWhitelist,
    ) -> Result<DomainWhitelist, EmbeddingError> {
        for rule in &whitelist.rules {
            self.validate_domain_rule(rule)?;
        }
        whitelist.updated_at = chrono::Utc::now();
        self.domain_whitelist_repo
            .update(whitelist)
            .await
            .map_err(Into::into)
    }

    /// 删除域名白名单
    pub async fn delete_domain_whitelist(&self, id: &str) -> Result<(), EmbeddingError> {
        self.domain_whitelist_repo
            .delete(id)
            .await
            .map_err(|_| EmbeddingError::DomainWhitelistNotFound(id.to_string()))
    }

    /// 验证域名规则
    fn validate_domain_rule(&self, rule: &DomainRule) -> Result<(), EmbeddingError> {
        if rule.pattern.is_empty() {
            return Err(EmbeddingError::DomainValidationFailed(
                "域名模式不能为空".to_string(),
            ));
        }

        // 验证正则表达式
        if rule.match_type == DomainMatchType::Regex {
            Regex::new(&rule.pattern).map_err(|e| {
                EmbeddingError::DomainValidationFailed(format!("无效的正则表达式: {}", e))
            })?;
        }

        Ok(())
    }

    /// 验证域名是否允许访问
    ///
    /// 使用增强的域名白名单进行细粒度验证
    pub async fn validate_domain_access(
        &self,
        embed_config_id: &str,
        origin: &str,
        path: Option<&str>,
    ) -> Result<DomainValidationResult, EmbeddingError> {
        let whitelist = match self.get_domain_whitelist_by_embed(embed_config_id).await {
            Ok(wl) => wl,
            Err(_) => {
                // 如果没有白名单配置，使用嵌入配置中的简单域名列表
                let config = self.get_embed_config(embed_config_id).await?;
                return self.validate_domain_simple(&config.security.allowed_domains, origin);
            }
        };

        self.validate_domain_with_whitelist(&whitelist, origin, path)
    }

    /// 使用简单域名列表验证
    fn validate_domain_simple(
        &self,
        allowed_domains: &[String],
        origin: &str,
    ) -> Result<DomainValidationResult, EmbeddingError> {
        if allowed_domains.is_empty() {
            return Ok(DomainValidationResult {
                allowed: true,
                matched_rule: None,
                reason: "无域名限制".to_string(),
            });
        }

        let origin_domain = extract_domain(origin);

        for pattern in allowed_domains {
            if domain_matches(pattern, &origin_domain) {
                return Ok(DomainValidationResult {
                    allowed: true,
                    matched_rule: Some(pattern.clone()),
                    reason: format!("匹配域名模式: {}", pattern),
                });
            }
        }

        Err(EmbeddingError::DomainNotAllowed(origin_domain))
    }

    /// 使用白名单配置验证域名
    fn validate_domain_with_whitelist(
        &self,
        whitelist: &DomainWhitelist,
        origin: &str,
        path: Option<&str>,
    ) -> Result<DomainValidationResult, EmbeddingError> {
        let origin_info = parse_origin(origin);

        // 检查 localhost
        if whitelist.allow_localhost && is_localhost(&origin_info.host) {
            return Ok(DomainValidationResult {
                allowed: true,
                matched_rule: None,
                reason: "localhost 允许访问".to_string(),
            });
        }

        // 按优先级排序规则
        let mut sorted_rules = whitelist.rules.clone();
        sorted_rules.sort_by_key(|r| r.priority);

        // 逐个检查规则
        for rule in &sorted_rules {
            if self.match_domain_rule(rule, &origin_info, path) {
                match rule.policy {
                    DomainPolicy::Allow => {
                        return Ok(DomainValidationResult {
                            allowed: true,
                            matched_rule: Some(rule.pattern.clone()),
                            reason: format!("匹配允许规则: {}", rule.pattern),
                        });
                    }
                    DomainPolicy::Deny => {
                        return Err(EmbeddingError::DomainNotAllowed(format!(
                            "匹配拒绝规则: {}",
                            rule.pattern
                        )));
                    }
                    DomainPolicy::RequireVerification => {
                        return Ok(DomainValidationResult {
                            allowed: true,
                            matched_rule: Some(rule.pattern.clone()),
                            reason: "需要额外验证".to_string(),
                        });
                    }
                }
            }
        }

        // 应用默认策略
        match whitelist.default_policy {
            DomainPolicy::Allow => Ok(DomainValidationResult {
                allowed: true,
                matched_rule: None,
                reason: "默认策略允许".to_string(),
            }),
            DomainPolicy::Deny => {
                if whitelist.strict_mode {
                    Err(EmbeddingError::DomainNotAllowed(
                        "严格模式：域名未在白名单中".to_string(),
                    ))
                } else {
                    Ok(DomainValidationResult {
                        allowed: false,
                        matched_rule: None,
                        reason: "默认策略拒绝".to_string(),
                    })
                }
            }
            DomainPolicy::RequireVerification => Ok(DomainValidationResult {
                allowed: true,
                matched_rule: None,
                reason: "需要额外验证".to_string(),
            }),
        }
    }

    /// 匹配域名规则
    fn match_domain_rule(&self, rule: &DomainRule, origin: &OriginInfo, path: Option<&str>) -> bool {
        // 检查协议
        if rule.require_https && origin.protocol != "https" {
            return false;
        }

        // 检查端口
        if let Some(allowed_ports) = &rule.allowed_ports {
            if !allowed_ports.contains(&origin.port) {
                return false;
            }
        }

        // 检查路径
        if let (Some(allowed_paths), Some(request_path)) = (&rule.allowed_paths, path) {
            let path_match = allowed_paths
                .iter()
                .any(|p| request_path.starts_with(p));
            if !path_match {
                return false;
            }
        }

        // 检查域名
        match rule.match_type {
            DomainMatchType::Exact => rule.pattern == origin.host,
            DomainMatchType::Wildcard => domain_matches(&rule.pattern, &origin.host),
            DomainMatchType::Suffix => origin.host.ends_with(&rule.pattern),
            DomainMatchType::Regex => {
                Regex::new(&rule.pattern)
                    .map(|re| re.is_match(&origin.host))
                    .unwrap_or(false)
            }
        }
    }

    // ==================== 使用计量管理 ====================

    /// 记录使用量
    pub async fn record_usage(
        &self,
        tenant_id: &str,
        embed_config_id: Option<&str>,
        token_id: Option<&str>,
        operation: UsageOperation,
        quantity: i64,
        unit: UsageUnit,
        metadata: UsageMetadata,
    ) -> Result<(), EmbeddingError> {
        let record = UsageRecord {
            id: uuid::Uuid::new_v4().to_string(),
            tenant_id: tenant_id.to_string(),
            embed_config_id: embed_config_id.map(String::from),
            token_id: token_id.map(String::from),
            operation,
            quantity,
            unit,
            metadata,
            recorded_at: chrono::Utc::now(),
        };

        self.usage_repo.record(record).await.map_err(Into::into)
    }

    /// 检查配额
    pub async fn check_quota(
        &self,
        tenant_id: &str,
        quota_type: QuotaType,
        requested_quantity: i64,
    ) -> Result<QuotaCheckResult, EmbeddingError> {
        let quota = match self.usage_repo.get_quota(tenant_id, quota_type).await {
            Ok(q) => q,
            Err(_) => {
                // 没有配额限制
                return Ok(QuotaCheckResult {
                    allowed: true,
                    current_usage: 0,
                    limit: i64::MAX,
                    remaining: i64::MAX,
                    reset_at: None,
                });
            }
        };

        if !quota.is_active {
            return Ok(QuotaCheckResult {
                allowed: true,
                current_usage: quota.current_usage,
                limit: quota.limit,
                remaining: quota.limit - quota.current_usage,
                reset_at: Some(quota.period_end),
            });
        }

        let new_usage = quota.current_usage + requested_quantity;
        let allowed = new_usage <= quota.limit;

        // 检查是否需要发送告警
        let usage_percentage = (new_usage as f64 / quota.limit as f64) * 100.0;
        for threshold in &quota.alert_thresholds {
            if usage_percentage >= *threshold as f64 {
                // 触发告警（实际实现中应发送通知）
                let _ = self.create_usage_alert(
                    tenant_id,
                    quota_type,
                    new_usage,
                    quota.limit,
                    usage_percentage,
                ).await;
            }
        }

        // 处理超额策略
        if !allowed {
            match &quota.overage_policy {
                OveragePolicy::HardLimit => {
                    return Err(EmbeddingError::QuotaExceeded(format!(
                        "{:?} 配额已用尽",
                        quota_type
                    )));
                }
                OveragePolicy::SoftLimit { .. } | OveragePolicy::PayAsYouGo { .. } | OveragePolicy::AlertOnly => {
                    // 允许继续，但记录超额
                }
            }
        }

        Ok(QuotaCheckResult {
            allowed,
            current_usage: quota.current_usage,
            limit: quota.limit,
            remaining: (quota.limit - quota.current_usage).max(0),
            reset_at: Some(quota.period_end),
        })
    }

    /// 增加配额使用量
    pub async fn increment_quota(
        &self,
        tenant_id: &str,
        quota_type: QuotaType,
        quantity: i64,
    ) -> Result<(), EmbeddingError> {
        self.usage_repo
            .increment_usage(tenant_id, quota_type, quantity)
            .await
            .map_err(Into::into)
    }

    /// 创建使用告警
    async fn create_usage_alert(
        &self,
        tenant_id: &str,
        quota_type: QuotaType,
        current_usage: i64,
        limit: i64,
        percentage: f64,
    ) -> Result<(), EmbeddingError> {
        let severity = if percentage >= 100.0 {
            AlertSeverity::Critical
        } else if percentage >= 90.0 {
            AlertSeverity::Warning
        } else {
            AlertSeverity::Info
        };

        let alert_type = if percentage >= 100.0 {
            AlertType::QuotaExceeded
        } else {
            AlertType::ApproachingQuota
        };

        let alert = UsageAlert {
            id: uuid::Uuid::new_v4().to_string(),
            tenant_id: tenant_id.to_string(),
            alert_type,
            quota_type,
            current_usage,
            quota_limit: limit,
            usage_percentage: percentage,
            severity,
            message: format!(
                "{:?} 使用量已达到 {:.1}% ({}/{})",
                quota_type, percentage, current_usage, limit
            ),
            acknowledged: false,
            created_at: chrono::Utc::now(),
        };

        self.usage_repo.create_alert(alert).await.map_err(Into::into)
    }

    /// 获取使用摘要
    pub async fn get_usage_summary(
        &self,
        tenant_id: &str,
        embed_config_id: Option<&str>,
        period: QuotaPeriod,
        start: chrono::DateTime<chrono::Utc>,
        end: chrono::DateTime<chrono::Utc>,
    ) -> Result<UsageSummary, EmbeddingError> {
        self.usage_repo
            .get_summary(tenant_id, embed_config_id, period, start, end)
            .await
            .map_err(Into::into)
    }

    /// 获取配额列表
    pub async fn list_quotas(&self, tenant_id: &str) -> Result<Vec<UsageQuota>, EmbeddingError> {
        self.usage_repo
            .list_quotas(tenant_id)
            .await
            .map_err(Into::into)
    }

    /// 创建或更新配额
    pub async fn upsert_quota(&self, quota: UsageQuota) -> Result<UsageQuota, EmbeddingError> {
        self.usage_repo.upsert_quota(quota).await.map_err(Into::into)
    }

    /// 获取告警列表
    pub async fn list_alerts(
        &self,
        tenant_id: &str,
        acknowledged: Option<bool>,
    ) -> Result<Vec<UsageAlert>, EmbeddingError> {
        self.usage_repo
            .list_alerts(tenant_id, acknowledged)
            .await
            .map_err(Into::into)
    }

    /// 确认告警
    pub async fn acknowledge_alert(&self, alert_id: &str) -> Result<(), EmbeddingError> {
        self.usage_repo
            .acknowledge_alert(alert_id)
            .await
            .map_err(Into::into)
    }
}

// ==================== RLS SQL 条件结构 ====================

/// RLS SQL 条件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RlsSqlCondition {
    /// 组名
    pub group_name: Option<String>,
    /// 条件列表
    pub conditions: Vec<String>,
    /// 逻辑运算符
    pub logic_operator: LogicOperator,
}

impl RlsSqlCondition {
    /// 转换为 SQL WHERE 子句
    pub fn to_sql(&self) -> String {
        let operator = match self.logic_operator {
            LogicOperator::And => " AND ",
            LogicOperator::Or => " OR ",
        };
        self.conditions.join(operator)
    }
}

// ==================== 域名验证结果 ====================

/// 域名验证结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainValidationResult {
    /// 是否允许
    pub allowed: bool,
    /// 匹配的规则
    pub matched_rule: Option<String>,
    /// 原因
    pub reason: String,
}

/// Origin 信息
#[derive(Debug, Clone)]
struct OriginInfo {
    protocol: String,
    host: String,
    port: u16,
}

/// 配额检查结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuotaCheckResult {
    /// 是否允许
    pub allowed: bool,
    /// 当前使用量
    pub current_usage: i64,
    /// 限制
    pub limit: i64,
    /// 剩余量
    pub remaining: i64,
    /// 重置时间
    pub reset_at: Option<chrono::DateTime<chrono::Utc>>,
}

// ==================== 辅助函数 ====================

/// 解析 Origin URL
fn parse_origin(origin: &str) -> OriginInfo {
    let (protocol, rest) = if origin.starts_with("https://") {
        ("https".to_string(), &origin[8..])
    } else if origin.starts_with("http://") {
        ("http".to_string(), &origin[7..])
    } else {
        ("http".to_string(), origin)
    };

    let (host, port) = if let Some(pos) = rest.find(':') {
        let host = &rest[..pos];
        let port_str = rest[pos + 1..].split('/').next().unwrap_or("80");
        let port = port_str.parse().unwrap_or(if protocol == "https" { 443 } else { 80 });
        (host.to_string(), port)
    } else {
        let host = rest.split('/').next().unwrap_or(rest);
        let default_port = if protocol == "https" { 443 } else { 80 };
        (host.to_string(), default_port)
    };

    OriginInfo { protocol, host, port }
}

/// 检查是否为 localhost
fn is_localhost(host: &str) -> bool {
    host == "localhost"
        || host == "127.0.0.1"
        || host == "::1"
        || host.starts_with("localhost:")
        || host.starts_with("127.0.0.1:")
}

/// 生成应用密钥
fn generate_app_key() -> String {
    let random_bytes: [u8; 16] = rand_bytes();
    format!("if_{}", URL_SAFE_NO_PAD.encode(random_bytes))
}

/// 生成应用密钥
fn generate_app_secret() -> String {
    let random_bytes: [u8; 32] = rand_bytes();
    URL_SAFE_NO_PAD.encode(random_bytes)
}

/// 生成随机字节
fn rand_bytes<const N: usize>() -> [u8; N] {
    let mut bytes = [0u8; N];
    for byte in bytes.iter_mut() {
        *byte = (std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .subsec_nanos() as u8)
            .wrapping_add(uuid::Uuid::new_v4().as_bytes()[0]);
    }
    bytes
}

/// 从 URL 提取域名
fn extract_domain(url: &str) -> String {
    url.trim_start_matches("http://")
        .trim_start_matches("https://")
        .split('/')
        .next()
        .unwrap_or("")
        .split(':')
        .next()
        .unwrap_or("")
        .to_string()
}

/// 检查域名是否匹配
fn domain_matches(pattern: &str, domain: &str) -> bool {
    if pattern.starts_with("*.") {
        let suffix = &pattern[1..];
        domain.ends_with(suffix) || domain == &pattern[2..]
    } else {
        pattern == domain
    }
}

/// 检查 IP 是否在范围内
fn ip_in_ranges(ip: &str, ranges: &[String]) -> bool {
    // 简化实现，仅支持精确匹配和 CIDR 格式
    for range in ranges {
        if range.contains('/') {
            // CIDR 格式，简化处理
            let prefix = range.split('/').next().unwrap_or("");
            if ip.starts_with(prefix.trim_end_matches(|c: char| c.is_ascii_digit())) {
                return true;
            }
        } else if range == ip {
            return true;
        }
    }
    false
}

/// 创建嵌入服务
pub fn create_embedding_service(repositories: &Repositories) -> EmbeddingService {
    EmbeddingService::new(repositories, JwtConfig::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_service() -> EmbeddingService {
        let repos = Repositories::new();
        EmbeddingService::new(&repos, JwtConfig::default())
    }

    #[tokio::test]
    async fn test_embed_config_lifecycle() {
        let service = create_test_service();

        // 创建配置
        let config = service
            .create_embed_config(
                "tenant-1",
                "Test Embed",
                "dashboard-1",
                EmbedResourceType::Dashboard,
                EmbedType::Iframe,
                "user-1",
            )
            .await
            .unwrap();

        assert_eq!(config.name, "Test Embed");
        assert!(config.is_active);

        // 获取配置
        let fetched = service.get_embed_config(&config.id).await.unwrap();
        assert_eq!(fetched.id, config.id);

        // 删除配置
        service.delete_embed_config(&config.id).await.unwrap();
        assert!(service.get_embed_config(&config.id).await.is_err());
    }

    #[tokio::test]
    async fn test_token_generation_and_verification() {
        let service = create_test_service();

        // 创建配置
        let config = service
            .create_embed_config(
                "tenant-1",
                "Test",
                "dashboard-1",
                EmbedResourceType::Dashboard,
                EmbedType::Iframe,
                "user-1",
            )
            .await
            .unwrap();

        // 生成令牌
        let (jwt, token) = service
            .generate_token(
                &config.id,
                "user-1",
                TokenType::Session,
                vec![EmbedPermission::View],
                HashMap::new(),
                HashMap::new(),
            )
            .await
            .unwrap();

        assert!(!jwt.is_empty());
        assert_eq!(token.embed_config_id, config.id);

        // 验证令牌
        let claims = service.verify_token(&jwt, None, None).await.unwrap();
        assert_eq!(claims.sub, "user-1");
        assert_eq!(claims.embed_id, config.id);
    }

    #[tokio::test]
    async fn test_sdk_app_management() {
        let service = create_test_service();

        // 创建 SDK 应用
        let (app, secret) = service
            .create_sdk_app("tenant-1", "Test App", SdkType::JavaScript)
            .await
            .unwrap();

        assert!(!app.app_key.is_empty());
        assert!(!secret.is_empty());

        // 验证凭据
        let verified = service
            .verify_sdk_credentials(&app.app_key, &secret)
            .await
            .unwrap();
        assert_eq!(verified.id, app.id);

        // 错误的密钥应该失败
        assert!(service
            .verify_sdk_credentials(&app.app_key, "wrong-secret")
            .await
            .is_err());
    }

    #[test]
    fn test_domain_matching() {
        assert!(domain_matches("example.com", "example.com"));
        assert!(domain_matches("*.example.com", "sub.example.com"));
        assert!(domain_matches("*.example.com", "example.com"));
        assert!(!domain_matches("example.com", "other.com"));
        assert!(!domain_matches("*.example.com", "example.org"));
    }

    #[test]
    fn test_extract_domain() {
        assert_eq!(extract_domain("https://example.com/path"), "example.com");
        assert_eq!(extract_domain("http://example.com:8080"), "example.com");
        assert_eq!(extract_domain("example.com"), "example.com");
    }
}
