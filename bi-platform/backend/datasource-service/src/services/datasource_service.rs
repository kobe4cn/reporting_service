//! 数据源服务
//!
//! 处理数据源的创建、管理、连接测试等业务逻辑

use std::sync::Arc;

use sea_orm::DatabaseConnection;
use tracing::{info, instrument};

use crate::connectors::{ConnectorFactory, Connector};
use crate::metadata::MetadataSyncService;
use crate::models::DataSourceStatus;
use crate::repositories::{
    DataSourceFilter, DataSourceRepository, PaginatedResult, Pagination, RepositoryError,
};

/// 数据源服务错误
#[derive(Debug, thiserror::Error)]
pub enum DataSourceServiceError {
    #[error("数据源不存在")]
    NotFound,
    #[error("数据源名称已存在")]
    NameAlreadyExists,
    #[error("连接失败: {0}")]
    ConnectionFailed(String),
    #[error("不支持的数据源类型: {0}")]
    UnsupportedType(String),
    #[error("配置无效: {0}")]
    InvalidConfig(String),
    #[error("数据库错误: {0}")]
    Database(String),
    #[error("元数据同步失败: {0}")]
    MetadataSyncFailed(String),
}

impl From<RepositoryError> for DataSourceServiceError {
    fn from(e: RepositoryError) -> Self {
        match e {
            RepositoryError::NotFound => Self::NotFound,
            RepositoryError::NameAlreadyExists => Self::NameAlreadyExists,
            RepositoryError::Database(e) => Self::Database(e.to_string()),
        }
    }
}

/// 创建数据源参数
#[derive(Debug)]
pub struct CreateDataSourceParams {
    pub tenant_id: String,
    pub name: String,
    pub description: Option<String>,
    pub source_type: String,
    pub connection_config: serde_json::Value,
    pub created_by: String,
}

/// 更新数据源参数
#[derive(Debug)]
pub struct UpdateDataSourceParams {
    pub name: Option<String>,
    pub description: Option<Option<String>>,
    pub connection_config: Option<serde_json::Value>,
}

/// 数据源响应
#[derive(Debug, serde::Serialize)]
pub struct DataSourceInfo {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub source_type: String,
    pub status: String,
    pub last_sync_at: Option<String>,
    pub last_test_at: Option<String>,
    pub last_error: Option<String>,
    pub created_at: String,
    pub created_by: String,
}

impl From<crate::models::datasource::Model> for DataSourceInfo {
    fn from(m: crate::models::datasource::Model) -> Self {
        Self {
            id: m.id,
            name: m.name,
            description: m.description,
            source_type: m.source_type,
            status: format!("{:?}", m.status).to_lowercase(),
            last_sync_at: m.last_sync_at.map(|t| t.to_rfc3339()),
            last_test_at: m.last_test_at.map(|t| t.to_rfc3339()),
            last_error: m.last_error,
            created_at: m.created_at.to_rfc3339(),
            created_by: m.created_by,
        }
    }
}

/// 连接测试结果
#[derive(Debug, serde::Serialize)]
pub struct ConnectionTestResult {
    pub success: bool,
    pub message: String,
    pub latency_ms: Option<u64>,
    pub server_version: Option<String>,
}

/// 元数据同步结果
#[derive(Debug, serde::Serialize)]
pub struct SyncMetadataResult {
    pub schemas_synced: i32,
    pub tables_synced: i32,
    pub columns_synced: i32,
    pub duration_ms: u64,
}

/// 数据源服务
pub struct DataSourceService {
    db: Arc<DatabaseConnection>,
    connector_factory: Arc<ConnectorFactory>,
    metadata_sync_service: Arc<MetadataSyncService>,
}

impl DataSourceService {
    /// 创建数据源服务实例
    pub fn new(db: Arc<DatabaseConnection>) -> Self {
        let metadata_sync_service = Arc::new(MetadataSyncService::new(db.clone()));
        Self {
            db,
            connector_factory: Arc::new(ConnectorFactory::new()),
            metadata_sync_service,
        }
    }

    /// 创建数据源
    #[instrument(skip(self, params), fields(name = %params.name, source_type = %params.source_type))]
    pub async fn create(
        &self,
        params: CreateDataSourceParams,
    ) -> Result<DataSourceInfo, DataSourceServiceError> {
        // 验证数据源类型
        if !self.connector_factory.supported_types().contains(&params.source_type.as_str()) {
            return Err(DataSourceServiceError::UnsupportedType(params.source_type.clone()));
        }

        // 验证连接配置
        let connector = self
            .connector_factory
            .create(&params.source_type, &params.connection_config)
            .map_err(|e| DataSourceServiceError::InvalidConfig(e.to_string()))?;

        // 测试连接
        connector
            .test_connection()
            .await
            .map_err(|e| DataSourceServiceError::ConnectionFailed(e.to_string()))?;

        // 保存数据源
        let model = DataSourceRepository::create(
            &self.db,
            &params.tenant_id,
            &params.name,
            params.description.as_deref(),
            &params.source_type,
            params.connection_config,
            &params.created_by,
        )
        .await?;

        // 更新状态为已连接
        DataSourceRepository::update_status(&self.db, &model.id, DataSourceStatus::Connected, None)
            .await?;

        info!(id = %model.id, "数据源创建成功");

        // 异步触发元数据同步（不阻塞返回）
        let sync_service = self.metadata_sync_service.clone();
        let datasource_id = model.id.clone();
        let tenant_id = params.tenant_id.clone();
        tokio::spawn(async move {
            let _ = sync_service.sync_all(&datasource_id, &tenant_id).await;
        });

        // 重新获取更新后的模型
        let updated = DataSourceRepository::find_by_id(&self.db, &model.id, &params.tenant_id)
            .await?
            .ok_or(DataSourceServiceError::NotFound)?;

        Ok(DataSourceInfo::from(updated))
    }

    /// 获取数据源详情
    pub async fn get(
        &self,
        id: &str,
        tenant_id: &str,
    ) -> Result<DataSourceInfo, DataSourceServiceError> {
        let model = DataSourceRepository::find_by_id(&self.db, id, tenant_id)
            .await?
            .ok_or(DataSourceServiceError::NotFound)?;

        Ok(DataSourceInfo::from(model))
    }

    /// 获取数据源列表
    pub async fn list(
        &self,
        tenant_id: &str,
        source_type: Option<String>,
        status: Option<String>,
        search: Option<String>,
        page: u32,
        page_size: u32,
    ) -> Result<PaginatedResult<DataSourceInfo>, DataSourceServiceError> {
        let status_enum = status.and_then(|s| match s.as_str() {
            "pending" => Some(DataSourceStatus::Pending),
            "connected" => Some(DataSourceStatus::Connected),
            "disconnected" => Some(DataSourceStatus::Disconnected),
            "error" => Some(DataSourceStatus::Error),
            _ => None,
        });

        let filter = DataSourceFilter {
            source_type,
            status: status_enum,
            search,
        };

        let pagination = Pagination { page, page_size };

        let result = DataSourceRepository::list(&self.db, tenant_id, &filter, &pagination).await?;

        Ok(PaginatedResult {
            data: result.data.into_iter().map(DataSourceInfo::from).collect(),
            total: result.total,
            page: result.page,
            page_size: result.page_size,
            total_pages: result.total_pages,
        })
    }

    /// 更新数据源
    #[instrument(skip(self, params))]
    pub async fn update(
        &self,
        id: &str,
        tenant_id: &str,
        params: UpdateDataSourceParams,
    ) -> Result<DataSourceInfo, DataSourceServiceError> {
        // 如果更新了连接配置，需要重新验证
        if let Some(ref config) = params.connection_config {
            // 获取当前数据源以获取类型
            let current = DataSourceRepository::find_by_id(&self.db, id, tenant_id)
                .await?
                .ok_or(DataSourceServiceError::NotFound)?;

            let connector = self
                .connector_factory
                .create(&current.source_type, config)
                .map_err(|e| DataSourceServiceError::InvalidConfig(e.to_string()))?;

            connector
                .test_connection()
                .await
                .map_err(|e| DataSourceServiceError::ConnectionFailed(e.to_string()))?;
        }

        let model = DataSourceRepository::update(
            &self.db,
            id,
            tenant_id,
            params.name.as_deref(),
            params.description.as_ref().map(|d| d.as_deref()),
            params.connection_config,
        )
        .await?;

        info!(id = %id, "数据源更新成功");

        Ok(DataSourceInfo::from(model))
    }

    /// 删除数据源
    #[instrument(skip(self))]
    pub async fn delete(&self, id: &str, tenant_id: &str) -> Result<(), DataSourceServiceError> {
        DataSourceRepository::delete(&self.db, id, tenant_id).await?;
        info!(id = %id, "数据源删除成功");
        Ok(())
    }

    /// 测试数据源连接
    #[instrument(skip(self))]
    pub async fn test_connection(
        &self,
        id: &str,
        tenant_id: &str,
    ) -> Result<ConnectionTestResult, DataSourceServiceError> {
        let model = DataSourceRepository::find_by_id(&self.db, id, tenant_id)
            .await?
            .ok_or(DataSourceServiceError::NotFound)?;

        let config: serde_json::Value = model.connection_config.into();
        let connector = self
            .connector_factory
            .create(&model.source_type, &config)
            .map_err(|e| DataSourceServiceError::InvalidConfig(e.to_string()))?;

        let start = std::time::Instant::now();
        let result = connector.test_connection().await;
        let latency_ms = start.elapsed().as_millis() as u64;

        match result {
            Ok(info) => {
                // 更新状态为已连接
                DataSourceRepository::update_status(
                    &self.db,
                    id,
                    DataSourceStatus::Connected,
                    None,
                )
                .await?;

                Ok(ConnectionTestResult {
                    success: true,
                    message: "连接成功".to_string(),
                    latency_ms: Some(latency_ms),
                    server_version: info.server_version,
                })
            }
            Err(e) => {
                // 更新状态为错误
                DataSourceRepository::update_status(
                    &self.db,
                    id,
                    DataSourceStatus::Error,
                    Some(&e.to_string()),
                )
                .await?;

                Ok(ConnectionTestResult {
                    success: false,
                    message: e.to_string(),
                    latency_ms: None,
                    server_version: None,
                })
            }
        }
    }

    /// 同步元数据
    #[instrument(skip(self))]
    pub async fn sync_metadata(
        &self,
        id: &str,
        tenant_id: &str,
    ) -> Result<SyncMetadataResult, DataSourceServiceError> {
        let result = self
            .metadata_sync_service
            .sync_all(id, tenant_id)
            .await
            .map_err(|e| DataSourceServiceError::MetadataSyncFailed(e.to_string()))?;

        Ok(SyncMetadataResult {
            schemas_synced: result.schemas_synced,
            tables_synced: result.tables_synced,
            columns_synced: result.columns_synced,
            duration_ms: result.duration_ms,
        })
    }

    /// 执行查询
    pub async fn execute_query(
        &self,
        id: &str,
        tenant_id: &str,
        sql: &str,
        params: &[serde_json::Value],
    ) -> Result<crate::connectors::QueryResult, DataSourceServiceError> {
        let model = DataSourceRepository::find_by_id(&self.db, id, tenant_id)
            .await?
            .ok_or(DataSourceServiceError::NotFound)?;

        let config: serde_json::Value = model.connection_config.into();
        let connector = self
            .connector_factory
            .create(&model.source_type, &config)
            .map_err(|e| DataSourceServiceError::InvalidConfig(e.to_string()))?;

        connector
            .execute_query(sql, params)
            .await
            .map_err(|e| DataSourceServiceError::ConnectionFailed(e.to_string()))
    }
}
