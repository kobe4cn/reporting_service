//! 协作服务业务逻辑层
//!
//! 提供工作空间管理、分享、评论、通知等协作功能

use crate::models::*;
use crate::repositories::*;
use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;

/// 协作服务错误
#[derive(Debug, Error)]
pub enum CollaborationError {
    #[error("工作空间未找到: {0}")]
    WorkspaceNotFound(String),

    #[error("分享链接未找到: {0}")]
    ShareLinkNotFound(String),

    #[error("评论未找到: {0}")]
    CommentNotFound(String),

    #[error("告警未找到: {0}")]
    AlertNotFound(String),

    #[error("无权限: {0}")]
    Unauthorized(String),

    #[error("无效请求: {0}")]
    InvalidRequest(String),

    #[error("仓储错误: {0}")]
    RepositoryError(String),

    #[error("分享链接已过期")]
    ShareLinkExpired,

    #[error("分享链接已达到最大访问次数")]
    ShareLinkMaxViewsReached,

    #[error("密码错误")]
    InvalidPassword,
}

impl From<RepositoryError> for CollaborationError {
    fn from(e: RepositoryError) -> Self {
        CollaborationError::RepositoryError(e.to_string())
    }
}

/// 协作服务
pub struct CollaborationService {
    workspace_repo: Arc<WorkspaceRepository>,
    share_repo: Arc<ShareRepository>,
    comment_repo: Arc<CommentRepository>,
    notification_repo: Arc<NotificationRepository>,
    alert_repo: Arc<AlertRepository>,
}

impl CollaborationService {
    pub fn new(repositories: &Repositories) -> Self {
        Self {
            workspace_repo: Arc::clone(&repositories.workspaces),
            share_repo: Arc::clone(&repositories.shares),
            comment_repo: Arc::clone(&repositories.comments),
            notification_repo: Arc::clone(&repositories.notifications),
            alert_repo: Arc::clone(&repositories.alerts),
        }
    }

    // ==================== 工作空间管理 ====================

    /// 创建工作空间
    pub async fn create_workspace(
        &self,
        tenant_id: &str,
        name: &str,
        description: Option<String>,
        owner_id: &str,
        workspace_type: WorkspaceType,
    ) -> Result<Workspace, CollaborationError> {
        let now = chrono::Utc::now();
        let workspace = Workspace {
            id: uuid::Uuid::new_v4().to_string(),
            tenant_id: tenant_id.to_string(),
            name: name.to_string(),
            description,
            owner_id: owner_id.to_string(),
            workspace_type,
            settings: WorkspaceSettings::default(),
            created_at: now,
            updated_at: now,
        };

        let created = self.workspace_repo.create(workspace).await?;

        // 添加所有者为成员
        let owner_member = WorkspaceMember {
            workspace_id: created.id.clone(),
            user_id: owner_id.to_string(),
            role: WorkspaceRole::Owner,
            joined_at: now,
            invited_by: None,
        };
        self.workspace_repo.add_member(owner_member).await?;

        Ok(created)
    }

    /// 获取工作空间
    pub async fn get_workspace(&self, id: &str) -> Result<Workspace, CollaborationError> {
        self.workspace_repo
            .get(id)
            .await
            .map_err(|_| CollaborationError::WorkspaceNotFound(id.to_string()))
    }

    /// 更新工作空间
    pub async fn update_workspace(
        &self,
        id: &str,
        name: Option<String>,
        description: Option<String>,
        settings: Option<WorkspaceSettings>,
    ) -> Result<Workspace, CollaborationError> {
        let mut workspace = self.get_workspace(id).await?;

        if let Some(n) = name {
            workspace.name = n;
        }
        if let Some(d) = description {
            workspace.description = Some(d);
        }
        if let Some(s) = settings {
            workspace.settings = s;
        }
        workspace.updated_at = chrono::Utc::now();

        self.workspace_repo.update(workspace).await.map_err(Into::into)
    }

    /// 删除工作空间
    pub async fn delete_workspace(&self, id: &str) -> Result<(), CollaborationError> {
        self.workspace_repo
            .delete(id)
            .await
            .map_err(|_| CollaborationError::WorkspaceNotFound(id.to_string()))
    }

    /// 列出用户工作空间
    pub async fn list_user_workspaces(&self, user_id: &str) -> Result<Vec<Workspace>, CollaborationError> {
        self.workspace_repo.list_by_user(user_id).await.map_err(Into::into)
    }

    /// 邀请成员
    pub async fn invite_member(
        &self,
        workspace_id: &str,
        user_id: &str,
        role: WorkspaceRole,
        invited_by: &str,
    ) -> Result<WorkspaceMember, CollaborationError> {
        let member = WorkspaceMember {
            workspace_id: workspace_id.to_string(),
            user_id: user_id.to_string(),
            role,
            joined_at: chrono::Utc::now(),
            invited_by: Some(invited_by.to_string()),
        };

        let added = self.workspace_repo.add_member(member).await?;

        // 发送通知
        self.send_notification(
            &added.user_id,
            NotificationType::WorkspaceInvite,
            "工作空间邀请",
            &format!("您已被邀请加入工作空间"),
            HashMap::from([
                ("workspace_id".to_string(), serde_json::json!(workspace_id)),
                ("invited_by".to_string(), serde_json::json!(invited_by)),
            ]),
        )
        .await?;

        Ok(added)
    }

    /// 移除成员
    pub async fn remove_member(
        &self,
        workspace_id: &str,
        user_id: &str,
    ) -> Result<(), CollaborationError> {
        self.workspace_repo
            .remove_member(workspace_id, user_id)
            .await
            .map_err(Into::into)
    }

    /// 获取工作空间成员
    pub async fn get_workspace_members(
        &self,
        workspace_id: &str,
    ) -> Result<Vec<WorkspaceMember>, CollaborationError> {
        self.workspace_repo.get_members(workspace_id).await.map_err(Into::into)
    }

    // ==================== 分享管理 ====================

    /// 创建分享链接
    pub async fn create_share_link(
        &self,
        resource_id: &str,
        resource_type: ResourceType,
        created_by: &str,
        share_type: ShareType,
        permission: Permission,
        password: Option<String>,
        expires_at: Option<chrono::DateTime<chrono::Utc>>,
        max_views: Option<i32>,
    ) -> Result<ShareLink, CollaborationError> {
        let password_hash = password.map(|p| {
            // 简化的密码哈希，实际应使用 argon2 等
            format!("{:x}", sha2::Sha256::digest(p.as_bytes()))
        });

        let link = ShareLink {
            id: uuid::Uuid::new_v4().to_string(),
            resource_id: resource_id.to_string(),
            resource_type,
            created_by: created_by.to_string(),
            share_type,
            permission,
            password_hash,
            expires_at,
            max_views,
            view_count: 0,
            is_active: true,
            settings: ShareSettings::default(),
            created_at: chrono::Utc::now(),
        };

        self.share_repo.create_link(link).await.map_err(Into::into)
    }

    /// 访问分享链接
    pub async fn access_share_link(
        &self,
        link_id: &str,
        password: Option<&str>,
        accessor_id: Option<&str>,
        accessor_ip: &str,
        user_agent: Option<&str>,
    ) -> Result<ShareLink, CollaborationError> {
        let link = self
            .share_repo
            .get_link(link_id)
            .await
            .map_err(|_| CollaborationError::ShareLinkNotFound(link_id.to_string()))?;

        // 检查是否激活
        if !link.is_active {
            return Err(CollaborationError::ShareLinkExpired);
        }

        // 检查过期时间
        if let Some(expires_at) = link.expires_at {
            if expires_at < chrono::Utc::now() {
                return Err(CollaborationError::ShareLinkExpired);
            }
        }

        // 检查最大访问次数
        if let Some(max_views) = link.max_views {
            if link.view_count >= max_views {
                return Err(CollaborationError::ShareLinkMaxViewsReached);
            }
        }

        // 验证密码
        if link.share_type == ShareType::PasswordProtected {
            if let Some(hash) = &link.password_hash {
                let provided_hash = password.map(|p| format!("{:x}", sha2::Sha256::digest(p.as_bytes())));
                if provided_hash.as_deref() != Some(hash.as_str()) {
                    return Err(CollaborationError::InvalidPassword);
                }
            }
        }

        // 记录访问
        self.share_repo.increment_view_count(link_id).await?;

        let access_log = ShareAccessLog {
            id: uuid::Uuid::new_v4().to_string(),
            share_link_id: link_id.to_string(),
            accessor_id: accessor_id.map(String::from),
            accessor_ip: accessor_ip.to_string(),
            accessor_user_agent: user_agent.map(String::from),
            accessed_at: chrono::Utc::now(),
        };
        self.share_repo.log_access(access_log).await?;

        Ok(link)
    }

    /// 删除分享链接
    pub async fn delete_share_link(&self, id: &str) -> Result<(), CollaborationError> {
        self.share_repo
            .delete_link(id)
            .await
            .map_err(|_| CollaborationError::ShareLinkNotFound(id.to_string()))
    }

    /// 列出资源的分享链接
    pub async fn list_resource_shares(&self, resource_id: &str) -> Result<Vec<ShareLink>, CollaborationError> {
        self.share_repo.list_by_resource(resource_id).await.map_err(Into::into)
    }

    /// 获取分享链接（不验证访问）
    pub async fn get_share_link(&self, id: &str) -> Result<ShareLink, CollaborationError> {
        self.share_repo
            .get_link(id)
            .await
            .map_err(|_| CollaborationError::ShareLinkNotFound(id.to_string()))
    }

    // ==================== 评论管理 ====================

    /// 添加评论
    pub async fn add_comment(
        &self,
        resource_id: &str,
        resource_type: ResourceType,
        author_id: &str,
        content: &str,
        parent_id: Option<String>,
        mentions: Vec<String>,
    ) -> Result<Comment, CollaborationError> {
        let comment = Comment {
            id: uuid::Uuid::new_v4().to_string(),
            resource_id: resource_id.to_string(),
            resource_type,
            author_id: author_id.to_string(),
            parent_id,
            content: content.to_string(),
            mentions: mentions.clone(),
            attachments: vec![],
            reactions: vec![],
            is_resolved: false,
            resolved_by: None,
            resolved_at: None,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };

        let created = self.comment_repo.create(comment).await?;

        // 发送提及通知
        for mentioned_user in &mentions {
            self.send_notification(
                mentioned_user,
                NotificationType::Mention,
                "您被提及了",
                &format!("用户在评论中提及了您"),
                HashMap::from([
                    ("comment_id".to_string(), serde_json::json!(created.id)),
                    ("resource_id".to_string(), serde_json::json!(resource_id)),
                ]),
            )
            .await?;
        }

        Ok(created)
    }

    /// 获取评论
    pub async fn get_comment(&self, id: &str) -> Result<Comment, CollaborationError> {
        self.comment_repo
            .get(id)
            .await
            .map_err(|_| CollaborationError::CommentNotFound(id.to_string()))
    }

    /// 更新评论
    pub async fn update_comment(&self, id: &str, content: &str) -> Result<Comment, CollaborationError> {
        let mut comment = self.get_comment(id).await?;
        comment.content = content.to_string();
        comment.updated_at = chrono::Utc::now();
        self.comment_repo.update(comment).await.map_err(Into::into)
    }

    /// 删除评论
    pub async fn delete_comment(&self, id: &str) -> Result<(), CollaborationError> {
        self.comment_repo
            .delete(id)
            .await
            .map_err(|_| CollaborationError::CommentNotFound(id.to_string()))
    }

    /// 列出资源评论
    pub async fn list_resource_comments(
        &self,
        resource_id: &str,
        resource_type: ResourceType,
    ) -> Result<Vec<Comment>, CollaborationError> {
        self.comment_repo
            .list_by_resource(resource_id, resource_type)
            .await
            .map_err(Into::into)
    }

    /// 解决评论
    pub async fn resolve_comment(&self, id: &str, resolved_by: &str) -> Result<Comment, CollaborationError> {
        self.comment_repo
            .resolve(id, resolved_by)
            .await
            .map_err(|_| CollaborationError::CommentNotFound(id.to_string()))
    }

    /// 添加反应
    pub async fn add_reaction(&self, comment_id: &str, user_id: &str, emoji: &str) -> Result<(), CollaborationError> {
        let reaction = Reaction {
            emoji: emoji.to_string(),
            user_id: user_id.to_string(),
            created_at: chrono::Utc::now(),
        };
        self.comment_repo.add_reaction(comment_id, reaction).await.map_err(Into::into)
    }

    // ==================== 通知管理 ====================

    /// 发送通知
    pub async fn send_notification(
        &self,
        user_id: &str,
        notification_type: NotificationType,
        title: &str,
        message: &str,
        data: HashMap<String, serde_json::Value>,
    ) -> Result<Notification, CollaborationError> {
        // 检查用户偏好
        let preferences = self.notification_repo.get_preferences(user_id).await?;

        if preferences.disabled_types.contains(&notification_type) {
            return Err(CollaborationError::InvalidRequest(
                "用户已禁用此类型通知".to_string(),
            ));
        }

        let notification = Notification {
            id: uuid::Uuid::new_v4().to_string(),
            tenant_id: String::new(), // 从上下文获取
            user_id: user_id.to_string(),
            notification_type,
            title: title.to_string(),
            message: message.to_string(),
            data,
            is_read: false,
            read_at: None,
            created_at: chrono::Utc::now(),
        };

        self.notification_repo.create(notification).await.map_err(Into::into)
    }

    /// 获取用户通知
    pub async fn get_user_notifications(
        &self,
        user_id: &str,
        unread_only: bool,
        limit: usize,
    ) -> Result<Vec<Notification>, CollaborationError> {
        self.notification_repo
            .list_by_user(user_id, unread_only, limit)
            .await
            .map_err(Into::into)
    }

    /// 标记通知已读
    pub async fn mark_notification_read(&self, id: &str) -> Result<Notification, CollaborationError> {
        self.notification_repo.mark_as_read(id).await.map_err(Into::into)
    }

    /// 标记所有通知已读
    pub async fn mark_all_notifications_read(&self, user_id: &str) -> Result<usize, CollaborationError> {
        self.notification_repo.mark_all_as_read(user_id).await.map_err(Into::into)
    }

    /// 获取未读通知数
    pub async fn get_unread_notification_count(&self, user_id: &str) -> Result<usize, CollaborationError> {
        self.notification_repo.get_unread_count(user_id).await.map_err(Into::into)
    }

    // ==================== 告警管理 ====================

    /// 创建告警
    pub async fn create_alert(
        &self,
        tenant_id: &str,
        name: &str,
        description: Option<String>,
        resource_id: &str,
        resource_type: ResourceType,
        owner_id: &str,
        condition: AlertCondition,
        schedule: ScheduleConfig,
        recipients: Vec<String>,
    ) -> Result<DataAlert, CollaborationError> {
        let alert = DataAlert {
            id: uuid::Uuid::new_v4().to_string(),
            tenant_id: tenant_id.to_string(),
            name: name.to_string(),
            description,
            resource_id: resource_id.to_string(),
            resource_type,
            owner_id: owner_id.to_string(),
            condition,
            schedule,
            recipients,
            is_active: true,
            last_triggered_at: None,
            trigger_count: 0,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };

        self.alert_repo.create(alert).await.map_err(Into::into)
    }

    /// 获取告警
    pub async fn get_alert(&self, id: &str) -> Result<DataAlert, CollaborationError> {
        self.alert_repo
            .get(id)
            .await
            .map_err(|_| CollaborationError::AlertNotFound(id.to_string()))
    }

    /// 更新告警
    pub async fn update_alert(&self, alert: DataAlert) -> Result<DataAlert, CollaborationError> {
        self.alert_repo.update(alert).await.map_err(Into::into)
    }

    /// 删除告警
    pub async fn delete_alert(&self, id: &str) -> Result<(), CollaborationError> {
        self.alert_repo
            .delete(id)
            .await
            .map_err(|_| CollaborationError::AlertNotFound(id.to_string()))
    }

    /// 触发告警
    pub async fn trigger_alert(
        &self,
        alert_id: &str,
        condition_value: serde_json::Value,
    ) -> Result<(), CollaborationError> {
        let alert = self.get_alert(alert_id).await?;

        let history = AlertHistory {
            id: uuid::Uuid::new_v4().to_string(),
            alert_id: alert_id.to_string(),
            triggered_at: chrono::Utc::now(),
            condition_value,
            threshold_value: alert.condition.threshold.clone(),
            status: AlertStatus::Triggered,
            notified_users: alert.recipients.clone(),
        };

        self.alert_repo.record_trigger(history).await?;

        // 发送通知给所有接收者
        for recipient in &alert.recipients {
            self.send_notification(
                recipient,
                NotificationType::Alert,
                &format!("告警触发: {}", alert.name),
                &format!("数据告警 '{}' 已触发", alert.name),
                HashMap::from([("alert_id".to_string(), serde_json::json!(alert_id))]),
            )
            .await?;
        }

        Ok(())
    }

    /// 获取告警历史
    pub async fn get_alert_history(
        &self,
        alert_id: &str,
        limit: usize,
    ) -> Result<Vec<AlertHistory>, CollaborationError> {
        self.alert_repo.get_history(alert_id, limit).await.map_err(Into::into)
    }
}

// SHA256 导入
use sha2::Digest;

/// 创建协作服务
pub fn create_collaboration_service(repositories: &Repositories) -> CollaborationService {
    CollaborationService::new(repositories)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_service() -> CollaborationService {
        let repos = Repositories::new();
        CollaborationService::new(&repos)
    }

    #[tokio::test]
    async fn test_workspace_lifecycle() {
        let service = create_test_service();

        // 创建工作空间
        let workspace = service
            .create_workspace(
                "tenant-1",
                "Test Workspace",
                Some("Description".to_string()),
                "user-1",
                WorkspaceType::Team,
            )
            .await
            .unwrap();

        assert_eq!(workspace.name, "Test Workspace");

        // 获取工作空间
        let fetched = service.get_workspace(&workspace.id).await.unwrap();
        assert_eq!(fetched.id, workspace.id);

        // 邀请成员
        let member = service
            .invite_member(&workspace.id, "user-2", WorkspaceRole::Editor, "user-1")
            .await
            .unwrap();
        assert_eq!(member.role, WorkspaceRole::Editor);

        // 获取成员
        let members = service.get_workspace_members(&workspace.id).await.unwrap();
        assert_eq!(members.len(), 2); // owner + invited
    }

    #[tokio::test]
    async fn test_comment_system() {
        let service = create_test_service();

        // 添加评论
        let comment = service
            .add_comment(
                "dashboard-1",
                ResourceType::Dashboard,
                "user-1",
                "This is a test comment",
                None,
                vec!["user-2".to_string()],
            )
            .await
            .unwrap();

        assert_eq!(comment.content, "This is a test comment");
        assert_eq!(comment.mentions.len(), 1);

        // 获取评论
        let comments = service
            .list_resource_comments("dashboard-1", ResourceType::Dashboard)
            .await
            .unwrap();
        assert_eq!(comments.len(), 1);

        // 解决评论
        let resolved = service.resolve_comment(&comment.id, "user-1").await.unwrap();
        assert!(resolved.is_resolved);
    }

    #[tokio::test]
    async fn test_notifications() {
        let service = create_test_service();

        // 发送通知
        let notification = service
            .send_notification(
                "user-1",
                NotificationType::System,
                "Test Notification",
                "This is a test",
                HashMap::new(),
            )
            .await
            .unwrap();

        // 获取未读数
        let count = service.get_unread_notification_count("user-1").await.unwrap();
        assert_eq!(count, 1);

        // 标记已读
        service.mark_notification_read(&notification.id).await.unwrap();

        let count = service.get_unread_notification_count("user-1").await.unwrap();
        assert_eq!(count, 0);
    }
}
