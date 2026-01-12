//! 元数据提取和同步服务
//!
//! 从数据源提取 schema、表、列等元数据信息

use sea_orm::DatabaseConnection;
use std::sync::Arc;
use tracing::{error, info, instrument};

use crate::connectors::{Connector, ConnectorFactory};
use crate::repositories::{
    ColumnMetadataRepository, DataSourceRepository, RepositoryError, SchemaMetadataRepository,
    SyncHistoryRepository, TableMetadataRepository,
};
use crate::models::DataSourceStatus;

/// 元数据同步服务错误
#[derive(Debug, thiserror::Error)]
pub enum MetadataSyncError {
    #[error("数据源不存在")]
    DataSourceNotFound,
    #[error("连接器创建失败: {0}")]
    ConnectorCreationFailed(String),
    #[error("连接失败: {0}")]
    ConnectionFailed(String),
    #[error("元数据提取失败: {0}")]
    ExtractionFailed(String),
    #[error("存储失败: {0}")]
    StorageFailed(#[from] RepositoryError),
}

/// 元数据同步结果
#[derive(Debug)]
pub struct MetadataSyncResult {
    pub sync_history_id: String,
    pub schemas_synced: i32,
    pub tables_synced: i32,
    pub columns_synced: i32,
    pub duration_ms: u64,
}

/// 元数据同步服务
pub struct MetadataSyncService {
    db: Arc<DatabaseConnection>,
    connector_factory: Arc<ConnectorFactory>,
}

impl MetadataSyncService {
    /// 创建元数据同步服务实例
    pub fn new(db: Arc<DatabaseConnection>) -> Self {
        Self {
            db,
            connector_factory: Arc::new(ConnectorFactory::new()),
        }
    }

    /// 同步数据源的所有元数据
    #[instrument(skip(self), fields(datasource_id = %datasource_id))]
    pub async fn sync_all(
        &self,
        datasource_id: &str,
        tenant_id: &str,
    ) -> Result<MetadataSyncResult, MetadataSyncError> {
        let start = std::time::Instant::now();

        // 获取数据源配置
        let datasource = DataSourceRepository::find_by_id(&self.db, datasource_id, tenant_id)
            .await?
            .ok_or(MetadataSyncError::DataSourceNotFound)?;

        // 创建同步历史记录
        let sync_history = SyncHistoryRepository::create(&self.db, datasource_id).await?;

        // 创建连接器
        let config: serde_json::Value = datasource.connection_config.into();
        let connector = self
            .connector_factory
            .create(&datasource.source_type, &config)
            .map_err(|e| MetadataSyncError::ConnectorCreationFailed(e.to_string()))?;

        // 执行同步
        let result = self
            .do_sync(datasource_id, connector.as_ref(), &sync_history.id)
            .await;

        let duration_ms = start.elapsed().as_millis() as u64;

        match result {
            Ok((schemas, tables, columns)) => {
                // 更新同步历史为完成
                SyncHistoryRepository::complete(
                    &self.db,
                    &sync_history.id,
                    schemas,
                    tables,
                    columns,
                )
                .await?;

                // 更新数据源状态和最后同步时间
                DataSourceRepository::update_status(
                    &self.db,
                    datasource_id,
                    DataSourceStatus::Connected,
                    None,
                )
                .await?;
                DataSourceRepository::update_last_sync(&self.db, datasource_id).await?;

                info!(
                    datasource_id = %datasource_id,
                    schemas = schemas,
                    tables = tables,
                    columns = columns,
                    duration_ms = duration_ms,
                    "元数据同步完成"
                );

                Ok(MetadataSyncResult {
                    sync_history_id: sync_history.id,
                    schemas_synced: schemas,
                    tables_synced: tables,
                    columns_synced: columns,
                    duration_ms,
                })
            }
            Err(e) => {
                // 更新同步历史为失败
                let _ = SyncHistoryRepository::fail(&self.db, &sync_history.id, &e.to_string()).await;

                // 更新数据源状态为错误
                let _ = DataSourceRepository::update_status(
                    &self.db,
                    datasource_id,
                    DataSourceStatus::Error,
                    Some(&e.to_string()),
                )
                .await;

                error!(
                    datasource_id = %datasource_id,
                    error = %e,
                    "元数据同步失败"
                );

                Err(e)
            }
        }
    }

    /// 执行实际的同步操作
    async fn do_sync(
        &self,
        datasource_id: &str,
        connector: &dyn Connector,
        _sync_history_id: &str,
    ) -> Result<(i32, i32, i32), MetadataSyncError> {
        let mut total_schemas = 0i32;
        let mut total_tables = 0i32;
        let mut total_columns = 0i32;

        // 1. 获取所有 schema
        let schemas = connector
            .get_schemas()
            .await
            .map_err(|e| MetadataSyncError::ExtractionFailed(e.to_string()))?;

        let schema_data: Vec<(String, bool)> = schemas
            .iter()
            .map(|s| (s.name.clone(), s.is_system))
            .collect();

        total_schemas = SchemaMetadataRepository::upsert_many(&self.db, datasource_id, schema_data)
            .await? as i32;

        // 2. 对每个非系统 schema，获取表
        for schema in schemas.iter().filter(|s| !s.is_system) {
            let tables = connector
                .get_tables(&schema.name)
                .await
                .map_err(|e| MetadataSyncError::ExtractionFailed(e.to_string()))?;

            let tables_count =
                TableMetadataRepository::upsert_many(&self.db, datasource_id, &schema.name, tables.clone())
                    .await? as i32;
            total_tables += tables_count;

            // 3. 对每个表，获取列信息
            for table in &tables {
                // 获取表 ID（需要先查询）
                if let Some(table_model) = TableMetadataRepository::find_by_name(
                    &self.db,
                    datasource_id,
                    &schema.name,
                    &table.name,
                )
                .await?
                {
                    let columns = connector
                        .get_columns(&schema.name, &table.name)
                        .await
                        .map_err(|e| MetadataSyncError::ExtractionFailed(e.to_string()))?;

                    let columns_count =
                        ColumnMetadataRepository::upsert_many(&self.db, &table_model.id, columns)
                            .await? as i32;
                    total_columns += columns_count;
                }
            }
        }

        Ok((total_schemas, total_tables, total_columns))
    }

    /// 仅同步指定 schema 的元数据
    pub async fn sync_schema(
        &self,
        datasource_id: &str,
        tenant_id: &str,
        schema_name: &str,
    ) -> Result<(i32, i32), MetadataSyncError> {
        // 获取数据源配置
        let datasource = DataSourceRepository::find_by_id(&self.db, datasource_id, tenant_id)
            .await?
            .ok_or(MetadataSyncError::DataSourceNotFound)?;

        // 创建连接器
        let config: serde_json::Value = datasource.connection_config.into();
        let connector = self
            .connector_factory
            .create(&datasource.source_type, &config)
            .map_err(|e| MetadataSyncError::ConnectorCreationFailed(e.to_string()))?;

        let mut total_tables = 0i32;
        let mut total_columns = 0i32;

        // 获取表
        let tables = connector
            .get_tables(schema_name)
            .await
            .map_err(|e| MetadataSyncError::ExtractionFailed(e.to_string()))?;

        total_tables =
            TableMetadataRepository::upsert_many(&self.db, datasource_id, schema_name, tables.clone())
                .await? as i32;

        // 获取列
        for table in &tables {
            if let Some(table_model) = TableMetadataRepository::find_by_name(
                &self.db,
                datasource_id,
                schema_name,
                &table.name,
            )
            .await?
            {
                let columns = connector
                    .get_columns(schema_name, &table.name)
                    .await
                    .map_err(|e| MetadataSyncError::ExtractionFailed(e.to_string()))?;

                total_columns +=
                    ColumnMetadataRepository::upsert_many(&self.db, &table_model.id, columns)
                        .await? as i32;
            }
        }

        // 更新最后同步时间
        DataSourceRepository::update_last_sync(&self.db, datasource_id).await?;

        Ok((total_tables, total_columns))
    }
}

/// 元数据查询服务
pub struct MetadataQueryService {
    db: Arc<DatabaseConnection>,
    connector_factory: Arc<ConnectorFactory>,
}

impl MetadataQueryService {
    /// 创建元数据查询服务实例
    pub fn new(db: Arc<DatabaseConnection>) -> Self {
        Self {
            db,
            connector_factory: Arc::new(ConnectorFactory::new()),
        }
    }

    /// 获取数据源的 schema 列表（从缓存元数据）
    pub async fn list_schemas(
        &self,
        datasource_id: &str,
    ) -> Result<Vec<crate::models::schema_metadata::Model>, RepositoryError> {
        SchemaMetadataRepository::list_by_datasource(&self.db, datasource_id).await
    }

    /// 获取 schema 下的表列表（从缓存元数据）
    pub async fn list_tables(
        &self,
        datasource_id: &str,
        schema_name: &str,
    ) -> Result<Vec<crate::models::table_metadata::Model>, RepositoryError> {
        TableMetadataRepository::list_by_schema(&self.db, datasource_id, schema_name).await
    }

    /// 获取表的列信息（从缓存元数据）
    pub async fn list_columns(
        &self,
        table_id: &str,
    ) -> Result<Vec<crate::models::column_metadata::Model>, RepositoryError> {
        ColumnMetadataRepository::list_by_table(&self.db, table_id).await
    }

    /// 直接从数据源获取 schema 列表（实时查询）
    pub async fn list_schemas_live(
        &self,
        datasource_id: &str,
        tenant_id: &str,
    ) -> Result<Vec<crate::connectors::SchemaMetadata>, MetadataSyncError> {
        let datasource = DataSourceRepository::find_by_id(&self.db, datasource_id, tenant_id)
            .await?
            .ok_or(MetadataSyncError::DataSourceNotFound)?;

        let config: serde_json::Value = datasource.connection_config.into();
        let connector = self
            .connector_factory
            .create(&datasource.source_type, &config)
            .map_err(|e| MetadataSyncError::ConnectorCreationFailed(e.to_string()))?;

        connector
            .get_schemas()
            .await
            .map_err(|e| MetadataSyncError::ExtractionFailed(e.to_string()))
    }

    /// 直接从数据源获取表列表（实时查询）
    pub async fn list_tables_live(
        &self,
        datasource_id: &str,
        tenant_id: &str,
        schema_name: &str,
    ) -> Result<Vec<crate::connectors::TableMetadata>, MetadataSyncError> {
        let datasource = DataSourceRepository::find_by_id(&self.db, datasource_id, tenant_id)
            .await?
            .ok_or(MetadataSyncError::DataSourceNotFound)?;

        let config: serde_json::Value = datasource.connection_config.into();
        let connector = self
            .connector_factory
            .create(&datasource.source_type, &config)
            .map_err(|e| MetadataSyncError::ConnectorCreationFailed(e.to_string()))?;

        connector
            .get_tables(schema_name)
            .await
            .map_err(|e| MetadataSyncError::ExtractionFailed(e.to_string()))
    }

    /// 直接从数据源获取列信息（实时查询）
    pub async fn list_columns_live(
        &self,
        datasource_id: &str,
        tenant_id: &str,
        schema_name: &str,
        table_name: &str,
    ) -> Result<Vec<crate::connectors::ColumnDetailMetadata>, MetadataSyncError> {
        let datasource = DataSourceRepository::find_by_id(&self.db, datasource_id, tenant_id)
            .await?
            .ok_or(MetadataSyncError::DataSourceNotFound)?;

        let config: serde_json::Value = datasource.connection_config.into();
        let connector = self
            .connector_factory
            .create(&datasource.source_type, &config)
            .map_err(|e| MetadataSyncError::ConnectorCreationFailed(e.to_string()))?;

        connector
            .get_columns(schema_name, table_name)
            .await
            .map_err(|e| MetadataSyncError::ExtractionFailed(e.to_string()))
    }

    /// 预览表数据
    pub async fn preview_data(
        &self,
        datasource_id: &str,
        tenant_id: &str,
        schema_name: &str,
        table_name: &str,
        limit: u32,
    ) -> Result<crate::connectors::QueryResult, MetadataSyncError> {
        let datasource = DataSourceRepository::find_by_id(&self.db, datasource_id, tenant_id)
            .await?
            .ok_or(MetadataSyncError::DataSourceNotFound)?;

        let config: serde_json::Value = datasource.connection_config.into();
        let connector = self
            .connector_factory
            .create(&datasource.source_type, &config)
            .map_err(|e| MetadataSyncError::ConnectorCreationFailed(e.to_string()))?;

        connector
            .preview_data(schema_name, table_name, limit)
            .await
            .map_err(|e| MetadataSyncError::ExtractionFailed(e.to_string()))
    }
}
