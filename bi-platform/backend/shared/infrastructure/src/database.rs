//! 数据库连接池管理
//!
//! 提供 PostgreSQL 连接池，支持多租户 Schema 隔离。

use insightflow_common::config::DatabaseConfig;
use sea_orm::{ConnectOptions, Database as SeaOrmDatabase, DatabaseConnection, DbErr};
use std::time::Duration;
use tracing::{info, instrument};

/// 数据库连接管理器
#[derive(Clone)]
pub struct Database {
    connection: DatabaseConnection,
}

impl Database {
    /// 创建数据库连接
    #[instrument(skip(config))]
    pub async fn connect(config: &DatabaseConfig) -> Result<Self, DbErr> {
        let mut opt = ConnectOptions::new(&config.url);
        opt.max_connections(config.max_connections)
            .min_connections(config.min_connections)
            .connect_timeout(Duration::from_secs(config.connect_timeout_secs))
            .idle_timeout(Duration::from_secs(config.idle_timeout_secs))
            .sqlx_logging(true)
            .sqlx_logging_level(tracing::log::LevelFilter::Debug);

        let connection = SeaOrmDatabase::connect(opt).await?;
        info!("Database connection established");

        Ok(Self { connection })
    }

    /// 获取数据库连接
    pub fn get_connection(&self) -> &DatabaseConnection {
        &self.connection
    }

    /// 为租户设置 Schema 搜索路径
    #[instrument(skip(self))]
    pub async fn set_tenant_schema(&self, tenant_id: &str) -> Result<(), DbErr> {
        let schema_name = format!("tenant_{}", tenant_id);
        let sql = format!("SET search_path TO {}, public", schema_name);

        sea_orm::ConnectionTrait::execute_unprepared(&self.connection, &sql).await?;
        Ok(())
    }

    /// 创建租户 Schema
    #[instrument(skip(self))]
    pub async fn create_tenant_schema(&self, tenant_id: &str) -> Result<(), DbErr> {
        let schema_name = format!("tenant_{}", tenant_id);
        let sql = format!("CREATE SCHEMA IF NOT EXISTS {}", schema_name);

        sea_orm::ConnectionTrait::execute_unprepared(&self.connection, &sql).await?;
        info!(schema = %schema_name, "Tenant schema created");
        Ok(())
    }

    /// 删除租户 Schema
    #[instrument(skip(self))]
    pub async fn drop_tenant_schema(&self, tenant_id: &str) -> Result<(), DbErr> {
        let schema_name = format!("tenant_{}", tenant_id);
        let sql = format!("DROP SCHEMA IF EXISTS {} CASCADE", schema_name);

        sea_orm::ConnectionTrait::execute_unprepared(&self.connection, &sql).await?;
        info!(schema = %schema_name, "Tenant schema dropped");
        Ok(())
    }

    /// 检查数据库连接健康状态
    pub async fn health_check(&self) -> Result<(), DbErr> {
        sea_orm::ConnectionTrait::execute_unprepared(&self.connection, "SELECT 1").await?;
        Ok(())
    }

    /// 关闭数据库连接
    pub async fn close(self) -> Result<(), DbErr> {
        self.connection.close().await
    }
}

/// 数据库事务扩展
#[async_trait::async_trait]
pub trait TransactionExt {
    async fn with_transaction<F, T, E>(&self, f: F) -> Result<T, E>
    where
        F: for<'c> FnOnce(
                &'c sea_orm::DatabaseTransaction,
            ) -> std::pin::Pin<
                Box<dyn std::future::Future<Output = Result<T, E>> + Send + 'c>,
            > + Send
            + 'static,
        E: From<DbErr> + std::fmt::Display + std::fmt::Debug + Send + 'static,
        T: Send + 'static;
}

#[async_trait::async_trait]
impl TransactionExt for Database {
    async fn with_transaction<F, T, E>(&self, f: F) -> Result<T, E>
    where
        F: for<'c> FnOnce(
                &'c sea_orm::DatabaseTransaction,
            ) -> std::pin::Pin<
                Box<dyn std::future::Future<Output = Result<T, E>> + Send + 'c>,
            > + Send
            + 'static,
        E: From<DbErr> + std::fmt::Display + std::fmt::Debug + Send + 'static,
        T: Send + 'static,
    {
        use sea_orm::TransactionTrait;

        self.connection
            .transaction::<_, T, E>(|txn| Box::pin(f(txn)))
            .await
            .map_err(|e| match e {
                sea_orm::TransactionError::Connection(db_err) => E::from(db_err),
                sea_orm::TransactionError::Transaction(e) => e,
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tenant_schema_name() {
        let tenant_id = "test-123";
        let schema_name = format!("tenant_{}", tenant_id);
        assert_eq!(schema_name, "tenant_test-123");
    }
}
