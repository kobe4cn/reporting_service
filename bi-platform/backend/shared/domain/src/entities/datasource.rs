//! 数据源实体

use chrono::{DateTime, Utc};
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/// 数据源实体
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "datasources")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: String,
    pub tenant_id: String,
    pub workspace_id: String,
    pub name: String,
    #[sea_orm(nullable)]
    pub description: Option<String>,
    pub source_type: DataSourceType,
    #[sea_orm(column_type = "JsonBinary")]
    pub connection_config: Json,
    pub status: DataSourceStatus,
    #[sea_orm(nullable)]
    pub last_sync_at: Option<DateTime<Utc>>,
    #[sea_orm(nullable)]
    pub last_health_check_at: Option<DateTime<Utc>>,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 数据源类型
#[derive(Clone, Debug, PartialEq, Eq, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "String(StringLen::N(30))")]
pub enum DataSourceType {
    // 关系型数据库
    #[sea_orm(string_value = "postgresql")]
    PostgreSQL,
    #[sea_orm(string_value = "mysql")]
    MySQL,
    #[sea_orm(string_value = "sqlserver")]
    SQLServer,
    #[sea_orm(string_value = "oracle")]
    Oracle,
    #[sea_orm(string_value = "sqlite")]
    SQLite,

    // 云数据仓库
    #[sea_orm(string_value = "bigquery")]
    BigQuery,
    #[sea_orm(string_value = "snowflake")]
    Snowflake,
    #[sea_orm(string_value = "redshift")]
    Redshift,
    #[sea_orm(string_value = "databricks")]
    Databricks,
    #[sea_orm(string_value = "clickhouse")]
    ClickHouse,

    // 文件
    #[sea_orm(string_value = "csv")]
    CSV,
    #[sea_orm(string_value = "excel")]
    Excel,
    #[sea_orm(string_value = "json")]
    JSON,
    #[sea_orm(string_value = "parquet")]
    Parquet,

    // API
    #[sea_orm(string_value = "rest_api")]
    RestAPI,
    #[sea_orm(string_value = "graphql")]
    GraphQL,

    // 流
    #[sea_orm(string_value = "kafka")]
    Kafka,
    #[sea_orm(string_value = "kinesis")]
    Kinesis,
}

/// 数据源状态
#[derive(Clone, Debug, PartialEq, Eq, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "String(StringLen::N(20))")]
pub enum DataSourceStatus {
    #[sea_orm(string_value = "connected")]
    Connected,
    #[sea_orm(string_value = "disconnected")]
    Disconnected,
    #[sea_orm(string_value = "error")]
    Error,
    #[sea_orm(string_value = "syncing")]
    Syncing,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}

/// 数据库连接配置
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DatabaseConnectionConfig {
    pub host: String,
    pub port: u16,
    pub database: String,
    pub username: String,
    #[serde(skip_serializing)]
    pub password: String,
    #[serde(default)]
    pub ssl_mode: SslMode,
    #[serde(default)]
    pub extra_params: std::collections::HashMap<String, String>,
}

/// SSL 模式
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SslMode {
    #[default]
    Disable,
    Prefer,
    Require,
    VerifyCa,
    VerifyFull,
}

/// 云数据仓库连接配置
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CloudWarehouseConfig {
    pub project_id: Option<String>,
    pub account: Option<String>,
    pub warehouse: Option<String>,
    pub database: String,
    pub schema: Option<String>,
    pub credentials: CredentialType,
}

/// 凭证类型
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum CredentialType {
    #[serde(rename = "service_account")]
    ServiceAccount { key_json: String },
    #[serde(rename = "oauth")]
    OAuth { client_id: String, client_secret: String, refresh_token: String },
    #[serde(rename = "api_key")]
    ApiKey { key: String },
    #[serde(rename = "basic")]
    Basic { username: String, password: String },
}

/// 文件数据源配置
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FileSourceConfig {
    pub storage_type: FileStorageType,
    pub path: String,
    pub delimiter: Option<char>,
    pub encoding: Option<String>,
    pub has_header: bool,
}

/// 文件存储类型
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FileStorageType {
    Local,
    S3,
    Azure,
    Gcs,
}

/// 流数据源配置
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StreamSourceConfig {
    pub bootstrap_servers: Vec<String>,
    pub topic: String,
    pub consumer_group: String,
    pub offset_reset: OffsetReset,
    pub security_protocol: Option<String>,
}

/// 偏移量重置策略
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OffsetReset {
    #[default]
    Latest,
    Earliest,
    None,
}
