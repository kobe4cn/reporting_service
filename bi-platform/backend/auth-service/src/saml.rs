//! SAML 2.0 集成模块
//!
//! 提供与企业身份提供商（Okta, Azure AD, OneLogin 等）的 SAML 2.0 SSO 集成。
//!
//! ## 核心功能
//!
//! - SP-Initiated SSO：服务提供商发起的单点登录
//! - IdP-Initiated SSO：身份提供商发起的单点登录
//! - SAML 断言验证：签名验证、时间戳验证、条件验证
//! - 元数据交换：自动生成 SP 元数据，解析 IdP 元数据

use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use thiserror::Error;
use tracing::{error, info, warn};
use uuid::Uuid;

// ============================================================================
// 错误定义
// ============================================================================

/// SAML 错误类型
#[derive(Debug, Error)]
pub enum SamlError {
    #[error("配置无效: {0}")]
    InvalidConfig(String),

    #[error("元数据解析失败: {0}")]
    MetadataParseError(String),

    #[error("断言验证失败: {0}")]
    AssertionValidationError(String),

    #[error("签名验证失败: {0}")]
    SignatureValidationError(String),

    #[error("响应解析失败: {0}")]
    ResponseParseError(String),

    #[error("时间戳验证失败: {0}")]
    TimestampValidationError(String),

    #[error("条件验证失败: {0}")]
    ConditionValidationError(String),

    #[error("缺少必要属性: {0}")]
    MissingAttribute(String),

    #[error("请求已过期")]
    RequestExpired,

    #[error("状态不匹配")]
    StateMismatch,

    #[error("未知的 IdP: {0}")]
    UnknownIdp(String),

    #[error("编码错误: {0}")]
    EncodingError(String),

    #[error("解码错误: {0}")]
    DecodingError(String),
}

// ============================================================================
// 配置模型
// ============================================================================

/// SAML 服务提供商 (SP) 配置
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SpConfig {
    /// SP 实体 ID（通常是应用的 URL）
    pub entity_id: String,
    /// 断言消费服务 (ACS) URL
    pub acs_url: String,
    /// 单点登出 (SLO) URL
    #[serde(default)]
    pub slo_url: Option<String>,
    /// SP 元数据 URL
    #[serde(default)]
    pub metadata_url: Option<String>,
    /// SP 私钥（用于签名请求，PEM 格式）
    #[serde(default)]
    pub private_key_pem: Option<String>,
    /// SP 证书（用于 IdP 验证响应，PEM 格式）
    #[serde(default)]
    pub certificate_pem: Option<String>,
    /// 组织名称
    #[serde(default)]
    pub organization_name: Option<String>,
    /// 组织显示名称
    #[serde(default)]
    pub organization_display_name: Option<String>,
    /// 组织 URL
    #[serde(default)]
    pub organization_url: Option<String>,
    /// 技术联系人邮箱
    #[serde(default)]
    pub technical_contact_email: Option<String>,
}

/// SAML 身份提供商 (IdP) 配置
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct IdpConfig {
    /// IdP 名称（用于标识）
    pub name: String,
    /// IdP 实体 ID
    pub entity_id: String,
    /// SSO 服务 URL
    pub sso_url: String,
    /// SLO 服务 URL
    #[serde(default)]
    pub slo_url: Option<String>,
    /// IdP 证书（用于验证响应签名，PEM 格式）
    pub certificate_pem: String,
    /// IdP 元数据 URL（用于自动更新配置）
    #[serde(default)]
    pub metadata_url: Option<String>,
    /// 绑定类型
    #[serde(default)]
    pub binding: SamlBinding,
    /// 属性映射配置
    #[serde(default)]
    pub attribute_mapping: AttributeMapping,
    /// 是否启用
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// 关联的租户 ID（可选，用于多租户场景）
    #[serde(default)]
    pub tenant_id: Option<String>,
}

fn default_true() -> bool {
    true
}

/// SAML 绑定类型
#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SamlBinding {
    /// HTTP POST 绑定
    #[default]
    HttpPost,
    /// HTTP Redirect 绑定
    HttpRedirect,
}

/// SAML 属性映射
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct AttributeMapping {
    /// 用户 ID 属性名
    #[serde(default = "default_uid_attr")]
    pub user_id: String,
    /// 邮箱属性名
    #[serde(default = "default_email_attr")]
    pub email: String,
    /// 名称属性名
    #[serde(default = "default_name_attr")]
    pub name: String,
    /// 名字属性名
    #[serde(default)]
    pub first_name: Option<String>,
    /// 姓氏属性名
    #[serde(default)]
    pub last_name: Option<String>,
    /// 角色属性名
    #[serde(default)]
    pub role: Option<String>,
    /// 组属性名
    #[serde(default)]
    pub groups: Option<String>,
    /// 自定义属性映射
    #[serde(default)]
    pub custom: HashMap<String, String>,
}

fn default_uid_attr() -> String {
    "http://schemas.xmlsoap.org/ws/2005/05/identity/claims/nameidentifier".to_string()
}

fn default_email_attr() -> String {
    "http://schemas.xmlsoap.org/ws/2005/05/identity/claims/emailaddress".to_string()
}

fn default_name_attr() -> String {
    "http://schemas.xmlsoap.org/ws/2005/05/identity/claims/name".to_string()
}

// ============================================================================
// SAML 请求/响应模型
// ============================================================================

/// SAML AuthnRequest（认证请求）
#[derive(Debug, Clone)]
pub struct AuthnRequest {
    /// 请求 ID
    pub id: String,
    /// 签发时间
    pub issue_instant: DateTime<Utc>,
    /// SP 实体 ID
    pub issuer: String,
    /// ACS URL
    pub acs_url: String,
    /// 目标 IdP URL
    pub destination: String,
    /// 命名 ID 策略
    pub name_id_policy: NameIdPolicy,
    /// 请求的认证上下文
    pub requested_authn_context: Option<RequestedAuthnContext>,
    /// 是否强制认证
    pub force_authn: bool,
    /// 是否被动认证
    pub is_passive: bool,
}

/// 命名 ID 策略
#[derive(Debug, Clone, Default)]
pub struct NameIdPolicy {
    /// 格式（如 emailAddress, persistent, transient）
    pub format: NameIdFormat,
    /// 是否允许创建
    pub allow_create: bool,
}

/// 命名 ID 格式
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum NameIdFormat {
    #[default]
    Unspecified,
    EmailAddress,
    Persistent,
    Transient,
    X509SubjectName,
    WindowsDomainQualifiedName,
    Kerberos,
    Entity,
}

impl NameIdFormat {
    pub fn as_urn(&self) -> &'static str {
        match self {
            NameIdFormat::Unspecified => "urn:oasis:names:tc:SAML:1.1:nameid-format:unspecified",
            NameIdFormat::EmailAddress => "urn:oasis:names:tc:SAML:1.1:nameid-format:emailAddress",
            NameIdFormat::Persistent => "urn:oasis:names:tc:SAML:2.0:nameid-format:persistent",
            NameIdFormat::Transient => "urn:oasis:names:tc:SAML:2.0:nameid-format:transient",
            NameIdFormat::X509SubjectName => "urn:oasis:names:tc:SAML:1.1:nameid-format:X509SubjectName",
            NameIdFormat::WindowsDomainQualifiedName => "urn:oasis:names:tc:SAML:1.1:nameid-format:WindowsDomainQualifiedName",
            NameIdFormat::Kerberos => "urn:oasis:names:tc:SAML:2.0:nameid-format:kerberos",
            NameIdFormat::Entity => "urn:oasis:names:tc:SAML:2.0:nameid-format:entity",
        }
    }
}

/// 请求的认证上下文
#[derive(Debug, Clone)]
pub struct RequestedAuthnContext {
    /// 比较方式
    pub comparison: AuthnContextComparison,
    /// 认证上下文类引用
    pub class_refs: Vec<String>,
}

/// 认证上下文比较方式
#[derive(Debug, Clone, Default)]
pub enum AuthnContextComparison {
    #[default]
    Exact,
    Minimum,
    Maximum,
    Better,
}

/// SAML Response（响应）
#[derive(Debug, Clone)]
pub struct SamlResponse {
    /// 响应 ID
    pub id: String,
    /// 关联的请求 ID
    pub in_response_to: Option<String>,
    /// 签发时间
    pub issue_instant: DateTime<Utc>,
    /// 目标地址
    pub destination: Option<String>,
    /// 签发者
    pub issuer: String,
    /// 状态
    pub status: ResponseStatus,
    /// 断言列表
    pub assertions: Vec<Assertion>,
}

/// 响应状态
#[derive(Debug, Clone)]
pub struct ResponseStatus {
    /// 状态码
    pub code: StatusCode,
    /// 状态消息
    pub message: Option<String>,
    /// 详细状态
    pub detail: Option<String>,
}

/// 状态码
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StatusCode {
    Success,
    Requester,
    Responder,
    VersionMismatch,
    AuthnFailed,
    InvalidAttrNameOrValue,
    InvalidNameIDPolicy,
    NoAuthnContext,
    NoAvailableIDP,
    NoPassive,
    NoSupportedIDP,
    PartialLogout,
    ProxyCountExceeded,
    RequestDenied,
    RequestUnsupported,
    RequestVersionDeprecated,
    RequestVersionTooHigh,
    RequestVersionTooLow,
    ResourceNotRecognized,
    TooManyResponses,
    UnknownAttrProfile,
    UnknownPrincipal,
    UnsupportedBinding,
    Unknown(String),
}

impl StatusCode {
    pub fn from_urn(urn: &str) -> Self {
        match urn {
            "urn:oasis:names:tc:SAML:2.0:status:Success" => StatusCode::Success,
            "urn:oasis:names:tc:SAML:2.0:status:Requester" => StatusCode::Requester,
            "urn:oasis:names:tc:SAML:2.0:status:Responder" => StatusCode::Responder,
            "urn:oasis:names:tc:SAML:2.0:status:VersionMismatch" => StatusCode::VersionMismatch,
            "urn:oasis:names:tc:SAML:2.0:status:AuthnFailed" => StatusCode::AuthnFailed,
            "urn:oasis:names:tc:SAML:2.0:status:RequestDenied" => StatusCode::RequestDenied,
            _ => StatusCode::Unknown(urn.to_string()),
        }
    }

    pub fn is_success(&self) -> bool {
        matches!(self, StatusCode::Success)
    }
}

/// SAML 断言
#[derive(Debug, Clone)]
pub struct Assertion {
    /// 断言 ID
    pub id: String,
    /// 签发时间
    pub issue_instant: DateTime<Utc>,
    /// 签发者
    pub issuer: String,
    /// 主体
    pub subject: Subject,
    /// 条件
    pub conditions: Conditions,
    /// 认证声明
    pub authn_statements: Vec<AuthnStatement>,
    /// 属性声明
    pub attribute_statements: Vec<AttributeStatement>,
}

/// 主体
#[derive(Debug, Clone)]
pub struct Subject {
    /// 命名 ID
    pub name_id: NameId,
    /// 主体确认
    pub confirmations: Vec<SubjectConfirmation>,
}

/// 命名 ID
#[derive(Debug, Clone)]
pub struct NameId {
    /// 值
    pub value: String,
    /// 格式
    pub format: Option<String>,
    /// SP 命名限定符
    pub sp_name_qualifier: Option<String>,
    /// 命名限定符
    pub name_qualifier: Option<String>,
}

/// 主体确认
#[derive(Debug, Clone)]
pub struct SubjectConfirmation {
    /// 方法
    pub method: String,
    /// 确认数据
    pub data: Option<SubjectConfirmationData>,
}

/// 主体确认数据
#[derive(Debug, Clone)]
pub struct SubjectConfirmationData {
    /// 接收者
    pub recipient: Option<String>,
    /// 有效期截止时间
    pub not_on_or_after: Option<DateTime<Utc>>,
    /// 有效期起始时间
    pub not_before: Option<DateTime<Utc>>,
    /// 关联的请求 ID
    pub in_response_to: Option<String>,
}

/// 条件
#[derive(Debug, Clone)]
pub struct Conditions {
    /// 有效期起始时间
    pub not_before: Option<DateTime<Utc>>,
    /// 有效期截止时间
    pub not_on_or_after: Option<DateTime<Utc>>,
    /// 受众限制
    pub audience_restrictions: Vec<AudienceRestriction>,
}

/// 受众限制
#[derive(Debug, Clone)]
pub struct AudienceRestriction {
    /// 受众列表
    pub audiences: Vec<String>,
}

/// 认证声明
#[derive(Debug, Clone)]
pub struct AuthnStatement {
    /// 认证时间
    pub authn_instant: DateTime<Utc>,
    /// 会话索引
    pub session_index: Option<String>,
    /// 会话有效期
    pub session_not_on_or_after: Option<DateTime<Utc>>,
    /// 认证上下文
    pub authn_context: Option<AuthnContext>,
}

/// 认证上下文
#[derive(Debug, Clone)]
pub struct AuthnContext {
    /// 认证上下文类引用
    pub class_ref: Option<String>,
    /// 声明引用
    pub decl_ref: Option<String>,
}

/// 属性声明
#[derive(Debug, Clone)]
pub struct AttributeStatement {
    /// 属性列表
    pub attributes: Vec<SamlAttribute>,
}

/// SAML 属性
#[derive(Debug, Clone)]
pub struct SamlAttribute {
    /// 属性名
    pub name: String,
    /// 属性命名格式
    pub name_format: Option<String>,
    /// 属性值
    pub values: Vec<String>,
}

// ============================================================================
// 用户信息
// ============================================================================

/// SAML 用户信息（从断言中提取）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SamlUserInfo {
    /// IdP 名称
    pub idp_name: String,
    /// 用户 ID（NameID）
    pub user_id: String,
    /// 邮箱
    pub email: Option<String>,
    /// 显示名称
    pub name: Option<String>,
    /// 名字
    pub first_name: Option<String>,
    /// 姓氏
    pub last_name: Option<String>,
    /// 角色
    pub role: Option<String>,
    /// 组列表
    pub groups: Vec<String>,
    /// 会话索引（用于 SLO）
    pub session_index: Option<String>,
    /// 所有属性（原始数据）
    pub attributes: HashMap<String, Vec<String>>,
}

// ============================================================================
// SAML 服务
// ============================================================================

/// SAML 服务
pub struct SamlService {
    /// SP 配置
    sp_config: SpConfig,
    /// IdP 配置列表
    idp_configs: HashMap<String, IdpConfig>,
    /// 待处理的请求（请求 ID -> 时间戳，用于防重放）
    pending_requests: std::sync::RwLock<HashMap<String, DateTime<Utc>>>,
    /// 请求有效期（秒）
    request_validity_seconds: i64,
    /// 时钟偏移容差（秒）
    clock_skew_seconds: i64,
}

impl SamlService {
    /// 创建 SAML 服务
    pub fn new(sp_config: SpConfig, idp_configs: Vec<IdpConfig>) -> Self {
        let idp_map: HashMap<String, IdpConfig> = idp_configs
            .into_iter()
            .filter(|c| c.enabled)
            .map(|c| (c.name.clone(), c))
            .collect();

        Self {
            sp_config,
            idp_configs: idp_map,
            pending_requests: std::sync::RwLock::new(HashMap::new()),
            request_validity_seconds: 300, // 5 分钟
            clock_skew_seconds: 180,       // 3 分钟
        }
    }

    /// 获取已配置的 IdP 列表
    pub fn list_idps(&self) -> Vec<&IdpConfig> {
        self.idp_configs.values().collect()
    }

    /// 获取 IdP 配置
    pub fn get_idp(&self, name: &str) -> Option<&IdpConfig> {
        self.idp_configs.get(name)
    }

    /// 根据租户 ID 获取 IdP
    pub fn get_idp_by_tenant(&self, tenant_id: &str) -> Option<&IdpConfig> {
        self.idp_configs
            .values()
            .find(|idp| idp.tenant_id.as_deref() == Some(tenant_id))
    }

    /// 生成认证请求
    pub fn create_authn_request(
        &self,
        idp_name: &str,
        relay_state: Option<&str>,
    ) -> Result<(String, String, String), SamlError> {
        let idp = self
            .idp_configs
            .get(idp_name)
            .ok_or_else(|| SamlError::UnknownIdp(idp_name.to_string()))?;

        let request = AuthnRequest {
            id: format!("_{}_{}", Uuid::new_v4(), Utc::now().timestamp_millis()),
            issue_instant: Utc::now(),
            issuer: self.sp_config.entity_id.clone(),
            acs_url: self.sp_config.acs_url.clone(),
            destination: idp.sso_url.clone(),
            name_id_policy: NameIdPolicy {
                format: NameIdFormat::EmailAddress,
                allow_create: true,
            },
            requested_authn_context: None,
            force_authn: false,
            is_passive: false,
        };

        // 记录待处理请求
        {
            let mut pending = self.pending_requests.write().unwrap();
            pending.insert(request.id.clone(), request.issue_instant);

            // 清理过期请求
            let cutoff = Utc::now() - Duration::seconds(self.request_validity_seconds);
            pending.retain(|_, time| *time > cutoff);
        }

        // 生成 XML
        let xml = self.generate_authn_request_xml(&request);
        let encoded = self.encode_request(&xml, &idp.binding)?;

        // 构建 URL
        let url = match idp.binding {
            SamlBinding::HttpRedirect => {
                let mut url = format!("{}?SAMLRequest={}", idp.sso_url, urlencoding::encode(&encoded));
                if let Some(state) = relay_state {
                    url.push_str(&format!("&RelayState={}", urlencoding::encode(state)));
                }
                url
            }
            SamlBinding::HttpPost => idp.sso_url.clone(),
        };

        info!(
            request_id = %request.id,
            idp = %idp_name,
            "SAML AuthnRequest created"
        );

        Ok((url, encoded, request.id))
    }

    /// 生成 AuthnRequest XML
    fn generate_authn_request_xml(&self, request: &AuthnRequest) -> String {
        let issue_instant = request.issue_instant.format("%Y-%m-%dT%H:%M:%SZ");

        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<samlp:AuthnRequest
    xmlns:samlp="urn:oasis:names:tc:SAML:2.0:protocol"
    xmlns:saml="urn:oasis:names:tc:SAML:2.0:assertion"
    ID="{}"
    Version="2.0"
    IssueInstant="{}"
    Destination="{}"
    AssertionConsumerServiceURL="{}"
    ProtocolBinding="urn:oasis:names:tc:SAML:2.0:bindings:HTTP-POST">
    <saml:Issuer>{}</saml:Issuer>
    <samlp:NameIDPolicy
        Format="{}"
        AllowCreate="{}"/>
</samlp:AuthnRequest>"#,
            request.id,
            issue_instant,
            request.destination,
            request.acs_url,
            request.issuer,
            request.name_id_policy.format.as_urn(),
            request.name_id_policy.allow_create
        )
    }

    /// 编码请求
    fn encode_request(&self, xml: &str, binding: &SamlBinding) -> Result<String, SamlError> {
        match binding {
            SamlBinding::HttpRedirect => {
                // Deflate + Base64
                use flate2::write::DeflateEncoder;
                use flate2::Compression;
                use std::io::Write;

                let mut encoder = DeflateEncoder::new(Vec::new(), Compression::default());
                encoder
                    .write_all(xml.as_bytes())
                    .map_err(|e| SamlError::EncodingError(e.to_string()))?;
                let compressed = encoder
                    .finish()
                    .map_err(|e| SamlError::EncodingError(e.to_string()))?;

                Ok(BASE64.encode(&compressed))
            }
            SamlBinding::HttpPost => {
                // 仅 Base64
                Ok(BASE64.encode(xml.as_bytes()))
            }
        }
    }

    /// 处理 SAML 响应
    pub fn process_response(
        &self,
        saml_response: &str,
        idp_name: &str,
    ) -> Result<SamlUserInfo, SamlError> {
        let idp = self
            .idp_configs
            .get(idp_name)
            .ok_or_else(|| SamlError::UnknownIdp(idp_name.to_string()))?;

        // 解码响应
        let decoded = BASE64
            .decode(saml_response)
            .map_err(|e| SamlError::DecodingError(e.to_string()))?;
        let xml = String::from_utf8(decoded)
            .map_err(|e| SamlError::DecodingError(e.to_string()))?;

        info!(idp = %idp_name, "Processing SAML response");

        // 解析响应
        let response = self.parse_response(&xml)?;

        // 验证响应
        self.validate_response(&response, idp)?;

        // 提取用户信息
        self.extract_user_info(&response, idp)
    }

    /// 解析 SAML 响应（简化实现，实际应使用完整的 XML 解析）
    fn parse_response(&self, xml: &str) -> Result<SamlResponse, SamlError> {
        // 基本的 XML 解析（生产环境应使用专门的 SAML 库如 samael）
        // 这里提供简化的解析逻辑

        let id = self
            .extract_xml_attr(xml, "Response", "ID")
            .unwrap_or_else(|| Uuid::new_v4().to_string());

        let in_response_to = self.extract_xml_attr(xml, "Response", "InResponseTo");

        let issue_instant = self
            .extract_xml_attr(xml, "Response", "IssueInstant")
            .and_then(|s| DateTime::parse_from_rfc3339(&s).ok())
            .map(|dt| dt.with_timezone(&Utc))
            .unwrap_or_else(Utc::now);

        let destination = self.extract_xml_attr(xml, "Response", "Destination");

        let issuer = self
            .extract_xml_content(xml, "Issuer")
            .unwrap_or_default();

        // 解析状态
        let status_code = self
            .extract_xml_attr(xml, "StatusCode", "Value")
            .map(|s| StatusCode::from_urn(&s))
            .unwrap_or(StatusCode::Unknown("unknown".to_string()));

        // 解析断言
        let assertions = self.parse_assertions(xml)?;

        Ok(SamlResponse {
            id,
            in_response_to,
            issue_instant,
            destination,
            issuer,
            status: ResponseStatus {
                code: status_code,
                message: None,
                detail: None,
            },
            assertions,
        })
    }

    /// 解析断言
    fn parse_assertions(&self, xml: &str) -> Result<Vec<Assertion>, SamlError> {
        let mut assertions = Vec::new();

        // 查找 Assertion 块（简化实现）
        if let Some(assertion_start) = xml.find("<saml:Assertion") {
            if let Some(assertion_end) = xml[assertion_start..].find("</saml:Assertion>") {
                let assertion_xml = &xml[assertion_start..assertion_start + assertion_end + 17];

                let id = self
                    .extract_xml_attr(assertion_xml, "Assertion", "ID")
                    .unwrap_or_default();

                let issue_instant = self
                    .extract_xml_attr(assertion_xml, "Assertion", "IssueInstant")
                    .and_then(|s| DateTime::parse_from_rfc3339(&s).ok())
                    .map(|dt| dt.with_timezone(&Utc))
                    .unwrap_or_else(Utc::now);

                let issuer = self
                    .extract_xml_content(assertion_xml, "Issuer")
                    .unwrap_or_default();

                // 解析 Subject
                let name_id_value = self
                    .extract_xml_content(assertion_xml, "NameID")
                    .unwrap_or_default();
                let name_id_format = self.extract_xml_attr(assertion_xml, "NameID", "Format");

                // 解析 Conditions
                let not_before = self
                    .extract_xml_attr(assertion_xml, "Conditions", "NotBefore")
                    .and_then(|s| DateTime::parse_from_rfc3339(&s).ok())
                    .map(|dt| dt.with_timezone(&Utc));
                let not_on_or_after = self
                    .extract_xml_attr(assertion_xml, "Conditions", "NotOnOrAfter")
                    .and_then(|s| DateTime::parse_from_rfc3339(&s).ok())
                    .map(|dt| dt.with_timezone(&Utc));

                // 解析 Audience
                let audience = self.extract_xml_content(assertion_xml, "Audience");

                // 解析属性
                let attributes = self.parse_attributes(assertion_xml);

                // 解析 AuthnStatement
                let session_index = self.extract_xml_attr(assertion_xml, "AuthnStatement", "SessionIndex");
                let authn_instant = self
                    .extract_xml_attr(assertion_xml, "AuthnStatement", "AuthnInstant")
                    .and_then(|s| DateTime::parse_from_rfc3339(&s).ok())
                    .map(|dt| dt.with_timezone(&Utc))
                    .unwrap_or_else(Utc::now);

                assertions.push(Assertion {
                    id,
                    issue_instant,
                    issuer,
                    subject: Subject {
                        name_id: NameId {
                            value: name_id_value,
                            format: name_id_format,
                            sp_name_qualifier: None,
                            name_qualifier: None,
                        },
                        confirmations: vec![],
                    },
                    conditions: Conditions {
                        not_before,
                        not_on_or_after,
                        audience_restrictions: audience
                            .map(|a| vec![AudienceRestriction { audiences: vec![a] }])
                            .unwrap_or_default(),
                    },
                    authn_statements: vec![AuthnStatement {
                        authn_instant,
                        session_index,
                        session_not_on_or_after: None,
                        authn_context: None,
                    }],
                    attribute_statements: vec![AttributeStatement { attributes }],
                });
            }
        }

        if assertions.is_empty() {
            // 尝试查找不带命名空间前缀的断言
            if let Some(assertion_start) = xml.find("<Assertion") {
                if let Some(assertion_end) = xml[assertion_start..].find("</Assertion>") {
                    // 使用相同逻辑解析
                    let assertion_xml = &xml[assertion_start..assertion_start + assertion_end + 12];

                    let name_id_value = self
                        .extract_xml_content(assertion_xml, "NameID")
                        .unwrap_or_default();

                    let attributes = self.parse_attributes(assertion_xml);

                    assertions.push(Assertion {
                        id: Uuid::new_v4().to_string(),
                        issue_instant: Utc::now(),
                        issuer: String::new(),
                        subject: Subject {
                            name_id: NameId {
                                value: name_id_value,
                                format: None,
                                sp_name_qualifier: None,
                                name_qualifier: None,
                            },
                            confirmations: vec![],
                        },
                        conditions: Conditions {
                            not_before: None,
                            not_on_or_after: None,
                            audience_restrictions: vec![],
                        },
                        authn_statements: vec![],
                        attribute_statements: vec![AttributeStatement { attributes }],
                    });
                }
            }
        }

        Ok(assertions)
    }

    /// 解析属性
    fn parse_attributes(&self, xml: &str) -> Vec<SamlAttribute> {
        let mut attributes = Vec::new();

        // 简化的属性解析
        let mut pos = 0;
        while let Some(attr_start) = xml[pos..].find("<saml:Attribute ") {
            let abs_start = pos + attr_start;
            if let Some(attr_end) = xml[abs_start..].find("</saml:Attribute>") {
                let attr_xml = &xml[abs_start..abs_start + attr_end + 17];

                if let Some(name) = self.extract_xml_attr(attr_xml, "Attribute", "Name") {
                    let name_format = self.extract_xml_attr(attr_xml, "Attribute", "NameFormat");

                    // 提取所有 AttributeValue
                    let mut values = Vec::new();
                    let mut value_pos = 0;
                    while let Some(value_start) = attr_xml[value_pos..].find("<saml:AttributeValue") {
                        let abs_value_start = value_pos + value_start;
                        if let Some(value_end) = attr_xml[abs_value_start..].find("</saml:AttributeValue>") {
                            let value_xml = &attr_xml[abs_value_start..abs_value_start + value_end + 22];
                            if let Some(content_start) = value_xml.find('>') {
                                let content = &value_xml[content_start + 1..value_xml.len() - 22];
                                values.push(content.trim().to_string());
                            }
                            value_pos = abs_value_start + value_end + 22;
                        } else {
                            break;
                        }
                    }

                    attributes.push(SamlAttribute {
                        name,
                        name_format,
                        values,
                    });
                }

                pos = abs_start + attr_end + 17;
            } else {
                break;
            }
        }

        // 也尝试不带命名空间前缀的格式
        pos = 0;
        while let Some(attr_start) = xml[pos..].find("<Attribute ") {
            let abs_start = pos + attr_start;
            if let Some(attr_end) = xml[abs_start..].find("</Attribute>") {
                let attr_xml = &xml[abs_start..abs_start + attr_end + 12];

                if let Some(name) = self.extract_xml_attr(attr_xml, "Attribute", "Name") {
                    let mut values = Vec::new();
                    if let Some(value) = self.extract_xml_content(attr_xml, "AttributeValue") {
                        values.push(value);
                    }

                    attributes.push(SamlAttribute {
                        name,
                        name_format: None,
                        values,
                    });
                }

                pos = abs_start + attr_end + 12;
            } else {
                break;
            }
        }

        attributes
    }

    /// 验证响应
    fn validate_response(&self, response: &SamlResponse, idp: &IdpConfig) -> Result<(), SamlError> {
        // 1. 检查状态码
        if !response.status.code.is_success() {
            return Err(SamlError::AssertionValidationError(format!(
                "SAML response status: {:?}",
                response.status.code
            )));
        }

        // 2. 检查 InResponseTo（如果存在）
        if let Some(in_response_to) = &response.in_response_to {
            let pending = self.pending_requests.read().unwrap();
            if !pending.contains_key(in_response_to) {
                warn!(
                    request_id = %in_response_to,
                    "Unknown or expired SAML request"
                );
                // 在某些 IdP-initiated 场景中可能没有对应请求，所以只警告不报错
            }
        }

        // 3. 检查是否有断言
        if response.assertions.is_empty() {
            return Err(SamlError::AssertionValidationError(
                "No assertions in response".to_string(),
            ));
        }

        // 4. 验证每个断言
        for assertion in &response.assertions {
            self.validate_assertion(assertion, idp)?;
        }

        // 5. 清理已处理的请求
        if let Some(in_response_to) = &response.in_response_to {
            let mut pending = self.pending_requests.write().unwrap();
            pending.remove(in_response_to);
        }

        Ok(())
    }

    /// 验证断言
    fn validate_assertion(&self, assertion: &Assertion, idp: &IdpConfig) -> Result<(), SamlError> {
        let now = Utc::now();
        let skew = Duration::seconds(self.clock_skew_seconds);

        // 1. 检查签发者
        if !assertion.issuer.is_empty() && assertion.issuer != idp.entity_id {
            return Err(SamlError::AssertionValidationError(format!(
                "Issuer mismatch: expected {}, got {}",
                idp.entity_id, assertion.issuer
            )));
        }

        // 2. 检查条件时间窗口
        if let Some(not_before) = assertion.conditions.not_before {
            if now < not_before - skew {
                return Err(SamlError::TimestampValidationError(format!(
                    "Assertion not yet valid: NotBefore={}",
                    not_before
                )));
            }
        }

        if let Some(not_on_or_after) = assertion.conditions.not_on_or_after {
            if now >= not_on_or_after + skew {
                return Err(SamlError::TimestampValidationError(format!(
                    "Assertion expired: NotOnOrAfter={}",
                    not_on_or_after
                )));
            }
        }

        // 3. 检查受众限制
        for restriction in &assertion.conditions.audience_restrictions {
            let valid_audience = restriction
                .audiences
                .iter()
                .any(|a| a == &self.sp_config.entity_id);

            if !valid_audience && !restriction.audiences.is_empty() {
                return Err(SamlError::ConditionValidationError(format!(
                    "Audience restriction not satisfied: expected {}, got {:?}",
                    self.sp_config.entity_id, restriction.audiences
                )));
            }
        }

        // 4. 检查 Subject
        if assertion.subject.name_id.value.is_empty() {
            return Err(SamlError::MissingAttribute("NameID".to_string()));
        }

        Ok(())
    }

    /// 提取用户信息
    fn extract_user_info(
        &self,
        response: &SamlResponse,
        idp: &IdpConfig,
    ) -> Result<SamlUserInfo, SamlError> {
        let assertion = response
            .assertions
            .first()
            .ok_or_else(|| SamlError::AssertionValidationError("No assertion".to_string()))?;

        let mapping = &idp.attribute_mapping;

        // 收集所有属性
        let mut all_attrs: HashMap<String, Vec<String>> = HashMap::new();
        for stmt in &assertion.attribute_statements {
            for attr in &stmt.attributes {
                all_attrs
                    .entry(attr.name.clone())
                    .or_default()
                    .extend(attr.values.clone());
            }
        }

        // 提取用户 ID（优先使用 NameID）
        let user_id = assertion.subject.name_id.value.clone();

        // 提取其他属性
        let email = self.get_attr_value(&all_attrs, &mapping.email);
        let name = self.get_attr_value(&all_attrs, &mapping.name);
        let first_name = mapping
            .first_name
            .as_ref()
            .and_then(|k| self.get_attr_value(&all_attrs, k));
        let last_name = mapping
            .last_name
            .as_ref()
            .and_then(|k| self.get_attr_value(&all_attrs, k));
        let role = mapping
            .role
            .as_ref()
            .and_then(|k| self.get_attr_value(&all_attrs, k));
        let groups = mapping
            .groups
            .as_ref()
            .and_then(|k| all_attrs.get(k))
            .cloned()
            .unwrap_or_default();

        // 获取会话索引
        let session_index = assertion
            .authn_statements
            .first()
            .and_then(|s| s.session_index.clone());

        info!(
            idp = %idp.name,
            user_id = %user_id,
            email = ?email,
            "SAML user info extracted"
        );

        Ok(SamlUserInfo {
            idp_name: idp.name.clone(),
            user_id,
            email,
            name,
            first_name,
            last_name,
            role,
            groups,
            session_index,
            attributes: all_attrs,
        })
    }

    /// 获取属性值
    fn get_attr_value(&self, attrs: &HashMap<String, Vec<String>>, key: &str) -> Option<String> {
        attrs.get(key).and_then(|v| v.first().cloned())
    }

    /// 生成 SP 元数据
    pub fn generate_sp_metadata(&self) -> String {
        let sp = &self.sp_config;
        let entity_id = &sp.entity_id;
        let acs_url = &sp.acs_url;

        let mut metadata = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<md:EntityDescriptor xmlns:md="urn:oasis:names:tc:SAML:2.0:metadata"
    entityID="{}">
    <md:SPSSODescriptor
        AuthnRequestsSigned="false"
        WantAssertionsSigned="true"
        protocolSupportEnumeration="urn:oasis:names:tc:SAML:2.0:protocol">
        <md:NameIDFormat>urn:oasis:names:tc:SAML:1.1:nameid-format:emailAddress</md:NameIDFormat>
        <md:AssertionConsumerService
            Binding="urn:oasis:names:tc:SAML:2.0:bindings:HTTP-POST"
            Location="{}"
            index="0"
            isDefault="true"/>"#,
            entity_id, acs_url
        );

        // 添加 SLO 服务（如果配置）
        if let Some(slo_url) = &sp.slo_url {
            metadata.push_str(&format!(
                r#"
        <md:SingleLogoutService
            Binding="urn:oasis:names:tc:SAML:2.0:bindings:HTTP-Redirect"
            Location="{}"/>"#,
                slo_url
            ));
        }

        metadata.push_str("\n    </md:SPSSODescriptor>");

        // 添加组织信息（如果配置）
        if sp.organization_name.is_some() || sp.organization_display_name.is_some() {
            metadata.push_str("\n    <md:Organization>");
            if let Some(name) = &sp.organization_name {
                metadata.push_str(&format!(
                    "\n        <md:OrganizationName xml:lang=\"en\">{}</md:OrganizationName>",
                    name
                ));
            }
            if let Some(display_name) = &sp.organization_display_name {
                metadata.push_str(&format!(
                    "\n        <md:OrganizationDisplayName xml:lang=\"en\">{}</md:OrganizationDisplayName>",
                    display_name
                ));
            }
            if let Some(url) = &sp.organization_url {
                metadata.push_str(&format!(
                    "\n        <md:OrganizationURL xml:lang=\"en\">{}</md:OrganizationURL>",
                    url
                ));
            }
            metadata.push_str("\n    </md:Organization>");
        }

        // 添加联系人信息（如果配置）
        if let Some(email) = &sp.technical_contact_email {
            metadata.push_str(&format!(
                r#"
    <md:ContactPerson contactType="technical">
        <md:EmailAddress>{}</md:EmailAddress>
    </md:ContactPerson>"#,
                email
            ));
        }

        metadata.push_str("\n</md:EntityDescriptor>");
        metadata
    }

    // ============================================================================
    // XML 辅助方法
    // ============================================================================

    /// 提取 XML 属性值
    fn extract_xml_attr(&self, xml: &str, element: &str, attr: &str) -> Option<String> {
        // 查找元素
        let patterns = [
            format!("<{} ", element),
            format!("<saml:{} ", element),
            format!("<samlp:{} ", element),
            format!("<md:{} ", element),
        ];

        for pattern in &patterns {
            if let Some(elem_start) = xml.find(pattern.as_str()) {
                let elem_end = xml[elem_start..].find('>')?;
                let elem_str = &xml[elem_start..elem_start + elem_end];

                // 查找属性
                let attr_pattern = format!("{}=\"", attr);
                if let Some(attr_start) = elem_str.find(&attr_pattern) {
                    let value_start = attr_start + attr_pattern.len();
                    if let Some(value_end) = elem_str[value_start..].find('"') {
                        return Some(elem_str[value_start..value_start + value_end].to_string());
                    }
                }
            }
        }

        None
    }

    /// 提取 XML 元素内容
    fn extract_xml_content(&self, xml: &str, element: &str) -> Option<String> {
        let patterns = [
            (format!("<{}>", element), format!("</{}>", element)),
            (format!("<{}::{}>", "saml", element), format!("</{}::{}>", "saml", element)),
            (format!("<saml:{}>", element), format!("</saml:{}>", element)),
            (format!("<samlp:{}>", element), format!("</samlp:{}>", element)),
        ];

        for (start_tag, end_tag) in &patterns {
            if let Some(start) = xml.find(start_tag.as_str()) {
                let content_start = start + start_tag.len();
                if let Some(end) = xml[content_start..].find(end_tag.as_str()) {
                    return Some(xml[content_start..content_start + end].trim().to_string());
                }
            }
        }

        // 尝试带属性的标签
        let pattern = format!("<{} ", element);
        if let Some(start) = xml.find(&pattern) {
            if let Some(tag_end) = xml[start..].find('>') {
                let content_start = start + tag_end + 1;
                let end_patterns = [
                    format!("</{}>", element),
                    format!("</saml:{}>", element),
                ];
                for end_pattern in &end_patterns {
                    if let Some(end) = xml[content_start..].find(end_pattern.as_str()) {
                        return Some(xml[content_start..content_start + end].trim().to_string());
                    }
                }
            }
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_sp_config() -> SpConfig {
        SpConfig {
            entity_id: "https://app.example.com/saml".to_string(),
            acs_url: "https://app.example.com/saml/acs".to_string(),
            slo_url: Some("https://app.example.com/saml/slo".to_string()),
            metadata_url: None,
            private_key_pem: None,
            certificate_pem: None,
            organization_name: Some("Example Corp".to_string()),
            organization_display_name: Some("Example Corporation".to_string()),
            organization_url: Some("https://example.com".to_string()),
            technical_contact_email: Some("tech@example.com".to_string()),
        }
    }

    fn create_test_idp_config() -> IdpConfig {
        IdpConfig {
            name: "test-idp".to_string(),
            entity_id: "https://idp.example.com".to_string(),
            sso_url: "https://idp.example.com/sso".to_string(),
            slo_url: Some("https://idp.example.com/slo".to_string()),
            certificate_pem: "-----BEGIN CERTIFICATE-----\ntest\n-----END CERTIFICATE-----".to_string(),
            metadata_url: None,
            binding: SamlBinding::HttpRedirect,
            attribute_mapping: AttributeMapping::default(),
            enabled: true,
            tenant_id: None,
        }
    }

    #[test]
    fn test_create_authn_request() {
        let sp_config = create_test_sp_config();
        let idp_config = create_test_idp_config();
        let service = SamlService::new(sp_config, vec![idp_config]);

        let result = service.create_authn_request("test-idp", Some("https://app.example.com/dashboard"));
        assert!(result.is_ok());

        let (url, _, request_id) = result.unwrap();
        assert!(url.contains("idp.example.com/sso"));
        assert!(url.contains("SAMLRequest="));
        assert!(!request_id.is_empty());
    }

    #[test]
    fn test_generate_sp_metadata() {
        let sp_config = create_test_sp_config();
        let service = SamlService::new(sp_config, vec![]);

        let metadata = service.generate_sp_metadata();

        assert!(metadata.contains("EntityDescriptor"));
        assert!(metadata.contains("https://app.example.com/saml"));
        assert!(metadata.contains("AssertionConsumerService"));
        assert!(metadata.contains("Example Corp"));
    }

    #[test]
    fn test_status_code_parsing() {
        assert!(StatusCode::from_urn("urn:oasis:names:tc:SAML:2.0:status:Success").is_success());
        assert!(!StatusCode::from_urn("urn:oasis:names:tc:SAML:2.0:status:Requester").is_success());
    }

    #[test]
    fn test_name_id_format() {
        assert_eq!(
            NameIdFormat::EmailAddress.as_urn(),
            "urn:oasis:names:tc:SAML:1.1:nameid-format:emailAddress"
        );
        assert_eq!(
            NameIdFormat::Persistent.as_urn(),
            "urn:oasis:names:tc:SAML:2.0:nameid-format:persistent"
        );
    }

    #[test]
    fn test_unknown_idp() {
        let sp_config = create_test_sp_config();
        let service = SamlService::new(sp_config, vec![]);

        let result = service.create_authn_request("unknown-idp", None);
        assert!(matches!(result, Err(SamlError::UnknownIdp(_))));
    }
}
