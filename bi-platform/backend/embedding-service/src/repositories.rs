//! 嵌入式分析服务数据访问层
//!
//! 提供嵌入配置、令牌、SDK应用等数据存储操作

use crate::models::*;
use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::RwLock;

/// 仓储错误
#[derive(Debug, Error)]
pub enum RepositoryError {
    #[error("未找到: {0}")]
    NotFound(String),

    #[error("已存在: {0}")]
    AlreadyExists(String),

    #[error("数据库错误: {0}")]
    DatabaseError(String),

    #[error("无效操作: {0}")]
    InvalidOperation(String),
}

/// 仓储集合
pub struct Repositories {
    pub embeds: Arc<EmbedConfigRepository>,
    pub tokens: Arc<EmbedTokenRepository>,
    pub sdk_apps: Arc<SdkAppRepository>,
    pub events: Arc<EmbedEventRepository>,
    pub white_labels: Arc<WhiteLabelRepository>,
    pub rls_contexts: Arc<RlsContextRepository>,
    pub domain_whitelists: Arc<DomainWhitelistRepository>,
    pub usage: Arc<UsageRepository>,
}

impl Repositories {
    pub fn new() -> Self {
        Self {
            embeds: Arc::new(EmbedConfigRepository::new()),
            tokens: Arc::new(EmbedTokenRepository::new()),
            sdk_apps: Arc::new(SdkAppRepository::new()),
            events: Arc::new(EmbedEventRepository::new()),
            white_labels: Arc::new(WhiteLabelRepository::new()),
            rls_contexts: Arc::new(RlsContextRepository::new()),
            domain_whitelists: Arc::new(DomainWhitelistRepository::new()),
            usage: Arc::new(UsageRepository::new()),
        }
    }
}

impl Default for Repositories {
    fn default() -> Self {
        Self::new()
    }
}

// ==================== 嵌入配置仓储 ====================

/// 嵌入配置仓储
pub struct EmbedConfigRepository {
    configs: RwLock<HashMap<String, EmbedConfig>>,
}

impl EmbedConfigRepository {
    pub fn new() -> Self {
        Self {
            configs: RwLock::new(HashMap::new()),
        }
    }

    pub async fn create(&self, config: EmbedConfig) -> Result<EmbedConfig, RepositoryError> {
        let mut configs = self.configs.write().await;
        if configs.contains_key(&config.id) {
            return Err(RepositoryError::AlreadyExists(config.id));
        }
        configs.insert(config.id.clone(), config.clone());
        Ok(config)
    }

    pub async fn get(&self, id: &str) -> Result<EmbedConfig, RepositoryError> {
        let configs = self.configs.read().await;
        configs
            .get(id)
            .cloned()
            .ok_or_else(|| RepositoryError::NotFound(id.to_string()))
    }

    pub async fn update(&self, config: EmbedConfig) -> Result<EmbedConfig, RepositoryError> {
        let mut configs = self.configs.write().await;
        if !configs.contains_key(&config.id) {
            return Err(RepositoryError::NotFound(config.id));
        }
        configs.insert(config.id.clone(), config.clone());
        Ok(config)
    }

    pub async fn delete(&self, id: &str) -> Result<(), RepositoryError> {
        let mut configs = self.configs.write().await;
        configs
            .remove(id)
            .map(|_| ())
            .ok_or_else(|| RepositoryError::NotFound(id.to_string()))
    }

    pub async fn list_by_tenant(&self, tenant_id: &str) -> Result<Vec<EmbedConfig>, RepositoryError> {
        let configs = self.configs.read().await;
        Ok(configs
            .values()
            .filter(|c| c.tenant_id == tenant_id)
            .cloned()
            .collect())
    }

    pub async fn list_by_resource(
        &self,
        resource_id: &str,
        resource_type: EmbedResourceType,
    ) -> Result<Vec<EmbedConfig>, RepositoryError> {
        let configs = self.configs.read().await;
        Ok(configs
            .values()
            .filter(|c| c.resource_id == resource_id && c.resource_type == resource_type)
            .cloned()
            .collect())
    }

    pub async fn list_active(&self, tenant_id: &str) -> Result<Vec<EmbedConfig>, RepositoryError> {
        let configs = self.configs.read().await;
        Ok(configs
            .values()
            .filter(|c| c.tenant_id == tenant_id && c.is_active)
            .cloned()
            .collect())
    }
}

impl Default for EmbedConfigRepository {
    fn default() -> Self {
        Self::new()
    }
}

// ==================== 令牌仓储 ====================

/// 嵌入令牌仓储
pub struct EmbedTokenRepository {
    tokens: RwLock<HashMap<String, EmbedToken>>,
    /// token_hash -> token_id 索引
    hash_index: RwLock<HashMap<String, String>>,
}

impl EmbedTokenRepository {
    pub fn new() -> Self {
        Self {
            tokens: RwLock::new(HashMap::new()),
            hash_index: RwLock::new(HashMap::new()),
        }
    }

    pub async fn create(&self, token: EmbedToken) -> Result<EmbedToken, RepositoryError> {
        let mut tokens = self.tokens.write().await;
        let mut hash_index = self.hash_index.write().await;

        if tokens.contains_key(&token.id) {
            return Err(RepositoryError::AlreadyExists(token.id));
        }

        hash_index.insert(token.token_hash.clone(), token.id.clone());
        tokens.insert(token.id.clone(), token.clone());
        Ok(token)
    }

    pub async fn get(&self, id: &str) -> Result<EmbedToken, RepositoryError> {
        let tokens = self.tokens.read().await;
        tokens
            .get(id)
            .cloned()
            .ok_or_else(|| RepositoryError::NotFound(id.to_string()))
    }

    pub async fn get_by_hash(&self, hash: &str) -> Result<EmbedToken, RepositoryError> {
        let hash_index = self.hash_index.read().await;
        let token_id = hash_index
            .get(hash)
            .ok_or_else(|| RepositoryError::NotFound(hash.to_string()))?;

        let tokens = self.tokens.read().await;
        tokens
            .get(token_id)
            .cloned()
            .ok_or_else(|| RepositoryError::NotFound(token_id.to_string()))
    }

    pub async fn update(&self, token: EmbedToken) -> Result<EmbedToken, RepositoryError> {
        let mut tokens = self.tokens.write().await;
        if !tokens.contains_key(&token.id) {
            return Err(RepositoryError::NotFound(token.id));
        }
        tokens.insert(token.id.clone(), token.clone());
        Ok(token)
    }

    pub async fn revoke(&self, id: &str) -> Result<(), RepositoryError> {
        let mut tokens = self.tokens.write().await;
        let token = tokens
            .get_mut(id)
            .ok_or_else(|| RepositoryError::NotFound(id.to_string()))?;
        token.is_revoked = true;
        Ok(())
    }

    pub async fn delete(&self, id: &str) -> Result<(), RepositoryError> {
        let mut tokens = self.tokens.write().await;
        let mut hash_index = self.hash_index.write().await;

        let token = tokens
            .remove(id)
            .ok_or_else(|| RepositoryError::NotFound(id.to_string()))?;
        hash_index.remove(&token.token_hash);
        Ok(())
    }

    pub async fn list_by_embed(&self, embed_config_id: &str) -> Result<Vec<EmbedToken>, RepositoryError> {
        let tokens = self.tokens.read().await;
        Ok(tokens
            .values()
            .filter(|t| t.embed_config_id == embed_config_id)
            .cloned()
            .collect())
    }

    pub async fn list_active(&self, embed_config_id: &str) -> Result<Vec<EmbedToken>, RepositoryError> {
        let tokens = self.tokens.read().await;
        let now = chrono::Utc::now();
        Ok(tokens
            .values()
            .filter(|t| {
                t.embed_config_id == embed_config_id && !t.is_revoked && t.expires_at > now
            })
            .cloned()
            .collect())
    }

    pub async fn cleanup_expired(&self) -> Result<usize, RepositoryError> {
        let mut tokens = self.tokens.write().await;
        let mut hash_index = self.hash_index.write().await;
        let now = chrono::Utc::now();

        let expired: Vec<_> = tokens
            .iter()
            .filter(|(_, t)| t.expires_at < now)
            .map(|(id, t)| (id.clone(), t.token_hash.clone()))
            .collect();

        let count = expired.len();
        for (id, hash) in expired {
            tokens.remove(&id);
            hash_index.remove(&hash);
        }

        Ok(count)
    }

    pub async fn record_usage(&self, id: &str) -> Result<(), RepositoryError> {
        let mut tokens = self.tokens.write().await;
        let token = tokens
            .get_mut(id)
            .ok_or_else(|| RepositoryError::NotFound(id.to_string()))?;
        token.use_count += 1;
        token.last_used_at = Some(chrono::Utc::now());
        Ok(())
    }
}

impl Default for EmbedTokenRepository {
    fn default() -> Self {
        Self::new()
    }
}

// ==================== SDK 应用仓储 ====================

/// SDK 应用仓储
pub struct SdkAppRepository {
    apps: RwLock<HashMap<String, SdkApp>>,
    /// app_key -> app_id 索引
    key_index: RwLock<HashMap<String, String>>,
}

impl SdkAppRepository {
    pub fn new() -> Self {
        Self {
            apps: RwLock::new(HashMap::new()),
            key_index: RwLock::new(HashMap::new()),
        }
    }

    pub async fn create(&self, app: SdkApp) -> Result<SdkApp, RepositoryError> {
        let mut apps = self.apps.write().await;
        let mut key_index = self.key_index.write().await;

        if apps.contains_key(&app.id) {
            return Err(RepositoryError::AlreadyExists(app.id));
        }
        if key_index.contains_key(&app.app_key) {
            return Err(RepositoryError::AlreadyExists(format!("app_key: {}", app.app_key)));
        }

        key_index.insert(app.app_key.clone(), app.id.clone());
        apps.insert(app.id.clone(), app.clone());
        Ok(app)
    }

    pub async fn get(&self, id: &str) -> Result<SdkApp, RepositoryError> {
        let apps = self.apps.read().await;
        apps.get(id)
            .cloned()
            .ok_or_else(|| RepositoryError::NotFound(id.to_string()))
    }

    pub async fn get_by_app_key(&self, app_key: &str) -> Result<SdkApp, RepositoryError> {
        let key_index = self.key_index.read().await;
        let app_id = key_index
            .get(app_key)
            .ok_or_else(|| RepositoryError::NotFound(app_key.to_string()))?;

        let apps = self.apps.read().await;
        apps.get(app_id)
            .cloned()
            .ok_or_else(|| RepositoryError::NotFound(app_id.to_string()))
    }

    pub async fn update(&self, app: SdkApp) -> Result<SdkApp, RepositoryError> {
        let mut apps = self.apps.write().await;
        if !apps.contains_key(&app.id) {
            return Err(RepositoryError::NotFound(app.id));
        }
        apps.insert(app.id.clone(), app.clone());
        Ok(app)
    }

    pub async fn delete(&self, id: &str) -> Result<(), RepositoryError> {
        let mut apps = self.apps.write().await;
        let mut key_index = self.key_index.write().await;

        let app = apps
            .remove(id)
            .ok_or_else(|| RepositoryError::NotFound(id.to_string()))?;
        key_index.remove(&app.app_key);
        Ok(())
    }

    pub async fn list_by_tenant(&self, tenant_id: &str) -> Result<Vec<SdkApp>, RepositoryError> {
        let apps = self.apps.read().await;
        Ok(apps
            .values()
            .filter(|a| a.tenant_id == tenant_id)
            .cloned()
            .collect())
    }

    pub async fn regenerate_secret(&self, id: &str, new_secret_hash: &str) -> Result<SdkApp, RepositoryError> {
        let mut apps = self.apps.write().await;
        let app = apps
            .get_mut(id)
            .ok_or_else(|| RepositoryError::NotFound(id.to_string()))?;
        app.app_secret_hash = new_secret_hash.to_string();
        app.updated_at = chrono::Utc::now();
        Ok(app.clone())
    }
}

impl Default for SdkAppRepository {
    fn default() -> Self {
        Self::new()
    }
}

// ==================== 事件仓储 ====================

/// 嵌入事件仓储
pub struct EmbedEventRepository {
    events: RwLock<Vec<EmbedEvent>>,
}

impl EmbedEventRepository {
    pub fn new() -> Self {
        Self {
            events: RwLock::new(Vec::new()),
        }
    }

    pub async fn record(&self, event: EmbedEvent) -> Result<(), RepositoryError> {
        let mut events = self.events.write().await;
        events.push(event);
        Ok(())
    }

    pub async fn list_by_embed(
        &self,
        embed_config_id: &str,
        limit: usize,
    ) -> Result<Vec<EmbedEvent>, RepositoryError> {
        let events = self.events.read().await;
        Ok(events
            .iter()
            .filter(|e| e.embed_config_id == embed_config_id)
            .rev()
            .take(limit)
            .cloned()
            .collect())
    }

    pub async fn list_by_token(
        &self,
        token_id: &str,
        limit: usize,
    ) -> Result<Vec<EmbedEvent>, RepositoryError> {
        let events = self.events.read().await;
        Ok(events
            .iter()
            .filter(|e| e.token_id.as_deref() == Some(token_id))
            .rev()
            .take(limit)
            .cloned()
            .collect())
    }

    pub async fn list_by_type(
        &self,
        embed_config_id: &str,
        event_type: EmbedEventType,
        limit: usize,
    ) -> Result<Vec<EmbedEvent>, RepositoryError> {
        let events = self.events.read().await;
        Ok(events
            .iter()
            .filter(|e| e.embed_config_id == embed_config_id && e.event_type == event_type)
            .rev()
            .take(limit)
            .cloned()
            .collect())
    }

    pub async fn get_stats(
        &self,
        embed_config_id: &str,
        start: chrono::DateTime<chrono::Utc>,
        end: chrono::DateTime<chrono::Utc>,
    ) -> Result<EmbedUsageStats, RepositoryError> {
        let events = self.events.read().await;
        let filtered: Vec<_> = events
            .iter()
            .filter(|e| {
                e.embed_config_id == embed_config_id
                    && e.created_at >= start
                    && e.created_at <= end
            })
            .collect();

        let total_views = filtered
            .iter()
            .filter(|e| e.event_type == EmbedEventType::LoadComplete)
            .count() as i64;

        let unique_users = filtered
            .iter()
            .filter_map(|e| e.client_info.ip_address.as_ref())
            .collect::<std::collections::HashSet<_>>()
            .len() as i64;

        let total_interactions = filtered
            .iter()
            .filter(|e| e.event_type == EmbedEventType::Interaction)
            .count() as i64;

        let error_count = filtered
            .iter()
            .filter(|e| e.event_type == EmbedEventType::LoadError)
            .count() as i64;

        let export_count = filtered
            .iter()
            .filter(|e| e.event_type == EmbedEventType::Export)
            .count() as i64;

        Ok(EmbedUsageStats {
            embed_config_id: embed_config_id.to_string(),
            period_start: start,
            period_end: end,
            total_views,
            unique_users,
            total_interactions,
            avg_load_time_ms: 0.0, // 需要从事件数据中计算
            error_count,
            export_count,
            top_filters: vec![],
            top_drill_paths: vec![],
        })
    }

    pub async fn cleanup_old(&self, before: chrono::DateTime<chrono::Utc>) -> Result<usize, RepositoryError> {
        let mut events = self.events.write().await;
        let original_len = events.len();
        events.retain(|e| e.created_at >= before);
        Ok(original_len - events.len())
    }
}

impl Default for EmbedEventRepository {
    fn default() -> Self {
        Self::new()
    }
}

// ==================== 白标仓储 ====================

/// 白标配置仓储
pub struct WhiteLabelRepository {
    configs: RwLock<HashMap<String, WhiteLabelConfig>>,
    /// domain -> config_id 索引
    domain_index: RwLock<HashMap<String, String>>,
}

impl WhiteLabelRepository {
    pub fn new() -> Self {
        Self {
            configs: RwLock::new(HashMap::new()),
            domain_index: RwLock::new(HashMap::new()),
        }
    }

    pub async fn create(&self, config: WhiteLabelConfig) -> Result<WhiteLabelConfig, RepositoryError> {
        let mut configs = self.configs.write().await;
        let mut domain_index = self.domain_index.write().await;

        if configs.contains_key(&config.id) {
            return Err(RepositoryError::AlreadyExists(config.id));
        }
        if domain_index.contains_key(&config.domain) {
            return Err(RepositoryError::AlreadyExists(format!("domain: {}", config.domain)));
        }

        domain_index.insert(config.domain.clone(), config.id.clone());
        configs.insert(config.id.clone(), config.clone());
        Ok(config)
    }

    pub async fn get(&self, id: &str) -> Result<WhiteLabelConfig, RepositoryError> {
        let configs = self.configs.read().await;
        configs
            .get(id)
            .cloned()
            .ok_or_else(|| RepositoryError::NotFound(id.to_string()))
    }

    pub async fn get_by_domain(&self, domain: &str) -> Result<WhiteLabelConfig, RepositoryError> {
        let domain_index = self.domain_index.read().await;
        let config_id = domain_index
            .get(domain)
            .ok_or_else(|| RepositoryError::NotFound(domain.to_string()))?;

        let configs = self.configs.read().await;
        configs
            .get(config_id)
            .cloned()
            .ok_or_else(|| RepositoryError::NotFound(config_id.to_string()))
    }

    pub async fn update(&self, config: WhiteLabelConfig) -> Result<WhiteLabelConfig, RepositoryError> {
        let mut configs = self.configs.write().await;
        if !configs.contains_key(&config.id) {
            return Err(RepositoryError::NotFound(config.id));
        }
        configs.insert(config.id.clone(), config.clone());
        Ok(config)
    }

    pub async fn delete(&self, id: &str) -> Result<(), RepositoryError> {
        let mut configs = self.configs.write().await;
        let mut domain_index = self.domain_index.write().await;

        let config = configs
            .remove(id)
            .ok_or_else(|| RepositoryError::NotFound(id.to_string()))?;
        domain_index.remove(&config.domain);
        Ok(())
    }

    pub async fn list_by_tenant(&self, tenant_id: &str) -> Result<Vec<WhiteLabelConfig>, RepositoryError> {
        let configs = self.configs.read().await;
        Ok(configs
            .values()
            .filter(|c| c.tenant_id == tenant_id)
            .cloned()
            .collect())
    }
}

impl Default for WhiteLabelRepository {
    fn default() -> Self {
        Self::new()
    }
}

// ==================== RLS 上下文仓储 ====================

/// RLS 上下文仓储
pub struct RlsContextRepository {
    contexts: RwLock<HashMap<String, RlsContext>>,
    /// (embed_config_id, external_user_id) -> context_id 索引
    user_index: RwLock<HashMap<(String, String), String>>,
}

impl RlsContextRepository {
    pub fn new() -> Self {
        Self {
            contexts: RwLock::new(HashMap::new()),
            user_index: RwLock::new(HashMap::new()),
        }
    }

    pub async fn create(&self, context: RlsContext) -> Result<RlsContext, RepositoryError> {
        let mut contexts = self.contexts.write().await;
        let mut user_index = self.user_index.write().await;

        if contexts.contains_key(&context.id) {
            return Err(RepositoryError::AlreadyExists(context.id));
        }

        let key = (context.embed_config_id.clone(), context.external_user_id.clone());
        user_index.insert(key, context.id.clone());
        contexts.insert(context.id.clone(), context.clone());
        Ok(context)
    }

    pub async fn get(&self, id: &str) -> Result<RlsContext, RepositoryError> {
        let contexts = self.contexts.read().await;
        contexts
            .get(id)
            .cloned()
            .ok_or_else(|| RepositoryError::NotFound(id.to_string()))
    }

    pub async fn get_by_external_user(
        &self,
        embed_config_id: &str,
        external_user_id: &str,
    ) -> Result<RlsContext, RepositoryError> {
        let user_index = self.user_index.read().await;
        let key = (embed_config_id.to_string(), external_user_id.to_string());
        let context_id = user_index
            .get(&key)
            .ok_or_else(|| RepositoryError::NotFound(external_user_id.to_string()))?;

        let contexts = self.contexts.read().await;
        contexts
            .get(context_id)
            .cloned()
            .ok_or_else(|| RepositoryError::NotFound(context_id.to_string()))
    }

    pub async fn update(&self, context: RlsContext) -> Result<RlsContext, RepositoryError> {
        let mut contexts = self.contexts.write().await;
        if !contexts.contains_key(&context.id) {
            return Err(RepositoryError::NotFound(context.id));
        }
        contexts.insert(context.id.clone(), context.clone());
        Ok(context)
    }

    pub async fn delete(&self, id: &str) -> Result<(), RepositoryError> {
        let mut contexts = self.contexts.write().await;
        let mut user_index = self.user_index.write().await;

        let context = contexts
            .remove(id)
            .ok_or_else(|| RepositoryError::NotFound(id.to_string()))?;
        let key = (context.embed_config_id, context.external_user_id);
        user_index.remove(&key);
        Ok(())
    }

    pub async fn list_by_embed(&self, embed_config_id: &str) -> Result<Vec<RlsContext>, RepositoryError> {
        let contexts = self.contexts.read().await;
        Ok(contexts
            .values()
            .filter(|c| c.embed_config_id == embed_config_id)
            .cloned()
            .collect())
    }

    pub async fn list_active(&self, embed_config_id: &str) -> Result<Vec<RlsContext>, RepositoryError> {
        let contexts = self.contexts.read().await;
        let now = chrono::Utc::now();
        Ok(contexts
            .values()
            .filter(|c| {
                c.embed_config_id == embed_config_id
                    && c.is_active
                    && c.expires_at.map(|exp| exp > now).unwrap_or(true)
            })
            .cloned()
            .collect())
    }

    pub async fn cleanup_expired(&self) -> Result<usize, RepositoryError> {
        let mut contexts = self.contexts.write().await;
        let mut user_index = self.user_index.write().await;
        let now = chrono::Utc::now();

        let expired: Vec<_> = contexts
            .iter()
            .filter(|(_, c)| c.expires_at.map(|exp| exp < now).unwrap_or(false))
            .map(|(id, c)| (id.clone(), c.embed_config_id.clone(), c.external_user_id.clone()))
            .collect();

        let count = expired.len();
        for (id, embed_id, user_id) in expired {
            contexts.remove(&id);
            user_index.remove(&(embed_id, user_id));
        }

        Ok(count)
    }
}

impl Default for RlsContextRepository {
    fn default() -> Self {
        Self::new()
    }
}

// ==================== 域名白名单仓储 ====================

/// 域名白名单仓储
pub struct DomainWhitelistRepository {
    whitelists: RwLock<HashMap<String, DomainWhitelist>>,
    /// embed_config_id -> whitelist_id 索引
    embed_index: RwLock<HashMap<String, String>>,
}

impl DomainWhitelistRepository {
    pub fn new() -> Self {
        Self {
            whitelists: RwLock::new(HashMap::new()),
            embed_index: RwLock::new(HashMap::new()),
        }
    }

    pub async fn create(&self, whitelist: DomainWhitelist) -> Result<DomainWhitelist, RepositoryError> {
        let mut whitelists = self.whitelists.write().await;
        let mut embed_index = self.embed_index.write().await;

        if whitelists.contains_key(&whitelist.id) {
            return Err(RepositoryError::AlreadyExists(whitelist.id));
        }
        if embed_index.contains_key(&whitelist.embed_config_id) {
            return Err(RepositoryError::AlreadyExists(format!(
                "embed_config_id: {}",
                whitelist.embed_config_id
            )));
        }

        embed_index.insert(whitelist.embed_config_id.clone(), whitelist.id.clone());
        whitelists.insert(whitelist.id.clone(), whitelist.clone());
        Ok(whitelist)
    }

    pub async fn get(&self, id: &str) -> Result<DomainWhitelist, RepositoryError> {
        let whitelists = self.whitelists.read().await;
        whitelists
            .get(id)
            .cloned()
            .ok_or_else(|| RepositoryError::NotFound(id.to_string()))
    }

    pub async fn get_by_embed(&self, embed_config_id: &str) -> Result<DomainWhitelist, RepositoryError> {
        let embed_index = self.embed_index.read().await;
        let whitelist_id = embed_index
            .get(embed_config_id)
            .ok_or_else(|| RepositoryError::NotFound(embed_config_id.to_string()))?;

        let whitelists = self.whitelists.read().await;
        whitelists
            .get(whitelist_id)
            .cloned()
            .ok_or_else(|| RepositoryError::NotFound(whitelist_id.to_string()))
    }

    pub async fn update(&self, whitelist: DomainWhitelist) -> Result<DomainWhitelist, RepositoryError> {
        let mut whitelists = self.whitelists.write().await;
        if !whitelists.contains_key(&whitelist.id) {
            return Err(RepositoryError::NotFound(whitelist.id));
        }
        whitelists.insert(whitelist.id.clone(), whitelist.clone());
        Ok(whitelist)
    }

    pub async fn delete(&self, id: &str) -> Result<(), RepositoryError> {
        let mut whitelists = self.whitelists.write().await;
        let mut embed_index = self.embed_index.write().await;

        let whitelist = whitelists
            .remove(id)
            .ok_or_else(|| RepositoryError::NotFound(id.to_string()))?;
        embed_index.remove(&whitelist.embed_config_id);
        Ok(())
    }
}

impl Default for DomainWhitelistRepository {
    fn default() -> Self {
        Self::new()
    }
}

// ==================== 使用计量仓储 ====================

/// 使用计量仓储
pub struct UsageRepository {
    records: RwLock<Vec<UsageRecord>>,
    quotas: RwLock<HashMap<String, UsageQuota>>,
    alerts: RwLock<HashMap<String, UsageAlert>>,
    /// (tenant_id, quota_type) -> quota_id 索引
    quota_index: RwLock<HashMap<(String, String), String>>,
}

impl UsageRepository {
    pub fn new() -> Self {
        Self {
            records: RwLock::new(Vec::new()),
            quotas: RwLock::new(HashMap::new()),
            alerts: RwLock::new(HashMap::new()),
            quota_index: RwLock::new(HashMap::new()),
        }
    }

    /// 记录使用量
    pub async fn record(&self, record: UsageRecord) -> Result<(), RepositoryError> {
        let mut records = self.records.write().await;
        records.push(record);
        Ok(())
    }

    /// 获取配额
    pub async fn get_quota(
        &self,
        tenant_id: &str,
        quota_type: QuotaType,
    ) -> Result<UsageQuota, RepositoryError> {
        let quota_index = self.quota_index.read().await;
        let key = (tenant_id.to_string(), format!("{:?}", quota_type));
        let quota_id = quota_index
            .get(&key)
            .ok_or_else(|| RepositoryError::NotFound(format!("{:?}", quota_type)))?;

        let quotas = self.quotas.read().await;
        quotas
            .get(quota_id)
            .cloned()
            .ok_or_else(|| RepositoryError::NotFound(quota_id.to_string()))
    }

    /// 创建或更新配额
    pub async fn upsert_quota(&self, quota: UsageQuota) -> Result<UsageQuota, RepositoryError> {
        let mut quotas = self.quotas.write().await;
        let mut quota_index = self.quota_index.write().await;

        let key = (quota.tenant_id.clone(), format!("{:?}", quota.quota_type));
        quota_index.insert(key, quota.id.clone());
        quotas.insert(quota.id.clone(), quota.clone());
        Ok(quota)
    }

    /// 增加使用量
    pub async fn increment_usage(
        &self,
        tenant_id: &str,
        quota_type: QuotaType,
        quantity: i64,
    ) -> Result<(), RepositoryError> {
        let quota_index = self.quota_index.read().await;
        let key = (tenant_id.to_string(), format!("{:?}", quota_type));
        let quota_id = match quota_index.get(&key) {
            Some(id) => id.clone(),
            None => return Ok(()), // 无配额限制，忽略
        };
        drop(quota_index);

        let mut quotas = self.quotas.write().await;
        if let Some(quota) = quotas.get_mut(&quota_id) {
            quota.current_usage += quantity;
        }
        Ok(())
    }

    /// 列出配额
    pub async fn list_quotas(&self, tenant_id: &str) -> Result<Vec<UsageQuota>, RepositoryError> {
        let quotas = self.quotas.read().await;
        Ok(quotas
            .values()
            .filter(|q| q.tenant_id == tenant_id)
            .cloned()
            .collect())
    }

    /// 获取使用摘要
    pub async fn get_summary(
        &self,
        tenant_id: &str,
        embed_config_id: Option<&str>,
        period: QuotaPeriod,
        start: chrono::DateTime<chrono::Utc>,
        end: chrono::DateTime<chrono::Utc>,
    ) -> Result<UsageSummary, RepositoryError> {
        let records = self.records.read().await;

        let filtered: Vec<_> = records
            .iter()
            .filter(|r| {
                r.tenant_id == tenant_id
                    && r.recorded_at >= start
                    && r.recorded_at <= end
                    && embed_config_id
                        .map(|id| r.embed_config_id.as_deref() == Some(id))
                        .unwrap_or(true)
            })
            .collect();

        // 计算 API 调用统计
        let api_calls: Vec<_> = filtered
            .iter()
            .filter(|r| r.operation == UsageOperation::ApiCall)
            .collect();

        let total_calls = api_calls.len() as i64;
        let success_count = api_calls
            .iter()
            .filter(|r| r.metadata.status_code.map(|c| c < 400).unwrap_or(true))
            .count() as i64;
        let failure_count = total_calls - success_count;

        let response_times: Vec<i64> = api_calls
            .iter()
            .filter_map(|r| r.metadata.response_time_ms)
            .collect();

        let avg_response_time_ms = if response_times.is_empty() {
            0.0
        } else {
            response_times.iter().sum::<i64>() as f64 / response_times.len() as f64
        };

        // 计算查询统计
        let queries: Vec<_> = filtered
            .iter()
            .filter(|r| r.operation == UsageOperation::DataQuery)
            .collect();

        let total_queries = queries.len() as i64;
        let total_rows_returned: i64 = queries
            .iter()
            .filter_map(|r| r.metadata.row_count)
            .sum();

        // 计算数据传输统计
        let total_bytes: i64 = filtered
            .iter()
            .filter_map(|r| r.metadata.data_size_bytes)
            .sum();

        // 计算错误统计
        let errors: Vec<_> = filtered
            .iter()
            .filter(|r| r.metadata.status_code.map(|c| c >= 400).unwrap_or(false))
            .collect();

        let total_errors = errors.len() as i64;
        let mut by_status_code: HashMap<i32, i64> = HashMap::new();
        for r in &errors {
            if let Some(code) = r.metadata.status_code {
                *by_status_code.entry(code).or_default() += 1;
            }
        }

        Ok(UsageSummary {
            tenant_id: tenant_id.to_string(),
            embed_config_id: embed_config_id.map(String::from),
            period,
            period_start: start,
            period_end: end,
            api_calls: ApiCallStats {
                total_calls,
                success_count,
                failure_count,
                avg_response_time_ms,
                p95_response_time_ms: 0.0, // 需要更复杂的计算
                p99_response_time_ms: 0.0,
                by_endpoint: HashMap::new(),
            },
            query_stats: QueryStats {
                total_queries,
                cache_hits: 0,
                cache_misses: 0,
                avg_query_time_ms: 0.0,
                total_rows_returned,
                by_dataset: HashMap::new(),
            },
            render_stats: RenderStats::default(),
            transfer_stats: TransferStats {
                inbound_bytes: 0,
                outbound_bytes: total_bytes,
                total_bytes,
            },
            error_stats: ErrorStats {
                total_errors,
                by_type: HashMap::new(),
                by_status_code,
            },
        })
    }

    /// 创建告警
    pub async fn create_alert(&self, alert: UsageAlert) -> Result<(), RepositoryError> {
        let mut alerts = self.alerts.write().await;
        alerts.insert(alert.id.clone(), alert);
        Ok(())
    }

    /// 列出告警
    pub async fn list_alerts(
        &self,
        tenant_id: &str,
        acknowledged: Option<bool>,
    ) -> Result<Vec<UsageAlert>, RepositoryError> {
        let alerts = self.alerts.read().await;
        Ok(alerts
            .values()
            .filter(|a| {
                a.tenant_id == tenant_id
                    && acknowledged
                        .map(|ack| a.acknowledged == ack)
                        .unwrap_or(true)
            })
            .cloned()
            .collect())
    }

    /// 确认告警
    pub async fn acknowledge_alert(&self, alert_id: &str) -> Result<(), RepositoryError> {
        let mut alerts = self.alerts.write().await;
        let alert = alerts
            .get_mut(alert_id)
            .ok_or_else(|| RepositoryError::NotFound(alert_id.to_string()))?;
        alert.acknowledged = true;
        Ok(())
    }

    /// 清理过期记录
    pub async fn cleanup_old_records(
        &self,
        before: chrono::DateTime<chrono::Utc>,
    ) -> Result<usize, RepositoryError> {
        let mut records = self.records.write().await;
        let original_len = records.len();
        records.retain(|r| r.recorded_at >= before);
        Ok(original_len - records.len())
    }

    /// 重置配额（新周期开始时调用）
    pub async fn reset_quota(&self, quota_id: &str) -> Result<(), RepositoryError> {
        let mut quotas = self.quotas.write().await;
        let quota = quotas
            .get_mut(quota_id)
            .ok_or_else(|| RepositoryError::NotFound(quota_id.to_string()))?;

        quota.current_usage = 0;
        // 更新周期时间
        let duration = match quota.period {
            QuotaPeriod::Hourly => chrono::Duration::hours(1),
            QuotaPeriod::Daily => chrono::Duration::days(1),
            QuotaPeriod::Weekly => chrono::Duration::weeks(1),
            QuotaPeriod::Monthly => chrono::Duration::days(30),
            QuotaPeriod::Yearly => chrono::Duration::days(365),
            QuotaPeriod::Unlimited => chrono::Duration::days(36500), // 100 年
        };
        quota.period_start = chrono::Utc::now();
        quota.period_end = quota.period_start + duration;

        Ok(())
    }
}

impl Default for UsageRepository {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_embed_config_repository() {
        let repo = EmbedConfigRepository::new();

        let config = EmbedConfig {
            id: "embed-1".to_string(),
            tenant_id: "tenant-1".to_string(),
            name: "Test".to_string(),
            description: None,
            resource_id: "dashboard-1".to_string(),
            resource_type: EmbedResourceType::Dashboard,
            embed_type: EmbedType::Iframe,
            settings: EmbedSettings::default(),
            security: EmbedSecurity::default(),
            customization: EmbedCustomization::default(),
            is_active: true,
            created_by: "user-1".to_string(),
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };

        // Create
        let created = repo.create(config.clone()).await.unwrap();
        assert_eq!(created.id, "embed-1");

        // Get
        let fetched = repo.get("embed-1").await.unwrap();
        assert_eq!(fetched.name, "Test");

        // List
        let list = repo.list_by_tenant("tenant-1").await.unwrap();
        assert_eq!(list.len(), 1);

        // Delete
        repo.delete("embed-1").await.unwrap();
        assert!(repo.get("embed-1").await.is_err());
    }

    #[tokio::test]
    async fn test_token_repository() {
        let repo = EmbedTokenRepository::new();

        let token = EmbedToken {
            id: "token-1".to_string(),
            embed_config_id: "embed-1".to_string(),
            token_hash: "hash123".to_string(),
            token_type: TokenType::Session,
            claims: TokenClaims {
                sub: "user-1".to_string(),
                iss: "test".to_string(),
                aud: "embed".to_string(),
                iat: 1000,
                exp: 9999999999,
                jti: "token-1".to_string(),
                embed_id: "embed-1".to_string(),
                resource_id: "dashboard-1".to_string(),
                resource_type: EmbedResourceType::Dashboard,
                permissions: vec![EmbedPermission::View],
                filters: HashMap::new(),
                custom_claims: HashMap::new(),
            },
            is_revoked: false,
            created_at: chrono::Utc::now(),
            expires_at: chrono::Utc::now() + chrono::Duration::hours(1),
            last_used_at: None,
            use_count: 0,
        };

        repo.create(token).await.unwrap();

        // Get by hash
        let fetched = repo.get_by_hash("hash123").await.unwrap();
        assert_eq!(fetched.id, "token-1");

        // Record usage
        repo.record_usage("token-1").await.unwrap();
        let updated = repo.get("token-1").await.unwrap();
        assert_eq!(updated.use_count, 1);

        // Revoke
        repo.revoke("token-1").await.unwrap();
        let revoked = repo.get("token-1").await.unwrap();
        assert!(revoked.is_revoked);
    }
}
