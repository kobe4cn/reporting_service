//! 协作服务数据模型
//!
//! 定义工作空间、分享、评论、通知等核心数据结构

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ==================== 工作空间模型 ====================

/// 工作空间
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Workspace {
    pub id: String,
    pub tenant_id: String,
    pub name: String,
    pub description: Option<String>,
    pub owner_id: String,
    pub workspace_type: WorkspaceType,
    pub settings: WorkspaceSettings,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// 工作空间类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum WorkspaceType {
    /// 个人工作空间
    Personal,
    /// 团队工作空间
    Team,
    /// 部门工作空间
    Department,
    /// 项目工作空间
    Project,
}

/// 工作空间设置
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorkspaceSettings {
    pub default_permission: Permission,
    pub allow_external_sharing: bool,
    pub require_approval_for_sharing: bool,
    pub max_members: Option<usize>,
    pub retention_days: Option<i32>,
}

/// 工作空间成员
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceMember {
    pub workspace_id: String,
    pub user_id: String,
    pub role: WorkspaceRole,
    pub joined_at: chrono::DateTime<chrono::Utc>,
    pub invited_by: Option<String>,
}

/// 工作空间角色
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum WorkspaceRole {
    Owner,
    Admin,
    Editor,
    Viewer,
}

// ==================== 资源模型 ====================

/// 可协作资源
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Resource {
    pub id: String,
    pub tenant_id: String,
    pub workspace_id: String,
    pub resource_type: ResourceType,
    pub name: String,
    pub description: Option<String>,
    pub owner_id: String,
    pub parent_id: Option<String>,
    pub tags: Vec<String>,
    pub metadata: HashMap<String, serde_json::Value>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// 资源类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ResourceType {
    Dashboard,
    Report,
    Dataset,
    DataSource,
    Chart,
    Folder,
}

/// 资源权限
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourcePermission {
    pub resource_id: String,
    pub grantee_type: GranteeType,
    pub grantee_id: String,
    pub permission: Permission,
    pub granted_by: String,
    pub granted_at: chrono::DateTime<chrono::Utc>,
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// 受让人类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum GranteeType {
    User,
    Group,
    Role,
    Everyone,
}

/// 权限级别
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Permission {
    #[default]
    None,
    View,
    Edit,
    Admin,
    Owner,
}

// ==================== 分享模型 ====================

/// 分享链接
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShareLink {
    pub id: String,
    pub resource_id: String,
    pub resource_type: ResourceType,
    pub created_by: String,
    pub share_type: ShareType,
    pub permission: Permission,
    pub password_hash: Option<String>,
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
    pub max_views: Option<i32>,
    pub view_count: i32,
    pub is_active: bool,
    pub settings: ShareSettings,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// 分享类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ShareType {
    /// 私密链接（需要登录）
    Private,
    /// 公开链接（任何人可访问）
    Public,
    /// 密码保护链接
    PasswordProtected,
    /// 仅限域内用户
    DomainOnly,
}

/// 分享设置
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ShareSettings {
    pub allow_download: bool,
    pub allow_copy: bool,
    pub show_watermark: bool,
    pub allowed_domains: Vec<String>,
}

/// 分享访问日志
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShareAccessLog {
    pub id: String,
    pub share_link_id: String,
    pub accessor_id: Option<String>,
    pub accessor_ip: String,
    pub accessor_user_agent: Option<String>,
    pub accessed_at: chrono::DateTime<chrono::Utc>,
}

// ==================== 订阅模型 ====================

/// 订阅
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Subscription {
    pub id: String,
    pub tenant_id: String,
    pub resource_id: String,
    pub resource_type: ResourceType,
    pub subscriber_id: String,
    pub subscription_type: SubscriptionType,
    pub schedule: Option<ScheduleConfig>,
    pub delivery_config: DeliveryConfig,
    pub is_active: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// 订阅类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SubscriptionType {
    /// 即时通知（数据更新时）
    Instant,
    /// 定时订阅
    Scheduled,
    /// 告警触发时
    Alert,
}

/// 调度配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleConfig {
    pub cron_expression: String,
    pub timezone: String,
    pub next_run_at: Option<chrono::DateTime<chrono::Utc>>,
    pub last_run_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// 分发配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeliveryConfig {
    pub channels: Vec<DeliveryChannel>,
    pub format: DeliveryFormat,
    pub include_data: bool,
    pub recipients: Vec<String>,
}

/// 分发渠道
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DeliveryChannel {
    Email { to: Vec<String>, cc: Vec<String> },
    Slack { webhook_url: String, channel: String },
    Webhook { url: String, headers: HashMap<String, String> },
    InApp,
}

/// 分发格式
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DeliveryFormat {
    Pdf,
    Excel,
    Csv,
    Html,
    Image,
}

// ==================== 评论模型 ====================

/// 评论
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Comment {
    pub id: String,
    pub resource_id: String,
    pub resource_type: ResourceType,
    pub author_id: String,
    pub parent_id: Option<String>,
    pub content: String,
    pub mentions: Vec<String>,
    pub attachments: Vec<Attachment>,
    pub reactions: Vec<Reaction>,
    pub is_resolved: bool,
    pub resolved_by: Option<String>,
    pub resolved_at: Option<chrono::DateTime<chrono::Utc>>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// 附件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Attachment {
    pub id: String,
    pub name: String,
    pub content_type: String,
    pub size: i64,
    pub url: String,
}

/// 反应（表情）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reaction {
    pub emoji: String,
    pub user_id: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

// ==================== 通知模型 ====================

/// 通知
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Notification {
    pub id: String,
    pub tenant_id: String,
    pub user_id: String,
    pub notification_type: NotificationType,
    pub title: String,
    pub message: String,
    pub data: HashMap<String, serde_json::Value>,
    pub is_read: bool,
    pub read_at: Option<chrono::DateTime<chrono::Utc>>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// 通知类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum NotificationType {
    /// 资源分享
    Share,
    /// 评论提及
    Mention,
    /// 评论回复
    CommentReply,
    /// 订阅内容
    Subscription,
    /// 数据告警
    Alert,
    /// 系统通知
    System,
    /// 权限变更
    PermissionChange,
    /// 工作空间邀请
    WorkspaceInvite,
}

/// 通知偏好
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationPreferences {
    pub user_id: String,
    pub email_enabled: bool,
    pub push_enabled: bool,
    pub in_app_enabled: bool,
    pub digest_frequency: DigestFrequency,
    pub quiet_hours: Option<QuietHours>,
    pub disabled_types: Vec<NotificationType>,
}

/// 摘要频率
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DigestFrequency {
    Instant,
    Hourly,
    Daily,
    Weekly,
    Never,
}

/// 静默时段
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuietHours {
    pub start_hour: u8,
    pub end_hour: u8,
    pub timezone: String,
}

// ==================== 告警模型 ====================

/// 数据告警
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataAlert {
    pub id: String,
    pub tenant_id: String,
    pub name: String,
    pub description: Option<String>,
    pub resource_id: String,
    pub resource_type: ResourceType,
    pub owner_id: String,
    pub condition: AlertCondition,
    pub schedule: ScheduleConfig,
    pub recipients: Vec<String>,
    pub is_active: bool,
    pub last_triggered_at: Option<chrono::DateTime<chrono::Utc>>,
    pub trigger_count: i32,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// 告警条件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertCondition {
    pub field: String,
    pub operator: AlertOperator,
    pub threshold: serde_json::Value,
    pub aggregation: Option<AlertAggregation>,
}

/// 告警操作符
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AlertOperator {
    Equals,
    NotEquals,
    GreaterThan,
    GreaterThanOrEquals,
    LessThan,
    LessThanOrEquals,
    Contains,
    IsNull,
    IsNotNull,
    InRange,
    OutOfRange,
}

/// 告警聚合
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AlertAggregation {
    Sum,
    Avg,
    Min,
    Max,
    Count,
    CountDistinct,
}

/// 告警历史
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertHistory {
    pub id: String,
    pub alert_id: String,
    pub triggered_at: chrono::DateTime<chrono::Utc>,
    pub condition_value: serde_json::Value,
    pub threshold_value: serde_json::Value,
    pub status: AlertStatus,
    pub notified_users: Vec<String>,
}

/// 告警状态
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AlertStatus {
    Triggered,
    Acknowledged,
    Resolved,
    Suppressed,
}

// ==================== 活动日志 ====================

/// 活动日志
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityLog {
    pub id: String,
    pub tenant_id: String,
    pub user_id: String,
    pub action: ActivityAction,
    pub resource_type: ResourceType,
    pub resource_id: String,
    pub resource_name: String,
    pub details: HashMap<String, serde_json::Value>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// 活动操作
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ActivityAction {
    Create,
    Read,
    Update,
    Delete,
    Share,
    Unshare,
    Comment,
    Export,
    Subscribe,
    Unsubscribe,
    Move,
    Copy,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_workspace_serialization() {
        let workspace = Workspace {
            id: "ws-1".to_string(),
            tenant_id: "tenant-1".to_string(),
            name: "Test Workspace".to_string(),
            description: Some("A test workspace".to_string()),
            owner_id: "user-1".to_string(),
            workspace_type: WorkspaceType::Team,
            settings: WorkspaceSettings::default(),
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };

        let json = serde_json::to_string(&workspace).unwrap();
        assert!(json.contains("Test Workspace"));
    }

    #[test]
    fn test_notification_type() {
        let notification = Notification {
            id: "notif-1".to_string(),
            tenant_id: "tenant-1".to_string(),
            user_id: "user-1".to_string(),
            notification_type: NotificationType::Mention,
            title: "You were mentioned".to_string(),
            message: "@user mentioned you in a comment".to_string(),
            data: HashMap::new(),
            is_read: false,
            read_at: None,
            created_at: chrono::Utc::now(),
        };

        let json = serde_json::to_string(&notification).unwrap();
        assert!(json.contains("mention"));
    }
}
