//! 租户实体

use chrono::{DateTime, Utc};
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// 租户实体
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(schema_name = "system", table_name = "tenants")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub status: TenantStatus,
    pub plan: TenantPlan,
    #[sea_orm(column_type = "JsonBinary", nullable)]
    pub settings: Option<Json>,
    #[sea_orm(column_type = "JsonBinary", nullable)]
    pub quotas: Option<Json>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[sea_orm(nullable)]
    pub deleted_at: Option<DateTime<Utc>>,
}

/// 租户状态
#[derive(Clone, Debug, PartialEq, Eq, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "String(StringLen::N(20))")]
pub enum TenantStatus {
    #[sea_orm(string_value = "active")]
    Active,
    #[sea_orm(string_value = "suspended")]
    Suspended,
    #[sea_orm(string_value = "pending")]
    Pending,
    #[sea_orm(string_value = "deleted")]
    Deleted,
}

/// 租户计划
#[derive(Clone, Debug, PartialEq, Eq, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "String(StringLen::N(20))")]
pub enum TenantPlan {
    #[sea_orm(string_value = "free")]
    Free,
    #[sea_orm(string_value = "starter")]
    Starter,
    #[sea_orm(string_value = "professional")]
    Professional,
    #[sea_orm(string_value = "enterprise")]
    Enterprise,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}

/// 租户配额
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TenantQuotas {
    pub max_users: u32,
    pub max_datasources: u32,
    pub max_datasets: u32,
    pub max_dashboards: u32,
    pub max_reports: u32,
    pub max_storage_gb: u32,
    pub max_query_rows: u64,
}

impl Default for TenantQuotas {
    fn default() -> Self {
        Self {
            max_users: 5,
            max_datasources: 3,
            max_datasets: 10,
            max_dashboards: 20,
            max_reports: 10,
            max_storage_gb: 1,
            max_query_rows: 100_000,
        }
    }
}

/// 租户设置
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TenantSettings {
    pub locale: Option<String>,
    pub timezone: Option<String>,
    pub date_format: Option<String>,
    pub number_format: Option<String>,
    pub theme: Option<String>,
    pub custom_domain: Option<String>,
    pub sso_config: Option<SsoConfig>,
}

/// SSO 配置
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SsoConfig {
    pub provider: SsoProvider,
    pub client_id: String,
    pub issuer_url: String,
    pub enabled: bool,
}

/// SSO 提供商
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SsoProvider {
    Okta,
    AzureAd,
    Google,
    Auth0,
    Custom,
}
