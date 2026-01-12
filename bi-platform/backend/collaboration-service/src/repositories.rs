//! 协作服务数据访问层
//!
//! 提供工作空间、分享、评论、通知等数据的持久化存储

use crate::models::*;
use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::RwLock;

/// 仓储错误
#[derive(Debug, Error)]
pub enum RepositoryError {
    #[error("资源未找到: {0}")]
    NotFound(String),

    #[error("资源已存在: {0}")]
    AlreadyExists(String),

    #[error("存储错误: {0}")]
    StorageError(String),

    #[error("无权限: {0}")]
    Unauthorized(String),
}

// ==================== 工作空间仓储 ====================

/// 工作空间仓储
pub struct WorkspaceRepository {
    workspaces: RwLock<HashMap<String, Workspace>>,
    members: RwLock<HashMap<String, Vec<WorkspaceMember>>>,
}

impl WorkspaceRepository {
    pub fn new() -> Self {
        Self {
            workspaces: RwLock::new(HashMap::new()),
            members: RwLock::new(HashMap::new()),
        }
    }

    pub async fn create(&self, workspace: Workspace) -> Result<Workspace, RepositoryError> {
        let mut workspaces = self.workspaces.write().await;
        if workspaces.contains_key(&workspace.id) {
            return Err(RepositoryError::AlreadyExists(workspace.id));
        }
        workspaces.insert(workspace.id.clone(), workspace.clone());
        Ok(workspace)
    }

    pub async fn get(&self, id: &str) -> Result<Workspace, RepositoryError> {
        let workspaces = self.workspaces.read().await;
        workspaces
            .get(id)
            .cloned()
            .ok_or_else(|| RepositoryError::NotFound(id.to_string()))
    }

    pub async fn update(&self, workspace: Workspace) -> Result<Workspace, RepositoryError> {
        let mut workspaces = self.workspaces.write().await;
        if !workspaces.contains_key(&workspace.id) {
            return Err(RepositoryError::NotFound(workspace.id));
        }
        workspaces.insert(workspace.id.clone(), workspace.clone());
        Ok(workspace)
    }

    pub async fn delete(&self, id: &str) -> Result<(), RepositoryError> {
        let mut workspaces = self.workspaces.write().await;
        if workspaces.remove(id).is_none() {
            return Err(RepositoryError::NotFound(id.to_string()));
        }

        let mut members = self.members.write().await;
        members.remove(id);

        Ok(())
    }

    pub async fn list_by_tenant(&self, tenant_id: &str) -> Result<Vec<Workspace>, RepositoryError> {
        let workspaces = self.workspaces.read().await;
        Ok(workspaces
            .values()
            .filter(|w| w.tenant_id == tenant_id)
            .cloned()
            .collect())
    }

    pub async fn list_by_user(&self, user_id: &str) -> Result<Vec<Workspace>, RepositoryError> {
        let workspaces = self.workspaces.read().await;
        let members = self.members.read().await;

        let user_workspace_ids: Vec<String> = members
            .iter()
            .filter_map(|(ws_id, ws_members)| {
                if ws_members.iter().any(|m| m.user_id == user_id) {
                    Some(ws_id.clone())
                } else {
                    None
                }
            })
            .collect();

        Ok(workspaces
            .values()
            .filter(|w| w.owner_id == user_id || user_workspace_ids.contains(&w.id))
            .cloned()
            .collect())
    }

    pub async fn add_member(&self, member: WorkspaceMember) -> Result<WorkspaceMember, RepositoryError> {
        let mut members = self.members.write().await;
        let ws_members = members.entry(member.workspace_id.clone()).or_default();

        if ws_members.iter().any(|m| m.user_id == member.user_id) {
            return Err(RepositoryError::AlreadyExists(format!(
                "User {} is already a member",
                member.user_id
            )));
        }

        ws_members.push(member.clone());
        Ok(member)
    }

    pub async fn remove_member(&self, workspace_id: &str, user_id: &str) -> Result<(), RepositoryError> {
        let mut members = self.members.write().await;
        if let Some(ws_members) = members.get_mut(workspace_id) {
            ws_members.retain(|m| m.user_id != user_id);
            Ok(())
        } else {
            Err(RepositoryError::NotFound(workspace_id.to_string()))
        }
    }

    pub async fn get_members(&self, workspace_id: &str) -> Result<Vec<WorkspaceMember>, RepositoryError> {
        let members = self.members.read().await;
        Ok(members.get(workspace_id).cloned().unwrap_or_default())
    }

    pub async fn update_member_role(
        &self,
        workspace_id: &str,
        user_id: &str,
        role: WorkspaceRole,
    ) -> Result<WorkspaceMember, RepositoryError> {
        let mut members = self.members.write().await;
        if let Some(ws_members) = members.get_mut(workspace_id) {
            if let Some(member) = ws_members.iter_mut().find(|m| m.user_id == user_id) {
                member.role = role;
                return Ok(member.clone());
            }
        }
        Err(RepositoryError::NotFound(format!(
            "Member {} in workspace {}",
            user_id, workspace_id
        )))
    }
}

impl Default for WorkspaceRepository {
    fn default() -> Self {
        Self::new()
    }
}

// ==================== 分享仓储 ====================

/// 分享仓储
pub struct ShareRepository {
    share_links: RwLock<HashMap<String, ShareLink>>,
    access_logs: RwLock<Vec<ShareAccessLog>>,
}

impl ShareRepository {
    pub fn new() -> Self {
        Self {
            share_links: RwLock::new(HashMap::new()),
            access_logs: RwLock::new(Vec::new()),
        }
    }

    pub async fn create_link(&self, link: ShareLink) -> Result<ShareLink, RepositoryError> {
        let mut links = self.share_links.write().await;
        if links.contains_key(&link.id) {
            return Err(RepositoryError::AlreadyExists(link.id));
        }
        links.insert(link.id.clone(), link.clone());
        Ok(link)
    }

    pub async fn get_link(&self, id: &str) -> Result<ShareLink, RepositoryError> {
        let links = self.share_links.read().await;
        links
            .get(id)
            .cloned()
            .ok_or_else(|| RepositoryError::NotFound(id.to_string()))
    }

    pub async fn update_link(&self, link: ShareLink) -> Result<ShareLink, RepositoryError> {
        let mut links = self.share_links.write().await;
        if !links.contains_key(&link.id) {
            return Err(RepositoryError::NotFound(link.id));
        }
        links.insert(link.id.clone(), link.clone());
        Ok(link)
    }

    pub async fn delete_link(&self, id: &str) -> Result<(), RepositoryError> {
        let mut links = self.share_links.write().await;
        if links.remove(id).is_none() {
            return Err(RepositoryError::NotFound(id.to_string()));
        }
        Ok(())
    }

    pub async fn list_by_resource(&self, resource_id: &str) -> Result<Vec<ShareLink>, RepositoryError> {
        let links = self.share_links.read().await;
        Ok(links
            .values()
            .filter(|l| l.resource_id == resource_id)
            .cloned()
            .collect())
    }

    pub async fn list_by_creator(&self, user_id: &str) -> Result<Vec<ShareLink>, RepositoryError> {
        let links = self.share_links.read().await;
        Ok(links
            .values()
            .filter(|l| l.created_by == user_id)
            .cloned()
            .collect())
    }

    pub async fn increment_view_count(&self, id: &str) -> Result<i32, RepositoryError> {
        let mut links = self.share_links.write().await;
        if let Some(link) = links.get_mut(id) {
            link.view_count += 1;
            Ok(link.view_count)
        } else {
            Err(RepositoryError::NotFound(id.to_string()))
        }
    }

    pub async fn log_access(&self, log: ShareAccessLog) -> Result<(), RepositoryError> {
        let mut logs = self.access_logs.write().await;
        logs.push(log);
        Ok(())
    }

    pub async fn get_access_logs(&self, share_link_id: &str) -> Result<Vec<ShareAccessLog>, RepositoryError> {
        let logs = self.access_logs.read().await;
        Ok(logs
            .iter()
            .filter(|l| l.share_link_id == share_link_id)
            .cloned()
            .collect())
    }
}

impl Default for ShareRepository {
    fn default() -> Self {
        Self::new()
    }
}

// ==================== 评论仓储 ====================

/// 评论仓储
pub struct CommentRepository {
    comments: RwLock<HashMap<String, Comment>>,
}

impl CommentRepository {
    pub fn new() -> Self {
        Self {
            comments: RwLock::new(HashMap::new()),
        }
    }

    pub async fn create(&self, comment: Comment) -> Result<Comment, RepositoryError> {
        let mut comments = self.comments.write().await;
        if comments.contains_key(&comment.id) {
            return Err(RepositoryError::AlreadyExists(comment.id));
        }
        comments.insert(comment.id.clone(), comment.clone());
        Ok(comment)
    }

    pub async fn get(&self, id: &str) -> Result<Comment, RepositoryError> {
        let comments = self.comments.read().await;
        comments
            .get(id)
            .cloned()
            .ok_or_else(|| RepositoryError::NotFound(id.to_string()))
    }

    pub async fn update(&self, comment: Comment) -> Result<Comment, RepositoryError> {
        let mut comments = self.comments.write().await;
        if !comments.contains_key(&comment.id) {
            return Err(RepositoryError::NotFound(comment.id));
        }
        comments.insert(comment.id.clone(), comment.clone());
        Ok(comment)
    }

    pub async fn delete(&self, id: &str) -> Result<(), RepositoryError> {
        let mut comments = self.comments.write().await;
        if comments.remove(id).is_none() {
            return Err(RepositoryError::NotFound(id.to_string()));
        }
        Ok(())
    }

    pub async fn list_by_resource(
        &self,
        resource_id: &str,
        resource_type: ResourceType,
    ) -> Result<Vec<Comment>, RepositoryError> {
        let comments = self.comments.read().await;
        let mut result: Vec<Comment> = comments
            .values()
            .filter(|c| c.resource_id == resource_id && c.resource_type == resource_type)
            .cloned()
            .collect();
        result.sort_by(|a, b| a.created_at.cmp(&b.created_at));
        Ok(result)
    }

    pub async fn list_replies(&self, parent_id: &str) -> Result<Vec<Comment>, RepositoryError> {
        let comments = self.comments.read().await;
        let mut result: Vec<Comment> = comments
            .values()
            .filter(|c| c.parent_id.as_deref() == Some(parent_id))
            .cloned()
            .collect();
        result.sort_by(|a, b| a.created_at.cmp(&b.created_at));
        Ok(result)
    }

    pub async fn add_reaction(
        &self,
        comment_id: &str,
        reaction: Reaction,
    ) -> Result<(), RepositoryError> {
        let mut comments = self.comments.write().await;
        if let Some(comment) = comments.get_mut(comment_id) {
            comment.reactions.push(reaction);
            Ok(())
        } else {
            Err(RepositoryError::NotFound(comment_id.to_string()))
        }
    }

    pub async fn remove_reaction(
        &self,
        comment_id: &str,
        user_id: &str,
        emoji: &str,
    ) -> Result<(), RepositoryError> {
        let mut comments = self.comments.write().await;
        if let Some(comment) = comments.get_mut(comment_id) {
            comment.reactions.retain(|r| !(r.user_id == user_id && r.emoji == emoji));
            Ok(())
        } else {
            Err(RepositoryError::NotFound(comment_id.to_string()))
        }
    }

    pub async fn resolve(&self, comment_id: &str, resolved_by: &str) -> Result<Comment, RepositoryError> {
        let mut comments = self.comments.write().await;
        if let Some(comment) = comments.get_mut(comment_id) {
            comment.is_resolved = true;
            comment.resolved_by = Some(resolved_by.to_string());
            comment.resolved_at = Some(chrono::Utc::now());
            Ok(comment.clone())
        } else {
            Err(RepositoryError::NotFound(comment_id.to_string()))
        }
    }
}

impl Default for CommentRepository {
    fn default() -> Self {
        Self::new()
    }
}

// ==================== 通知仓储 ====================

/// 通知仓储
pub struct NotificationRepository {
    notifications: RwLock<HashMap<String, Notification>>,
    preferences: RwLock<HashMap<String, NotificationPreferences>>,
}

impl NotificationRepository {
    pub fn new() -> Self {
        Self {
            notifications: RwLock::new(HashMap::new()),
            preferences: RwLock::new(HashMap::new()),
        }
    }

    pub async fn create(&self, notification: Notification) -> Result<Notification, RepositoryError> {
        let mut notifications = self.notifications.write().await;
        notifications.insert(notification.id.clone(), notification.clone());
        Ok(notification)
    }

    pub async fn get(&self, id: &str) -> Result<Notification, RepositoryError> {
        let notifications = self.notifications.read().await;
        notifications
            .get(id)
            .cloned()
            .ok_or_else(|| RepositoryError::NotFound(id.to_string()))
    }

    pub async fn list_by_user(
        &self,
        user_id: &str,
        unread_only: bool,
        limit: usize,
    ) -> Result<Vec<Notification>, RepositoryError> {
        let notifications = self.notifications.read().await;
        let mut result: Vec<Notification> = notifications
            .values()
            .filter(|n| n.user_id == user_id && (!unread_only || !n.is_read))
            .cloned()
            .collect();
        result.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        Ok(result.into_iter().take(limit).collect())
    }

    pub async fn mark_as_read(&self, id: &str) -> Result<Notification, RepositoryError> {
        let mut notifications = self.notifications.write().await;
        if let Some(notification) = notifications.get_mut(id) {
            notification.is_read = true;
            notification.read_at = Some(chrono::Utc::now());
            Ok(notification.clone())
        } else {
            Err(RepositoryError::NotFound(id.to_string()))
        }
    }

    pub async fn mark_all_as_read(&self, user_id: &str) -> Result<usize, RepositoryError> {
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

    pub async fn delete(&self, id: &str) -> Result<(), RepositoryError> {
        let mut notifications = self.notifications.write().await;
        notifications.remove(id);
        Ok(())
    }

    pub async fn get_unread_count(&self, user_id: &str) -> Result<usize, RepositoryError> {
        let notifications = self.notifications.read().await;
        Ok(notifications
            .values()
            .filter(|n| n.user_id == user_id && !n.is_read)
            .count())
    }

    pub async fn get_preferences(&self, user_id: &str) -> Result<NotificationPreferences, RepositoryError> {
        let preferences = self.preferences.read().await;
        Ok(preferences.get(user_id).cloned().unwrap_or_else(|| {
            NotificationPreferences {
                user_id: user_id.to_string(),
                email_enabled: true,
                push_enabled: true,
                in_app_enabled: true,
                digest_frequency: DigestFrequency::Instant,
                quiet_hours: None,
                disabled_types: vec![],
            }
        }))
    }

    pub async fn update_preferences(
        &self,
        preferences: NotificationPreferences,
    ) -> Result<NotificationPreferences, RepositoryError> {
        let mut prefs = self.preferences.write().await;
        prefs.insert(preferences.user_id.clone(), preferences.clone());
        Ok(preferences)
    }
}

impl Default for NotificationRepository {
    fn default() -> Self {
        Self::new()
    }
}

// ==================== 告警仓储 ====================

/// 告警仓储
pub struct AlertRepository {
    alerts: RwLock<HashMap<String, DataAlert>>,
    history: RwLock<Vec<AlertHistory>>,
}

impl AlertRepository {
    pub fn new() -> Self {
        Self {
            alerts: RwLock::new(HashMap::new()),
            history: RwLock::new(Vec::new()),
        }
    }

    pub async fn create(&self, alert: DataAlert) -> Result<DataAlert, RepositoryError> {
        let mut alerts = self.alerts.write().await;
        if alerts.contains_key(&alert.id) {
            return Err(RepositoryError::AlreadyExists(alert.id));
        }
        alerts.insert(alert.id.clone(), alert.clone());
        Ok(alert)
    }

    pub async fn get(&self, id: &str) -> Result<DataAlert, RepositoryError> {
        let alerts = self.alerts.read().await;
        alerts
            .get(id)
            .cloned()
            .ok_or_else(|| RepositoryError::NotFound(id.to_string()))
    }

    pub async fn update(&self, alert: DataAlert) -> Result<DataAlert, RepositoryError> {
        let mut alerts = self.alerts.write().await;
        if !alerts.contains_key(&alert.id) {
            return Err(RepositoryError::NotFound(alert.id));
        }
        alerts.insert(alert.id.clone(), alert.clone());
        Ok(alert)
    }

    pub async fn delete(&self, id: &str) -> Result<(), RepositoryError> {
        let mut alerts = self.alerts.write().await;
        if alerts.remove(id).is_none() {
            return Err(RepositoryError::NotFound(id.to_string()));
        }
        Ok(())
    }

    pub async fn list_by_resource(&self, resource_id: &str) -> Result<Vec<DataAlert>, RepositoryError> {
        let alerts = self.alerts.read().await;
        Ok(alerts
            .values()
            .filter(|a| a.resource_id == resource_id)
            .cloned()
            .collect())
    }

    pub async fn list_active(&self, tenant_id: &str) -> Result<Vec<DataAlert>, RepositoryError> {
        let alerts = self.alerts.read().await;
        Ok(alerts
            .values()
            .filter(|a| a.tenant_id == tenant_id && a.is_active)
            .cloned()
            .collect())
    }

    pub async fn record_trigger(&self, history: AlertHistory) -> Result<(), RepositoryError> {
        let mut alerts = self.alerts.write().await;
        if let Some(alert) = alerts.get_mut(&history.alert_id) {
            alert.last_triggered_at = Some(history.triggered_at);
            alert.trigger_count += 1;
        }

        let mut hist = self.history.write().await;
        hist.push(history);
        Ok(())
    }

    pub async fn get_history(&self, alert_id: &str, limit: usize) -> Result<Vec<AlertHistory>, RepositoryError> {
        let history = self.history.read().await;
        let mut result: Vec<AlertHistory> = history
            .iter()
            .filter(|h| h.alert_id == alert_id)
            .cloned()
            .collect();
        result.sort_by(|a, b| b.triggered_at.cmp(&a.triggered_at));
        Ok(result.into_iter().take(limit).collect())
    }
}

impl Default for AlertRepository {
    fn default() -> Self {
        Self::new()
    }
}

// ==================== 仓储集合 ====================

/// 仓储集合
pub struct Repositories {
    pub workspaces: Arc<WorkspaceRepository>,
    pub shares: Arc<ShareRepository>,
    pub comments: Arc<CommentRepository>,
    pub notifications: Arc<NotificationRepository>,
    pub alerts: Arc<AlertRepository>,
}

impl Repositories {
    pub fn new() -> Self {
        Self {
            workspaces: Arc::new(WorkspaceRepository::new()),
            shares: Arc::new(ShareRepository::new()),
            comments: Arc::new(CommentRepository::new()),
            notifications: Arc::new(NotificationRepository::new()),
            alerts: Arc::new(AlertRepository::new()),
        }
    }
}

impl Default for Repositories {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_workspace_crud() {
        let repo = WorkspaceRepository::new();

        let workspace = Workspace {
            id: "ws-1".to_string(),
            tenant_id: "tenant-1".to_string(),
            name: "Test Workspace".to_string(),
            description: None,
            owner_id: "user-1".to_string(),
            workspace_type: WorkspaceType::Team,
            settings: WorkspaceSettings::default(),
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };

        // Create
        let created = repo.create(workspace.clone()).await.unwrap();
        assert_eq!(created.name, "Test Workspace");

        // Read
        let fetched = repo.get("ws-1").await.unwrap();
        assert_eq!(fetched.id, "ws-1");

        // Delete
        repo.delete("ws-1").await.unwrap();
        assert!(repo.get("ws-1").await.is_err());
    }

    #[tokio::test]
    async fn test_notification_operations() {
        let repo = NotificationRepository::new();

        let notification = Notification {
            id: "notif-1".to_string(),
            tenant_id: "tenant-1".to_string(),
            user_id: "user-1".to_string(),
            notification_type: NotificationType::Mention,
            title: "Test".to_string(),
            message: "Test message".to_string(),
            data: HashMap::new(),
            is_read: false,
            read_at: None,
            created_at: chrono::Utc::now(),
        };

        repo.create(notification).await.unwrap();

        let unread_count = repo.get_unread_count("user-1").await.unwrap();
        assert_eq!(unread_count, 1);

        repo.mark_as_read("notif-1").await.unwrap();

        let unread_count = repo.get_unread_count("user-1").await.unwrap();
        assert_eq!(unread_count, 0);
    }
}
