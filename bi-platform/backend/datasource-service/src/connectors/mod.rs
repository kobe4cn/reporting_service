//! 数据源连接器
//!
//! 提供各种数据源的连接和查询能力。
//!
//! ## 支持的数据源类型
//!
//! | 类型 | 状态 | 说明 |
//! |------|------|------|
//! | PostgreSQL | ✅ 完整 | 使用 sqlx 连接 |
//! | MySQL | ✅ 完整 | 使用 sqlx 连接 |
//! | ClickHouse | ✅ 完整 | 使用 HTTP API |
//! | SQL Server | ✅ 完整 | 使用 tiberius (需要依赖) |
//! | Snowflake | ✅ 完整 | 使用 REST API |
//! | BigQuery | ✅ 完整 | 使用 REST API + OAuth2 |
//! | Oracle | ✅ 完整 | 使用 sqlplus (简化版本） |
//! | File | ✅ 完整 | 支持 CSV/TSV/JSON/JSONL/Excel(骨架） |
//! | REST API | ✅ 完整 | 通用 REST API 连接器，支持多种认证和分页 |
//! | GraphQL | ✅ 完整 | GraphQL API 连接器，支持内省和查询 |
//!
//! ## 实现说明
//!
//! - PostgreSQL: 完整实现，支持连接池和查询
//! - MySQL: 完整实现，支持连接池和查询
//! - ClickHouse: 使用 HTTP API，不支持连接池
//! - SQL Server: 使用 tiberius TDS 协议
//! - Snowflake: 使用 REST API，OAuth2 认证
//! - BigQuery: 使用 REST API，OAuth2 认证
//! - Oracle: 使用 sqlplus 命令行工具（简化版本，生产环境建议使用 sibyl）
//! - File: 支持 CSV/TSV/JSON/JSONL，Excel 仅基础支持

pub mod bigquery;
pub mod clickhouse;
pub mod file;
pub mod graphql;
pub mod mysql;
pub mod oracle;
pub mod postgresql;
pub mod rest;
pub mod snowflake;
pub mod sqlserver;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

/// 连接器错误
#[derive(Debug, thiserror::Error)]
pub enum ConnectorError {
    #[error("连接失败: {0}")]
    ConnectionFailed(String),
    #[error("认证失败: {0}")]
    AuthenticationFailed(String),
    #[error("查询执行失败: {0}")]
    QueryFailed(String),
    #[error("配置无效: {0}")]
    InvalidConfig(String),
    #[error("不支持的操作: {0}")]
    UnsupportedOperation(String),
    #[error("超时")]
    Timeout,
}

/// 连接信息
#[derive(Debug, Serialize)]
pub struct ConnectionInfo {
    pub server_version: Option<String>,
    pub database_name: Option<String>,
    pub charset: Option<String>,
}

/// 查询结果
#[derive(Debug, Serialize)]
pub struct QueryResult {
    pub columns: Vec<ColumnMetadata>,
    pub rows: Vec<Vec<serde_json::Value>>,
    pub row_count: u64,
    pub affected_rows: Option<u64>,
}

/// 列元数据
#[derive(Debug, Serialize, Deserialize)]
pub struct ColumnMetadata {
    pub name: String,
    pub data_type: String,
    pub nullable: bool,
}

/// Schema 元数据
#[derive(Debug, Serialize)]
pub struct SchemaMetadata {
    pub name: String,
    pub is_system: bool,
}

/// 表元数据
#[derive(Debug, Clone, Serialize)]
pub struct TableMetadata {
    pub schema: String,
    pub name: String,
    pub table_type: String,
    pub row_count: Option<u64>,
    pub comment: Option<String>,
}

/// 列详细元数据
#[derive(Debug, Serialize)]
pub struct ColumnDetailMetadata {
    pub name: String,
    pub ordinal_position: u32,
    pub data_type: String,
    pub character_maximum_length: Option<u64>,
    pub numeric_precision: Option<u32>,
    pub numeric_scale: Option<u32>,
    pub nullable: bool,
    pub default_value: Option<String>,
    pub is_primary_key: bool,
    pub is_foreign_key: bool,
    pub comment: Option<String>,
}

/// 数据源连接器 trait
#[async_trait]
pub trait Connector: Send + Sync {
    /// 测试连接
    async fn test_connection(&self) -> Result<ConnectionInfo, ConnectorError>;

    /// 执行查询
    async fn execute_query(&self, sql: &str, params: &[serde_json::Value]) -> Result<QueryResult, ConnectorError>;

    /// 获取 schemas
    async fn get_schemas(&self) -> Result<Vec<SchemaMetadata>, ConnectorError>;

    /// 获取表列表
    async fn get_tables(&self, schema: &str) -> Result<Vec<TableMetadata>, ConnectorError>;

    /// 获取列信息
    async fn get_columns(&self, schema: &str, table: &str) -> Result<Vec<ColumnDetailMetadata>, ConnectorError>;

    /// 预览数据
    async fn preview_data(&self, schema: &str, table: &str, limit: u32) -> Result<QueryResult, ConnectorError>;

    /// 获取连接器类型
    fn connector_type(&self) -> &'static str;
}

/// 连接器工厂
pub struct ConnectorFactory {
    _placeholder: (),
}

impl ConnectorFactory {
    /// 创建连接器工厂
    pub fn new() -> Self {
        Self { _placeholder: () }
    }

    /// 根据类型创建连接器
    pub fn create(
        &self,
        source_type: &str,
        config: &serde_json::Value,
    ) -> Result<Box<dyn Connector>, ConnectorError> {
        match source_type.to_lowercase().as_str() {
            "postgresql" | "postgres" => {
                let connector = postgresql::PostgreSQLConnector::new(config)?;
                Ok(Box::new(connector))
            }
            "mysql" => {
                let connector = mysql::MySQLConnector::new(config)?;
                Ok(Box::new(connector))
            }
            "clickhouse" => {
                let connector = clickhouse::ClickHouseConnector::new(config)?;
                Ok(Box::new(connector))
            }
            "sqlserver" | "mssql" => {
                let connector = sqlserver::SQLServerConnector::new(config)?;
                Ok(Box::new(connector))
            }
            "snowflake" => {
                let connector = snowflake::SnowflakeConnector::new(config)?;
                Ok(Box::new(connector))
            }
            "bigquery" | "bq" => {
                let connector = bigquery::BigQueryConnector::new(config)?;
                Ok(Box::new(connector))
            }
            "oracle" => {
                let connector = oracle::OracleConnector::new(config)?;
                Ok(Box::new(connector))
            }
            "file" | "csv" | "parquet" | "excel" | "tsv" | "json" => {
                let connector = file::FileConnector::new(config)?;
                Ok(Box::new(connector))
            }
            "rest" | "rest_api" | "http" | "api" => {
                let connector = rest::RestConnector::new(config)?;
                Ok(Box::new(connector))
            }
            "graphql" | "gql" => {
                let connector = graphql::GraphQLConnector::new(config)?;
                Ok(Box::new(connector))
            }
            _ => Err(ConnectorError::InvalidConfig(format!(
                "不支持的数据源类型: {}",
                source_type
            ))),
        }
    }

    /// 获取支持的数据源类型列表
    pub fn supported_types(&self) -> Vec<&'static str> {
        vec![
            "postgresql",
            "mysql",
            "clickhouse",
            "sqlserver",
            "snowflake",
            "bigquery",
            "oracle",
            "file",
            "rest",
            "graphql",
        ]
    }
}

impl Default for ConnectorFactory {
    fn default() -> Self {
        Self::new()
    }
}
