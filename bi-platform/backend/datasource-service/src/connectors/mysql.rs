//! MySQL 连接器

use async_trait::async_trait;
use serde::Deserialize;
use sqlx::{mysql::MySqlPoolOptions, Column, MySqlPool, Row, TypeInfo};

use super::{
    ColumnDetailMetadata, ColumnMetadata, ConnectionInfo, Connector, ConnectorError,
    QueryResult, SchemaMetadata, TableMetadata,
};

/// MySQL 连接配置
#[derive(Debug, Deserialize)]
pub struct MySQLConfig {
    pub host: String,
    pub port: u16,
    pub database: String,
    pub username: String,
    pub password: String,
    #[serde(default)]
    pub ssl_mode: String,
    #[serde(default)]
    pub connection_timeout_seconds: Option<u64>,
}

/// MySQL 连接器
pub struct MySQLConnector {
    config: MySQLConfig,
}

impl MySQLConnector {
    /// 创建 MySQL 连接器
    pub fn new(config: &serde_json::Value) -> Result<Self, ConnectorError> {
        let config: MySQLConfig = serde_json::from_value(config.clone())
            .map_err(|e| ConnectorError::InvalidConfig(e.to_string()))?;

        Ok(Self { config })
    }

    /// 获取连接字符串
    fn connection_string(&self) -> String {
        format!(
            "mysql://{}:{}@{}:{}/{}",
            self.config.username,
            self.config.password,
            self.config.host,
            self.config.port,
            self.config.database
        )
    }

    /// 获取或创建连接池
    async fn get_pool(&self) -> Result<MySqlPool, ConnectorError> {
        let timeout = self.config.connection_timeout_seconds.unwrap_or(30);

        let pool = MySqlPoolOptions::new()
            .max_connections(5)
            .acquire_timeout(std::time::Duration::from_secs(timeout))
            .connect(&self.connection_string())
            .await
            .map_err(|e| ConnectorError::ConnectionFailed(e.to_string()))?;

        Ok(pool)
    }
}

#[async_trait]
impl Connector for MySQLConnector {
    async fn test_connection(&self) -> Result<ConnectionInfo, ConnectorError> {
        let pool = self.get_pool().await?;

        // 获取服务器版本
        let row: (String,) = sqlx::query_as("SELECT VERSION()")
            .fetch_one(&pool)
            .await
            .map_err(|e| ConnectorError::QueryFailed(e.to_string()))?;

        Ok(ConnectionInfo {
            server_version: Some(row.0),
            database_name: Some(self.config.database.clone()),
            charset: Some("utf8mb4".to_string()),
        })
    }

    async fn execute_query(
        &self,
        sql: &str,
        _params: &[serde_json::Value],
    ) -> Result<QueryResult, ConnectorError> {
        let pool = self.get_pool().await?;

        let rows = sqlx::query(sql)
            .fetch_all(&pool)
            .await
            .map_err(|e| ConnectorError::QueryFailed(e.to_string()))?;

        if rows.is_empty() {
            return Ok(QueryResult {
                columns: vec![],
                rows: vec![],
                row_count: 0,
                affected_rows: None,
            });
        }

        // 获取列信息
        let first_row = &rows[0];
        let columns: Vec<ColumnMetadata> = first_row
            .columns()
            .iter()
            .map(|col| ColumnMetadata {
                name: col.name().to_string(),
                data_type: col.type_info().to_string(),
                nullable: true,
            })
            .collect();

        // 转换行数据
        let result_rows: Vec<Vec<serde_json::Value>> = rows
            .iter()
            .map(|row| {
                (0..columns.len())
                    .map(|i| {
                        if let Ok(v) = row.try_get::<String, _>(i) {
                            serde_json::Value::String(v)
                        } else if let Ok(v) = row.try_get::<i64, _>(i) {
                            serde_json::Value::Number(v.into())
                        } else if let Ok(v) = row.try_get::<f64, _>(i) {
                            serde_json::json!(v)
                        } else if let Ok(v) = row.try_get::<bool, _>(i) {
                            serde_json::Value::Bool(v)
                        } else {
                            serde_json::Value::Null
                        }
                    })
                    .collect()
            })
            .collect();

        let row_count = result_rows.len() as u64;

        Ok(QueryResult {
            columns,
            rows: result_rows,
            row_count,
            affected_rows: None,
        })
    }

    async fn get_schemas(&self) -> Result<Vec<SchemaMetadata>, ConnectorError> {
        let pool = self.get_pool().await?;

        let sql = r#"
            SELECT SCHEMA_NAME,
                   SCHEMA_NAME IN ('mysql', 'information_schema', 'performance_schema', 'sys') as is_system
            FROM information_schema.SCHEMATA
            ORDER BY SCHEMA_NAME
        "#;

        let rows = sqlx::query(sql)
            .fetch_all(&pool)
            .await
            .map_err(|e| ConnectorError::QueryFailed(e.to_string()))?;

        let schemas = rows
            .iter()
            .map(|row| SchemaMetadata {
                name: row.get("SCHEMA_NAME"),
                is_system: row.get::<i8, _>("is_system") == 1,
            })
            .collect();

        Ok(schemas)
    }

    async fn get_tables(&self, schema: &str) -> Result<Vec<TableMetadata>, ConnectorError> {
        let pool = self.get_pool().await?;

        let sql = r#"
            SELECT TABLE_SCHEMA,
                   TABLE_NAME,
                   TABLE_TYPE,
                   TABLE_ROWS,
                   TABLE_COMMENT
            FROM information_schema.TABLES
            WHERE TABLE_SCHEMA = ?
            ORDER BY TABLE_NAME
        "#;

        let rows = sqlx::query(sql)
            .bind(schema)
            .fetch_all(&pool)
            .await
            .map_err(|e| ConnectorError::QueryFailed(e.to_string()))?;

        let tables = rows
            .iter()
            .map(|row| TableMetadata {
                schema: row.get("TABLE_SCHEMA"),
                name: row.get("TABLE_NAME"),
                table_type: row.get("TABLE_TYPE"),
                row_count: row.try_get::<u64, _>("TABLE_ROWS").ok(),
                comment: row.try_get("TABLE_COMMENT").ok(),
            })
            .collect();

        Ok(tables)
    }

    async fn get_columns(
        &self,
        schema: &str,
        table: &str,
    ) -> Result<Vec<ColumnDetailMetadata>, ConnectorError> {
        let pool = self.get_pool().await?;

        let sql = r#"
            SELECT
                c.COLUMN_NAME,
                c.ORDINAL_POSITION,
                c.DATA_TYPE,
                c.CHARACTER_MAXIMUM_LENGTH,
                c.NUMERIC_PRECISION,
                c.NUMERIC_SCALE,
                c.IS_NULLABLE = 'YES' as NULLABLE,
                c.COLUMN_DEFAULT,
                c.COLUMN_KEY = 'PRI' as IS_PRIMARY_KEY,
                c.COLUMN_KEY = 'MUL' as IS_FOREIGN_KEY,
                c.COLUMN_COMMENT
            FROM information_schema.COLUMNS c
            WHERE c.TABLE_SCHEMA = ? AND c.TABLE_NAME = ?
            ORDER BY c.ORDINAL_POSITION
        "#;

        let rows = sqlx::query(sql)
            .bind(schema)
            .bind(table)
            .fetch_all(&pool)
            .await
            .map_err(|e| ConnectorError::QueryFailed(e.to_string()))?;

        let columns = rows
            .iter()
            .map(|row| ColumnDetailMetadata {
                name: row.get("COLUMN_NAME"),
                ordinal_position: row.get::<u32, _>("ORDINAL_POSITION"),
                data_type: row.get("DATA_TYPE"),
                character_maximum_length: row.try_get::<u64, _>("CHARACTER_MAXIMUM_LENGTH").ok(),
                numeric_precision: row.try_get::<u32, _>("NUMERIC_PRECISION").ok(),
                numeric_scale: row.try_get::<u32, _>("NUMERIC_SCALE").ok(),
                nullable: row.get::<i8, _>("NULLABLE") == 1,
                default_value: row.try_get("COLUMN_DEFAULT").ok(),
                is_primary_key: row.get::<i8, _>("IS_PRIMARY_KEY") == 1,
                is_foreign_key: row.get::<i8, _>("IS_FOREIGN_KEY") == 1,
                comment: row.try_get("COLUMN_COMMENT").ok(),
            })
            .collect();

        Ok(columns)
    }

    async fn preview_data(
        &self,
        schema: &str,
        table: &str,
        limit: u32,
    ) -> Result<QueryResult, ConnectorError> {
        let sql = format!(
            "SELECT * FROM `{}`.`{}` LIMIT {}",
            schema, table, limit
        );

        self.execute_query(&sql, &[]).await
    }

    fn connector_type(&self) -> &'static str {
        "mysql"
    }
}
