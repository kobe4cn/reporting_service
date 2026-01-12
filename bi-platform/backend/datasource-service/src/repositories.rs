//! 数据源仓库层
//!
//! 提供数据源相关的数据库 CRUD 操作

use chrono::Utc;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, DatabaseConnection, EntityTrait, PaginatorTrait,
    QueryFilter, QueryOrder, QuerySelect, Set, TransactionTrait,
};
use uuid::Uuid;

use crate::models::{
    column_metadata, datasource, schema_metadata, sync_history, table_metadata, DataSourceStatus,
};

/// 仓库错误
#[derive(Debug, thiserror::Error)]
pub enum RepositoryError {
    #[error("数据库错误: {0}")]
    Database(#[from] sea_orm::DbErr),
    #[error("记录不存在")]
    NotFound,
    #[error("名称已存在")]
    NameAlreadyExists,
}

/// 分页参数
#[derive(Debug, Clone)]
pub struct Pagination {
    pub page: u32,
    pub page_size: u32,
}

impl Default for Pagination {
    fn default() -> Self {
        Self {
            page: 1,
            page_size: 20,
        }
    }
}

/// 分页结果
#[derive(Debug)]
pub struct PaginatedResult<T> {
    pub data: Vec<T>,
    pub total: u64,
    pub page: u32,
    pub page_size: u32,
    pub total_pages: u32,
}

/// 数据源筛选条件
#[derive(Debug, Default)]
pub struct DataSourceFilter {
    pub source_type: Option<String>,
    pub status: Option<DataSourceStatus>,
    pub search: Option<String>,
}

/// 数据源仓库
pub struct DataSourceRepository;

impl DataSourceRepository {
    /// 创建数据源
    pub async fn create(
        db: &DatabaseConnection,
        tenant_id: &str,
        name: &str,
        description: Option<&str>,
        source_type: &str,
        connection_config: serde_json::Value,
        created_by: &str,
    ) -> Result<datasource::Model, RepositoryError> {
        // 检查名称是否已存在
        let existing = datasource::Entity::find()
            .filter(datasource::Column::TenantId.eq(tenant_id))
            .filter(datasource::Column::Name.eq(name))
            .filter(datasource::Column::DeletedAt.is_null())
            .one(db)
            .await?;

        if existing.is_some() {
            return Err(RepositoryError::NameAlreadyExists);
        }

        let now = Utc::now();
        let model = datasource::ActiveModel {
            id: Set(Uuid::new_v4().to_string()),
            tenant_id: Set(tenant_id.to_string()),
            name: Set(name.to_string()),
            description: Set(description.map(|s| s.to_string())),
            source_type: Set(source_type.to_string()),
            connection_config: Set(connection_config.into()),
            status: Set(DataSourceStatus::Pending),
            last_sync_at: Set(None),
            last_test_at: Set(None),
            last_error: Set(None),
            created_by: Set(created_by.to_string()),
            created_at: Set(now),
            updated_at: Set(now),
            deleted_at: Set(None),
        };

        let result = model.insert(db).await?;
        Ok(result)
    }

    /// 根据 ID 获取数据源
    pub async fn find_by_id(
        db: &DatabaseConnection,
        id: &str,
        tenant_id: &str,
    ) -> Result<Option<datasource::Model>, RepositoryError> {
        let result = datasource::Entity::find_by_id(id)
            .filter(datasource::Column::TenantId.eq(tenant_id))
            .filter(datasource::Column::DeletedAt.is_null())
            .one(db)
            .await?;

        Ok(result)
    }

    /// 获取数据源列表
    pub async fn list(
        db: &DatabaseConnection,
        tenant_id: &str,
        filter: &DataSourceFilter,
        pagination: &Pagination,
    ) -> Result<PaginatedResult<datasource::Model>, RepositoryError> {
        let mut condition = Condition::all()
            .add(datasource::Column::TenantId.eq(tenant_id))
            .add(datasource::Column::DeletedAt.is_null());

        if let Some(ref source_type) = filter.source_type {
            condition = condition.add(datasource::Column::SourceType.eq(source_type));
        }

        if let Some(ref status) = filter.status {
            condition = condition.add(datasource::Column::Status.eq(*status));
        }

        if let Some(ref search) = filter.search {
            condition = condition.add(
                Condition::any()
                    .add(datasource::Column::Name.contains(search))
                    .add(datasource::Column::Description.contains(search)),
            );
        }

        // 计算总数
        let total = datasource::Entity::find()
            .filter(condition.clone())
            .count(db)
            .await?;

        // 分页查询
        let offset = ((pagination.page - 1) * pagination.page_size) as u64;
        let data = datasource::Entity::find()
            .filter(condition)
            .order_by_desc(datasource::Column::CreatedAt)
            .offset(offset)
            .limit(pagination.page_size as u64)
            .all(db)
            .await?;

        let total_pages = ((total as f64) / (pagination.page_size as f64)).ceil() as u32;

        Ok(PaginatedResult {
            data,
            total,
            page: pagination.page,
            page_size: pagination.page_size,
            total_pages,
        })
    }

    /// 更新数据源
    pub async fn update(
        db: &DatabaseConnection,
        id: &str,
        tenant_id: &str,
        name: Option<&str>,
        description: Option<Option<&str>>,
        connection_config: Option<serde_json::Value>,
    ) -> Result<datasource::Model, RepositoryError> {
        let existing = Self::find_by_id(db, id, tenant_id).await?;
        let model = existing.ok_or(RepositoryError::NotFound)?;

        // 如果更新名称，检查是否与其他数据源冲突
        if let Some(new_name) = name {
            if new_name != model.name {
                let conflict = datasource::Entity::find()
                    .filter(datasource::Column::TenantId.eq(tenant_id))
                    .filter(datasource::Column::Name.eq(new_name))
                    .filter(datasource::Column::Id.ne(id))
                    .filter(datasource::Column::DeletedAt.is_null())
                    .one(db)
                    .await?;

                if conflict.is_some() {
                    return Err(RepositoryError::NameAlreadyExists);
                }
            }
        }

        let mut active_model: datasource::ActiveModel = model.into();
        active_model.updated_at = Set(Utc::now());

        if let Some(new_name) = name {
            active_model.name = Set(new_name.to_string());
        }

        if let Some(new_desc) = description {
            active_model.description = Set(new_desc.map(|s| s.to_string()));
        }

        if let Some(new_config) = connection_config {
            active_model.connection_config = Set(new_config.into());
            // 更新连接配置后重置状态
            active_model.status = Set(DataSourceStatus::Pending);
        }

        let result = active_model.update(db).await?;
        Ok(result)
    }

    /// 软删除数据源
    pub async fn delete(
        db: &DatabaseConnection,
        id: &str,
        tenant_id: &str,
    ) -> Result<(), RepositoryError> {
        let existing = Self::find_by_id(db, id, tenant_id).await?;
        let model = existing.ok_or(RepositoryError::NotFound)?;

        let mut active_model: datasource::ActiveModel = model.into();
        active_model.deleted_at = Set(Some(Utc::now()));
        active_model.update(db).await?;

        Ok(())
    }

    /// 更新数据源状态
    pub async fn update_status(
        db: &DatabaseConnection,
        id: &str,
        status: DataSourceStatus,
        error_message: Option<&str>,
    ) -> Result<(), RepositoryError> {
        let model = datasource::Entity::find_by_id(id)
            .one(db)
            .await?
            .ok_or(RepositoryError::NotFound)?;

        let mut active_model: datasource::ActiveModel = model.into();
        active_model.status = Set(status);
        active_model.last_error = Set(error_message.map(|s| s.to_string()));
        active_model.updated_at = Set(Utc::now());

        if status == DataSourceStatus::Connected {
            active_model.last_test_at = Set(Some(Utc::now()));
        }

        active_model.update(db).await?;
        Ok(())
    }

    /// 更新最后同步时间
    pub async fn update_last_sync(db: &DatabaseConnection, id: &str) -> Result<(), RepositoryError> {
        let model = datasource::Entity::find_by_id(id)
            .one(db)
            .await?
            .ok_or(RepositoryError::NotFound)?;

        let mut active_model: datasource::ActiveModel = model.into();
        active_model.last_sync_at = Set(Some(Utc::now()));
        active_model.updated_at = Set(Utc::now());
        active_model.update(db).await?;

        Ok(())
    }
}

/// Schema 元数据仓库
pub struct SchemaMetadataRepository;

impl SchemaMetadataRepository {
    /// 批量保存 schema 元数据
    pub async fn upsert_many(
        db: &DatabaseConnection,
        datasource_id: &str,
        schemas: Vec<(String, bool)>, // (name, is_system)
    ) -> Result<usize, RepositoryError> {
        let now = Utc::now();
        let txn = db.begin().await?;

        // 先删除旧的记录
        schema_metadata::Entity::delete_many()
            .filter(schema_metadata::Column::DatasourceId.eq(datasource_id))
            .exec(&txn)
            .await?;

        // 批量插入新记录
        let models: Vec<schema_metadata::ActiveModel> = schemas
            .iter()
            .map(|(name, is_system)| schema_metadata::ActiveModel {
                id: Set(Uuid::new_v4().to_string()),
                datasource_id: Set(datasource_id.to_string()),
                name: Set(name.clone()),
                is_system: Set(*is_system),
                synced_at: Set(now),
            })
            .collect();

        let count = models.len();
        if !models.is_empty() {
            schema_metadata::Entity::insert_many(models)
                .exec(&txn)
                .await?;
        }

        txn.commit().await?;
        Ok(count)
    }

    /// 获取数据源的所有 schema
    pub async fn list_by_datasource(
        db: &DatabaseConnection,
        datasource_id: &str,
    ) -> Result<Vec<schema_metadata::Model>, RepositoryError> {
        let result = schema_metadata::Entity::find()
            .filter(schema_metadata::Column::DatasourceId.eq(datasource_id))
            .order_by_asc(schema_metadata::Column::Name)
            .all(db)
            .await?;

        Ok(result)
    }
}

/// 表元数据仓库
pub struct TableMetadataRepository;

impl TableMetadataRepository {
    /// 批量保存表元数据
    pub async fn upsert_many(
        db: &DatabaseConnection,
        datasource_id: &str,
        schema_name: &str,
        tables: Vec<crate::connectors::TableMetadata>,
    ) -> Result<usize, RepositoryError> {
        let now = Utc::now();
        let txn = db.begin().await?;

        // 先删除该 schema 下的旧记录
        table_metadata::Entity::delete_many()
            .filter(table_metadata::Column::DatasourceId.eq(datasource_id))
            .filter(table_metadata::Column::SchemaName.eq(schema_name))
            .exec(&txn)
            .await?;

        // 批量插入新记录
        let models: Vec<table_metadata::ActiveModel> = tables
            .iter()
            .map(|t| table_metadata::ActiveModel {
                id: Set(Uuid::new_v4().to_string()),
                datasource_id: Set(datasource_id.to_string()),
                schema_name: Set(schema_name.to_string()),
                name: Set(t.name.clone()),
                table_type: Set(t.table_type.clone()),
                row_count: Set(t.row_count.map(|c| c as i64)),
                comment: Set(t.comment.clone()),
                synced_at: Set(now),
            })
            .collect();

        let count = models.len();
        if !models.is_empty() {
            table_metadata::Entity::insert_many(models)
                .exec(&txn)
                .await?;
        }

        txn.commit().await?;
        Ok(count)
    }

    /// 获取 schema 下的所有表
    pub async fn list_by_schema(
        db: &DatabaseConnection,
        datasource_id: &str,
        schema_name: &str,
    ) -> Result<Vec<table_metadata::Model>, RepositoryError> {
        let result = table_metadata::Entity::find()
            .filter(table_metadata::Column::DatasourceId.eq(datasource_id))
            .filter(table_metadata::Column::SchemaName.eq(schema_name))
            .order_by_asc(table_metadata::Column::Name)
            .all(db)
            .await?;

        Ok(result)
    }

    /// 根据名称查找表
    pub async fn find_by_name(
        db: &DatabaseConnection,
        datasource_id: &str,
        schema_name: &str,
        table_name: &str,
    ) -> Result<Option<table_metadata::Model>, RepositoryError> {
        let result = table_metadata::Entity::find()
            .filter(table_metadata::Column::DatasourceId.eq(datasource_id))
            .filter(table_metadata::Column::SchemaName.eq(schema_name))
            .filter(table_metadata::Column::Name.eq(table_name))
            .one(db)
            .await?;

        Ok(result)
    }
}

/// 列元数据仓库
pub struct ColumnMetadataRepository;

impl ColumnMetadataRepository {
    /// 批量保存列元数据
    pub async fn upsert_many(
        db: &DatabaseConnection,
        table_id: &str,
        columns: Vec<crate::connectors::ColumnDetailMetadata>,
    ) -> Result<usize, RepositoryError> {
        let now = Utc::now();
        let txn = db.begin().await?;

        // 先删除旧记录
        column_metadata::Entity::delete_many()
            .filter(column_metadata::Column::TableId.eq(table_id))
            .exec(&txn)
            .await?;

        // 批量插入新记录
        let models: Vec<column_metadata::ActiveModel> = columns
            .iter()
            .map(|c| column_metadata::ActiveModel {
                id: Set(Uuid::new_v4().to_string()),
                table_id: Set(table_id.to_string()),
                name: Set(c.name.clone()),
                ordinal_position: Set(c.ordinal_position as i32),
                data_type: Set(c.data_type.clone()),
                character_max_length: Set(c.character_maximum_length.map(|l| l as i64)),
                numeric_precision: Set(c.numeric_precision.map(|p| p as i32)),
                numeric_scale: Set(c.numeric_scale.map(|s| s as i32)),
                nullable: Set(c.nullable),
                default_value: Set(c.default_value.clone()),
                is_primary_key: Set(c.is_primary_key),
                is_foreign_key: Set(c.is_foreign_key),
                comment: Set(c.comment.clone()),
                synced_at: Set(now),
            })
            .collect();

        let count = models.len();
        if !models.is_empty() {
            column_metadata::Entity::insert_many(models)
                .exec(&txn)
                .await?;
        }

        txn.commit().await?;
        Ok(count)
    }

    /// 获取表的所有列
    pub async fn list_by_table(
        db: &DatabaseConnection,
        table_id: &str,
    ) -> Result<Vec<column_metadata::Model>, RepositoryError> {
        let result = column_metadata::Entity::find()
            .filter(column_metadata::Column::TableId.eq(table_id))
            .order_by_asc(column_metadata::Column::OrdinalPosition)
            .all(db)
            .await?;

        Ok(result)
    }
}

/// 同步历史仓库
pub struct SyncHistoryRepository;

impl SyncHistoryRepository {
    /// 创建同步记录
    pub async fn create(
        db: &DatabaseConnection,
        datasource_id: &str,
    ) -> Result<sync_history::Model, RepositoryError> {
        let model = sync_history::ActiveModel {
            id: Set(Uuid::new_v4().to_string()),
            datasource_id: Set(datasource_id.to_string()),
            status: Set(sync_history::SyncStatus::Running),
            schemas_synced: Set(0),
            tables_synced: Set(0),
            columns_synced: Set(0),
            started_at: Set(Utc::now()),
            completed_at: Set(None),
            error_message: Set(None),
        };

        let result = model.insert(db).await?;
        Ok(result)
    }

    /// 更新同步记录为完成
    pub async fn complete(
        db: &DatabaseConnection,
        id: &str,
        schemas_synced: i32,
        tables_synced: i32,
        columns_synced: i32,
    ) -> Result<(), RepositoryError> {
        let model = sync_history::Entity::find_by_id(id)
            .one(db)
            .await?
            .ok_or(RepositoryError::NotFound)?;

        let mut active_model: sync_history::ActiveModel = model.into();
        active_model.status = Set(sync_history::SyncStatus::Completed);
        active_model.schemas_synced = Set(schemas_synced);
        active_model.tables_synced = Set(tables_synced);
        active_model.columns_synced = Set(columns_synced);
        active_model.completed_at = Set(Some(Utc::now()));
        active_model.update(db).await?;

        Ok(())
    }

    /// 更新同步记录为失败
    pub async fn fail(
        db: &DatabaseConnection,
        id: &str,
        error_message: &str,
    ) -> Result<(), RepositoryError> {
        let model = sync_history::Entity::find_by_id(id)
            .one(db)
            .await?
            .ok_or(RepositoryError::NotFound)?;

        let mut active_model: sync_history::ActiveModel = model.into();
        active_model.status = Set(sync_history::SyncStatus::Failed);
        active_model.completed_at = Set(Some(Utc::now()));
        active_model.error_message = Set(Some(error_message.to_string()));
        active_model.update(db).await?;

        Ok(())
    }

    /// 获取数据源的最近同步历史
    pub async fn list_by_datasource(
        db: &DatabaseConnection,
        datasource_id: &str,
        limit: u64,
    ) -> Result<Vec<sync_history::Model>, RepositoryError> {
        let result = sync_history::Entity::find()
            .filter(sync_history::Column::DatasourceId.eq(datasource_id))
            .order_by_desc(sync_history::Column::StartedAt)
            .limit(limit)
            .all(db)
            .await?;

        Ok(result)
    }
}
