//! 租户服务
//!
//! 处理租户创建、管理、配额检查等业务逻辑

use std::sync::Arc;

use sea_orm::{DatabaseConnection, EntityTrait, QueryFilter, ColumnTrait, Set, ActiveModelTrait};
use uuid::Uuid;
use chrono::Utc;

use insightflow_domain::entities::tenant::{
    self, Entity as TenantEntity, Model as TenantModel,
    TenantStatus, TenantPlan, TenantQuotas, TenantSettings,
};

/// 租户服务错误
#[derive(Debug, thiserror::Error)]
pub enum TenantServiceError {
    #[error("租户不存在")]
    NotFound,
    #[error("租户 slug 已存在")]
    SlugAlreadyExists,
    #[error("配额超限: {0}")]
    QuotaExceeded(String),
    #[error("数据库错误: {0}")]
    Database(#[from] sea_orm::DbErr),
}

/// 创建租户参数
pub struct CreateTenantParams {
    pub name: String,
    pub slug: String,
    pub plan: TenantPlan,
    pub settings: Option<TenantSettings>,
}

/// 更新租户参数
pub struct UpdateTenantParams {
    pub name: Option<String>,
    pub status: Option<TenantStatus>,
    pub plan: Option<TenantPlan>,
}

/// 租户服务
pub struct TenantService {
    db: Arc<DatabaseConnection>,
}

impl TenantService {
    /// 创建租户服务实例
    pub fn new(db: Arc<DatabaseConnection>) -> Self {
        Self { db }
    }

    /// 创建租户
    pub async fn create_tenant(&self, params: CreateTenantParams) -> Result<TenantModel, TenantServiceError> {
        // 检查 slug 是否已存在
        let existing = TenantEntity::find()
            .filter(tenant::Column::Slug.eq(&params.slug))
            .one(self.db.as_ref())
            .await?;

        if existing.is_some() {
            return Err(TenantServiceError::SlugAlreadyExists);
        }

        // 创建租户记录
        let tenant_id = Uuid::new_v4();
        let now = Utc::now();

        let quotas = match params.plan {
            TenantPlan::Free => TenantQuotas::default(),
            TenantPlan::Starter => TenantQuotas {
                max_users: 10,
                max_datasources: 10,
                max_datasets: 50,
                max_dashboards: 100,
                max_reports: 50,
                max_storage_gb: 10,
                max_query_rows: 1_000_000,
            },
            TenantPlan::Professional => TenantQuotas {
                max_users: 50,
                max_datasources: 50,
                max_datasets: 200,
                max_dashboards: 500,
                max_reports: 200,
                max_storage_gb: 100,
                max_query_rows: 10_000_000,
            },
            TenantPlan::Enterprise => TenantQuotas {
                max_users: u32::MAX,
                max_datasources: u32::MAX,
                max_datasets: u32::MAX,
                max_dashboards: u32::MAX,
                max_reports: u32::MAX,
                max_storage_gb: u32::MAX,
                max_query_rows: u64::MAX,
            },
        };

        let tenant = tenant::ActiveModel {
            id: Set(tenant_id),
            name: Set(params.name),
            slug: Set(params.slug),
            status: Set(TenantStatus::Active),
            plan: Set(params.plan),
            settings: Set(params.settings.map(|s| serde_json::to_value(s).unwrap().into())),
            quotas: Set(Some(serde_json::to_value(quotas).unwrap().into())),
            created_at: Set(now),
            updated_at: Set(now),
            deleted_at: Set(None),
        };

        let result = tenant.insert(self.db.as_ref()).await?;

        // TODO: 创建租户专属数据库 schema
        // self.create_tenant_schema(&result.id).await?;

        Ok(result)
    }

    /// 获取租户
    pub async fn get_tenant(&self, id: &str) -> Result<TenantModel, TenantServiceError> {
        let uuid = Uuid::parse_str(id).map_err(|_| TenantServiceError::NotFound)?;
        TenantEntity::find_by_id(uuid)
            .one(self.db.as_ref())
            .await?
            .ok_or(TenantServiceError::NotFound)
    }

    /// 通过 slug 获取租户
    pub async fn get_tenant_by_slug(&self, slug: &str) -> Result<TenantModel, TenantServiceError> {
        TenantEntity::find()
            .filter(tenant::Column::Slug.eq(slug))
            .one(self.db.as_ref())
            .await?
            .ok_or(TenantServiceError::NotFound)
    }

    /// 更新租户
    pub async fn update_tenant(
        &self,
        id: &str,
        params: UpdateTenantParams,
    ) -> Result<TenantModel, TenantServiceError> {
        let tenant = self.get_tenant(id).await?;

        let mut active_model: tenant::ActiveModel = tenant.into();

        if let Some(name) = params.name {
            active_model.name = Set(name);
        }
        if let Some(status) = params.status {
            active_model.status = Set(status);
        }
        if let Some(plan) = params.plan {
            active_model.plan = Set(plan);
        }

        active_model.updated_at = Set(Utc::now());

        let result = active_model.update(self.db.as_ref()).await?;
        Ok(result)
    }

    /// 软删除租户
    pub async fn delete_tenant(&self, id: &str) -> Result<(), TenantServiceError> {
        let tenant = self.get_tenant(id).await?;

        let mut active_model: tenant::ActiveModel = tenant.into();
        active_model.status = Set(TenantStatus::Deleted);
        active_model.deleted_at = Set(Some(Utc::now()));
        active_model.updated_at = Set(Utc::now());

        active_model.update(self.db.as_ref()).await?;
        Ok(())
    }

    /// 获取租户配额
    pub async fn get_quotas(&self, id: &str) -> Result<TenantQuotas, TenantServiceError> {
        let tenant = self.get_tenant(id).await?;

        let quotas = tenant
            .quotas
            .map(|q| serde_json::from_value(q.into()).unwrap_or_default())
            .unwrap_or_default();

        Ok(quotas)
    }

    /// 检查配额
    pub async fn check_quota(
        &self,
        tenant_id: &str,
        resource: &str,
        current_count: u32,
    ) -> Result<bool, TenantServiceError> {
        let quotas = self.get_quotas(tenant_id).await?;

        let limit = match resource {
            "users" => quotas.max_users,
            "datasources" => quotas.max_datasources,
            "datasets" => quotas.max_datasets,
            "dashboards" => quotas.max_dashboards,
            "reports" => quotas.max_reports,
            _ => return Ok(true),
        };

        if current_count >= limit {
            return Err(TenantServiceError::QuotaExceeded(format!(
                "{} 已达上限 {}",
                resource, limit
            )));
        }

        Ok(true)
    }

    /// 更新租户设置
    pub async fn update_settings(
        &self,
        id: &str,
        settings: TenantSettings,
    ) -> Result<TenantModel, TenantServiceError> {
        let tenant = self.get_tenant(id).await?;

        let mut active_model: tenant::ActiveModel = tenant.into();
        active_model.settings = Set(Some(serde_json::to_value(settings).unwrap().into()));
        active_model.updated_at = Set(Utc::now());

        let result = active_model.update(self.db.as_ref()).await?;
        Ok(result)
    }
}
