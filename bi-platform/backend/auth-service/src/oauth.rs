//! OAuth2/OIDC 集成模块
//!
//! 提供与第三方身份提供商（Google、GitHub、Azure AD 等）的 OAuth2/OIDC 集成。

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use thiserror::Error;

/// OAuth 错误
#[derive(Debug, Error)]
pub enum OAuthError {
    #[error("配置无效: {0}")]
    InvalidConfig(String),

    #[error("授权失败: {0}")]
    AuthorizationFailed(String),

    #[error("Token 交换失败: {0}")]
    TokenExchangeFailed(String),

    #[error("获取用户信息失败: {0}")]
    UserInfoFailed(String),

    #[error("状态验证失败")]
    InvalidState,

    #[error("Provider 不支持: {0}")]
    UnsupportedProvider(String),

    #[error("网络错误: {0}")]
    NetworkError(String),
}

/// OAuth 提供商类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OAuthProvider {
    Google,
    GitHub,
    Microsoft,
    Azure,
    Okta,
    Auth0,
    Custom,
}

impl std::fmt::Display for OAuthProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OAuthProvider::Google => write!(f, "google"),
            OAuthProvider::GitHub => write!(f, "github"),
            OAuthProvider::Microsoft => write!(f, "microsoft"),
            OAuthProvider::Azure => write!(f, "azure"),
            OAuthProvider::Okta => write!(f, "okta"),
            OAuthProvider::Auth0 => write!(f, "auth0"),
            OAuthProvider::Custom => write!(f, "custom"),
        }
    }
}

/// OAuth 提供商配置
#[derive(Debug, Clone, Deserialize)]
pub struct OAuthProviderConfig {
    pub provider: OAuthProvider,
    pub client_id: String,
    pub client_secret: String,
    /// 授权端点（对于标准提供商可以省略）
    pub authorization_url: Option<String>,
    /// Token 端点
    pub token_url: Option<String>,
    /// 用户信息端点
    pub userinfo_url: Option<String>,
    /// OIDC 发现 URL（用于自动配置）
    pub issuer_url: Option<String>,
    /// 请求的权限范围
    #[serde(default)]
    pub scopes: Vec<String>,
    /// 额外参数
    #[serde(default)]
    pub extra_params: HashMap<String, String>,
}

impl OAuthProviderConfig {
    /// 获取授权 URL
    pub fn get_authorization_url(&self) -> String {
        if let Some(url) = &self.authorization_url {
            return url.clone();
        }

        match self.provider {
            OAuthProvider::Google => "https://accounts.google.com/o/oauth2/v2/auth".to_string(),
            OAuthProvider::GitHub => "https://github.com/login/oauth/authorize".to_string(),
            OAuthProvider::Microsoft => "https://login.microsoftonline.com/common/oauth2/v2.0/authorize".to_string(),
            OAuthProvider::Azure => "https://login.microsoftonline.com/common/oauth2/v2.0/authorize".to_string(),
            _ => self.authorization_url.clone().unwrap_or_default(),
        }
    }

    /// 获取 Token URL
    pub fn get_token_url(&self) -> String {
        if let Some(url) = &self.token_url {
            return url.clone();
        }

        match self.provider {
            OAuthProvider::Google => "https://oauth2.googleapis.com/token".to_string(),
            OAuthProvider::GitHub => "https://github.com/login/oauth/access_token".to_string(),
            OAuthProvider::Microsoft => "https://login.microsoftonline.com/common/oauth2/v2.0/token".to_string(),
            OAuthProvider::Azure => "https://login.microsoftonline.com/common/oauth2/v2.0/token".to_string(),
            _ => self.token_url.clone().unwrap_or_default(),
        }
    }

    /// 获取用户信息 URL
    pub fn get_userinfo_url(&self) -> String {
        if let Some(url) = &self.userinfo_url {
            return url.clone();
        }

        match self.provider {
            OAuthProvider::Google => "https://www.googleapis.com/oauth2/v3/userinfo".to_string(),
            OAuthProvider::GitHub => "https://api.github.com/user".to_string(),
            OAuthProvider::Microsoft | OAuthProvider::Azure => "https://graph.microsoft.com/v1.0/me".to_string(),
            _ => self.userinfo_url.clone().unwrap_or_default(),
        }
    }

    /// 获取默认 scopes
    pub fn get_scopes(&self) -> Vec<String> {
        if !self.scopes.is_empty() {
            return self.scopes.clone();
        }

        match self.provider {
            OAuthProvider::Google => vec![
                "openid".to_string(),
                "email".to_string(),
                "profile".to_string(),
            ],
            OAuthProvider::GitHub => vec![
                "user:email".to_string(),
                "read:user".to_string(),
            ],
            OAuthProvider::Microsoft | OAuthProvider::Azure => vec![
                "openid".to_string(),
                "email".to_string(),
                "profile".to_string(),
                "User.Read".to_string(),
            ],
            OAuthProvider::Okta | OAuthProvider::Auth0 => vec![
                "openid".to_string(),
                "email".to_string(),
                "profile".to_string(),
            ],
            OAuthProvider::Custom => vec!["openid".to_string()],
        }
    }
}

/// OAuth 用户信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuthUserInfo {
    /// 提供商
    pub provider: OAuthProvider,
    /// 提供商用户 ID
    pub provider_user_id: String,
    /// 邮箱
    pub email: Option<String>,
    /// 邮箱是否已验证
    pub email_verified: Option<bool>,
    /// 显示名称
    pub name: Option<String>,
    /// 头像 URL
    pub picture: Option<String>,
    /// 原始数据
    pub raw: serde_json::Value,
}

/// OAuth Token 响应
#[derive(Debug, Clone, Deserialize)]
pub struct OAuthTokenResponse {
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: Option<String>,
    #[serde(default)]
    pub token_type: String,
    #[serde(default)]
    pub expires_in: Option<i64>,
    #[serde(default)]
    pub id_token: Option<String>,
    #[serde(default)]
    pub scope: Option<String>,
}

/// OAuth 客户端 Trait
#[async_trait]
pub trait OAuthClient: Send + Sync {
    /// 生成授权 URL
    fn get_authorization_url(&self, redirect_uri: &str, state: &str) -> String;

    /// 用授权码交换 Token
    async fn exchange_code(
        &self,
        code: &str,
        redirect_uri: &str,
    ) -> Result<OAuthTokenResponse, OAuthError>;

    /// 获取用户信息
    async fn get_user_info(&self, access_token: &str) -> Result<OAuthUserInfo, OAuthError>;

    /// 获取提供商类型
    fn provider(&self) -> OAuthProvider;
}

// ============================================================================
// Google OAuth 客户端
// ============================================================================

/// Google OAuth 客户端
pub struct GoogleOAuthClient {
    config: OAuthProviderConfig,
    http_client: reqwest::Client,
}

impl GoogleOAuthClient {
    pub fn new(config: OAuthProviderConfig) -> Self {
        Self {
            config,
            http_client: reqwest::Client::new(),
        }
    }
}

#[async_trait]
impl OAuthClient for GoogleOAuthClient {
    fn get_authorization_url(&self, redirect_uri: &str, state: &str) -> String {
        let scopes = self.config.get_scopes().join(" ");

        format!(
            "{}?client_id={}&redirect_uri={}&response_type=code&scope={}&state={}&access_type=offline&prompt=consent",
            self.config.get_authorization_url(),
            urlencoding::encode(&self.config.client_id),
            urlencoding::encode(redirect_uri),
            urlencoding::encode(&scopes),
            urlencoding::encode(state)
        )
    }

    async fn exchange_code(
        &self,
        code: &str,
        redirect_uri: &str,
    ) -> Result<OAuthTokenResponse, OAuthError> {
        let response = self
            .http_client
            .post(&self.config.get_token_url())
            .form(&[
                ("client_id", &self.config.client_id),
                ("client_secret", &self.config.client_secret),
                ("code", &code.to_string()),
                ("redirect_uri", &redirect_uri.to_string()),
                ("grant_type", &"authorization_code".to_string()),
            ])
            .send()
            .await
            .map_err(|e| OAuthError::NetworkError(e.to_string()))?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(OAuthError::TokenExchangeFailed(error_text));
        }

        response
            .json::<OAuthTokenResponse>()
            .await
            .map_err(|e| OAuthError::TokenExchangeFailed(e.to_string()))
    }

    async fn get_user_info(&self, access_token: &str) -> Result<OAuthUserInfo, OAuthError> {
        let response = self
            .http_client
            .get(&self.config.get_userinfo_url())
            .header("Authorization", format!("Bearer {}", access_token))
            .send()
            .await
            .map_err(|e| OAuthError::NetworkError(e.to_string()))?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(OAuthError::UserInfoFailed(error_text));
        }

        let raw: serde_json::Value = response
            .json()
            .await
            .map_err(|e| OAuthError::UserInfoFailed(e.to_string()))?;

        Ok(OAuthUserInfo {
            provider: OAuthProvider::Google,
            provider_user_id: raw["sub"].as_str().unwrap_or("").to_string(),
            email: raw["email"].as_str().map(String::from),
            email_verified: raw["email_verified"].as_bool(),
            name: raw["name"].as_str().map(String::from),
            picture: raw["picture"].as_str().map(String::from),
            raw,
        })
    }

    fn provider(&self) -> OAuthProvider {
        OAuthProvider::Google
    }
}

// ============================================================================
// GitHub OAuth 客户端
// ============================================================================

/// GitHub OAuth 客户端
pub struct GitHubOAuthClient {
    config: OAuthProviderConfig,
    http_client: reqwest::Client,
}

impl GitHubOAuthClient {
    pub fn new(config: OAuthProviderConfig) -> Self {
        Self {
            config,
            http_client: reqwest::Client::new(),
        }
    }
}

#[async_trait]
impl OAuthClient for GitHubOAuthClient {
    fn get_authorization_url(&self, redirect_uri: &str, state: &str) -> String {
        let scopes = self.config.get_scopes().join(" ");

        format!(
            "{}?client_id={}&redirect_uri={}&scope={}&state={}",
            self.config.get_authorization_url(),
            urlencoding::encode(&self.config.client_id),
            urlencoding::encode(redirect_uri),
            urlencoding::encode(&scopes),
            urlencoding::encode(state)
        )
    }

    async fn exchange_code(
        &self,
        code: &str,
        redirect_uri: &str,
    ) -> Result<OAuthTokenResponse, OAuthError> {
        let response = self
            .http_client
            .post(&self.config.get_token_url())
            .header("Accept", "application/json")
            .form(&[
                ("client_id", &self.config.client_id),
                ("client_secret", &self.config.client_secret),
                ("code", &code.to_string()),
                ("redirect_uri", &redirect_uri.to_string()),
            ])
            .send()
            .await
            .map_err(|e| OAuthError::NetworkError(e.to_string()))?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(OAuthError::TokenExchangeFailed(error_text));
        }

        response
            .json::<OAuthTokenResponse>()
            .await
            .map_err(|e| OAuthError::TokenExchangeFailed(e.to_string()))
    }

    async fn get_user_info(&self, access_token: &str) -> Result<OAuthUserInfo, OAuthError> {
        // 获取用户基本信息
        let response = self
            .http_client
            .get(&self.config.get_userinfo_url())
            .header("Authorization", format!("Bearer {}", access_token))
            .header("User-Agent", "InsightFlow-BI")
            .send()
            .await
            .map_err(|e| OAuthError::NetworkError(e.to_string()))?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(OAuthError::UserInfoFailed(error_text));
        }

        let raw: serde_json::Value = response
            .json()
            .await
            .map_err(|e| OAuthError::UserInfoFailed(e.to_string()))?;

        // GitHub 的 email 可能需要单独获取
        let mut email = raw["email"].as_str().map(String::from);

        if email.is_none() {
            // 获取邮箱列表
            if let Ok(emails) = self.get_user_emails(access_token).await {
                // 找到主邮箱或第一个已验证的邮箱
                email = emails
                    .iter()
                    .find(|e| e.primary)
                    .or_else(|| emails.iter().find(|e| e.verified))
                    .map(|e| e.email.clone());
            }
        }

        Ok(OAuthUserInfo {
            provider: OAuthProvider::GitHub,
            provider_user_id: raw["id"].to_string(),
            email,
            email_verified: Some(true), // GitHub 邮箱都是已验证的
            name: raw["name"].as_str().or(raw["login"].as_str()).map(String::from),
            picture: raw["avatar_url"].as_str().map(String::from),
            raw,
        })
    }

    fn provider(&self) -> OAuthProvider {
        OAuthProvider::GitHub
    }
}

/// GitHub 邮箱信息
#[derive(Debug, Deserialize)]
struct GitHubEmail {
    email: String,
    primary: bool,
    verified: bool,
}

impl GitHubOAuthClient {
    async fn get_user_emails(&self, access_token: &str) -> Result<Vec<GitHubEmail>, OAuthError> {
        let response = self
            .http_client
            .get("https://api.github.com/user/emails")
            .header("Authorization", format!("Bearer {}", access_token))
            .header("User-Agent", "InsightFlow-BI")
            .send()
            .await
            .map_err(|e| OAuthError::NetworkError(e.to_string()))?;

        if !response.status().is_success() {
            return Err(OAuthError::UserInfoFailed("Failed to get emails".to_string()));
        }

        response
            .json::<Vec<GitHubEmail>>()
            .await
            .map_err(|e| OAuthError::UserInfoFailed(e.to_string()))
    }
}

// ============================================================================
// Microsoft/Azure AD OAuth 客户端
// ============================================================================

/// Microsoft OAuth 客户端（支持 Microsoft 个人账户和 Azure AD）
pub struct MicrosoftOAuthClient {
    config: OAuthProviderConfig,
    http_client: reqwest::Client,
    /// Azure AD 租户 ID（对于多租户应用使用 "common"）
    tenant_id: String,
}

impl MicrosoftOAuthClient {
    pub fn new(config: OAuthProviderConfig, tenant_id: Option<String>) -> Self {
        Self {
            config,
            http_client: reqwest::Client::new(),
            tenant_id: tenant_id.unwrap_or_else(|| "common".to_string()),
        }
    }

    fn get_base_url(&self) -> String {
        format!("https://login.microsoftonline.com/{}/oauth2/v2.0", self.tenant_id)
    }
}

#[async_trait]
impl OAuthClient for MicrosoftOAuthClient {
    fn get_authorization_url(&self, redirect_uri: &str, state: &str) -> String {
        let scopes = self.config.get_scopes().join(" ");

        format!(
            "{}/authorize?client_id={}&redirect_uri={}&response_type=code&scope={}&state={}&response_mode=query",
            self.get_base_url(),
            urlencoding::encode(&self.config.client_id),
            urlencoding::encode(redirect_uri),
            urlencoding::encode(&scopes),
            urlencoding::encode(state)
        )
    }

    async fn exchange_code(
        &self,
        code: &str,
        redirect_uri: &str,
    ) -> Result<OAuthTokenResponse, OAuthError> {
        let response = self
            .http_client
            .post(format!("{}/token", self.get_base_url()))
            .form(&[
                ("client_id", &self.config.client_id),
                ("client_secret", &self.config.client_secret),
                ("code", &code.to_string()),
                ("redirect_uri", &redirect_uri.to_string()),
                ("grant_type", &"authorization_code".to_string()),
                ("scope", &self.config.get_scopes().join(" ")),
            ])
            .send()
            .await
            .map_err(|e| OAuthError::NetworkError(e.to_string()))?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(OAuthError::TokenExchangeFailed(error_text));
        }

        response
            .json::<OAuthTokenResponse>()
            .await
            .map_err(|e| OAuthError::TokenExchangeFailed(e.to_string()))
    }

    async fn get_user_info(&self, access_token: &str) -> Result<OAuthUserInfo, OAuthError> {
        let response = self
            .http_client
            .get("https://graph.microsoft.com/v1.0/me")
            .header("Authorization", format!("Bearer {}", access_token))
            .send()
            .await
            .map_err(|e| OAuthError::NetworkError(e.to_string()))?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(OAuthError::UserInfoFailed(error_text));
        }

        let raw: serde_json::Value = response
            .json()
            .await
            .map_err(|e| OAuthError::UserInfoFailed(e.to_string()))?;

        // 获取头像（如果有）
        let picture = self.get_user_photo(access_token).await.ok();

        Ok(OAuthUserInfo {
            provider: self.config.provider,
            provider_user_id: raw["id"].as_str().unwrap_or("").to_string(),
            email: raw["mail"]
                .as_str()
                .or(raw["userPrincipalName"].as_str())
                .map(String::from),
            email_verified: Some(true), // Microsoft 账户邮箱都是已验证的
            name: raw["displayName"].as_str().map(String::from),
            picture,
            raw,
        })
    }

    fn provider(&self) -> OAuthProvider {
        self.config.provider
    }
}

impl MicrosoftOAuthClient {
    async fn get_user_photo(&self, access_token: &str) -> Result<String, OAuthError> {
        // Microsoft Graph API 返回二进制图片，需要转换为 data URI
        // 为简化实现，这里返回默认头像 URL
        Ok("https://graph.microsoft.com/v1.0/me/photo/$value".to_string())
    }
}

// ============================================================================
// OAuth 服务
// ============================================================================

/// OAuth 服务配置
#[derive(Debug, Clone, Deserialize)]
pub struct OAuthConfig {
    pub providers: Vec<OAuthProviderConfig>,
    pub state_secret: String,
    pub redirect_base_url: String,
}

/// OAuth 服务
pub struct OAuthService {
    clients: HashMap<OAuthProvider, Box<dyn OAuthClient>>,
    config: OAuthConfig,
    http_client: reqwest::Client,
}

impl OAuthService {
    pub fn new(config: OAuthConfig) -> Self {
        let mut clients: HashMap<OAuthProvider, Box<dyn OAuthClient>> = HashMap::new();

        for provider_config in &config.providers {
            let client: Box<dyn OAuthClient> = match provider_config.provider {
                OAuthProvider::Google => {
                    Box::new(GoogleOAuthClient::new(provider_config.clone()))
                }
                OAuthProvider::GitHub => {
                    Box::new(GitHubOAuthClient::new(provider_config.clone()))
                }
                OAuthProvider::Microsoft | OAuthProvider::Azure => {
                    Box::new(MicrosoftOAuthClient::new(provider_config.clone(), None))
                }
                _ => continue, // 跳过不支持的提供商
            };

            clients.insert(provider_config.provider, client);
        }

        Self {
            clients,
            config,
            http_client: reqwest::Client::new(),
        }
    }

    /// 获取支持的提供商列表
    pub fn supported_providers(&self) -> Vec<OAuthProvider> {
        self.clients.keys().copied().collect()
    }

    /// 生成授权 URL
    pub fn get_authorization_url(
        &self,
        provider: OAuthProvider,
        state: &str,
    ) -> Result<String, OAuthError> {
        let client = self
            .clients
            .get(&provider)
            .ok_or_else(|| OAuthError::UnsupportedProvider(provider.to_string()))?;

        let redirect_uri = format!("{}/auth/oauth/{}/callback", self.config.redirect_base_url, provider);
        Ok(client.get_authorization_url(&redirect_uri, state))
    }

    /// 处理 OAuth 回调
    pub async fn handle_callback(
        &self,
        provider: OAuthProvider,
        code: &str,
        _state: &str,
    ) -> Result<OAuthUserInfo, OAuthError> {
        let client = self
            .clients
            .get(&provider)
            .ok_or_else(|| OAuthError::UnsupportedProvider(provider.to_string()))?;

        let redirect_uri = format!("{}/auth/oauth/{}/callback", self.config.redirect_base_url, provider);

        // 交换授权码
        let tokens = client.exchange_code(code, &redirect_uri).await?;

        // 获取用户信息
        client.get_user_info(&tokens.access_token).await
    }

    /// 生成安全的 state 参数
    pub fn generate_state(&self) -> String {
        use sha2::{Sha256, Digest};

        let timestamp = chrono::Utc::now().timestamp().to_string();
        let random = uuid::Uuid::new_v4().to_string();

        let mut hasher = Sha256::new();
        hasher.update(&self.config.state_secret);
        hasher.update(&timestamp);
        hasher.update(&random);

        let result = hasher.finalize();
        base64::Engine::encode(&base64::engine::general_purpose::URL_SAFE_NO_PAD, result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_google_authorization_url() {
        let config = OAuthProviderConfig {
            provider: OAuthProvider::Google,
            client_id: "test-client-id".to_string(),
            client_secret: "test-secret".to_string(),
            authorization_url: None,
            token_url: None,
            userinfo_url: None,
            issuer_url: None,
            scopes: vec![],
            extra_params: HashMap::new(),
        };

        let client = GoogleOAuthClient::new(config);
        let url = client.get_authorization_url("http://localhost/callback", "test-state");

        assert!(url.contains("accounts.google.com"));
        assert!(url.contains("client_id=test-client-id"));
        assert!(url.contains("state=test-state"));
    }

    #[test]
    fn test_github_authorization_url() {
        let config = OAuthProviderConfig {
            provider: OAuthProvider::GitHub,
            client_id: "test-client-id".to_string(),
            client_secret: "test-secret".to_string(),
            authorization_url: None,
            token_url: None,
            userinfo_url: None,
            issuer_url: None,
            scopes: vec![],
            extra_params: HashMap::new(),
        };

        let client = GitHubOAuthClient::new(config);
        let url = client.get_authorization_url("http://localhost/callback", "test-state");

        assert!(url.contains("github.com/login/oauth/authorize"));
        assert!(url.contains("client_id=test-client-id"));
    }

    #[test]
    fn test_provider_default_scopes() {
        let google_config = OAuthProviderConfig {
            provider: OAuthProvider::Google,
            client_id: "".to_string(),
            client_secret: "".to_string(),
            authorization_url: None,
            token_url: None,
            userinfo_url: None,
            issuer_url: None,
            scopes: vec![],
            extra_params: HashMap::new(),
        };

        let scopes = google_config.get_scopes();
        assert!(scopes.contains(&"openid".to_string()));
        assert!(scopes.contains(&"email".to_string()));
    }
}
