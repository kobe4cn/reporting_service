//! 增强通知系统模块
//!
//! 提供通知偏好设置、消息摘要、多渠道投递等高级功能

use crate::models::*;
use chrono::Timelike;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::RwLock;

/// 通知模块错误
#[derive(Debug, Error)]
pub enum NotificationError {
    #[error("通知未找到: {0}")]
    NotFound(String),

    #[error("用户未找到: {0}")]
    UserNotFound(String),

    #[error("投递失败: {0}")]
    DeliveryFailed(String),

    #[error("存储错误: {0}")]
    StorageError(String),
}

/// 批量通知请求
#[derive(Debug, Clone, Deserialize)]
pub struct BatchNotificationRequest {
    /// 接收用户列表
    pub user_ids: Vec<String>,
    /// 通知类型
    pub notification_type: NotificationType,
    /// 标题
    pub title: String,
    /// 消息内容
    pub message: String,
    /// 附加数据
    pub data: HashMap<String, serde_json::Value>,
    /// 是否推送
    pub push: bool,
    /// 是否发送邮件
    pub email: bool,
}

/// 通知摘要
#[derive(Debug, Clone, Serialize)]
pub struct NotificationDigest {
    /// 用户 ID
    pub user_id: String,
    /// 摘要周期
    pub period: DigestPeriod,
    /// 摘要开始时间
    pub period_start: chrono::DateTime<chrono::Utc>,
    /// 摘要结束时间
    pub period_end: chrono::DateTime<chrono::Utc>,
    /// 按类型分组的通知数量
    pub counts_by_type: HashMap<String, usize>,
    /// 总数量
    pub total_count: usize,
    /// 高亮通知（重要的几条）
    pub highlights: Vec<Notification>,
    /// 未读数量
    pub unread_count: usize,
}

/// 摘要周期
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DigestPeriod {
    Hourly,
    Daily,
    Weekly,
}

/// 通知渠道配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationChannelConfig {
    /// 用户 ID
    pub user_id: String,
    /// 邮件配置
    pub email: EmailChannelConfig,
    /// 推送配置
    pub push: PushChannelConfig,
    /// Webhook 配置
    pub webhook: Option<WebhookChannelConfig>,
    /// Slack 配置
    pub slack: Option<SlackChannelConfig>,
}

/// 邮件渠道配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailChannelConfig {
    pub enabled: bool,
    pub address: String,
    pub digest_only: bool,
}

/// 推送渠道配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PushChannelConfig {
    pub enabled: bool,
    pub device_tokens: Vec<String>,
}

/// Webhook 渠道配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebhookChannelConfig {
    pub enabled: bool,
    pub url: String,
    pub headers: HashMap<String, String>,
}

/// Slack 渠道配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SlackChannelConfig {
    pub enabled: bool,
    pub webhook_url: String,
    pub channel: String,
}

/// 通知偏好（扩展版）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtendedNotificationPreferences {
    pub user_id: String,
    /// 全局开关
    pub enabled: bool,
    /// 各类型通知的开关
    pub type_settings: HashMap<String, TypeNotificationSettings>,
    /// 静默时段
    pub quiet_hours: Option<QuietHours>,
    /// 摘要频率
    pub digest_frequency: DigestFrequency,
    /// 渠道配置
    pub channels: NotificationChannelConfig,
    /// 更新时间
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// 类型通知设置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypeNotificationSettings {
    pub enabled: bool,
    pub email: bool,
    pub push: bool,
    pub in_app: bool,
}

impl Default for TypeNotificationSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            email: true,
            push: true,
            in_app: true,
        }
    }
}

/// 通知统计
#[derive(Debug, Clone, Serialize)]
pub struct NotificationStats {
    /// 总通知数
    pub total: usize,
    /// 未读数
    pub unread: usize,
    /// 按类型统计
    pub by_type: HashMap<String, usize>,
    /// 今日通知数
    pub today_count: usize,
    /// 本周通知数
    pub week_count: usize,
}

/// 通知仓储扩展
pub struct NotificationRepository {
    notifications: RwLock<HashMap<String, Notification>>,
    preferences: RwLock<HashMap<String, ExtendedNotificationPreferences>>,
    channel_configs: RwLock<HashMap<String, NotificationChannelConfig>>,
}

impl NotificationRepository {
    pub fn new() -> Self {
        Self {
            notifications: RwLock::new(HashMap::new()),
            preferences: RwLock::new(HashMap::new()),
            channel_configs: RwLock::new(HashMap::new()),
        }
    }

    /// 创建通知
    pub async fn create(&self, notification: Notification) -> Result<Notification, NotificationError> {
        let mut notifications = self.notifications.write().await;
        notifications.insert(notification.id.clone(), notification.clone());
        Ok(notification)
    }

    /// 批量创建通知
    pub async fn create_batch(&self, notifications: Vec<Notification>) -> Result<Vec<Notification>, NotificationError> {
        let mut store = self.notifications.write().await;
        for notification in &notifications {
            store.insert(notification.id.clone(), notification.clone());
        }
        Ok(notifications)
    }

    /// 获取通知
    pub async fn get(&self, id: &str) -> Result<Notification, NotificationError> {
        let notifications = self.notifications.read().await;
        notifications
            .get(id)
            .cloned()
            .ok_or_else(|| NotificationError::NotFound(id.to_string()))
    }

    /// 获取用户通知列表
    pub async fn list_by_user(
        &self,
        user_id: &str,
        unread_only: bool,
        notification_type: Option<NotificationType>,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<Notification>, NotificationError> {
        let notifications = self.notifications.read().await;

        let mut result: Vec<Notification> = notifications
            .values()
            .filter(|n| n.user_id == user_id)
            .filter(|n| !unread_only || !n.is_read)
            .filter(|n| {
                if let Some(ref t) = notification_type {
                    &n.notification_type == t
                } else {
                    true
                }
            })
            .cloned()
            .collect();

        result.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        Ok(result.into_iter().skip(offset).take(limit).collect())
    }

    /// 标记已读
    pub async fn mark_as_read(&self, id: &str) -> Result<Notification, NotificationError> {
        let mut notifications = self.notifications.write().await;
        if let Some(notification) = notifications.get_mut(id) {
            notification.is_read = true;
            notification.read_at = Some(chrono::Utc::now());
            Ok(notification.clone())
        } else {
            Err(NotificationError::NotFound(id.to_string()))
        }
    }

    /// 批量标记已读
    pub async fn mark_batch_as_read(&self, ids: &[String]) -> Result<usize, NotificationError> {
        let mut notifications = self.notifications.write().await;
        let now = chrono::Utc::now();
        let mut count = 0;

        for id in ids {
            if let Some(notification) = notifications.get_mut(id) {
                if !notification.is_read {
                    notification.is_read = true;
                    notification.read_at = Some(now);
                    count += 1;
                }
            }
        }

        Ok(count)
    }

    /// 标记所有已读
    pub async fn mark_all_as_read(&self, user_id: &str) -> Result<usize, NotificationError> {
        let mut notifications = self.notifications.write().await;
        let now = chrono::Utc::now();
        let mut count = 0;

        for notification in notifications.values_mut() {
            if notification.user_id == user_id && !notification.is_read {
                notification.is_read = true;
                notification.read_at = Some(now);
                count += 1;
            }
        }

        Ok(count)
    }

    /// 删除通知
    pub async fn delete(&self, id: &str) -> Result<(), NotificationError> {
        let mut notifications = self.notifications.write().await;
        notifications.remove(id);
        Ok(())
    }

    /// 清理旧通知
    pub async fn cleanup(&self, before: chrono::DateTime<chrono::Utc>) -> Result<usize, NotificationError> {
        let mut notifications = self.notifications.write().await;
        let original_len = notifications.len();
        notifications.retain(|_, n| n.created_at >= before);
        Ok(original_len - notifications.len())
    }

    /// 获取未读数量
    pub async fn get_unread_count(&self, user_id: &str) -> Result<usize, NotificationError> {
        let notifications = self.notifications.read().await;
        Ok(notifications
            .values()
            .filter(|n| n.user_id == user_id && !n.is_read)
            .count())
    }

    /// 获取偏好设置
    pub async fn get_preferences(&self, user_id: &str) -> Result<ExtendedNotificationPreferences, NotificationError> {
        let preferences = self.preferences.read().await;
        Ok(preferences.get(user_id).cloned().unwrap_or_else(|| self.default_preferences(user_id)))
    }

    /// 更新偏好设置
    pub async fn update_preferences(
        &self,
        preferences: ExtendedNotificationPreferences,
    ) -> Result<ExtendedNotificationPreferences, NotificationError> {
        let mut prefs = self.preferences.write().await;
        prefs.insert(preferences.user_id.clone(), preferences.clone());
        Ok(preferences)
    }

    /// 默认偏好设置
    fn default_preferences(&self, user_id: &str) -> ExtendedNotificationPreferences {
        ExtendedNotificationPreferences {
            user_id: user_id.to_string(),
            enabled: true,
            type_settings: HashMap::new(),
            quiet_hours: None,
            digest_frequency: DigestFrequency::Instant,
            channels: NotificationChannelConfig {
                user_id: user_id.to_string(),
                email: EmailChannelConfig {
                    enabled: true,
                    address: String::new(),
                    digest_only: false,
                },
                push: PushChannelConfig {
                    enabled: true,
                    device_tokens: vec![],
                },
                webhook: None,
                slack: None,
            },
            updated_at: chrono::Utc::now(),
        }
    }
}

impl Default for NotificationRepository {
    fn default() -> Self {
        Self::new()
    }
}

/// 通知服务
pub struct NotificationService {
    repository: Arc<NotificationRepository>,
}

impl NotificationService {
    pub fn new(repository: Arc<NotificationRepository>) -> Self {
        Self { repository }
    }

    /// 发送通知
    pub async fn send_notification(
        &self,
        tenant_id: &str,
        user_id: &str,
        notification_type: NotificationType,
        title: &str,
        message: &str,
        data: HashMap<String, serde_json::Value>,
    ) -> Result<Notification, NotificationError> {
        // 检查用户偏好
        let prefs = self.repository.get_preferences(user_id).await?;

        if !prefs.enabled {
            return Err(NotificationError::DeliveryFailed("用户已禁用通知".to_string()));
        }

        // 检查类型设置
        let type_key = format!("{:?}", notification_type).to_lowercase();
        if let Some(type_setting) = prefs.type_settings.get(&type_key) {
            if !type_setting.enabled {
                return Err(NotificationError::DeliveryFailed("用户已禁用此类型通知".to_string()));
            }
        }

        // 检查静默时段
        if let Some(ref quiet_hours) = prefs.quiet_hours {
            if self.is_in_quiet_hours(quiet_hours) {
                // 静默时段内，只创建通知但不推送
            }
        }

        let notification = Notification {
            id: uuid::Uuid::new_v4().to_string(),
            tenant_id: tenant_id.to_string(),
            user_id: user_id.to_string(),
            notification_type,
            title: title.to_string(),
            message: message.to_string(),
            data,
            is_read: false,
            read_at: None,
            created_at: chrono::Utc::now(),
        };

        self.repository.create(notification).await
    }

    /// 批量发送通知
    pub async fn send_batch_notifications(
        &self,
        tenant_id: &str,
        request: BatchNotificationRequest,
    ) -> Result<Vec<Notification>, NotificationError> {
        let mut notifications = Vec::new();

        for user_id in &request.user_ids {
            let notification = Notification {
                id: uuid::Uuid::new_v4().to_string(),
                tenant_id: tenant_id.to_string(),
                user_id: user_id.clone(),
                notification_type: request.notification_type,
                title: request.title.clone(),
                message: request.message.clone(),
                data: request.data.clone(),
                is_read: false,
                read_at: None,
                created_at: chrono::Utc::now(),
            };
            notifications.push(notification);
        }

        self.repository.create_batch(notifications).await
    }

    /// 获取用户通知
    pub async fn get_user_notifications(
        &self,
        user_id: &str,
        unread_only: bool,
        notification_type: Option<NotificationType>,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<Notification>, NotificationError> {
        self.repository
            .list_by_user(user_id, unread_only, notification_type, limit, offset)
            .await
    }

    /// 标记已读
    pub async fn mark_as_read(&self, notification_id: &str) -> Result<Notification, NotificationError> {
        self.repository.mark_as_read(notification_id).await
    }

    /// 批量标记已读
    pub async fn mark_batch_as_read(&self, ids: &[String]) -> Result<usize, NotificationError> {
        self.repository.mark_batch_as_read(ids).await
    }

    /// 标记所有已读
    pub async fn mark_all_as_read(&self, user_id: &str) -> Result<usize, NotificationError> {
        self.repository.mark_all_as_read(user_id).await
    }

    /// 删除通知
    pub async fn delete_notification(&self, notification_id: &str) -> Result<(), NotificationError> {
        self.repository.delete(notification_id).await
    }

    /// 获取未读数量
    pub async fn get_unread_count(&self, user_id: &str) -> Result<usize, NotificationError> {
        self.repository.get_unread_count(user_id).await
    }

    /// 获取通知统计
    pub async fn get_notification_stats(&self, user_id: &str) -> Result<NotificationStats, NotificationError> {
        let notifications = self
            .repository
            .list_by_user(user_id, false, None, 10000, 0)
            .await?;

        let now = chrono::Utc::now();
        let today_start = now.date_naive().and_hms_opt(0, 0, 0).unwrap();
        let today_start_utc = chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(today_start, chrono::Utc);
        let week_start = now - chrono::Duration::days(7);

        let mut by_type: HashMap<String, usize> = HashMap::new();
        let mut unread = 0;
        let mut today_count = 0;
        let mut week_count = 0;

        for notification in &notifications {
            let type_key = format!("{:?}", notification.notification_type).to_lowercase();
            *by_type.entry(type_key).or_insert(0) += 1;

            if !notification.is_read {
                unread += 1;
            }

            if notification.created_at >= today_start_utc {
                today_count += 1;
            }

            if notification.created_at >= week_start {
                week_count += 1;
            }
        }

        Ok(NotificationStats {
            total: notifications.len(),
            unread,
            by_type,
            today_count,
            week_count,
        })
    }

    /// 生成通知摘要
    pub async fn generate_digest(
        &self,
        user_id: &str,
        period: DigestPeriod,
    ) -> Result<NotificationDigest, NotificationError> {
        let now = chrono::Utc::now();
        let (period_start, period_end) = match period {
            DigestPeriod::Hourly => (now - chrono::Duration::hours(1), now),
            DigestPeriod::Daily => (now - chrono::Duration::days(1), now),
            DigestPeriod::Weekly => (now - chrono::Duration::weeks(1), now),
        };

        let notifications = self
            .repository
            .list_by_user(user_id, false, None, 10000, 0)
            .await?;

        let period_notifications: Vec<Notification> = notifications
            .into_iter()
            .filter(|n| n.created_at >= period_start && n.created_at <= period_end)
            .collect();

        let mut counts_by_type: HashMap<String, usize> = HashMap::new();
        let mut unread_count = 0;

        for notification in &period_notifications {
            let type_key = format!("{:?}", notification.notification_type).to_lowercase();
            *counts_by_type.entry(type_key).or_insert(0) += 1;

            if !notification.is_read {
                unread_count += 1;
            }
        }

        // 获取最重要的几条通知作为高亮
        let highlights: Vec<Notification> = period_notifications
            .iter()
            .filter(|n| !n.is_read)
            .take(5)
            .cloned()
            .collect();

        Ok(NotificationDigest {
            user_id: user_id.to_string(),
            period,
            period_start,
            period_end,
            counts_by_type,
            total_count: period_notifications.len(),
            highlights,
            unread_count,
        })
    }

    /// 获取偏好设置
    pub async fn get_preferences(&self, user_id: &str) -> Result<ExtendedNotificationPreferences, NotificationError> {
        self.repository.get_preferences(user_id).await
    }

    /// 更新偏好设置
    pub async fn update_preferences(
        &self,
        preferences: ExtendedNotificationPreferences,
    ) -> Result<ExtendedNotificationPreferences, NotificationError> {
        self.repository.update_preferences(preferences).await
    }

    /// 更新类型设置
    pub async fn update_type_settings(
        &self,
        user_id: &str,
        notification_type: NotificationType,
        settings: TypeNotificationSettings,
    ) -> Result<(), NotificationError> {
        let mut prefs = self.repository.get_preferences(user_id).await?;
        let type_key = format!("{:?}", notification_type).to_lowercase();
        prefs.type_settings.insert(type_key, settings);
        prefs.updated_at = chrono::Utc::now();
        self.repository.update_preferences(prefs).await?;
        Ok(())
    }

    /// 设置静默时段
    pub async fn set_quiet_hours(
        &self,
        user_id: &str,
        quiet_hours: Option<QuietHours>,
    ) -> Result<(), NotificationError> {
        let mut prefs = self.repository.get_preferences(user_id).await?;
        prefs.quiet_hours = quiet_hours;
        prefs.updated_at = chrono::Utc::now();
        self.repository.update_preferences(prefs).await?;
        Ok(())
    }

    /// 检查是否在静默时段内
    fn is_in_quiet_hours(&self, quiet_hours: &QuietHours) -> bool {
        let now = chrono::Utc::now();
        let current_hour = now.hour() as u8;

        if quiet_hours.start_hour <= quiet_hours.end_hour {
            // 不跨天
            current_hour >= quiet_hours.start_hour && current_hour < quiet_hours.end_hour
        } else {
            // 跨天（如 22:00 - 08:00）
            current_hour >= quiet_hours.start_hour || current_hour < quiet_hours.end_hour
        }
    }

    /// 清理旧通知
    pub async fn cleanup_old_notifications(&self, retention_days: i64) -> Result<usize, NotificationError> {
        let before = chrono::Utc::now() - chrono::Duration::days(retention_days);
        self.repository.cleanup(before).await
    }
}

/// 通知模板
pub struct NotificationTemplate {
    pub template_type: NotificationType,
    pub title_template: String,
    pub message_template: String,
}

impl NotificationTemplate {
    /// 获取默认模板
    pub fn get_default_template(notification_type: NotificationType) -> Self {
        match notification_type {
            NotificationType::Share => Self {
                template_type: notification_type,
                title_template: "您收到了新的分享".to_string(),
                message_template: "{sharer_name} 与您分享了 {resource_type} \"{resource_name}\"".to_string(),
            },
            NotificationType::Mention => Self {
                template_type: notification_type,
                title_template: "您被提及了".to_string(),
                message_template: "{author_name} 在 {resource_type} \"{resource_name}\" 的评论中提及了您".to_string(),
            },
            NotificationType::CommentReply => Self {
                template_type: notification_type,
                title_template: "您的评论收到了回复".to_string(),
                message_template: "{author_name} 回复了您在 \"{resource_name}\" 上的评论".to_string(),
            },
            NotificationType::Alert => Self {
                template_type: notification_type,
                title_template: "数据告警触发".to_string(),
                message_template: "告警 \"{alert_name}\" 已触发：{condition}".to_string(),
            },
            NotificationType::System => Self {
                template_type: notification_type,
                title_template: "系统通知".to_string(),
                message_template: "{message}".to_string(),
            },
            NotificationType::PermissionChange => Self {
                template_type: notification_type,
                title_template: "权限变更通知".to_string(),
                message_template: "您对 {resource_type} \"{resource_name}\" 的权限已变更为 {new_permission}".to_string(),
            },
            NotificationType::WorkspaceInvite => Self {
                template_type: notification_type,
                title_template: "工作空间邀请".to_string(),
                message_template: "{inviter_name} 邀请您加入工作空间 \"{workspace_name}\"".to_string(),
            },
            NotificationType::Subscription => Self {
                template_type: notification_type,
                title_template: "订阅内容更新".to_string(),
                message_template: "您订阅的 {resource_type} \"{resource_name}\" 有新的更新".to_string(),
            },
        }
    }

    /// 渲染模板
    pub fn render(&self, data: &HashMap<String, String>) -> (String, String) {
        let mut title = self.title_template.clone();
        let mut message = self.message_template.clone();

        for (key, value) in data {
            let placeholder = format!("{{{}}}", key);
            title = title.replace(&placeholder, value);
            message = message.replace(&placeholder, value);
        }

        (title, message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_service() -> NotificationService {
        let repo = Arc::new(NotificationRepository::new());
        NotificationService::new(repo)
    }

    #[tokio::test]
    async fn test_send_notification() {
        let service = create_test_service();

        let notification = service
            .send_notification(
                "tenant-1",
                "user-1",
                NotificationType::System,
                "测试通知",
                "这是一条测试通知",
                HashMap::new(),
            )
            .await
            .unwrap();

        assert_eq!(notification.user_id, "user-1");
        assert!(!notification.is_read);
    }

    #[tokio::test]
    async fn test_batch_notifications() {
        let service = create_test_service();

        let request = BatchNotificationRequest {
            user_ids: vec!["user-1".to_string(), "user-2".to_string(), "user-3".to_string()],
            notification_type: NotificationType::System,
            title: "批量通知".to_string(),
            message: "这是批量通知".to_string(),
            data: HashMap::new(),
            push: true,
            email: false,
        };

        let notifications = service
            .send_batch_notifications("tenant-1", request)
            .await
            .unwrap();

        assert_eq!(notifications.len(), 3);
    }

    #[tokio::test]
    async fn test_mark_as_read() {
        let service = create_test_service();

        let notification = service
            .send_notification(
                "tenant-1",
                "user-1",
                NotificationType::Mention,
                "提及",
                "您被提及了",
                HashMap::new(),
            )
            .await
            .unwrap();

        assert!(!notification.is_read);

        let read_notification = service.mark_as_read(&notification.id).await.unwrap();
        assert!(read_notification.is_read);
        assert!(read_notification.read_at.is_some());
    }

    #[tokio::test]
    async fn test_notification_stats() {
        let service = create_test_service();

        // 发送多个通知
        service
            .send_notification(
                "tenant-1",
                "user-1",
                NotificationType::Share,
                "分享",
                "分享通知",
                HashMap::new(),
            )
            .await
            .unwrap();

        service
            .send_notification(
                "tenant-1",
                "user-1",
                NotificationType::Alert,
                "告警",
                "告警通知",
                HashMap::new(),
            )
            .await
            .unwrap();

        let notification = service
            .send_notification(
                "tenant-1",
                "user-1",
                NotificationType::Share,
                "分享2",
                "另一个分享",
                HashMap::new(),
            )
            .await
            .unwrap();

        // 标记一个已读
        service.mark_as_read(&notification.id).await.unwrap();

        let stats = service.get_notification_stats("user-1").await.unwrap();

        assert_eq!(stats.total, 3);
        assert_eq!(stats.unread, 2);
        assert_eq!(*stats.by_type.get("share").unwrap(), 2);
        assert_eq!(*stats.by_type.get("alert").unwrap(), 1);
    }

    #[tokio::test]
    async fn test_preferences() {
        let service = create_test_service();

        // 获取默认偏好
        let prefs = service.get_preferences("user-1").await.unwrap();
        assert!(prefs.enabled);

        // 更新类型设置
        service
            .update_type_settings(
                "user-1",
                NotificationType::Share,
                TypeNotificationSettings {
                    enabled: false,
                    email: false,
                    push: false,
                    in_app: true,
                },
            )
            .await
            .unwrap();

        let updated_prefs = service.get_preferences("user-1").await.unwrap();
        let share_settings = updated_prefs.type_settings.get("share").unwrap();
        assert!(!share_settings.enabled);
    }

    #[test]
    fn test_template_rendering() {
        let template = NotificationTemplate::get_default_template(NotificationType::Share);

        let mut data = HashMap::new();
        data.insert("sharer_name".to_string(), "张三".to_string());
        data.insert("resource_type".to_string(), "仪表盘".to_string());
        data.insert("resource_name".to_string(), "销售报表".to_string());

        let (title, message) = template.render(&data);

        assert_eq!(title, "您收到了新的分享");
        assert!(message.contains("张三"));
        assert!(message.contains("销售报表"));
    }
}
