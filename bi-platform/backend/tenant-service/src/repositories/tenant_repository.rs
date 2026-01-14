//! 租户仓储
//!
//! 提供租户数据的底层数据库操作

use std::sync::Arc;

use sea_orm::{
    DatabaseConnection, EntityTrait, QueryFilter, QueryOrder, ColumnTrait,
    PaginatorTrait, Condition,
};
use uuid::Uuid;

use insightflow_domain::entities::tenant::{
    self, Entity as TenantEntity, Model as TenantModel, TenantStatus,
};

/// 租户仓储
pub struct TenantRepository {
    db: Arc<DatabaseConnection>,
}

/// 租户查询参数
pub struct TenantQueryParams {
    pub page: u64,
    pub page_size: u64,
    pub status: Option<TenantStatus>,
    pub search: Option<String>,
}

/// 查询结果
pub struct QueryResult<T> {
    pub items: Vec<T>,
    pub total: u64,
}

impl TenantRepository {
    /// 创建仓储实例
    pub fn new(db: Arc<DatabaseConnection>) -> Self {
        Self { db }
    }

    /// 根据 ID 查找租户
    pub async fn find_by_id(&self, id: &str) -> Result<Option<TenantModel>, sea_orm::DbErr> {
        let uuid = Uuid::parse_str(id).map_err(|e| sea_orm::DbErr::Custom(e.to_string()))?;
        TenantEntity::find_by_id(uuid)
            .filter(tenant::Column::DeletedAt.is_null())
            .one(self.db.as_ref())
            .await
    }

    /// 根据 slug 查找租户
    pub async fn find_by_slug(&self, slug: &str) -> Result<Option<TenantModel>, sea_orm::DbErr> {
        TenantEntity::find()
            .filter(tenant::Column::Slug.eq(slug))
            .filter(tenant::Column::DeletedAt.is_null())
            .one(self.db.as_ref())
            .await
    }

    /// 分页查询租户
    pub async fn find_all(&self, params: TenantQueryParams) -> Result<QueryResult<TenantModel>, sea_orm::DbErr> {
        let mut condition = Condition::all()
            .add(tenant::Column::DeletedAt.is_null());

        if let Some(status) = params.status {
            condition = condition.add(tenant::Column::Status.eq(status));
        }

        if let Some(search) = &params.search {
            condition = condition.add(
                Condition::any()
                    .add(tenant::Column::Name.contains(search))
                    .add(tenant::Column::Slug.contains(search))
            );
        }

        let query = TenantEntity::find()
            .filter(condition)
            .order_by_desc(tenant::Column::CreatedAt);

        let total = query.clone().count(self.db.as_ref()).await?;

        let items = query
            .paginate(self.db.as_ref(), params.page_size)
            .fetch_page(params.page - 1)
            .await?;

        Ok(QueryResult { items, total })
    }

    /// 检查 slug 是否存在
    pub async fn slug_exists(&self, slug: &str) -> Result<bool, sea_orm::DbErr> {
        let count = TenantEntity::find()
            .filter(tenant::Column::Slug.eq(slug))
            .count(self.db.as_ref())
            .await?;

        Ok(count > 0)
    }

    /// 获取活跃租户数量
    pub async fn count_active(&self) -> Result<u64, sea_orm::DbErr> {
        TenantEntity::find()
            .filter(tenant::Column::Status.eq(TenantStatus::Active))
            .filter(tenant::Column::DeletedAt.is_null())
            .count(self.db.as_ref())
            .await
    }
}
