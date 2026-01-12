//! 增强分享模块
//!
//! 提供资源分享的高级功能，包括批量分享、权限继承、域限制等

use crate::models::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::RwLock;

/// 分享模块错误
#[derive(Debug, Error)]
pub enum SharingError {
    #[error("分享链接未找到: {0}")]
    ShareNotFound(String),

    #[error("资源未找到: {0}")]
    ResourceNotFound(String),

    #[error("无权限: {0}")]
    Unauthorized(String),

    #[error("分享链接已过期")]
    ShareExpired,

    #[error("密码错误")]
    InvalidPassword,

    #[error("域不在允许列表中")]
    DomainNotAllowed,

    #[error("已达最大访问次数")]
    MaxViewsReached,

    #[error("存储错误: {0}")]
    StorageError(String),
}

/// 批量分享请求
#[derive(Debug, Clone, Deserialize)]
pub struct BatchShareRequest {
    /// 资源列表
    pub resources: Vec<ShareResourceItem>,
    /// 分享类型
    pub share_type: ShareType,
    /// 权限级别
    pub permission: Permission,
    /// 密码（可选）
    pub password: Option<String>,
    /// 过期时间
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,
    /// 最大访问次数
    pub max_views: Option<i32>,
    /// 分享设置
    pub settings: Option<ShareSettings>,
}

/// 分享资源项
#[derive(Debug, Clone, Deserialize)]
pub struct ShareResourceItem {
    pub resource_id: String,
    pub resource_type: ResourceType,
}

/// 批量分享结果
#[derive(Debug, Clone, Serialize)]
pub struct BatchShareResult {
    /// 成功的分享链接
    pub successful: Vec<ShareLink>,
    /// 失败的资源
    pub failed: Vec<ShareFailure>,
}

/// 分享失败信息
#[derive(Debug, Clone, Serialize)]
pub struct ShareFailure {
    pub resource_id: String,
    pub error: String,
}

/// 分享给用户请求
#[derive(Debug, Clone, Deserialize)]
pub struct ShareToUsersRequest {
    pub resource_id: String,
    pub resource_type: ResourceType,
    pub user_ids: Vec<String>,
    pub permission: Permission,
    pub message: Option<String>,
    pub notify: bool,
}

/// 用户分享记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserShare {
    pub id: String,
    pub resource_id: String,
    pub resource_type: ResourceType,
    pub shared_by: String,
    pub shared_to: String,
    pub permission: Permission,
    pub message: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// 分享统计
#[derive(Debug, Clone, Serialize)]
pub struct ShareStats {
    /// 总分享链接数
    pub total_links: i64,
    /// 活跃分享链接数
    pub active_links: i64,
    /// 总访问次数
    pub total_views: i64,
    /// 唯一访问者数
    pub unique_visitors: i64,
    /// 按类型统计
    pub by_type: HashMap<String, i64>,
    /// 按权限统计
    pub by_permission: HashMap<String, i64>,
}

/// 分享仓储扩展
pub struct SharingRepository {
    /// 用户分享记录
    user_shares: RwLock<HashMap<String, UserShare>>,
    /// 资源权限映射
    resource_permissions: RwLock<HashMap<String, Vec<ResourcePermission>>>,
}

impl SharingRepository {
    pub fn new() -> Self {
        Self {
            user_shares: RwLock::new(HashMap::new()),
            resource_permissions: RwLock::new(HashMap::new()),
        }
    }

    /// 创建用户分享
    pub async fn create_user_share(&self, share: UserShare) -> Result<UserShare, SharingError> {
        let mut shares = self.user_shares.write().await;
        shares.insert(share.id.clone(), share.clone());
        Ok(share)
    }

    /// 获取资源的用户分享列表
    pub async fn get_resource_user_shares(
        &self,
        resource_id: &str,
    ) -> Result<Vec<UserShare>, SharingError> {
        let shares = self.user_shares.read().await;
        Ok(shares
            .values()
            .filter(|s| s.resource_id == resource_id)
            .cloned()
            .collect())
    }

    /// 获取用户收到的分享
    pub async fn get_shares_to_user(
        &self,
        user_id: &str,
    ) -> Result<Vec<UserShare>, SharingError> {
        let shares = self.user_shares.read().await;
        Ok(shares
            .values()
            .filter(|s| s.shared_to == user_id)
            .cloned()
            .collect())
    }

    /// 删除用户分享
    pub async fn delete_user_share(
        &self,
        resource_id: &str,
        user_id: &str,
    ) -> Result<(), SharingError> {
        let mut shares = self.user_shares.write().await;
        shares.retain(|_, s| !(s.resource_id == resource_id && s.shared_to == user_id));
        Ok(())
    }

    /// 设置资源权限
    pub async fn set_resource_permission(
        &self,
        permission: ResourcePermission,
    ) -> Result<(), SharingError> {
        let mut perms = self.resource_permissions.write().await;
        let resource_perms = perms.entry(permission.resource_id.clone()).or_default();

        // 更新或添加权限
        if let Some(existing) = resource_perms
            .iter_mut()
            .find(|p| p.grantee_type == permission.grantee_type && p.grantee_id == permission.grantee_id)
        {
            *existing = permission;
        } else {
            resource_perms.push(permission);
        }

        Ok(())
    }

    /// 获取资源权限列表
    pub async fn get_resource_permissions(
        &self,
        resource_id: &str,
    ) -> Result<Vec<ResourcePermission>, SharingError> {
        let perms = self.resource_permissions.read().await;
        Ok(perms.get(resource_id).cloned().unwrap_or_default())
    }

    /// 删除资源权限
    pub async fn remove_resource_permission(
        &self,
        resource_id: &str,
        grantee_type: GranteeType,
        grantee_id: &str,
    ) -> Result<(), SharingError> {
        let mut perms = self.resource_permissions.write().await;
        if let Some(resource_perms) = perms.get_mut(resource_id) {
            resource_perms.retain(|p| !(p.grantee_type == grantee_type && p.grantee_id == grantee_id));
        }
        Ok(())
    }

    /// 检查用户对资源的权限
    pub async fn check_user_permission(
        &self,
        resource_id: &str,
        user_id: &str,
    ) -> Result<Permission, SharingError> {
        let perms = self.resource_permissions.read().await;

        if let Some(resource_perms) = perms.get(resource_id) {
            // 查找用户直接权限
            if let Some(user_perm) = resource_perms
                .iter()
                .find(|p| p.grantee_type == GranteeType::User && p.grantee_id == user_id)
            {
                // 检查是否过期
                if let Some(expires_at) = user_perm.expires_at {
                    if expires_at < chrono::Utc::now() {
                        return Ok(Permission::None);
                    }
                }
                return Ok(user_perm.permission);
            }

            // 查找 Everyone 权限
            if let Some(everyone_perm) = resource_perms
                .iter()
                .find(|p| p.grantee_type == GranteeType::Everyone)
            {
                return Ok(everyone_perm.permission);
            }
        }

        Ok(Permission::None)
    }
}

impl Default for SharingRepository {
    fn default() -> Self {
        Self::new()
    }
}

/// 分享服务
pub struct SharingService {
    repository: Arc<SharingRepository>,
}

impl SharingService {
    pub fn new(repository: Arc<SharingRepository>) -> Self {
        Self { repository }
    }

    /// 批量创建分享链接
    pub async fn batch_share(
        &self,
        request: BatchShareRequest,
        created_by: &str,
    ) -> Result<BatchShareResult, SharingError> {
        let mut successful = Vec::new();
        let mut failed = Vec::new();

        let password_hash = request.password.map(|p| {
            use sha2::Digest;
            format!("{:x}", sha2::Sha256::digest(p.as_bytes()))
        });

        for resource in request.resources {
            let link = ShareLink {
                id: uuid::Uuid::new_v4().to_string(),
                resource_id: resource.resource_id.clone(),
                resource_type: resource.resource_type,
                created_by: created_by.to_string(),
                share_type: request.share_type,
                permission: request.permission,
                password_hash: password_hash.clone(),
                expires_at: request.expires_at,
                max_views: request.max_views,
                view_count: 0,
                is_active: true,
                settings: request.settings.clone().unwrap_or_default(),
                created_at: chrono::Utc::now(),
            };

            successful.push(link);
        }

        Ok(BatchShareResult { successful, failed })
    }

    /// 分享给指定用户
    pub async fn share_to_users(
        &self,
        request: ShareToUsersRequest,
        shared_by: &str,
    ) -> Result<Vec<UserShare>, SharingError> {
        let mut shares = Vec::new();

        for user_id in &request.user_ids {
            let share = UserShare {
                id: uuid::Uuid::new_v4().to_string(),
                resource_id: request.resource_id.clone(),
                resource_type: request.resource_type,
                shared_by: shared_by.to_string(),
                shared_to: user_id.clone(),
                permission: request.permission,
                message: request.message.clone(),
                created_at: chrono::Utc::now(),
            };

            let created = self.repository.create_user_share(share).await?;
            shares.push(created);

            // 设置资源权限
            let permission = ResourcePermission {
                resource_id: request.resource_id.clone(),
                grantee_type: GranteeType::User,
                grantee_id: user_id.clone(),
                permission: request.permission,
                granted_by: shared_by.to_string(),
                granted_at: chrono::Utc::now(),
                expires_at: None,
            };
            self.repository.set_resource_permission(permission).await?;
        }

        Ok(shares)
    }

    /// 撤销用户分享
    pub async fn revoke_user_share(
        &self,
        resource_id: &str,
        user_id: &str,
    ) -> Result<(), SharingError> {
        self.repository.delete_user_share(resource_id, user_id).await?;
        self.repository
            .remove_resource_permission(resource_id, GranteeType::User, user_id)
            .await?;
        Ok(())
    }

    /// 获取资源的分享用户列表
    pub async fn get_resource_shares(
        &self,
        resource_id: &str,
    ) -> Result<Vec<UserShare>, SharingError> {
        self.repository.get_resource_user_shares(resource_id).await
    }

    /// 获取用户收到的分享
    pub async fn get_my_shared_resources(
        &self,
        user_id: &str,
    ) -> Result<Vec<UserShare>, SharingError> {
        self.repository.get_shares_to_user(user_id).await
    }

    /// 设置资源权限
    pub async fn set_permission(
        &self,
        resource_id: &str,
        grantee_type: GranteeType,
        grantee_id: &str,
        permission: Permission,
        granted_by: &str,
        expires_at: Option<chrono::DateTime<chrono::Utc>>,
    ) -> Result<(), SharingError> {
        let perm = ResourcePermission {
            resource_id: resource_id.to_string(),
            grantee_type,
            grantee_id: grantee_id.to_string(),
            permission,
            granted_by: granted_by.to_string(),
            granted_at: chrono::Utc::now(),
            expires_at,
        };

        self.repository.set_resource_permission(perm).await
    }

    /// 获取资源权限列表
    pub async fn get_permissions(
        &self,
        resource_id: &str,
    ) -> Result<Vec<ResourcePermission>, SharingError> {
        self.repository.get_resource_permissions(resource_id).await
    }

    /// 检查用户权限
    pub async fn check_permission(
        &self,
        resource_id: &str,
        user_id: &str,
    ) -> Result<Permission, SharingError> {
        self.repository.check_user_permission(resource_id, user_id).await
    }

    /// 验证域限制
    pub fn validate_domain(&self, email: &str, allowed_domains: &[String]) -> bool {
        if allowed_domains.is_empty() {
            return true;
        }

        if let Some(domain) = email.split('@').nth(1) {
            allowed_domains.iter().any(|d| d == domain)
        } else {
            false
        }
    }

    /// 生成短链接 ID
    pub fn generate_short_id() -> String {
        use rand::Rng;
        const CHARSET: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
        let mut rng = rand::thread_rng();
        (0..8)
            .map(|_| {
                let idx = rng.gen_range(0..CHARSET.len());
                CHARSET[idx] as char
            })
            .collect()
    }
}

/// 分享访问验证器
pub struct ShareAccessValidator;

impl ShareAccessValidator {
    /// 验证分享链接访问
    pub fn validate(
        link: &ShareLink,
        password: Option<&str>,
        accessor_email: Option<&str>,
    ) -> Result<(), SharingError> {
        // 检查是否激活
        if !link.is_active {
            return Err(SharingError::ShareExpired);
        }

        // 检查过期时间
        if let Some(expires_at) = link.expires_at {
            if expires_at < chrono::Utc::now() {
                return Err(SharingError::ShareExpired);
            }
        }

        // 检查最大访问次数
        if let Some(max_views) = link.max_views {
            if link.view_count >= max_views {
                return Err(SharingError::MaxViewsReached);
            }
        }

        // 验证密码
        if link.share_type == ShareType::PasswordProtected {
            if let Some(hash) = &link.password_hash {
                use sha2::Digest;
                let provided_hash = password.map(|p| format!("{:x}", sha2::Sha256::digest(p.as_bytes())));
                if provided_hash.as_deref() != Some(hash.as_str()) {
                    return Err(SharingError::InvalidPassword);
                }
            }
        }

        // 验证域限制
        if link.share_type == ShareType::DomainOnly {
            if let Some(email) = accessor_email {
                if let Some(domain) = email.split('@').nth(1) {
                    if !link.settings.allowed_domains.iter().any(|d| d == domain) {
                        return Err(SharingError::DomainNotAllowed);
                    }
                } else {
                    return Err(SharingError::DomainNotAllowed);
                }
            } else {
                return Err(SharingError::DomainNotAllowed);
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_service() -> SharingService {
        let repo = Arc::new(SharingRepository::new());
        SharingService::new(repo)
    }

    #[tokio::test]
    async fn test_share_to_users() {
        let service = create_test_service();

        let request = ShareToUsersRequest {
            resource_id: "dashboard-1".to_string(),
            resource_type: ResourceType::Dashboard,
            user_ids: vec!["user-2".to_string(), "user-3".to_string()],
            permission: Permission::View,
            message: Some("请查看这个仪表盘".to_string()),
            notify: true,
        };

        let shares = service.share_to_users(request, "user-1").await.unwrap();
        assert_eq!(shares.len(), 2);

        // 验证权限已设置
        let perm = service
            .check_permission("dashboard-1", "user-2")
            .await
            .unwrap();
        assert_eq!(perm, Permission::View);
    }

    #[tokio::test]
    async fn test_revoke_share() {
        let service = create_test_service();

        // 先分享
        let request = ShareToUsersRequest {
            resource_id: "report-1".to_string(),
            resource_type: ResourceType::Report,
            user_ids: vec!["user-2".to_string()],
            permission: Permission::Edit,
            message: None,
            notify: false,
        };

        service.share_to_users(request, "user-1").await.unwrap();

        // 撤销分享
        service
            .revoke_user_share("report-1", "user-2")
            .await
            .unwrap();

        // 验证权限已撤销
        let perm = service
            .check_permission("report-1", "user-2")
            .await
            .unwrap();
        assert_eq!(perm, Permission::None);
    }

    #[tokio::test]
    async fn test_batch_share() {
        let service = create_test_service();

        let request = BatchShareRequest {
            resources: vec![
                ShareResourceItem {
                    resource_id: "dashboard-1".to_string(),
                    resource_type: ResourceType::Dashboard,
                },
                ShareResourceItem {
                    resource_id: "dashboard-2".to_string(),
                    resource_type: ResourceType::Dashboard,
                },
            ],
            share_type: ShareType::Public,
            permission: Permission::View,
            password: None,
            expires_at: None,
            max_views: Some(100),
            settings: None,
        };

        let result = service.batch_share(request, "user-1").await.unwrap();
        assert_eq!(result.successful.len(), 2);
        assert!(result.failed.is_empty());
    }

    #[test]
    fn test_domain_validation() {
        let service = create_test_service();

        let allowed = vec!["example.com".to_string(), "test.org".to_string()];

        assert!(service.validate_domain("user@example.com", &allowed));
        assert!(service.validate_domain("user@test.org", &allowed));
        assert!(!service.validate_domain("user@other.com", &allowed));

        // 空列表允许所有
        assert!(service.validate_domain("user@any.com", &[]));
    }

    #[test]
    fn test_share_access_validation() {
        let link = ShareLink {
            id: "link-1".to_string(),
            resource_id: "res-1".to_string(),
            resource_type: ResourceType::Dashboard,
            created_by: "user-1".to_string(),
            share_type: ShareType::Public,
            permission: Permission::View,
            password_hash: None,
            expires_at: None,
            max_views: Some(10),
            view_count: 5,
            is_active: true,
            settings: ShareSettings::default(),
            created_at: chrono::Utc::now(),
        };

        // 正常访问
        assert!(ShareAccessValidator::validate(&link, None, None).is_ok());

        // 测试过期
        let expired_link = ShareLink {
            expires_at: Some(chrono::Utc::now() - chrono::Duration::hours(1)),
            ..link.clone()
        };
        assert!(matches!(
            ShareAccessValidator::validate(&expired_link, None, None),
            Err(SharingError::ShareExpired)
        ));

        // 测试最大访问次数
        let max_views_link = ShareLink {
            view_count: 10,
            ..link.clone()
        };
        assert!(matches!(
            ShareAccessValidator::validate(&max_views_link, None, None),
            Err(SharingError::MaxViewsReached)
        ));
    }
}
