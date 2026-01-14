//! 用户服务
//!
//! 处理用户创建、管理、认证等业务逻辑

use std::sync::Arc;

use sea_orm::{DatabaseConnection, EntityTrait, QueryFilter, ColumnTrait, Set, ActiveModelTrait, PaginatorTrait};
use uuid::Uuid;
use chrono::Utc;

use insightflow_domain::entities::user::{
    self, Entity as UserEntity, Model as UserModel,
    UserStatus, UserRole,
};

use super::auth_service::AuthService;

/// 用户服务错误
#[derive(Debug, thiserror::Error)]
pub enum UserServiceError {
    #[error("用户不存在")]
    NotFound,
    #[error("邮箱已存在")]
    EmailAlreadyExists,
    #[error("密码错误")]
    InvalidPassword,
    #[error("用户已被锁定")]
    UserLocked,
    #[error("密码哈希错误: {0}")]
    PasswordHash(String),
    #[error("数据库错误: {0}")]
    Database(#[from] sea_orm::DbErr),
}

/// 创建用户参数
pub struct CreateUserParams {
    pub tenant_id: String,
    pub email: String,
    pub password: Option<String>,
    pub name: String,
    pub role: UserRole,
}

/// 更新用户参数
pub struct UpdateUserParams {
    pub name: Option<String>,
    pub role: Option<UserRole>,
    pub status: Option<UserStatus>,
    pub avatar_url: Option<String>,
}

/// 用户列表参数
pub struct ListUsersParams {
    pub tenant_id: String,
    pub page: u64,
    pub page_size: u64,
    pub status: Option<UserStatus>,
    pub role: Option<UserRole>,
    pub search: Option<String>,
}

/// 用户列表结果
pub struct ListUsersResult {
    pub users: Vec<UserModel>,
    pub total: u64,
}

/// 用户服务
pub struct UserService {
    db: Arc<DatabaseConnection>,
}

impl UserService {
    /// 创建用户服务实例
    pub fn new(db: Arc<DatabaseConnection>) -> Self {
        Self { db }
    }

    /// 创建用户
    pub async fn create_user(&self, params: CreateUserParams) -> Result<UserModel, UserServiceError> {
        // 检查邮箱是否已存在
        let existing = UserEntity::find()
            .filter(user::Column::TenantId.eq(&params.tenant_id))
            .filter(user::Column::Email.eq(&params.email))
            .one(self.db.as_ref())
            .await?;

        if existing.is_some() {
            return Err(UserServiceError::EmailAlreadyExists);
        }

        // 哈希密码
        let password_hash = if let Some(password) = params.password {
            Some(AuthService::hash_password(&password)
                .map_err(|e| UserServiceError::PasswordHash(e.to_string()))?)
        } else {
            None
        };

        let user_id = Uuid::new_v4();
        let tenant_uuid = Uuid::parse_str(&params.tenant_id).map_err(|_| UserServiceError::NotFound)?;
        let now = Utc::now();

        let initial_status = if password_hash.is_some() { UserStatus::Active } else { UserStatus::Pending };

        let user = user::ActiveModel {
            id: Set(user_id),
            tenant_id: Set(tenant_uuid),
            email: Set(params.email),
            password_hash: Set(password_hash),
            name: Set(params.name),
            avatar_url: Set(None),
            status: Set(initial_status),
            role: Set(params.role),
            preferences: Set(None),
            last_login_at: Set(None),
            created_at: Set(now),
            updated_at: Set(now),
            deleted_at: Set(None),
        };

        let result = user.insert(self.db.as_ref()).await?;
        Ok(result)
    }

    /// 获取用户
    pub async fn get_user(&self, id: &str, tenant_id: &str) -> Result<UserModel, UserServiceError> {
        let uuid = Uuid::parse_str(id).map_err(|_| UserServiceError::NotFound)?;
        let tenant_uuid = Uuid::parse_str(tenant_id).map_err(|_| UserServiceError::NotFound)?;
        UserEntity::find_by_id(uuid)
            .filter(user::Column::TenantId.eq(tenant_uuid))
            .one(self.db.as_ref())
            .await?
            .ok_or(UserServiceError::NotFound)
    }

    /// 通过邮箱获取用户
    pub async fn get_user_by_email(&self, email: &str, tenant_id: &str) -> Result<UserModel, UserServiceError> {
        UserEntity::find()
            .filter(user::Column::TenantId.eq(tenant_id))
            .filter(user::Column::Email.eq(email))
            .one(self.db.as_ref())
            .await?
            .ok_or(UserServiceError::NotFound)
    }

    /// 获取用户列表
    pub async fn list_users(&self, params: ListUsersParams) -> Result<ListUsersResult, UserServiceError> {
        let mut query = UserEntity::find()
            .filter(user::Column::TenantId.eq(&params.tenant_id))
            .filter(user::Column::DeletedAt.is_null());

        if let Some(status) = params.status {
            query = query.filter(user::Column::Status.eq(status));
        }

        if let Some(role) = params.role {
            query = query.filter(user::Column::Role.eq(role));
        }

        if let Some(search) = &params.search {
            query = query.filter(
                user::Column::Name.contains(search)
                    .or(user::Column::Email.contains(search))
            );
        }

        let total = query.clone().count(self.db.as_ref()).await?;

        let users = query
            .paginate(self.db.as_ref(), params.page_size)
            .fetch_page(params.page - 1)
            .await?;

        Ok(ListUsersResult { users, total })
    }

    /// 更新用户
    pub async fn update_user(
        &self,
        id: &str,
        tenant_id: &str,
        params: UpdateUserParams,
    ) -> Result<UserModel, UserServiceError> {
        let user = self.get_user(id, tenant_id).await?;

        let mut active_model: user::ActiveModel = user.into();

        if let Some(name) = params.name {
            active_model.name = Set(name);
        }
        if let Some(role) = params.role {
            active_model.role = Set(role);
        }
        if let Some(status) = params.status {
            active_model.status = Set(status);
        }
        if let Some(avatar_url) = params.avatar_url {
            active_model.avatar_url = Set(Some(avatar_url));
        }

        active_model.updated_at = Set(Utc::now());

        let result = active_model.update(self.db.as_ref()).await?;
        Ok(result)
    }

    /// 软删除用户
    pub async fn delete_user(&self, id: &str, tenant_id: &str) -> Result<(), UserServiceError> {
        let user = self.get_user(id, tenant_id).await?;

        let mut active_model: user::ActiveModel = user.into();
        active_model.status = Set(UserStatus::Inactive);
        active_model.deleted_at = Set(Some(Utc::now()));
        active_model.updated_at = Set(Utc::now());

        active_model.update(self.db.as_ref()).await?;
        Ok(())
    }

    /// 验证用户密码
    pub async fn verify_password(
        &self,
        email: &str,
        tenant_id: &str,
        password: &str,
    ) -> Result<UserModel, UserServiceError> {
        let user = self.get_user_by_email(email, tenant_id).await?;

        // 检查用户状态
        if user.status == UserStatus::Locked {
            return Err(UserServiceError::UserLocked);
        }

        // 验证密码
        let password_hash = user.password_hash.as_ref()
            .ok_or(UserServiceError::InvalidPassword)?;

        let is_valid = AuthService::verify_password(password, password_hash)
            .map_err(|e| UserServiceError::PasswordHash(e.to_string()))?;

        if !is_valid {
            return Err(UserServiceError::InvalidPassword);
        }

        Ok(user)
    }

    /// 更新密码
    pub async fn update_password(
        &self,
        id: &str,
        tenant_id: &str,
        new_password: &str,
    ) -> Result<(), UserServiceError> {
        let user = self.get_user(id, tenant_id).await?;

        let password_hash = AuthService::hash_password(new_password)
            .map_err(|e| UserServiceError::PasswordHash(e.to_string()))?;

        let mut active_model: user::ActiveModel = user.into();
        active_model.password_hash = Set(Some(password_hash));
        active_model.updated_at = Set(Utc::now());

        active_model.update(self.db.as_ref()).await?;
        Ok(())
    }

    /// 更新最后登录时间
    pub async fn update_last_login(&self, id: &str, tenant_id: &str) -> Result<(), UserServiceError> {
        let user = self.get_user(id, tenant_id).await?;

        let mut active_model: user::ActiveModel = user.into();
        active_model.last_login_at = Set(Some(Utc::now()));
        active_model.updated_at = Set(Utc::now());

        active_model.update(self.db.as_ref()).await?;
        Ok(())
    }
}
