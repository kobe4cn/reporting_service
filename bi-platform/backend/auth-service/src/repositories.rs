//! 数据访问层
//!
//! 定义用户数据访问接口和实现。

use async_trait::async_trait;
use chrono::Utc;
use insightflow_common::{AppError, AppResult};
use insightflow_domain::entities::user::{
    ActiveModel as UserActiveModel, Column as UserColumn, Entity as UserEntity, Model as UserModel,
    UserStatus,
};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter,
    Set,
};
use std::sync::Arc;
use tracing::error;
use uuid::Uuid;

// ============================================================================
// 用户仓储接口
// ============================================================================

/// 用户仓储接口
#[async_trait]
pub trait UserRepository: Send + Sync {
    /// 根据 ID 查找用户
    async fn find_by_id(&self, id: &str) -> AppResult<Option<UserModel>>;

    /// 根据邮箱查找用户
    async fn find_by_email(&self, email: &str) -> AppResult<Option<UserModel>>;

    /// 创建用户
    async fn create(&self, user: &UserModel) -> AppResult<UserModel>;

    /// 更新用户
    async fn update(&self, user: &UserModel) -> AppResult<UserModel>;

    /// 更新最后登录时间
    async fn update_last_login(&self, user_id: &str) -> AppResult<()>;

    /// 更新密码
    async fn update_password(&self, user_id: &str, password_hash: &str) -> AppResult<()>;

    /// 更新用户状态
    async fn update_status(&self, user_id: &str, status: UserStatus) -> AppResult<()>;

    /// 软删除用户
    async fn soft_delete(&self, user_id: &str) -> AppResult<()>;

    /// 根据租户 ID 查找用户列表
    async fn find_by_tenant(&self, tenant_id: &str) -> AppResult<Vec<UserModel>>;

    /// 检查邮箱是否已存在
    async fn email_exists(&self, email: &str) -> AppResult<bool>;

    /// 更新用户名字
    async fn update_name(&self, user_id: &str, name: &str) -> AppResult<()>;

    /// 更新用户偏好设置
    async fn update_preferences(&self, user_id: &str, preferences: serde_json::Value) -> AppResult<()>;
}

// ============================================================================
// SeaORM 实现
// ============================================================================

/// SeaORM 用户仓储实现
pub struct SeaOrmUserRepository {
    db: Arc<DatabaseConnection>,
}

impl SeaOrmUserRepository {
    pub fn new(db: Arc<DatabaseConnection>) -> Self {
        Self { db }
    }
}

#[async_trait]
impl UserRepository for SeaOrmUserRepository {
    async fn find_by_id(&self, id: &str) -> AppResult<Option<UserModel>> {
        let uuid = Uuid::parse_str(id).map_err(|e| {
            error!("无效的用户 ID 格式: {}", e);
            AppError::ValidationError {
                message: format!("无效的用户 ID: {}", id),
            }
        })?;

        UserEntity::find_by_id(uuid)
            .filter(UserColumn::DeletedAt.is_null())
            .one(self.db.as_ref())
            .await
            .map_err(|e| {
                error!("查询用户失败: {}", e);
                AppError::DatabaseError(e.to_string())
            })
    }

    async fn find_by_email(&self, email: &str) -> AppResult<Option<UserModel>> {
        UserEntity::find()
            .filter(UserColumn::Email.eq(email.to_lowercase()))
            .filter(UserColumn::DeletedAt.is_null())
            .one(self.db.as_ref())
            .await
            .map_err(|e| {
                error!("根据邮箱查询用户失败: {}", e);
                AppError::DatabaseError(e.to_string())
            })
    }

    async fn create(&self, user: &UserModel) -> AppResult<UserModel> {
        let active_model = UserActiveModel {
            id: Set(user.id.clone()),
            tenant_id: Set(user.tenant_id.clone()),
            email: Set(user.email.clone()),
            password_hash: Set(user.password_hash.clone()),
            name: Set(user.name.clone()),
            avatar_url: Set(user.avatar_url.clone()),
            status: Set(user.status.clone()),
            role: Set(user.role.clone()),
            preferences: Set(user.preferences.clone()),
            last_login_at: Set(user.last_login_at),
            created_at: Set(user.created_at),
            updated_at: Set(user.updated_at),
            deleted_at: Set(None),
        };

        active_model.insert(self.db.as_ref()).await.map_err(|e| {
            error!("创建用户失败: {}", e);
            AppError::DatabaseError(e.to_string())
        })
    }

    async fn update(&self, user: &UserModel) -> AppResult<UserModel> {
        let active_model = UserActiveModel {
            id: Set(user.id.clone()),
            tenant_id: Set(user.tenant_id.clone()),
            email: Set(user.email.clone()),
            password_hash: Set(user.password_hash.clone()),
            name: Set(user.name.clone()),
            avatar_url: Set(user.avatar_url.clone()),
            status: Set(user.status.clone()),
            role: Set(user.role.clone()),
            preferences: Set(user.preferences.clone()),
            last_login_at: Set(user.last_login_at),
            created_at: Set(user.created_at),
            updated_at: Set(Utc::now()),
            deleted_at: Set(user.deleted_at),
        };

        active_model.update(self.db.as_ref()).await.map_err(|e| {
            error!("更新用户失败: {}", e);
            AppError::DatabaseError(e.to_string())
        })
    }

    async fn update_last_login(&self, user_id: &str) -> AppResult<()> {
        let user = self
            .find_by_id(user_id)
            .await?
            .ok_or_else(|| AppError::NotFound {
                resource_type: "user".to_string(),
                resource_id: user_id.to_string(),
            })?;

        let mut active_model: UserActiveModel = user.into();
        active_model.last_login_at = Set(Some(Utc::now()));
        active_model.updated_at = Set(Utc::now());

        active_model.update(self.db.as_ref()).await.map_err(|e| {
            error!("更新最后登录时间失败: {}", e);
            AppError::DatabaseError(e.to_string())
        })?;

        Ok(())
    }

    async fn update_password(&self, user_id: &str, password_hash: &str) -> AppResult<()> {
        let user = self
            .find_by_id(user_id)
            .await?
            .ok_or_else(|| AppError::NotFound {
                resource_type: "user".to_string(),
                resource_id: user_id.to_string(),
            })?;

        let mut active_model: UserActiveModel = user.into();
        active_model.password_hash = Set(Some(password_hash.to_string()));
        active_model.updated_at = Set(Utc::now());

        active_model.update(self.db.as_ref()).await.map_err(|e| {
            error!("更新密码失败: {}", e);
            AppError::DatabaseError(e.to_string())
        })?;

        Ok(())
    }

    async fn update_status(&self, user_id: &str, status: UserStatus) -> AppResult<()> {
        let user = self
            .find_by_id(user_id)
            .await?
            .ok_or_else(|| AppError::NotFound {
                resource_type: "user".to_string(),
                resource_id: user_id.to_string(),
            })?;

        let mut active_model: UserActiveModel = user.into();
        active_model.status = Set(status);
        active_model.updated_at = Set(Utc::now());

        active_model.update(self.db.as_ref()).await.map_err(|e| {
            error!("更新用户状态失败: {}", e);
            AppError::DatabaseError(e.to_string())
        })?;

        Ok(())
    }

    async fn soft_delete(&self, user_id: &str) -> AppResult<()> {
        let user = self
            .find_by_id(user_id)
            .await?
            .ok_or_else(|| AppError::NotFound {
                resource_type: "user".to_string(),
                resource_id: user_id.to_string(),
            })?;

        let mut active_model: UserActiveModel = user.into();
        active_model.deleted_at = Set(Some(Utc::now()));
        active_model.updated_at = Set(Utc::now());

        active_model.update(self.db.as_ref()).await.map_err(|e| {
            error!("软删除用户失败: {}", e);
            AppError::DatabaseError(e.to_string())
        })?;

        Ok(())
    }

    async fn find_by_tenant(&self, tenant_id: &str) -> AppResult<Vec<UserModel>> {
        UserEntity::find()
            .filter(UserColumn::TenantId.eq(tenant_id))
            .filter(UserColumn::DeletedAt.is_null())
            .all(self.db.as_ref())
            .await
            .map_err(|e| {
                error!("根据租户查询用户失败: {}", e);
                AppError::DatabaseError(e.to_string())
            })
    }

    async fn email_exists(&self, email: &str) -> AppResult<bool> {
        let count = UserEntity::find()
            .filter(UserColumn::Email.eq(email.to_lowercase()))
            .filter(UserColumn::DeletedAt.is_null())
            .count(self.db.as_ref())
            .await
            .map_err(|e| {
                error!("检查邮箱是否存在失败: {}", e);
                AppError::DatabaseError(e.to_string())
            })?;

        Ok(count > 0)
    }

    async fn update_name(&self, user_id: &str, name: &str) -> AppResult<()> {
        let user = self
            .find_by_id(user_id)
            .await?
            .ok_or_else(|| AppError::NotFound {
                resource_type: "user".to_string(),
                resource_id: user_id.to_string(),
            })?;

        let mut active_model: UserActiveModel = user.into();
        active_model.name = Set(name.to_string());
        active_model.updated_at = Set(Utc::now());

        active_model.update(self.db.as_ref()).await.map_err(|e| {
            error!("更新用户名字失败: {}", e);
            AppError::DatabaseError(e.to_string())
        })?;

        Ok(())
    }

    async fn update_preferences(&self, user_id: &str, preferences: serde_json::Value) -> AppResult<()> {
        let user = self
            .find_by_id(user_id)
            .await?
            .ok_or_else(|| AppError::NotFound {
                resource_type: "user".to_string(),
                resource_id: user_id.to_string(),
            })?;

        let mut active_model: UserActiveModel = user.into();
        active_model.preferences = Set(Some(sea_orm::JsonValue::from(preferences)));
        active_model.updated_at = Set(Utc::now());

        active_model.update(self.db.as_ref()).await.map_err(|e| {
            error!("更新用户偏好失败: {}", e);
            AppError::DatabaseError(e.to_string())
        })?;

        Ok(())
    }
}

// ============================================================================
// Mock 实现（用于测试）
// ============================================================================

#[cfg(test)]
pub mod mock {
    use super::*;
    use std::collections::HashMap;
    use std::sync::RwLock;

    /// 内存用户仓储（用于测试）
    pub struct InMemoryUserRepository {
        users: RwLock<HashMap<String, UserModel>>,
    }

    impl InMemoryUserRepository {
        pub fn new() -> Self {
            Self {
                users: RwLock::new(HashMap::new()),
            }
        }

        pub fn with_user(user: UserModel) -> Self {
            let repo = Self::new();
            repo.users
                .write()
                .unwrap()
                .insert(user.id.to_string(), user);
            repo
        }
    }

    #[async_trait]
    impl UserRepository for InMemoryUserRepository {
        async fn find_by_id(&self, id: &str) -> AppResult<Option<UserModel>> {
            let users = self.users.read().unwrap();
            Ok(users.get(id).cloned().filter(|u| u.deleted_at.is_none()))
        }

        async fn find_by_email(&self, email: &str) -> AppResult<Option<UserModel>> {
            let users = self.users.read().unwrap();
            Ok(users
                .values()
                .find(|u| u.email.to_lowercase() == email.to_lowercase() && u.deleted_at.is_none())
                .cloned())
        }

        async fn create(&self, user: &UserModel) -> AppResult<UserModel> {
            let mut users = self.users.write().unwrap();
            users.insert(user.id.to_string(), user.clone());
            Ok(user.clone())
        }

        async fn update(&self, user: &UserModel) -> AppResult<UserModel> {
            let mut users = self.users.write().unwrap();
            users.insert(user.id.to_string(), user.clone());
            Ok(user.clone())
        }

        async fn update_last_login(&self, user_id: &str) -> AppResult<()> {
            let mut users = self.users.write().unwrap();
            if let Some(user) = users.get_mut(user_id) {
                user.last_login_at = Some(Utc::now());
                user.updated_at = Utc::now();
            }
            Ok(())
        }

        async fn update_password(&self, user_id: &str, password_hash: &str) -> AppResult<()> {
            let mut users = self.users.write().unwrap();
            if let Some(user) = users.get_mut(user_id) {
                user.password_hash = Some(password_hash.to_string());
                user.updated_at = Utc::now();
            }
            Ok(())
        }

        async fn update_status(&self, user_id: &str, status: UserStatus) -> AppResult<()> {
            let mut users = self.users.write().unwrap();
            if let Some(user) = users.get_mut(user_id) {
                user.status = status;
                user.updated_at = Utc::now();
            }
            Ok(())
        }

        async fn soft_delete(&self, user_id: &str) -> AppResult<()> {
            let mut users = self.users.write().unwrap();
            if let Some(user) = users.get_mut(user_id) {
                user.deleted_at = Some(Utc::now());
                user.updated_at = Utc::now();
            }
            Ok(())
        }

        async fn find_by_tenant(&self, tenant_id: &str) -> AppResult<Vec<UserModel>> {
            let users = self.users.read().unwrap();
            Ok(users
                .values()
                .filter(|u| u.tenant_id == Uuid::parse_str(tenant_id).unwrap() && u.deleted_at.is_none())
                .cloned()
                .collect())
        }

        async fn email_exists(&self, email: &str) -> AppResult<bool> {
            let users = self.users.read().unwrap();
            Ok(users
                .values()
                .any(|u| u.email.to_lowercase() == email.to_lowercase() && u.deleted_at.is_none()))
        }

        async fn update_name(&self, user_id: &str, name: &str) -> AppResult<()> {
            let mut users = self.users.write().unwrap();
            if let Some(user) = users.get_mut(user_id) {
                user.name = name.to_string();
                user.updated_at = Utc::now();
            }
            Ok(())
        }

        async fn update_preferences(&self, user_id: &str, preferences: serde_json::Value) -> AppResult<()> {
            let mut users = self.users.write().unwrap();
            if let Some(user) = users.get_mut(user_id) {
                user.preferences = Some(sea_orm::JsonValue::from(preferences));
                user.updated_at = Utc::now();
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use insightflow_domain::UserRole;

    use super::mock::InMemoryUserRepository;
    use super::*;

    fn create_test_user() -> UserModel {
        UserModel {
            id: Uuid::parse_str("user-1").unwrap(),
            tenant_id: Uuid::parse_str("tenant-1").unwrap(),
            email: "test@example.com".to_string(),
            password_hash: Some("hash".to_string()),
            name: "Test User".to_string(),
            avatar_url: None,
            status: UserStatus::Active,
            role: UserRole::Developer,
            preferences: None,
            last_login_at: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            deleted_at: None,
        }
    }

    #[tokio::test]
    async fn test_create_and_find_by_id() {
        let repo = InMemoryUserRepository::new();
        let user = create_test_user();

        repo.create(&user).await.unwrap();
        let found = repo.find_by_id("user-1").await.unwrap();

        assert!(found.is_some());
        assert_eq!(found.unwrap().email, "test@example.com");
    }

    #[tokio::test]
    async fn test_find_by_email() {
        let repo = InMemoryUserRepository::with_user(create_test_user());
        let found = repo.find_by_email("test@example.com").await.unwrap();

        assert!(found.is_some());
        assert_eq!(found.unwrap().id, Uuid::parse_str("user-1").unwrap());
    }

    #[tokio::test]
    async fn test_email_exists() {
        let repo = InMemoryUserRepository::with_user(create_test_user());

        assert!(repo.email_exists("test@example.com").await.unwrap());
        assert!(!repo.email_exists("other@example.com").await.unwrap());
    }

    #[tokio::test]
    async fn test_soft_delete() {
        let repo = InMemoryUserRepository::with_user(create_test_user());

        repo.soft_delete("user-1").await.unwrap();
        let found = repo.find_by_id("user-1").await.unwrap();

        assert!(found.is_none());
    }
}
