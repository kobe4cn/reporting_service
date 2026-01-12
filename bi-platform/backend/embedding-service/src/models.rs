//! 嵌入式分析服务数据模型
//!
//! 定义嵌入配置、令牌、SDK配置等核心数据结构
//!
//! ## Phase D 增强功能
//!
//! - **行级安全 (RLS)**: 支持动态数据过滤和权限控制
//! - **使用计量**: 详细的 API 调用统计和配额管理
//! - **增强安全**: 细粒度的域名白名单和访问控制

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ==================== 嵌入配置模型 ====================

/// 嵌入配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbedConfig {
    pub id: String,
    pub tenant_id: String,
    pub name: String,
    pub description: Option<String>,
    pub resource_id: String,
    pub resource_type: EmbedResourceType,
    pub embed_type: EmbedType,
    pub settings: EmbedSettings,
    pub security: EmbedSecurity,
    pub customization: EmbedCustomization,
    pub is_active: bool,
    pub created_by: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// 可嵌入资源类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EmbedResourceType {
    Dashboard,
    Report,
    Chart,
    Table,
    Metric,
}

/// 嵌入类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EmbedType {
    /// iframe 嵌入
    Iframe,
    /// JavaScript SDK 嵌入
    Sdk,
    /// 静态 HTML 导出
    StaticHtml,
    /// API 数据嵌入
    Api,
}

/// 嵌入设置
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EmbedSettings {
    pub width: Option<String>,
    pub height: Option<String>,
    pub responsive: bool,
    pub auto_refresh: bool,
    pub refresh_interval_seconds: Option<i32>,
    pub show_toolbar: bool,
    pub show_filters: bool,
    pub allow_export: bool,
    pub allow_fullscreen: bool,
    pub locale: Option<String>,
    pub timezone: Option<String>,
}

/// 嵌入安全设置
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EmbedSecurity {
    /// 允许的域名列表
    pub allowed_domains: Vec<String>,
    /// 需要签名验证
    pub require_signature: bool,
    /// 令牌过期时间（秒）
    pub token_expiry_seconds: i32,
    /// 允许的 IP 范围
    pub allowed_ip_ranges: Vec<String>,
    /// 是否启用 CORS
    pub enable_cors: bool,
    /// 允许的 HTTP 方法
    pub allowed_methods: Vec<String>,
}

/// 嵌入自定义
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EmbedCustomization {
    pub theme: EmbedTheme,
    pub branding: BrandingConfig,
    pub css_overrides: Option<String>,
    pub js_callbacks: Option<String>,
}

/// 嵌入主题
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum EmbedTheme {
    #[default]
    Light,
    Dark,
    Auto,
    Custom,
}

/// 品牌配置
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BrandingConfig {
    pub logo_url: Option<String>,
    pub favicon_url: Option<String>,
    pub primary_color: Option<String>,
    pub secondary_color: Option<String>,
    pub font_family: Option<String>,
    pub hide_powered_by: bool,
}

// ==================== 令牌模型 ====================

/// 嵌入令牌
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbedToken {
    pub id: String,
    pub embed_config_id: String,
    pub token_hash: String,
    pub token_type: TokenType,
    pub claims: TokenClaims,
    pub is_revoked: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub expires_at: chrono::DateTime<chrono::Utc>,
    pub last_used_at: Option<chrono::DateTime<chrono::Utc>>,
    pub use_count: i64,
}

/// 令牌类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TokenType {
    /// 一次性令牌
    SingleUse,
    /// 会话令牌
    Session,
    /// 永久令牌
    Permanent,
    /// 刷新令牌
    Refresh,
}

/// 令牌声明
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenClaims {
    /// 主题（用户或应用标识）
    pub sub: String,
    /// 签发者
    pub iss: String,
    /// 受众
    pub aud: String,
    /// 签发时间
    pub iat: i64,
    /// 过期时间
    pub exp: i64,
    /// 令牌 ID
    pub jti: String,
    /// 嵌入配置 ID
    pub embed_id: String,
    /// 资源 ID
    pub resource_id: String,
    /// 资源类型
    pub resource_type: EmbedResourceType,
    /// 权限
    pub permissions: Vec<EmbedPermission>,
    /// 过滤器参数
    pub filters: HashMap<String, serde_json::Value>,
    /// 自定义声明
    pub custom_claims: HashMap<String, serde_json::Value>,
}

/// 嵌入权限
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EmbedPermission {
    View,
    Interact,
    Export,
    Filter,
    Drill,
}

// ==================== SDK 配置模型 ====================

/// SDK 应用配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SdkApp {
    pub id: String,
    pub tenant_id: String,
    pub name: String,
    pub description: Option<String>,
    pub app_key: String,
    pub app_secret_hash: String,
    pub sdk_type: SdkType,
    pub config: SdkConfig,
    pub rate_limits: RateLimits,
    pub is_active: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// SDK 类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SdkType {
    JavaScript,
    React,
    Vue,
    Angular,
    Flutter,
    ReactNative,
    Ios,
    Android,
}

/// SDK 配置
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SdkConfig {
    pub allowed_origins: Vec<String>,
    pub allowed_redirect_uris: Vec<String>,
    pub callback_urls: Vec<String>,
    pub default_locale: Option<String>,
    pub enable_analytics: bool,
    pub enable_error_reporting: bool,
    pub custom_headers: HashMap<String, String>,
}

/// 速率限制配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RateLimits {
    pub requests_per_second: i32,
    pub requests_per_minute: i32,
    pub requests_per_hour: i32,
    pub concurrent_connections: i32,
}

impl Default for RateLimits {
    fn default() -> Self {
        Self {
            requests_per_second: 10,
            requests_per_minute: 300,
            requests_per_hour: 5000,
            concurrent_connections: 100,
        }
    }
}

// ==================== 事件模型 ====================

/// 嵌入事件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbedEvent {
    pub id: String,
    pub embed_config_id: String,
    pub token_id: Option<String>,
    pub event_type: EmbedEventType,
    pub event_data: HashMap<String, serde_json::Value>,
    pub client_info: ClientInfo,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// 嵌入事件类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EmbedEventType {
    /// 加载开始
    LoadStart,
    /// 加载完成
    LoadComplete,
    /// 加载错误
    LoadError,
    /// 交互事件
    Interaction,
    /// 过滤器变更
    FilterChange,
    /// 钻取操作
    Drill,
    /// 导出操作
    Export,
    /// 全屏切换
    Fullscreen,
    /// 令牌刷新
    TokenRefresh,
    /// 心跳
    Heartbeat,
}

/// 客户端信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ClientInfo {
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub referrer: Option<String>,
    pub origin: Option<String>,
    pub screen_width: Option<i32>,
    pub screen_height: Option<i32>,
    pub timezone: Option<String>,
    pub language: Option<String>,
}

// ==================== 分析统计模型 ====================

/// 嵌入使用统计
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbedUsageStats {
    pub embed_config_id: String,
    pub period_start: chrono::DateTime<chrono::Utc>,
    pub period_end: chrono::DateTime<chrono::Utc>,
    pub total_views: i64,
    pub unique_users: i64,
    pub total_interactions: i64,
    pub avg_load_time_ms: f64,
    pub error_count: i64,
    pub export_count: i64,
    pub top_filters: Vec<FilterUsage>,
    pub top_drill_paths: Vec<DrillPathUsage>,
}

/// 过滤器使用统计
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilterUsage {
    pub filter_name: String,
    pub use_count: i64,
    pub top_values: Vec<String>,
}

/// 钻取路径使用统计
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DrillPathUsage {
    pub path: Vec<String>,
    pub use_count: i64,
}

// ==================== 渲染配置模型 ====================

/// 渲染请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenderRequest {
    pub embed_config_id: String,
    pub format: RenderFormat,
    pub options: RenderOptions,
    pub filters: HashMap<String, serde_json::Value>,
}

/// 渲染格式
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RenderFormat {
    Html,
    Png,
    Pdf,
    Svg,
    Json,
}

/// 渲染选项
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RenderOptions {
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub scale: Option<f32>,
    pub quality: Option<i32>,
    pub include_interactivity: bool,
    pub include_data: bool,
}

/// 渲染结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenderResult {
    pub request_id: String,
    pub embed_config_id: String,
    pub format: RenderFormat,
    pub content_type: String,
    pub content: Vec<u8>,
    pub metadata: RenderMetadata,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// 渲染元数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenderMetadata {
    pub width: i32,
    pub height: i32,
    pub file_size: i64,
    pub render_time_ms: i64,
    pub data_freshness: chrono::DateTime<chrono::Utc>,
}

// ==================== 白标配置 ====================

/// 白标配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WhiteLabelConfig {
    pub id: String,
    pub tenant_id: String,
    pub domain: String,
    pub branding: BrandingConfig,
    pub custom_css: Option<String>,
    pub custom_js: Option<String>,
    pub email_templates: HashMap<String, String>,
    pub is_active: bool,
    pub ssl_certificate: Option<SslCertificate>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// SSL 证书配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SslCertificate {
    pub certificate_pem: String,
    pub private_key_encrypted: String,
    pub chain_pem: Option<String>,
    pub expires_at: chrono::DateTime<chrono::Utc>,
    pub auto_renew: bool,
}

// ==================== 行级安全 (RLS) 模型 ====================

/// 行级安全上下文
///
/// 用于在嵌入场景下注入动态数据过滤条件，确保用户只能看到授权的数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RlsContext {
    /// 上下文 ID
    pub id: String,
    /// 关联的嵌入配置 ID
    pub embed_config_id: String,
    /// 外部用户标识（来自客户系统的用户 ID）
    pub external_user_id: String,
    /// 外部租户标识（来自客户系统的租户/组织 ID）
    pub external_tenant_id: Option<String>,
    /// RLS 规则集
    pub rules: Vec<RlsRule>,
    /// 动态参数（运行时注入的过滤值）
    pub parameters: HashMap<String, serde_json::Value>,
    /// 角色标签（用于基于角色的访问控制）
    pub role_tags: Vec<String>,
    /// 数据范围限制
    pub data_scope: DataScope,
    /// 是否启用
    pub is_active: bool,
    /// 创建时间
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// 过期时间
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// RLS 规则
///
/// 定义单个数据过滤规则，支持多种匹配模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RlsRule {
    /// 规则 ID
    pub id: String,
    /// 规则名称
    pub name: String,
    /// 目标数据集 ID（为空则应用于所有数据集）
    pub dataset_id: Option<String>,
    /// 目标列名
    pub column_name: String,
    /// 操作符
    pub operator: RlsOperator,
    /// 值来源
    pub value_source: RlsValueSource,
    /// 逻辑组（用于组合多个规则）
    pub logic_group: Option<String>,
    /// 组内逻辑运算符
    pub logic_operator: LogicOperator,
    /// 优先级（数值越小优先级越高）
    pub priority: i32,
}

/// RLS 操作符
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RlsOperator {
    /// 等于
    Equals,
    /// 不等于
    NotEquals,
    /// 包含在列表中
    In,
    /// 不在列表中
    NotIn,
    /// 大于
    GreaterThan,
    /// 大于等于
    GreaterThanOrEquals,
    /// 小于
    LessThan,
    /// 小于等于
    LessThanOrEquals,
    /// 模糊匹配
    Like,
    /// 正则匹配
    Regex,
    /// 在范围内
    Between,
    /// 为空
    IsNull,
    /// 不为空
    IsNotNull,
}

/// RLS 值来源
///
/// 定义过滤值的获取方式
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RlsValueSource {
    /// 静态值
    Static { value: serde_json::Value },
    /// 从上下文参数获取
    Parameter { param_name: String },
    /// 从外部用户 ID 获取
    ExternalUserId,
    /// 从外部租户 ID 获取
    ExternalTenantId,
    /// 从角色标签获取
    RoleTags,
    /// 从 JWT 声明获取
    JwtClaim { claim_path: String },
    /// 从自定义表达式计算
    Expression { expression: String },
}

/// 逻辑运算符
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum LogicOperator {
    #[default]
    And,
    Or,
}

/// 数据范围
///
/// 限制用户可访问的数据范围
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DataScope {
    /// 允许的数据集 ID 列表（为空则允许所有）
    pub allowed_datasets: Vec<String>,
    /// 禁止的数据集 ID 列表
    pub denied_datasets: Vec<String>,
    /// 允许的字段列表（按数据集）
    pub allowed_fields: HashMap<String, Vec<String>>,
    /// 禁止的字段列表（按数据集）
    pub denied_fields: HashMap<String, Vec<String>>,
    /// 行数限制
    pub row_limit: Option<i64>,
    /// 时间范围限制（仅允许访问指定时间范围内的数据）
    pub time_range: Option<TimeRange>,
}

/// 时间范围
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeRange {
    /// 时间列名
    pub column_name: String,
    /// 开始时间（可选）
    pub start: Option<chrono::DateTime<chrono::Utc>>,
    /// 结束时间（可选）
    pub end: Option<chrono::DateTime<chrono::Utc>>,
    /// 相对时间范围（如最近 30 天）
    pub relative: Option<RelativeTimeRange>,
}

/// 相对时间范围
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct RelativeTimeRange {
    /// 时间单位
    pub unit: TimeUnit,
    /// 数值（负数表示过去）
    pub value: i64,
}

/// 时间单位
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TimeUnit {
    Minutes,
    Hours,
    Days,
    Weeks,
    Months,
    Years,
}

// ==================== 域名白名单模型 ====================

/// 域名白名单配置
///
/// 提供细粒度的域名访问控制
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainWhitelist {
    /// 配置 ID
    pub id: String,
    /// 关联的嵌入配置 ID
    pub embed_config_id: String,
    /// 白名单规则
    pub rules: Vec<DomainRule>,
    /// 是否启用严格模式（所有请求必须匹配）
    pub strict_mode: bool,
    /// 是否允许 localhost（开发环境）
    pub allow_localhost: bool,
    /// 默认策略
    pub default_policy: DomainPolicy,
    /// 创建时间
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// 更新时间
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// 域名规则
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainRule {
    /// 规则 ID
    pub id: String,
    /// 域名模式（支持通配符 *）
    pub pattern: String,
    /// 匹配类型
    pub match_type: DomainMatchType,
    /// 策略
    pub policy: DomainPolicy,
    /// 允许的路径前缀（可选）
    pub allowed_paths: Option<Vec<String>>,
    /// 允许的端口（可选，为空则允许所有）
    pub allowed_ports: Option<Vec<u16>>,
    /// 是否要求 HTTPS
    pub require_https: bool,
    /// 描述
    pub description: Option<String>,
    /// 优先级
    pub priority: i32,
}

/// 域名匹配类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DomainMatchType {
    /// 精确匹配
    Exact,
    /// 通配符匹配
    Wildcard,
    /// 正则表达式匹配
    Regex,
    /// 后缀匹配（子域名）
    Suffix,
}

/// 域名策略
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum DomainPolicy {
    /// 允许
    #[default]
    Allow,
    /// 拒绝
    Deny,
    /// 需要额外验证
    RequireVerification,
}

// ==================== 使用计量模型 ====================

/// 使用配额
///
/// 定义嵌入服务的使用限制
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageQuota {
    /// 配额 ID
    pub id: String,
    /// 租户 ID
    pub tenant_id: String,
    /// 配额类型
    pub quota_type: QuotaType,
    /// 配额周期
    pub period: QuotaPeriod,
    /// 配额限制
    pub limit: i64,
    /// 当前使用量
    pub current_usage: i64,
    /// 周期开始时间
    pub period_start: chrono::DateTime<chrono::Utc>,
    /// 周期结束时间
    pub period_end: chrono::DateTime<chrono::Utc>,
    /// 是否启用
    pub is_active: bool,
    /// 超额策略
    pub overage_policy: OveragePolicy,
    /// 告警阈值（百分比）
    pub alert_thresholds: Vec<i32>,
}

/// 配额类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum QuotaType {
    /// API 调用次数
    ApiCalls,
    /// 数据查询次数
    QueryCount,
    /// 数据传输量（字节）
    DataTransfer,
    /// 活跃嵌入配置数
    ActiveEmbeds,
    /// 活跃令牌数
    ActiveTokens,
    /// 并发连接数
    ConcurrentConnections,
    /// 渲染次数
    RenderCount,
    /// 导出次数
    ExportCount,
}

/// 配额周期
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum QuotaPeriod {
    /// 每小时
    Hourly,
    /// 每天
    Daily,
    /// 每周
    Weekly,
    /// 每月
    Monthly,
    /// 每年
    Yearly,
    /// 无限制
    Unlimited,
}

/// 超额策略
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum OveragePolicy {
    /// 硬限制（超额后拒绝请求）
    HardLimit,
    /// 软限制（超额后降级服务）
    SoftLimit {
        /// 降级后的速率限制
        degraded_rate_limit: i32,
    },
    /// 按量计费（超额后按单价计费）
    PayAsYouGo {
        /// 单位价格
        unit_price: f64,
        /// 计费单位
        unit_size: i64,
    },
    /// 告警（仅发送告警，不限制）
    AlertOnly,
}

/// 使用记录
///
/// 记录单次 API 调用或操作
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageRecord {
    /// 记录 ID
    pub id: String,
    /// 租户 ID
    pub tenant_id: String,
    /// 嵌入配置 ID
    pub embed_config_id: Option<String>,
    /// 令牌 ID
    pub token_id: Option<String>,
    /// 操作类型
    pub operation: UsageOperation,
    /// 资源消耗量
    pub quantity: i64,
    /// 计量单位
    pub unit: UsageUnit,
    /// 元数据
    pub metadata: UsageMetadata,
    /// 记录时间
    pub recorded_at: chrono::DateTime<chrono::Utc>,
}

/// 使用操作类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UsageOperation {
    /// API 调用
    ApiCall,
    /// 数据查询
    DataQuery,
    /// 渲染
    Render,
    /// 导出
    Export,
    /// 令牌生成
    TokenGeneration,
    /// 令牌验证
    TokenValidation,
    /// 事件记录
    EventRecord,
}

/// 计量单位
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UsageUnit {
    /// 次数
    Count,
    /// 字节
    Bytes,
    /// 毫秒
    Milliseconds,
    /// 行数
    Rows,
}

/// 使用元数据
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UsageMetadata {
    /// 客户端 IP
    pub client_ip: Option<String>,
    /// 用户代理
    pub user_agent: Option<String>,
    /// 请求路径
    pub request_path: Option<String>,
    /// 响应时间（毫秒）
    pub response_time_ms: Option<i64>,
    /// 响应状态码
    pub status_code: Option<i32>,
    /// 错误信息
    pub error_message: Option<String>,
    /// 数据集 ID
    pub dataset_id: Option<String>,
    /// 查询哈希（用于去重统计）
    pub query_hash: Option<String>,
    /// 返回行数
    pub row_count: Option<i64>,
    /// 数据大小（字节）
    pub data_size_bytes: Option<i64>,
}

/// 使用摘要
///
/// 汇总统计数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageSummary {
    /// 租户 ID
    pub tenant_id: String,
    /// 嵌入配置 ID（可选）
    pub embed_config_id: Option<String>,
    /// 统计周期
    pub period: QuotaPeriod,
    /// 周期开始时间
    pub period_start: chrono::DateTime<chrono::Utc>,
    /// 周期结束时间
    pub period_end: chrono::DateTime<chrono::Utc>,
    /// API 调用统计
    pub api_calls: ApiCallStats,
    /// 数据查询统计
    pub query_stats: QueryStats,
    /// 渲染统计
    pub render_stats: RenderStats,
    /// 数据传输统计
    pub transfer_stats: TransferStats,
    /// 错误统计
    pub error_stats: ErrorStats,
}

/// API 调用统计
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ApiCallStats {
    /// 总调用次数
    pub total_calls: i64,
    /// 成功次数
    pub success_count: i64,
    /// 失败次数
    pub failure_count: i64,
    /// 平均响应时间（毫秒）
    pub avg_response_time_ms: f64,
    /// P95 响应时间（毫秒）
    pub p95_response_time_ms: f64,
    /// P99 响应时间（毫秒）
    pub p99_response_time_ms: f64,
    /// 按端点统计
    pub by_endpoint: HashMap<String, i64>,
}

/// 查询统计
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct QueryStats {
    /// 总查询次数
    pub total_queries: i64,
    /// 缓存命中次数
    pub cache_hits: i64,
    /// 缓存未命中次数
    pub cache_misses: i64,
    /// 平均查询时间（毫秒）
    pub avg_query_time_ms: f64,
    /// 总返回行数
    pub total_rows_returned: i64,
    /// 按数据集统计
    pub by_dataset: HashMap<String, i64>,
}

/// 渲染统计
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RenderStats {
    /// 总渲染次数
    pub total_renders: i64,
    /// 按格式统计
    pub by_format: HashMap<String, i64>,
    /// 平均渲染时间（毫秒）
    pub avg_render_time_ms: f64,
}

/// 数据传输统计
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TransferStats {
    /// 入站流量（字节）
    pub inbound_bytes: i64,
    /// 出站流量（字节）
    pub outbound_bytes: i64,
    /// 总流量（字节）
    pub total_bytes: i64,
}

/// 错误统计
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ErrorStats {
    /// 总错误数
    pub total_errors: i64,
    /// 按错误类型统计
    pub by_type: HashMap<String, i64>,
    /// 按状态码统计
    pub by_status_code: HashMap<i32, i64>,
}

/// 计量告警
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageAlert {
    /// 告警 ID
    pub id: String,
    /// 租户 ID
    pub tenant_id: String,
    /// 告警类型
    pub alert_type: AlertType,
    /// 配额类型
    pub quota_type: QuotaType,
    /// 当前使用量
    pub current_usage: i64,
    /// 配额限制
    pub quota_limit: i64,
    /// 使用百分比
    pub usage_percentage: f64,
    /// 告警级别
    pub severity: AlertSeverity,
    /// 消息
    pub message: String,
    /// 是否已确认
    pub acknowledged: bool,
    /// 创建时间
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// 告警类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AlertType {
    /// 接近配额
    ApproachingQuota,
    /// 超出配额
    QuotaExceeded,
    /// 异常使用模式
    AnomalousUsage,
    /// 安全告警
    SecurityAlert,
}

/// 告警级别
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AlertSeverity {
    Info,
    Warning,
    Critical,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_embed_config_serialization() {
        let config = EmbedConfig {
            id: "embed-1".to_string(),
            tenant_id: "tenant-1".to_string(),
            name: "Test Embed".to_string(),
            description: Some("A test embed configuration".to_string()),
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

        let json = serde_json::to_string(&config).unwrap();
        assert!(json.contains("Test Embed"));
        assert!(json.contains("dashboard"));
    }

    #[test]
    fn test_token_claims() {
        let claims = TokenClaims {
            sub: "user-1".to_string(),
            iss: "insightflow".to_string(),
            aud: "embed".to_string(),
            iat: 1000,
            exp: 2000,
            jti: "token-1".to_string(),
            embed_id: "embed-1".to_string(),
            resource_id: "dashboard-1".to_string(),
            resource_type: EmbedResourceType::Dashboard,
            permissions: vec![EmbedPermission::View, EmbedPermission::Interact],
            filters: HashMap::new(),
            custom_claims: HashMap::new(),
        };

        let json = serde_json::to_string(&claims).unwrap();
        assert!(json.contains("user-1"));
        assert!(json.contains("view"));
    }

    #[test]
    fn test_rate_limits_default() {
        let limits = RateLimits::default();
        assert_eq!(limits.requests_per_second, 10);
        assert_eq!(limits.requests_per_minute, 300);
    }
}
