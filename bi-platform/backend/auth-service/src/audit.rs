//! 认证审计日志服务
//!
//! 提供认证相关事件的审计日志记录功能，支持：
//! - 登录/登出事件记录
//! - 密码变更记录
//! - 权限变更记录
//! - 异常访问检测
//! - 合规性报告生成

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::Arc;
use thiserror::Error;
use tracing::{error, info, warn};
use uuid::Uuid;

// ============================================================================
// 错误定义
// ============================================================================

/// 审计服务错误
#[derive(Debug, Error)]
pub enum AuditError {
    #[error("存储错误: {0}")]
    StorageError(String),

    #[error("查询错误: {0}")]
    QueryError(String),

    #[error("序列化错误: {0}")]
    SerializationError(String),
}

// ============================================================================
// 审计事件类型
// ============================================================================

/// 认证事件类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthEventType {
    // 登录相关
    LoginSuccess,
    LoginFailed,
    LoginLocked,
    LogoutSuccess,
    SessionExpired,
    SessionRevoked,

    // Token 相关
    TokenIssued,
    TokenRefreshed,
    TokenRevoked,
    TokenValidationFailed,

    // 密码相关
    PasswordChanged,
    PasswordResetRequested,
    PasswordResetCompleted,
    PasswordResetFailed,

    // 账户相关
    AccountCreated,
    AccountUpdated,
    AccountDeleted,
    AccountLocked,
    AccountUnlocked,
    AccountActivated,
    AccountDeactivated,

    // 权限相关
    RoleAssigned,
    RoleRevoked,
    PermissionGranted,
    PermissionRevoked,

    // SSO 相关
    OAuthLoginSuccess,
    OAuthLoginFailed,
    SamlLoginSuccess,
    SamlLoginFailed,
    SsoLinkCreated,
    SsoLinkRemoved,

    // 安全相关
    MfaEnabled,
    MfaDisabled,
    MfaVerified,
    MfaFailed,
    SuspiciousActivity,
    IpBlocked,
    IpUnblocked,

    // 管理操作
    AdminAction,
    ConfigChanged,
    PolicyUpdated,
}

impl AuthEventType {
    /// 获取事件分类
    pub fn category(&self) -> EventCategory {
        match self {
            AuthEventType::LoginSuccess
            | AuthEventType::LoginFailed
            | AuthEventType::LoginLocked
            | AuthEventType::LogoutSuccess
            | AuthEventType::SessionExpired
            | AuthEventType::SessionRevoked => EventCategory::Session,

            AuthEventType::TokenIssued
            | AuthEventType::TokenRefreshed
            | AuthEventType::TokenRevoked
            | AuthEventType::TokenValidationFailed => EventCategory::Token,

            AuthEventType::PasswordChanged
            | AuthEventType::PasswordResetRequested
            | AuthEventType::PasswordResetCompleted
            | AuthEventType::PasswordResetFailed => EventCategory::Password,

            AuthEventType::AccountCreated
            | AuthEventType::AccountUpdated
            | AuthEventType::AccountDeleted
            | AuthEventType::AccountLocked
            | AuthEventType::AccountUnlocked
            | AuthEventType::AccountActivated
            | AuthEventType::AccountDeactivated => EventCategory::Account,

            AuthEventType::RoleAssigned
            | AuthEventType::RoleRevoked
            | AuthEventType::PermissionGranted
            | AuthEventType::PermissionRevoked => EventCategory::Permission,

            AuthEventType::OAuthLoginSuccess
            | AuthEventType::OAuthLoginFailed
            | AuthEventType::SamlLoginSuccess
            | AuthEventType::SamlLoginFailed
            | AuthEventType::SsoLinkCreated
            | AuthEventType::SsoLinkRemoved => EventCategory::Sso,

            AuthEventType::MfaEnabled
            | AuthEventType::MfaDisabled
            | AuthEventType::MfaVerified
            | AuthEventType::MfaFailed
            | AuthEventType::SuspiciousActivity
            | AuthEventType::IpBlocked
            | AuthEventType::IpUnblocked => EventCategory::Security,

            AuthEventType::AdminAction
            | AuthEventType::ConfigChanged
            | AuthEventType::PolicyUpdated => EventCategory::Admin,
        }
    }

    /// 获取严重性级别
    pub fn severity(&self) -> EventSeverity {
        match self {
            // 信息级别
            AuthEventType::LoginSuccess
            | AuthEventType::LogoutSuccess
            | AuthEventType::TokenIssued
            | AuthEventType::TokenRefreshed
            | AuthEventType::AccountCreated
            | AuthEventType::AccountUpdated
            | AuthEventType::OAuthLoginSuccess
            | AuthEventType::SamlLoginSuccess
            | AuthEventType::MfaVerified => EventSeverity::Info,

            // 警告级别
            AuthEventType::LoginFailed
            | AuthEventType::TokenValidationFailed
            | AuthEventType::PasswordResetRequested
            | AuthEventType::MfaFailed
            | AuthEventType::OAuthLoginFailed
            | AuthEventType::SamlLoginFailed
            | AuthEventType::SessionExpired => EventSeverity::Warning,

            // 高级别
            AuthEventType::LoginLocked
            | AuthEventType::PasswordChanged
            | AuthEventType::PasswordResetCompleted
            | AuthEventType::AccountLocked
            | AuthEventType::AccountDeleted
            | AuthEventType::RoleAssigned
            | AuthEventType::RoleRevoked
            | AuthEventType::PermissionGranted
            | AuthEventType::PermissionRevoked
            | AuthEventType::TokenRevoked
            | AuthEventType::SessionRevoked
            | AuthEventType::MfaEnabled
            | AuthEventType::MfaDisabled
            | AuthEventType::SsoLinkCreated
            | AuthEventType::SsoLinkRemoved
            | AuthEventType::AdminAction
            | AuthEventType::ConfigChanged
            | AuthEventType::PolicyUpdated => EventSeverity::High,

            // 紧急级别
            AuthEventType::PasswordResetFailed
            | AuthEventType::AccountUnlocked
            | AuthEventType::AccountActivated
            | AuthEventType::AccountDeactivated
            | AuthEventType::SuspiciousActivity
            | AuthEventType::IpBlocked
            | AuthEventType::IpUnblocked => EventSeverity::Critical,
        }
    }

    /// 是否需要立即告警
    pub fn requires_alert(&self) -> bool {
        matches!(
            self,
            AuthEventType::LoginLocked
                | AuthEventType::SuspiciousActivity
                | AuthEventType::IpBlocked
                | AuthEventType::AccountLocked
        )
    }
}

/// 事件分类
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventCategory {
    Session,
    Token,
    Password,
    Account,
    Permission,
    Sso,
    Security,
    Admin,
}

/// 事件严重性
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventSeverity {
    Info,
    Warning,
    High,
    Critical,
}

// ============================================================================
// 审计日志条目
// ============================================================================

/// 审计日志条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLogEntry {
    /// 日志 ID
    pub id: String,
    /// 事件类型
    pub event_type: AuthEventType,
    /// 事件分类
    pub category: EventCategory,
    /// 严重性
    pub severity: EventSeverity,
    /// 时间戳
    pub timestamp: DateTime<Utc>,
    /// 用户 ID（如果已知）
    pub user_id: Option<String>,
    /// 用户邮箱（如果已知）
    pub email: Option<String>,
    /// 租户 ID
    pub tenant_id: Option<String>,
    /// 会话 ID
    pub session_id: Option<String>,
    /// 来源 IP 地址
    pub ip_address: Option<String>,
    /// User-Agent
    pub user_agent: Option<String>,
    /// 地理位置
    pub geo_location: Option<GeoLocation>,
    /// 事件是否成功
    pub success: bool,
    /// 失败原因
    pub failure_reason: Option<String>,
    /// 资源类型（如 user, role, permission）
    pub resource_type: Option<String>,
    /// 资源 ID
    pub resource_id: Option<String>,
    /// 操作描述
    pub description: String,
    /// 变更前的值
    pub old_value: Option<serde_json::Value>,
    /// 变更后的值
    pub new_value: Option<serde_json::Value>,
    /// 额外元数据
    pub metadata: Option<serde_json::Value>,
    /// 关联的请求 ID
    pub request_id: Option<String>,
    /// 执行者 ID（管理员操作时与 user_id 不同）
    pub actor_id: Option<String>,
}

impl AuditLogEntry {
    /// 创建新的审计日志条目
    pub fn new(event_type: AuthEventType, description: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            event_type,
            category: event_type.category(),
            severity: event_type.severity(),
            timestamp: Utc::now(),
            user_id: None,
            email: None,
            tenant_id: None,
            session_id: None,
            ip_address: None,
            user_agent: None,
            geo_location: None,
            success: true,
            failure_reason: None,
            resource_type: None,
            resource_id: None,
            description: description.into(),
            old_value: None,
            new_value: None,
            metadata: None,
            request_id: None,
            actor_id: None,
        }
    }

    /// 设置用户信息
    pub fn with_user(mut self, user_id: impl Into<String>, email: Option<String>) -> Self {
        self.user_id = Some(user_id.into());
        self.email = email;
        self
    }

    /// 设置租户
    pub fn with_tenant(mut self, tenant_id: impl Into<String>) -> Self {
        self.tenant_id = Some(tenant_id.into());
        self
    }

    /// 设置会话
    pub fn with_session(mut self, session_id: impl Into<String>) -> Self {
        self.session_id = Some(session_id.into());
        self
    }

    /// 设置客户端信息
    pub fn with_client_info(
        mut self,
        ip_address: Option<String>,
        user_agent: Option<String>,
    ) -> Self {
        self.ip_address = ip_address;
        self.user_agent = user_agent;
        self
    }

    /// 设置地理位置
    pub fn with_geo_location(mut self, geo: GeoLocation) -> Self {
        self.geo_location = Some(geo);
        self
    }

    /// 标记为失败
    pub fn with_failure(mut self, reason: impl Into<String>) -> Self {
        self.success = false;
        self.failure_reason = Some(reason.into());
        self
    }

    /// 设置资源信息
    pub fn with_resource(
        mut self,
        resource_type: impl Into<String>,
        resource_id: impl Into<String>,
    ) -> Self {
        self.resource_type = Some(resource_type.into());
        self.resource_id = Some(resource_id.into());
        self
    }

    /// 设置变更值
    pub fn with_change(mut self, old_value: serde_json::Value, new_value: serde_json::Value) -> Self {
        self.old_value = Some(old_value);
        self.new_value = Some(new_value);
        self
    }

    /// 设置元数据
    pub fn with_metadata(mut self, metadata: serde_json::Value) -> Self {
        self.metadata = Some(metadata);
        self
    }

    /// 设置请求 ID
    pub fn with_request_id(mut self, request_id: impl Into<String>) -> Self {
        self.request_id = Some(request_id.into());
        self
    }

    /// 设置执行者
    pub fn with_actor(mut self, actor_id: impl Into<String>) -> Self {
        self.actor_id = Some(actor_id.into());
        self
    }
}

/// 地理位置信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeoLocation {
    pub country: Option<String>,
    pub country_code: Option<String>,
    pub region: Option<String>,
    pub city: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub timezone: Option<String>,
    pub isp: Option<String>,
}

// ============================================================================
// 查询过滤器
// ============================================================================

/// 审计日志查询过滤器
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AuditLogFilter {
    /// 用户 ID
    pub user_id: Option<String>,
    /// 租户 ID
    pub tenant_id: Option<String>,
    /// 事件类型列表
    pub event_types: Option<Vec<AuthEventType>>,
    /// 事件分类列表
    pub categories: Option<Vec<EventCategory>>,
    /// 最小严重性
    pub min_severity: Option<EventSeverity>,
    /// 开始时间
    pub start_time: Option<DateTime<Utc>>,
    /// 结束时间
    pub end_time: Option<DateTime<Utc>>,
    /// IP 地址
    pub ip_address: Option<String>,
    /// 是否成功
    pub success: Option<bool>,
    /// 资源类型
    pub resource_type: Option<String>,
    /// 资源 ID
    pub resource_id: Option<String>,
    /// 会话 ID
    pub session_id: Option<String>,
    /// 关键词搜索
    pub keyword: Option<String>,
    /// 页码
    pub page: Option<u32>,
    /// 每页数量
    pub page_size: Option<u32>,
}

impl AuditLogFilter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn for_user(mut self, user_id: impl Into<String>) -> Self {
        self.user_id = Some(user_id.into());
        self
    }

    pub fn for_tenant(mut self, tenant_id: impl Into<String>) -> Self {
        self.tenant_id = Some(tenant_id.into());
        self
    }

    pub fn with_event_types(mut self, types: Vec<AuthEventType>) -> Self {
        self.event_types = Some(types);
        self
    }

    pub fn with_categories(mut self, categories: Vec<EventCategory>) -> Self {
        self.categories = Some(categories);
        self
    }

    pub fn with_min_severity(mut self, severity: EventSeverity) -> Self {
        self.min_severity = Some(severity);
        self
    }

    pub fn in_time_range(mut self, start: DateTime<Utc>, end: DateTime<Utc>) -> Self {
        self.start_time = Some(start);
        self.end_time = Some(end);
        self
    }

    pub fn last_hours(mut self, hours: i64) -> Self {
        self.start_time = Some(Utc::now() - Duration::hours(hours));
        self.end_time = Some(Utc::now());
        self
    }

    pub fn last_days(mut self, days: i64) -> Self {
        self.start_time = Some(Utc::now() - Duration::days(days));
        self.end_time = Some(Utc::now());
        self
    }

    pub fn only_failures(mut self) -> Self {
        self.success = Some(false);
        self
    }

    pub fn paginate(mut self, page: u32, page_size: u32) -> Self {
        self.page = Some(page);
        self.page_size = Some(page_size);
        self
    }
}

// ============================================================================
// 审计日志统计
// ============================================================================

/// 审计日志统计
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditStats {
    /// 统计时间范围
    pub time_range: TimeRange,
    /// 总事件数
    pub total_events: u64,
    /// 成功事件数
    pub successful_events: u64,
    /// 失败事件数
    pub failed_events: u64,
    /// 按事件类型统计
    pub by_event_type: HashMap<AuthEventType, u64>,
    /// 按分类统计
    pub by_category: HashMap<EventCategory, u64>,
    /// 按严重性统计
    pub by_severity: HashMap<EventSeverity, u64>,
    /// 活跃用户数
    pub active_users: u64,
    /// 登录成功次数
    pub login_success_count: u64,
    /// 登录失败次数
    pub login_failure_count: u64,
    /// 被锁定的账户数
    pub locked_accounts: u64,
    /// 按小时统计的事件趋势
    pub hourly_trend: Vec<HourlyCount>,
    /// 按 IP 地址统计的登录分布
    pub top_ips: Vec<IpCount>,
    /// 按地区统计
    pub by_region: HashMap<String, u64>,
}

/// 时间范围
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeRange {
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}

/// 按小时统计
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HourlyCount {
    pub hour: DateTime<Utc>,
    pub count: u64,
    pub success_count: u64,
    pub failure_count: u64,
}

/// IP 统计
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IpCount {
    pub ip_address: String,
    pub count: u64,
    pub last_seen: DateTime<Utc>,
    pub geo_location: Option<GeoLocation>,
}

// ============================================================================
// 异常检测
// ============================================================================

/// 安全警报
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityAlert {
    pub id: String,
    pub alert_type: SecurityAlertType,
    pub severity: EventSeverity,
    pub timestamp: DateTime<Utc>,
    pub user_id: Option<String>,
    pub tenant_id: Option<String>,
    pub ip_address: Option<String>,
    pub description: String,
    pub related_events: Vec<String>,
    pub status: AlertStatus,
    pub acknowledged_by: Option<String>,
    pub acknowledged_at: Option<DateTime<Utc>>,
    pub resolution: Option<String>,
}

/// 安全警报类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SecurityAlertType {
    /// 暴力破解尝试
    BruteForceAttempt,
    /// 异常登录地点
    UnusualLoginLocation,
    /// 异常登录时间
    UnusualLoginTime,
    /// 多次失败后成功（可能泄露）
    SuccessAfterMultipleFailures,
    /// 权限提升
    PrivilegeEscalation,
    /// 凭证共享（同一凭证多 IP）
    CredentialSharing,
    /// 被盗凭证（已知泄露数据库）
    CompromisedCredential,
    /// 不可能的旅行（地理位置异常）
    ImpossibleTravel,
    /// 会话劫持
    SessionHijacking,
    /// 敏感操作异常
    SensitiveOperationAnomaly,
}

/// 警报状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AlertStatus {
    /// 新建
    New,
    /// 已确认
    Acknowledged,
    /// 调查中
    Investigating,
    /// 已解决
    Resolved,
    /// 误报
    FalsePositive,
}

// ============================================================================
// 审计服务
// ============================================================================

/// 审计服务配置
#[derive(Debug, Clone, Deserialize)]
pub struct AuditConfig {
    /// 是否启用
    pub enabled: bool,
    /// 日志保留天数
    pub retention_days: u32,
    /// 是否启用异常检测
    pub anomaly_detection_enabled: bool,
    /// 暴力破解检测阈值（失败次数）
    pub brute_force_threshold: u32,
    /// 暴力破解检测时间窗口（分钟）
    pub brute_force_window_minutes: u32,
    /// 是否启用地理位置解析
    pub geo_lookup_enabled: bool,
    /// 敏感操作列表
    pub sensitive_operations: Vec<AuthEventType>,
}

impl Default for AuditConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            retention_days: 90,
            anomaly_detection_enabled: true,
            brute_force_threshold: 5,
            brute_force_window_minutes: 15,
            geo_lookup_enabled: false,
            sensitive_operations: vec![
                AuthEventType::PasswordChanged,
                AuthEventType::RoleAssigned,
                AuthEventType::RoleRevoked,
                AuthEventType::AccountDeleted,
                AuthEventType::AdminAction,
                AuthEventType::ConfigChanged,
            ],
        }
    }
}

/// 审计日志存储接口
#[async_trait::async_trait]
pub trait AuditLogStorage: Send + Sync {
    /// 保存日志条目
    async fn save(&self, entry: &AuditLogEntry) -> Result<(), AuditError>;

    /// 批量保存日志
    async fn save_batch(&self, entries: &[AuditLogEntry]) -> Result<(), AuditError>;

    /// 查询日志
    async fn query(&self, filter: &AuditLogFilter) -> Result<Vec<AuditLogEntry>, AuditError>;

    /// 统计日志
    async fn stats(&self, filter: &AuditLogFilter) -> Result<AuditStats, AuditError>;

    /// 删除过期日志
    async fn delete_expired(&self, before: DateTime<Utc>) -> Result<u64, AuditError>;
}

/// 审计服务
pub struct AuditService {
    config: AuditConfig,
    storage: Arc<dyn AuditLogStorage>,
    /// 最近的事件缓存（用于异常检测）
    recent_events: std::sync::RwLock<HashMap<String, Vec<RecentEvent>>>,
    /// 告警回调
    alert_handlers: Vec<Box<dyn Fn(&SecurityAlert) + Send + Sync>>,
}

#[derive(Debug, Clone)]
struct RecentEvent {
    event_type: AuthEventType,
    timestamp: DateTime<Utc>,
    ip_address: Option<String>,
    success: bool,
}

impl AuditService {
    /// 创建审计服务
    pub fn new(config: AuditConfig, storage: Arc<dyn AuditLogStorage>) -> Self {
        Self {
            config,
            storage,
            recent_events: std::sync::RwLock::new(HashMap::new()),
            alert_handlers: Vec::new(),
        }
    }

    /// 添加告警处理器
    pub fn add_alert_handler<F>(&mut self, handler: F)
    where
        F: Fn(&SecurityAlert) + Send + Sync + 'static,
    {
        self.alert_handlers.push(Box::new(handler));
    }

    /// 记录审计事件
    pub async fn log(&self, entry: AuditLogEntry) -> Result<(), AuditError> {
        if !self.config.enabled {
            return Ok(());
        }

        // 保存到存储
        self.storage.save(&entry).await?;

        // 更新最近事件缓存
        self.update_recent_events(&entry);

        // 检查是否需要告警
        if entry.event_type.requires_alert() && !entry.success {
            self.check_and_raise_alert(&entry).await;
        }

        // 异常检测
        if self.config.anomaly_detection_enabled {
            self.detect_anomalies(&entry).await;
        }

        info!(
            event_type = ?entry.event_type,
            user_id = ?entry.user_id,
            success = %entry.success,
            "Audit event logged"
        );

        Ok(())
    }

    /// 批量记录
    pub async fn log_batch(&self, entries: Vec<AuditLogEntry>) -> Result<(), AuditError> {
        if !self.config.enabled {
            return Ok(());
        }

        self.storage.save_batch(&entries).await?;

        for entry in &entries {
            self.update_recent_events(entry);
        }

        info!(count = %entries.len(), "Batch audit events logged");
        Ok(())
    }

    /// 查询审计日志
    pub async fn query(&self, filter: &AuditLogFilter) -> Result<Vec<AuditLogEntry>, AuditError> {
        self.storage.query(filter).await
    }

    /// 获取统计信息
    pub async fn get_stats(&self, filter: &AuditLogFilter) -> Result<AuditStats, AuditError> {
        self.storage.stats(filter).await
    }

    /// 获取用户活动日志
    pub async fn get_user_activity(
        &self,
        user_id: &str,
        days: i64,
    ) -> Result<Vec<AuditLogEntry>, AuditError> {
        let filter = AuditLogFilter::new()
            .for_user(user_id)
            .last_days(days);
        self.storage.query(&filter).await
    }

    /// 获取租户活动日志
    pub async fn get_tenant_activity(
        &self,
        tenant_id: &str,
        days: i64,
    ) -> Result<Vec<AuditLogEntry>, AuditError> {
        let filter = AuditLogFilter::new()
            .for_tenant(tenant_id)
            .last_days(days);
        self.storage.query(&filter).await
    }

    /// 获取安全事件
    pub async fn get_security_events(
        &self,
        hours: i64,
    ) -> Result<Vec<AuditLogEntry>, AuditError> {
        let filter = AuditLogFilter::new()
            .with_categories(vec![EventCategory::Security])
            .last_hours(hours);
        self.storage.query(&filter).await
    }

    /// 获取失败的登录尝试
    pub async fn get_failed_logins(
        &self,
        hours: i64,
    ) -> Result<Vec<AuditLogEntry>, AuditError> {
        let filter = AuditLogFilter::new()
            .with_event_types(vec![AuthEventType::LoginFailed])
            .last_hours(hours)
            .only_failures();
        self.storage.query(&filter).await
    }

    /// 清理过期日志
    pub async fn cleanup_expired(&self) -> Result<u64, AuditError> {
        let cutoff = Utc::now() - Duration::days(self.config.retention_days as i64);
        let deleted = self.storage.delete_expired(cutoff).await?;
        info!(deleted = %deleted, "Expired audit logs cleaned up");
        Ok(deleted)
    }

    /// 更新最近事件缓存
    fn update_recent_events(&self, entry: &AuditLogEntry) {
        if let Some(user_id) = &entry.user_id {
            let mut cache = self.recent_events.write().unwrap();
            let events = cache.entry(user_id.clone()).or_default();

            events.push(RecentEvent {
                event_type: entry.event_type,
                timestamp: entry.timestamp,
                ip_address: entry.ip_address.clone(),
                success: entry.success,
            });

            // 保留最近 1 小时的事件
            let cutoff = Utc::now() - Duration::hours(1);
            events.retain(|e| e.timestamp > cutoff);

            // 限制缓存大小
            if events.len() > 100 {
                events.drain(0..50);
            }
        }
    }

    /// 检查并触发告警
    async fn check_and_raise_alert(&self, entry: &AuditLogEntry) {
        let alert = SecurityAlert {
            id: Uuid::new_v4().to_string(),
            alert_type: match entry.event_type {
                AuthEventType::LoginLocked => SecurityAlertType::BruteForceAttempt,
                AuthEventType::SuspiciousActivity => SecurityAlertType::SensitiveOperationAnomaly,
                _ => return,
            },
            severity: entry.severity,
            timestamp: Utc::now(),
            user_id: entry.user_id.clone(),
            tenant_id: entry.tenant_id.clone(),
            ip_address: entry.ip_address.clone(),
            description: entry.description.clone(),
            related_events: vec![entry.id.clone()],
            status: AlertStatus::New,
            acknowledged_by: None,
            acknowledged_at: None,
            resolution: None,
        };

        // 调用所有告警处理器
        for handler in &self.alert_handlers {
            handler(&alert);
        }

        warn!(
            alert_type = ?alert.alert_type,
            user_id = ?alert.user_id,
            "Security alert raised"
        );
    }

    /// 异常检测
    async fn detect_anomalies(&self, entry: &AuditLogEntry) {
        if let Some(user_id) = &entry.user_id {
            // 检测暴力破解
            self.detect_brute_force(user_id, entry).await;

            // 检测凭证共享（多 IP 登录）
            self.detect_credential_sharing(user_id, entry).await;
        }
    }

    /// 检测暴力破解
    async fn detect_brute_force(&self, user_id: &str, entry: &AuditLogEntry) {
        if !matches!(entry.event_type, AuthEventType::LoginFailed) {
            return;
        }

        let cache = self.recent_events.read().unwrap();
        if let Some(events) = cache.get(user_id) {
            let window_start = Utc::now() - Duration::minutes(self.config.brute_force_window_minutes as i64);
            let failed_count = events
                .iter()
                .filter(|e| {
                    e.timestamp > window_start
                        && matches!(e.event_type, AuthEventType::LoginFailed)
                        && !e.success
                })
                .count();

            if failed_count >= self.config.brute_force_threshold as usize {
                let alert = SecurityAlert {
                    id: Uuid::new_v4().to_string(),
                    alert_type: SecurityAlertType::BruteForceAttempt,
                    severity: EventSeverity::Critical,
                    timestamp: Utc::now(),
                    user_id: Some(user_id.to_string()),
                    tenant_id: entry.tenant_id.clone(),
                    ip_address: entry.ip_address.clone(),
                    description: format!(
                        "Detected {} failed login attempts in {} minutes for user {}",
                        failed_count,
                        self.config.brute_force_window_minutes,
                        user_id
                    ),
                    related_events: vec![entry.id.clone()],
                    status: AlertStatus::New,
                    acknowledged_by: None,
                    acknowledged_at: None,
                    resolution: None,
                };

                for handler in &self.alert_handlers {
                    handler(&alert);
                }

                warn!(
                    user_id = %user_id,
                    failed_count = %failed_count,
                    "Brute force attempt detected"
                );
            }
        }
    }

    /// 检测凭证共享
    async fn detect_credential_sharing(&self, user_id: &str, entry: &AuditLogEntry) {
        if !matches!(entry.event_type, AuthEventType::LoginSuccess) {
            return;
        }

        let cache = self.recent_events.read().unwrap();
        if let Some(events) = cache.get(user_id) {
            let window_start = Utc::now() - Duration::hours(1);
            let unique_ips: std::collections::HashSet<_> = events
                .iter()
                .filter(|e| {
                    e.timestamp > window_start
                        && matches!(e.event_type, AuthEventType::LoginSuccess)
                        && e.success
                })
                .filter_map(|e| e.ip_address.as_ref())
                .collect();

            // 如果同一用户在 1 小时内从超过 3 个不同 IP 登录
            if unique_ips.len() > 3 {
                let alert = SecurityAlert {
                    id: Uuid::new_v4().to_string(),
                    alert_type: SecurityAlertType::CredentialSharing,
                    severity: EventSeverity::High,
                    timestamp: Utc::now(),
                    user_id: Some(user_id.to_string()),
                    tenant_id: entry.tenant_id.clone(),
                    ip_address: entry.ip_address.clone(),
                    description: format!(
                        "User {} logged in from {} different IPs in the last hour",
                        user_id,
                        unique_ips.len()
                    ),
                    related_events: vec![entry.id.clone()],
                    status: AlertStatus::New,
                    acknowledged_by: None,
                    acknowledged_at: None,
                    resolution: None,
                };

                for handler in &self.alert_handlers {
                    handler(&alert);
                }

                warn!(
                    user_id = %user_id,
                    ip_count = %unique_ips.len(),
                    "Potential credential sharing detected"
                );
            }
        }
    }
}

// ============================================================================
// 便捷构建器
// ============================================================================

/// 审计日志构建器
pub struct AuditLogBuilder {
    entry: AuditLogEntry,
}

impl AuditLogBuilder {
    /// 创建登录成功日志
    pub fn login_success(user_id: &str, email: &str) -> Self {
        let entry = AuditLogEntry::new(
            AuthEventType::LoginSuccess,
            format!("User {} logged in successfully", email),
        )
        .with_user(user_id, Some(email.to_string()));
        Self { entry }
    }

    /// 创建登录失败日志
    pub fn login_failed(email: &str, reason: &str) -> Self {
        let entry = AuditLogEntry::new(
            AuthEventType::LoginFailed,
            format!("Login failed for {}: {}", email, reason),
        )
        .with_failure(reason);
        Self { entry }
    }

    /// 创建登出日志
    pub fn logout(user_id: &str, email: &str) -> Self {
        let entry = AuditLogEntry::new(
            AuthEventType::LogoutSuccess,
            format!("User {} logged out", email),
        )
        .with_user(user_id, Some(email.to_string()));
        Self { entry }
    }

    /// 创建密码变更日志
    pub fn password_changed(user_id: &str, email: &str) -> Self {
        let entry = AuditLogEntry::new(
            AuthEventType::PasswordChanged,
            format!("Password changed for user {}", email),
        )
        .with_user(user_id, Some(email.to_string()));
        Self { entry }
    }

    /// 创建角色变更日志
    pub fn role_changed(
        user_id: &str,
        actor_id: &str,
        old_role: &str,
        new_role: &str,
    ) -> Self {
        let entry = AuditLogEntry::new(
            AuthEventType::RoleAssigned,
            format!("Role changed from {} to {} for user {}", old_role, new_role, user_id),
        )
        .with_user(user_id, None)
        .with_actor(actor_id)
        .with_change(
            serde_json::json!({ "role": old_role }),
            serde_json::json!({ "role": new_role }),
        );
        Self { entry }
    }

    /// 设置租户
    pub fn tenant(mut self, tenant_id: &str) -> Self {
        self.entry = self.entry.with_tenant(tenant_id);
        self
    }

    /// 设置会话
    pub fn session(mut self, session_id: &str) -> Self {
        self.entry = self.entry.with_session(session_id);
        self
    }

    /// 设置客户端信息
    pub fn client_info(mut self, ip: Option<String>, user_agent: Option<String>) -> Self {
        self.entry = self.entry.with_client_info(ip, user_agent);
        self
    }

    /// 设置请求 ID
    pub fn request_id(mut self, request_id: &str) -> Self {
        self.entry = self.entry.with_request_id(request_id);
        self
    }

    /// 构建日志条目
    pub fn build(self) -> AuditLogEntry {
        self.entry
    }
}

// ============================================================================
// 内存存储实现（用于测试）
// ============================================================================

/// 内存审计日志存储（用于测试和开发）
pub struct InMemoryAuditStorage {
    entries: std::sync::RwLock<Vec<AuditLogEntry>>,
    max_entries: usize,
}

impl InMemoryAuditStorage {
    pub fn new(max_entries: usize) -> Self {
        Self {
            entries: std::sync::RwLock::new(Vec::new()),
            max_entries,
        }
    }
}

#[async_trait::async_trait]
impl AuditLogStorage for InMemoryAuditStorage {
    async fn save(&self, entry: &AuditLogEntry) -> Result<(), AuditError> {
        let mut entries = self.entries.write().unwrap();
        if entries.len() >= self.max_entries {
            entries.remove(0);
        }
        entries.push(entry.clone());
        Ok(())
    }

    async fn save_batch(&self, new_entries: &[AuditLogEntry]) -> Result<(), AuditError> {
        let mut entries = self.entries.write().unwrap();
        for entry in new_entries {
            if entries.len() >= self.max_entries {
                entries.remove(0);
            }
            entries.push(entry.clone());
        }
        Ok(())
    }

    async fn query(&self, filter: &AuditLogFilter) -> Result<Vec<AuditLogEntry>, AuditError> {
        let entries = self.entries.read().unwrap();
        let mut results: Vec<_> = entries
            .iter()
            .filter(|e| {
                // 应用过滤条件
                if let Some(user_id) = &filter.user_id {
                    if e.user_id.as_ref() != Some(user_id) {
                        return false;
                    }
                }
                if let Some(tenant_id) = &filter.tenant_id {
                    if e.tenant_id.as_ref() != Some(tenant_id) {
                        return false;
                    }
                }
                if let Some(types) = &filter.event_types {
                    if !types.contains(&e.event_type) {
                        return false;
                    }
                }
                if let Some(categories) = &filter.categories {
                    if !categories.contains(&e.category) {
                        return false;
                    }
                }
                if let Some(min_severity) = &filter.min_severity {
                    if e.severity < *min_severity {
                        return false;
                    }
                }
                if let Some(start) = &filter.start_time {
                    if e.timestamp < *start {
                        return false;
                    }
                }
                if let Some(end) = &filter.end_time {
                    if e.timestamp > *end {
                        return false;
                    }
                }
                if let Some(success) = filter.success {
                    if e.success != success {
                        return false;
                    }
                }
                true
            })
            .cloned()
            .collect();

        // 按时间倒序
        results.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));

        // 分页
        let page = filter.page.unwrap_or(1) as usize;
        let page_size = filter.page_size.unwrap_or(50) as usize;
        let start = (page - 1) * page_size;
        let end = start + page_size;

        Ok(results.into_iter().skip(start).take(page_size).collect())
    }

    async fn stats(&self, filter: &AuditLogFilter) -> Result<AuditStats, AuditError> {
        let entries = self.entries.read().unwrap();

        let start_time = filter.start_time.unwrap_or(Utc::now() - Duration::days(7));
        let end_time = filter.end_time.unwrap_or(Utc::now());

        let filtered: Vec<_> = entries
            .iter()
            .filter(|e| e.timestamp >= start_time && e.timestamp <= end_time)
            .collect();

        let total_events = filtered.len() as u64;
        let successful_events = filtered.iter().filter(|e| e.success).count() as u64;
        let failed_events = total_events - successful_events;

        let mut by_event_type = HashMap::new();
        let mut by_category = HashMap::new();
        let mut by_severity = HashMap::new();

        for entry in &filtered {
            *by_event_type.entry(entry.event_type).or_insert(0) += 1;
            *by_category.entry(entry.category).or_insert(0) += 1;
            *by_severity.entry(entry.severity).or_insert(0) += 1;
        }

        let active_users = filtered
            .iter()
            .filter_map(|e| e.user_id.as_ref())
            .collect::<std::collections::HashSet<_>>()
            .len() as u64;

        let login_success_count = filtered
            .iter()
            .filter(|e| matches!(e.event_type, AuthEventType::LoginSuccess))
            .count() as u64;

        let login_failure_count = filtered
            .iter()
            .filter(|e| matches!(e.event_type, AuthEventType::LoginFailed))
            .count() as u64;

        let locked_accounts = filtered
            .iter()
            .filter(|e| matches!(e.event_type, AuthEventType::AccountLocked))
            .count() as u64;

        Ok(AuditStats {
            time_range: TimeRange {
                start: start_time,
                end: end_time,
            },
            total_events,
            successful_events,
            failed_events,
            by_event_type,
            by_category,
            by_severity,
            active_users,
            login_success_count,
            login_failure_count,
            locked_accounts,
            hourly_trend: vec![],
            top_ips: vec![],
            by_region: HashMap::new(),
        })
    }

    async fn delete_expired(&self, before: DateTime<Utc>) -> Result<u64, AuditError> {
        let mut entries = self.entries.write().unwrap();
        let original_count = entries.len();
        entries.retain(|e| e.timestamp >= before);
        Ok((original_count - entries.len()) as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_event_type_categorization() {
        assert_eq!(AuthEventType::LoginSuccess.category(), EventCategory::Session);
        assert_eq!(AuthEventType::PasswordChanged.category(), EventCategory::Password);
        assert_eq!(AuthEventType::RoleAssigned.category(), EventCategory::Permission);
    }

    #[test]
    fn test_event_severity() {
        assert_eq!(AuthEventType::LoginSuccess.severity(), EventSeverity::Info);
        assert_eq!(AuthEventType::LoginFailed.severity(), EventSeverity::Warning);
        assert_eq!(AuthEventType::PasswordChanged.severity(), EventSeverity::High);
        assert_eq!(AuthEventType::SuspiciousActivity.severity(), EventSeverity::Critical);
    }

    #[test]
    fn test_audit_log_builder() {
        let entry = AuditLogBuilder::login_success("user-123", "test@example.com")
            .tenant("tenant-1")
            .session("session-456")
            .client_info(Some("192.168.1.1".to_string()), Some("Mozilla/5.0".to_string()))
            .build();

        assert_eq!(entry.event_type, AuthEventType::LoginSuccess);
        assert_eq!(entry.user_id, Some("user-123".to_string()));
        assert_eq!(entry.tenant_id, Some("tenant-1".to_string()));
        assert!(entry.success);
    }

    #[test]
    fn test_audit_log_filter() {
        let filter = AuditLogFilter::new()
            .for_user("user-123")
            .for_tenant("tenant-1")
            .with_event_types(vec![AuthEventType::LoginSuccess, AuthEventType::LoginFailed])
            .last_days(7)
            .paginate(1, 50);

        assert_eq!(filter.user_id, Some("user-123".to_string()));
        assert_eq!(filter.page, Some(1));
        assert_eq!(filter.page_size, Some(50));
    }

    #[tokio::test]
    async fn test_in_memory_storage() {
        let storage = InMemoryAuditStorage::new(100);

        let entry = AuditLogBuilder::login_success("user-123", "test@example.com")
            .tenant("tenant-1")
            .build();

        storage.save(&entry).await.unwrap();

        let filter = AuditLogFilter::new().for_user("user-123");
        let results = storage.query(&filter).await.unwrap();

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].user_id, Some("user-123".to_string()));
    }

    #[tokio::test]
    async fn test_audit_service() {
        let storage = Arc::new(InMemoryAuditStorage::new(100));
        let config = AuditConfig::default();
        let service = AuditService::new(config, storage);

        let entry = AuditLogBuilder::login_success("user-123", "test@example.com").build();
        service.log(entry).await.unwrap();

        let entries = service.get_user_activity("user-123", 1).await.unwrap();
        assert_eq!(entries.len(), 1);
    }
}
