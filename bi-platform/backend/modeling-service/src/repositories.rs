//! 数据访问层
//!
//! 提供数据集、版本和画布状态的持久化操作。
//! 使用 SeaORM 作为 ORM 框架，支持事务和批量操作。

use async_trait::async_trait;
use chrono::Utc;
use sea_orm::{
    entity::prelude::*, ActiveValue, Condition, DatabaseConnection, DatabaseTransaction,
    EntityTrait, Order, PaginatorTrait, QueryFilter, QueryOrder, QuerySelect, TransactionTrait,
};
use std::sync::Arc;
use tracing::{debug, instrument};

use crate::models::{
    CanvasState, DatasetSchemaConfig, DatasetListItem, VersionResponse,
    generate_id,
};

// ============================================================================
// 错误定义
// ============================================================================

/// 仓储层错误类型
#[derive(Debug, thiserror::Error)]
pub enum RepositoryError {
    #[error("数据集不存在: {0}")]
    DatasetNotFound(String),

    #[error("版本不存在: dataset={0}, version={1}")]
    VersionNotFound(String, i32),

    #[error("画布状态不存在: dataset={0}, user={1}")]
    CanvasStateNotFound(String, String),

    #[error("数据集名称已存在: {0}")]
    DatasetNameExists(String),

    #[error("数据库错误: {0}")]
    Database(#[from] DbErr),

    #[error("序列化错误: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("数据完整性错误: {0}")]
    DataIntegrity(String),
}

pub type RepositoryResult<T> = Result<T, RepositoryError>;

// ============================================================================
// 数据集 Entity 定义（与 models.rs 中的结构对应）
// ============================================================================

pub mod dataset {
    use sea_orm::entity::prelude::*;
    use serde::{Deserialize, Serialize};

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "datasets")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: String,
        pub tenant_id: String,
        pub workspace_id: String,
        pub name: String,
        #[sea_orm(nullable)]
        pub description: Option<String>,
        pub datasource_id: String,
        #[sea_orm(column_type = "JsonBinary")]
        pub schema_config: serde_json::Value,
        pub status: String,
        pub current_version: i32,
        pub created_by: String,
        pub created_at: DateTimeUtc,
        pub updated_at: DateTimeUtc,
        #[sea_orm(nullable)]
        pub deleted_at: Option<DateTimeUtc>,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {
        #[sea_orm(has_many = "super::dataset_version::Entity")]
        Versions,
        #[sea_orm(has_many = "super::canvas_state::Entity")]
        CanvasStates,
    }

    impl Related<super::dataset_version::Entity> for Entity {
        fn to() -> RelationDef {
            Relation::Versions.def()
        }
    }

    impl Related<super::canvas_state::Entity> for Entity {
        fn to() -> RelationDef {
            Relation::CanvasStates.def()
        }
    }

    impl ActiveModelBehavior for ActiveModel {}
}

pub mod dataset_version {
    use sea_orm::entity::prelude::*;
    use serde::{Deserialize, Serialize};

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "dataset_versions")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: String,
        pub dataset_id: String,
        pub version: i32,
        #[sea_orm(column_type = "JsonBinary")]
        pub schema_snapshot: serde_json::Value,
        pub change_summary: String,
        pub created_by: String,
        pub created_at: DateTimeUtc,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {
        #[sea_orm(
            belongs_to = "super::dataset::Entity",
            from = "Column::DatasetId",
            to = "super::dataset::Column::Id"
        )]
        Dataset,
    }

    impl Related<super::dataset::Entity> for Entity {
        fn to() -> RelationDef {
            Relation::Dataset.def()
        }
    }

    impl ActiveModelBehavior for ActiveModel {}
}

pub mod canvas_state {
    use sea_orm::entity::prelude::*;
    use serde::{Deserialize, Serialize};

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "canvas_states")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: String,
        pub dataset_id: String,
        pub user_id: String,
        #[sea_orm(column_type = "JsonBinary")]
        pub canvas_data: serde_json::Value,
        pub updated_at: DateTimeUtc,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {
        #[sea_orm(
            belongs_to = "super::dataset::Entity",
            from = "Column::DatasetId",
            to = "super::dataset::Column::Id"
        )]
        Dataset,
    }

    impl Related<super::dataset::Entity> for Entity {
        fn to() -> RelationDef {
            Relation::Dataset.def()
        }
    }

    impl ActiveModelBehavior for ActiveModel {}
}

// ============================================================================
// Repository Traits
// ============================================================================

/// 数据集仓储接口
#[async_trait]
pub trait DatasetRepository: Send + Sync {
    /// 创建数据集
    async fn create(
        &self,
        tenant_id: &str,
        workspace_id: &str,
        name: &str,
        description: Option<&str>,
        datasource_id: &str,
        schema_config: &DatasetSchemaConfig,
        created_by: &str,
    ) -> RepositoryResult<dataset::Model>;

    /// 根据 ID 获取数据集
    async fn find_by_id(&self, tenant_id: &str, id: &str) -> RepositoryResult<Option<dataset::Model>>;

    /// 获取数据集（必须存在，否则返回错误）
    async fn get_by_id(&self, tenant_id: &str, id: &str) -> RepositoryResult<dataset::Model>;

    /// 分页查询数据集列表
    async fn list(
        &self,
        tenant_id: &str,
        workspace_id: Option<&str>,
        datasource_id: Option<&str>,
        status: Option<&str>,
        search: Option<&str>,
        page: u32,
        page_size: u32,
    ) -> RepositoryResult<(Vec<dataset::Model>, u64)>;

    /// 更新数据集基本信息
    async fn update(
        &self,
        tenant_id: &str,
        id: &str,
        name: Option<&str>,
        description: Option<&str>,
    ) -> RepositoryResult<dataset::Model>;

    /// 更新数据集 Schema 配置
    async fn update_schema(
        &self,
        tenant_id: &str,
        id: &str,
        schema_config: &DatasetSchemaConfig,
    ) -> RepositoryResult<dataset::Model>;

    /// 更新数据集状态
    async fn update_status(
        &self,
        tenant_id: &str,
        id: &str,
        status: &str,
    ) -> RepositoryResult<dataset::Model>;

    /// 软删除数据集
    async fn soft_delete(&self, tenant_id: &str, id: &str) -> RepositoryResult<()>;

    /// 检查名称是否已存在
    async fn name_exists(
        &self,
        tenant_id: &str,
        workspace_id: &str,
        name: &str,
        exclude_id: Option<&str>,
    ) -> RepositoryResult<bool>;

    /// 发布数据集（创建新版本）
    async fn publish(
        &self,
        tenant_id: &str,
        id: &str,
        change_summary: &str,
        published_by: &str,
    ) -> RepositoryResult<i32>;
}

/// 版本仓储接口
#[async_trait]
pub trait VersionRepository: Send + Sync {
    /// 获取版本列表
    async fn list_versions(
        &self,
        dataset_id: &str,
    ) -> RepositoryResult<Vec<dataset_version::Model>>;

    /// 获取特定版本
    async fn get_version(
        &self,
        dataset_id: &str,
        version: i32,
    ) -> RepositoryResult<dataset_version::Model>;

    /// 创建版本
    async fn create_version(
        &self,
        dataset_id: &str,
        version: i32,
        schema_snapshot: &DatasetSchemaConfig,
        change_summary: &str,
        created_by: &str,
    ) -> RepositoryResult<dataset_version::Model>;
}

/// 画布状态仓储接口
#[async_trait]
pub trait CanvasStateRepository: Send + Sync {
    /// 获取画布状态
    async fn get_canvas_state(
        &self,
        dataset_id: &str,
        user_id: &str,
    ) -> RepositoryResult<Option<canvas_state::Model>>;

    /// 保存画布状态（upsert）
    async fn save_canvas_state(
        &self,
        dataset_id: &str,
        user_id: &str,
        canvas_state: &CanvasState,
    ) -> RepositoryResult<canvas_state::Model>;

    /// 删除画布状态
    async fn delete_canvas_state(
        &self,
        dataset_id: &str,
        user_id: &str,
    ) -> RepositoryResult<()>;
}

// ============================================================================
// Repository 实现
// ============================================================================

/// 数据集仓储实现
pub struct DatasetRepositoryImpl {
    db: Arc<DatabaseConnection>,
}

impl DatasetRepositoryImpl {
    pub fn new(db: Arc<DatabaseConnection>) -> Self {
        Self { db }
    }

    /// 在事务中执行操作
    pub async fn with_transaction<F, T>(&self, f: F) -> RepositoryResult<T>
    where
        F: for<'c> FnOnce(
                &'c DatabaseTransaction,
            ) -> std::pin::Pin<
                Box<dyn std::future::Future<Output = RepositoryResult<T>> + Send + 'c>,
            > + Send,
        T: Send,
    {
        let txn = self.db.begin().await?;
        match f(&txn).await {
            Ok(result) => {
                txn.commit().await?;
                Ok(result)
            }
            Err(e) => {
                txn.rollback().await?;
                Err(e)
            }
        }
    }
}

#[async_trait]
impl DatasetRepository for DatasetRepositoryImpl {
    #[instrument(skip(self, schema_config))]
    async fn create(
        &self,
        tenant_id: &str,
        workspace_id: &str,
        name: &str,
        description: Option<&str>,
        datasource_id: &str,
        schema_config: &DatasetSchemaConfig,
        created_by: &str,
    ) -> RepositoryResult<dataset::Model> {
        // 检查名称是否已存在
        if self
            .name_exists(tenant_id, workspace_id, name, None)
            .await?
        {
            return Err(RepositoryError::DatasetNameExists(name.to_string()));
        }

        let id = generate_id("ds");
        let now = Utc::now();
        let schema_json = serde_json::to_value(schema_config)?;

        let model = dataset::ActiveModel {
            id: ActiveValue::Set(id.clone()),
            tenant_id: ActiveValue::Set(tenant_id.to_string()),
            workspace_id: ActiveValue::Set(workspace_id.to_string()),
            name: ActiveValue::Set(name.to_string()),
            description: ActiveValue::Set(description.map(String::from)),
            datasource_id: ActiveValue::Set(datasource_id.to_string()),
            schema_config: ActiveValue::Set(schema_json),
            status: ActiveValue::Set("draft".to_string()),
            current_version: ActiveValue::Set(0),
            created_by: ActiveValue::Set(created_by.to_string()),
            created_at: ActiveValue::Set(now),
            updated_at: ActiveValue::Set(now),
            deleted_at: ActiveValue::Set(None),
        };

        let result = dataset::Entity::insert(model)
            .exec_with_returning(self.db.as_ref())
            .await?;

        debug!(dataset_id = %id, "Dataset created");
        Ok(result)
    }

    #[instrument(skip(self))]
    async fn find_by_id(&self, tenant_id: &str, id: &str) -> RepositoryResult<Option<dataset::Model>> {
        let result = dataset::Entity::find_by_id(id)
            .filter(dataset::Column::TenantId.eq(tenant_id))
            .filter(dataset::Column::DeletedAt.is_null())
            .one(self.db.as_ref())
            .await?;
        Ok(result)
    }

    #[instrument(skip(self))]
    async fn get_by_id(&self, tenant_id: &str, id: &str) -> RepositoryResult<dataset::Model> {
        self.find_by_id(tenant_id, id)
            .await?
            .ok_or_else(|| RepositoryError::DatasetNotFound(id.to_string()))
    }

    #[instrument(skip(self))]
    async fn list(
        &self,
        tenant_id: &str,
        workspace_id: Option<&str>,
        datasource_id: Option<&str>,
        status: Option<&str>,
        search: Option<&str>,
        page: u32,
        page_size: u32,
    ) -> RepositoryResult<(Vec<dataset::Model>, u64)> {
        let mut query = dataset::Entity::find()
            .filter(dataset::Column::TenantId.eq(tenant_id))
            .filter(dataset::Column::DeletedAt.is_null());

        // 应用过滤条件
        if let Some(ws_id) = workspace_id {
            query = query.filter(dataset::Column::WorkspaceId.eq(ws_id));
        }
        if let Some(ds_id) = datasource_id {
            query = query.filter(dataset::Column::DatasourceId.eq(ds_id));
        }
        if let Some(s) = status {
            query = query.filter(dataset::Column::Status.eq(s));
        }
        if let Some(s) = search {
            let pattern = format!("%{}%", s);
            query = query.filter(
                Condition::any()
                    .add(dataset::Column::Name.like(&pattern))
                    .add(dataset::Column::Description.like(&pattern)),
            );
        }

        // 排序和分页
        query = query.order_by(dataset::Column::UpdatedAt, Order::Desc);

        let paginator = query.paginate(self.db.as_ref(), page_size as u64);
        let total = paginator.num_items().await?;
        let items = paginator
            .fetch_page((page - 1) as u64)
            .await?;

        Ok((items, total))
    }

    #[instrument(skip(self))]
    async fn update(
        &self,
        tenant_id: &str,
        id: &str,
        name: Option<&str>,
        description: Option<&str>,
    ) -> RepositoryResult<dataset::Model> {
        let existing = self.get_by_id(tenant_id, id).await?;

        // 如果要更新名称，检查是否冲突
        if let Some(new_name) = name {
            if new_name != existing.name
                && self
                    .name_exists(tenant_id, &existing.workspace_id, new_name, Some(id))
                    .await?
            {
                return Err(RepositoryError::DatasetNameExists(new_name.to_string()));
            }
        }

        let mut model: dataset::ActiveModel = existing.into();
        model.updated_at = ActiveValue::Set(Utc::now());

        if let Some(n) = name {
            model.name = ActiveValue::Set(n.to_string());
        }
        if description.is_some() {
            model.description = ActiveValue::Set(description.map(String::from));
        }

        let result = model.update(self.db.as_ref()).await?;
        debug!(dataset_id = %id, "Dataset updated");
        Ok(result)
    }

    #[instrument(skip(self, schema_config))]
    async fn update_schema(
        &self,
        tenant_id: &str,
        id: &str,
        schema_config: &DatasetSchemaConfig,
    ) -> RepositoryResult<dataset::Model> {
        let existing = self.get_by_id(tenant_id, id).await?;
        let schema_json = serde_json::to_value(schema_config)?;

        let mut model: dataset::ActiveModel = existing.into();
        model.schema_config = ActiveValue::Set(schema_json);
        model.updated_at = ActiveValue::Set(Utc::now());
        // 更新 schema 后，状态变为 draft（如果之前是 published）
        model.status = ActiveValue::Set("draft".to_string());

        let result = model.update(self.db.as_ref()).await?;
        debug!(dataset_id = %id, "Dataset schema updated");
        Ok(result)
    }

    #[instrument(skip(self))]
    async fn update_status(
        &self,
        tenant_id: &str,
        id: &str,
        status: &str,
    ) -> RepositoryResult<dataset::Model> {
        let existing = self.get_by_id(tenant_id, id).await?;

        let mut model: dataset::ActiveModel = existing.into();
        model.status = ActiveValue::Set(status.to_string());
        model.updated_at = ActiveValue::Set(Utc::now());

        let result = model.update(self.db.as_ref()).await?;
        debug!(dataset_id = %id, status = %status, "Dataset status updated");
        Ok(result)
    }

    #[instrument(skip(self))]
    async fn soft_delete(&self, tenant_id: &str, id: &str) -> RepositoryResult<()> {
        let existing = self.get_by_id(tenant_id, id).await?;

        let mut model: dataset::ActiveModel = existing.into();
        model.deleted_at = ActiveValue::Set(Some(Utc::now()));
        model.updated_at = ActiveValue::Set(Utc::now());

        model.update(self.db.as_ref()).await?;
        debug!(dataset_id = %id, "Dataset soft deleted");
        Ok(())
    }

    #[instrument(skip(self))]
    async fn name_exists(
        &self,
        tenant_id: &str,
        workspace_id: &str,
        name: &str,
        exclude_id: Option<&str>,
    ) -> RepositoryResult<bool> {
        let mut query = dataset::Entity::find()
            .filter(dataset::Column::TenantId.eq(tenant_id))
            .filter(dataset::Column::WorkspaceId.eq(workspace_id))
            .filter(dataset::Column::Name.eq(name))
            .filter(dataset::Column::DeletedAt.is_null());

        if let Some(id) = exclude_id {
            query = query.filter(dataset::Column::Id.ne(id));
        }

        let count = query.count(self.db.as_ref()).await?;
        Ok(count > 0)
    }

    #[instrument(skip(self))]
    async fn publish(
        &self,
        tenant_id: &str,
        id: &str,
        change_summary: &str,
        published_by: &str,
    ) -> RepositoryResult<i32> {
        let txn = self.db.begin().await?;

        // 获取当前数据集
        let existing = dataset::Entity::find_by_id(id)
            .filter(dataset::Column::TenantId.eq(tenant_id))
            .filter(dataset::Column::DeletedAt.is_null())
            .one(&txn)
            .await?
            .ok_or_else(|| RepositoryError::DatasetNotFound(id.to_string()))?;

        let new_version = existing.current_version + 1;
        let now = Utc::now();

        // 创建版本快照
        let version_id = generate_id("dsv");
        let version_model = dataset_version::ActiveModel {
            id: ActiveValue::Set(version_id),
            dataset_id: ActiveValue::Set(id.to_string()),
            version: ActiveValue::Set(new_version),
            schema_snapshot: ActiveValue::Set(existing.schema_config.clone()),
            change_summary: ActiveValue::Set(change_summary.to_string()),
            created_by: ActiveValue::Set(published_by.to_string()),
            created_at: ActiveValue::Set(now),
        };
        dataset_version::Entity::insert(version_model)
            .exec(&txn)
            .await?;

        // 更新数据集状态和版本号
        let mut dataset_model: dataset::ActiveModel = existing.into();
        dataset_model.current_version = ActiveValue::Set(new_version);
        dataset_model.status = ActiveValue::Set("published".to_string());
        dataset_model.updated_at = ActiveValue::Set(now);
        dataset_model.update(&txn).await?;

        txn.commit().await?;

        debug!(dataset_id = %id, version = %new_version, "Dataset published");
        Ok(new_version)
    }
}

/// 版本仓储实现
pub struct VersionRepositoryImpl {
    db: Arc<DatabaseConnection>,
}

impl VersionRepositoryImpl {
    pub fn new(db: Arc<DatabaseConnection>) -> Self {
        Self { db }
    }
}

#[async_trait]
impl VersionRepository for VersionRepositoryImpl {
    #[instrument(skip(self))]
    async fn list_versions(
        &self,
        dataset_id: &str,
    ) -> RepositoryResult<Vec<dataset_version::Model>> {
        let versions = dataset_version::Entity::find()
            .filter(dataset_version::Column::DatasetId.eq(dataset_id))
            .order_by(dataset_version::Column::Version, Order::Desc)
            .all(self.db.as_ref())
            .await?;
        Ok(versions)
    }

    #[instrument(skip(self))]
    async fn get_version(
        &self,
        dataset_id: &str,
        version: i32,
    ) -> RepositoryResult<dataset_version::Model> {
        dataset_version::Entity::find()
            .filter(dataset_version::Column::DatasetId.eq(dataset_id))
            .filter(dataset_version::Column::Version.eq(version))
            .one(self.db.as_ref())
            .await?
            .ok_or_else(|| RepositoryError::VersionNotFound(dataset_id.to_string(), version))
    }

    #[instrument(skip(self, schema_snapshot))]
    async fn create_version(
        &self,
        dataset_id: &str,
        version: i32,
        schema_snapshot: &DatasetSchemaConfig,
        change_summary: &str,
        created_by: &str,
    ) -> RepositoryResult<dataset_version::Model> {
        let id = generate_id("dsv");
        let schema_json = serde_json::to_value(schema_snapshot)?;

        let model = dataset_version::ActiveModel {
            id: ActiveValue::Set(id),
            dataset_id: ActiveValue::Set(dataset_id.to_string()),
            version: ActiveValue::Set(version),
            schema_snapshot: ActiveValue::Set(schema_json),
            change_summary: ActiveValue::Set(change_summary.to_string()),
            created_by: ActiveValue::Set(created_by.to_string()),
            created_at: ActiveValue::Set(Utc::now()),
        };

        let result = dataset_version::Entity::insert(model)
            .exec_with_returning(self.db.as_ref())
            .await?;

        debug!(dataset_id = %dataset_id, version = %version, "Version created");
        Ok(result)
    }
}

/// 画布状态仓储实现
pub struct CanvasStateRepositoryImpl {
    db: Arc<DatabaseConnection>,
}

impl CanvasStateRepositoryImpl {
    pub fn new(db: Arc<DatabaseConnection>) -> Self {
        Self { db }
    }
}

#[async_trait]
impl CanvasStateRepository for CanvasStateRepositoryImpl {
    #[instrument(skip(self))]
    async fn get_canvas_state(
        &self,
        dataset_id: &str,
        user_id: &str,
    ) -> RepositoryResult<Option<canvas_state::Model>> {
        let result = canvas_state::Entity::find()
            .filter(canvas_state::Column::DatasetId.eq(dataset_id))
            .filter(canvas_state::Column::UserId.eq(user_id))
            .one(self.db.as_ref())
            .await?;
        Ok(result)
    }

    #[instrument(skip(self, canvas_state))]
    async fn save_canvas_state(
        &self,
        dataset_id: &str,
        user_id: &str,
        canvas_state: &CanvasState,
    ) -> RepositoryResult<canvas_state::Model> {
        let canvas_json = serde_json::to_value(canvas_state)?;
        let now = Utc::now();

        // 尝试查找现有记录
        let existing = self.get_canvas_state(dataset_id, user_id).await?;

        let result = if let Some(existing) = existing {
            // 更新现有记录
            let mut model: canvas_state::ActiveModel = existing.into();
            model.canvas_data = ActiveValue::Set(canvas_json);
            model.updated_at = ActiveValue::Set(now);
            model.update(self.db.as_ref()).await?
        } else {
            // 创建新记录
            let id = generate_id("cs");
            let model = canvas_state::ActiveModel {
                id: ActiveValue::Set(id),
                dataset_id: ActiveValue::Set(dataset_id.to_string()),
                user_id: ActiveValue::Set(user_id.to_string()),
                canvas_data: ActiveValue::Set(canvas_json),
                updated_at: ActiveValue::Set(now),
            };
            canvas_state::Entity::insert(model)
                .exec_with_returning(self.db.as_ref())
                .await?
        };

        debug!(dataset_id = %dataset_id, user_id = %user_id, "Canvas state saved");
        Ok(result)
    }

    #[instrument(skip(self))]
    async fn delete_canvas_state(
        &self,
        dataset_id: &str,
        user_id: &str,
    ) -> RepositoryResult<()> {
        canvas_state::Entity::delete_many()
            .filter(canvas_state::Column::DatasetId.eq(dataset_id))
            .filter(canvas_state::Column::UserId.eq(user_id))
            .exec(self.db.as_ref())
            .await?;

        debug!(dataset_id = %dataset_id, user_id = %user_id, "Canvas state deleted");
        Ok(())
    }
}

// ============================================================================
// 工具函数
// ============================================================================

/// 将数据库模型转换为列表项
pub fn dataset_to_list_item(
    model: &dataset::Model,
    datasource_name: &str,
) -> RepositoryResult<DatasetListItem> {
    let schema: DatasetSchemaConfig = serde_json::from_value(model.schema_config.clone())?;

    Ok(DatasetListItem {
        id: model.id.clone(),
        name: model.name.clone(),
        description: model.description.clone(),
        datasource_id: model.datasource_id.clone(),
        datasource_name: datasource_name.to_string(),
        status: model.status.clone(),
        version: model.current_version,
        dimension_count: schema.dimension_count(),
        measure_count: schema.measure_count(),
        relationship_count: schema.relationships.len(),
        created_at: model.created_at,
        updated_at: model.updated_at,
        created_by: model.created_by.clone(),
    })
}

/// 将版本模型转换为响应
pub fn version_to_response(model: &dataset_version::Model) -> VersionResponse {
    VersionResponse {
        version: model.version,
        created_at: model.created_at,
        created_by: model.created_by.clone(),
        change_summary: model.change_summary.clone(),
    }
}

// ============================================================================
// 测试
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dataset_to_list_item() {
        let schema = DatasetSchemaConfig::default();
        let schema_json = serde_json::to_value(&schema).unwrap();

        let model = dataset::Model {
            id: "ds_001".to_string(),
            tenant_id: "tenant_001".to_string(),
            workspace_id: "ws_001".to_string(),
            name: "Test Dataset".to_string(),
            description: Some("Test description".to_string()),
            datasource_id: "src_001".to_string(),
            schema_config: schema_json,
            status: "draft".to_string(),
            current_version: 1,
            created_by: "user_001".to_string(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            deleted_at: None,
        };

        let list_item = dataset_to_list_item(&model, "Production DB").unwrap();
        assert_eq!(list_item.id, "ds_001");
        assert_eq!(list_item.name, "Test Dataset");
        assert_eq!(list_item.datasource_name, "Production DB");
    }
}
