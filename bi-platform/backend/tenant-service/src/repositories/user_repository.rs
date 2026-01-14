//! 用户仓储
//!
//! 提供用户数据的底层数据库操作

use std::sync::Arc;

use sea_orm::{
    DatabaseConnection, EntityTrait, QueryFilter, QueryOrder, ColumnTrait,
    PaginatorTrait, Condition,
};
use uuid::Uuid;

use insightflow_domain::entities::user::{
    self, Entity as UserEntity, Model as UserModel, UserStatus, UserRole,
};

/// 用户仓储
pub struct UserRepository {
    db: Arc<DatabaseConnection>,
}

/// 用户查询参数
pub struct UserQueryParams {
    pub tenant_id: String,
    pub page: u64,
    pub page_size: u64,
    pub status: Option<UserStatus>,
    pub role: Option<UserRole>,
    pub search: Option<String>,
}

/// 查询结果
pub struct QueryResult<T> {
    pub items: Vec<T>,
    pub total: u64,
}

impl UserRepository {
    /// 创建仓储实例
    pub fn new(db: Arc<DatabaseConnection>) -> Self {
        Self { db }
    }

    /// 根据 ID 查找用户
    pub async fn find_by_id(&self, id: &str, tenant_id: &str) -> Result<Option<UserModel>, sea_orm::DbErr> {
        let uuid = Uuid::parse_str(id).map_err(|e| sea_orm::DbErr::Custom(e.to_string()))?;
        let tenant_uuid = Uuid::parse_str(tenant_id).map_err(|e| sea_orm::DbErr::Custom(e.to_string()))?;
        UserEntity::find_by_id(uuid)
            .filter(user::Column::TenantId.eq(tenant_uuid))
            .filter(user::Column::DeletedAt.is_null())
            .one(self.db.as_ref())
            .await
    }

    /// 根据邮箱查找用户
    pub async fn find_by_email(&self, email: &str, tenant_id: &str) -> Result<Option<UserModel>, sea_orm::DbErr> {
        UserEntity::find()
            .filter(user::Column::Email.eq(email))
            .filter(user::Column::TenantId.eq(tenant_id))
            .filter(user::Column::DeletedAt.is_null())
            .one(self.db.as_ref())
            .await
    }

    /// 分页查询用户
    pub async fn find_all(&self, params: UserQueryParams) -> Result<QueryResult<UserModel>, sea_orm::DbErr> {
        let mut condition = Condition::all()
            .add(user::Column::TenantId.eq(&params.tenant_id))
            .add(user::Column::DeletedAt.is_null());

        if let Some(status) = params.status {
            condition = condition.add(user::Column::Status.eq(status));
        }

        if let Some(role) = params.role {
            condition = condition.add(user::Column::Role.eq(role));
        }

        if let Some(search) = &params.search {
            condition = condition.add(
                Condition::any()
                    .add(user::Column::Name.contains(search))
                    .add(user::Column::Email.contains(search))
            );
        }

        let query = UserEntity::find()
            .filter(condition)
            .order_by_desc(user::Column::CreatedAt);

        let total = query.clone().count(self.db.as_ref()).await?;

        let items = query
            .paginate(self.db.as_ref(), params.page_size)
            .fetch_page(params.page - 1)
            .await?;

        Ok(QueryResult { items, total })
    }

    /// 检查邮箱是否存在
    pub async fn email_exists(&self, email: &str, tenant_id: &str) -> Result<bool, sea_orm::DbErr> {
        let count = UserEntity::find()
            .filter(user::Column::Email.eq(email))
            .filter(user::Column::TenantId.eq(tenant_id))
            .count(self.db.as_ref())
            .await?;

        Ok(count > 0)
    }

    /// 获取租户下的活跃用户数量
    pub async fn count_active_by_tenant(&self, tenant_id: &str) -> Result<u64, sea_orm::DbErr> {
        UserEntity::find()
            .filter(user::Column::TenantId.eq(tenant_id))
            .filter(user::Column::Status.eq(UserStatus::Active))
            .filter(user::Column::DeletedAt.is_null())
            .count(self.db.as_ref())
            .await
    }

    /// 获取租户下特定角色的用户数量
    pub async fn count_by_role(&self, tenant_id: &str, role: UserRole) -> Result<u64, sea_orm::DbErr> {
        UserEntity::find()
            .filter(user::Column::TenantId.eq(tenant_id))
            .filter(user::Column::Role.eq(role))
            .filter(user::Column::DeletedAt.is_null())
            .count(self.db.as_ref())
            .await
    }
}
