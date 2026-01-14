//! PostgreSQL 连接器

use async_trait::async_trait;
use rust_decimal::Decimal;
use serde::Deserialize;
use sqlx::{postgres::PgPoolOptions, Column, PgPool, Row, TypeInfo};

use super::{
    ColumnDetailMetadata, ColumnMetadata, ConnectionInfo, Connector, ConnectorError,
    QueryResult, SchemaMetadata, TableMetadata,
};

/// PostgreSQL 连接配置
#[derive(Debug, Deserialize)]
pub struct PostgreSQLConfig {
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

/// PostgreSQL 连接器
pub struct PostgreSQLConnector {
    config: PostgreSQLConfig,
    pool: Option<PgPool>,
}

impl PostgreSQLConnector {
    /// 创建 PostgreSQL 连接器
    pub fn new(config: &serde_json::Value) -> Result<Self, ConnectorError> {
        let config: PostgreSQLConfig = serde_json::from_value(config.clone())
            .map_err(|e| ConnectorError::InvalidConfig(e.to_string()))?;

        Ok(Self { config, pool: None })
    }

    /// 获取连接字符串
    fn connection_string(&self) -> String {
        let ssl_mode = if self.config.ssl_mode.is_empty() {
            "prefer"
        } else {
            &self.config.ssl_mode
        };

        format!(
            "postgresql://{}:{}@{}:{}/{}?sslmode={}",
            self.config.username,
            self.config.password,
            self.config.host,
            self.config.port,
            self.config.database,
            ssl_mode
        )
    }

    /// 获取或创建连接池
    async fn get_pool(&self) -> Result<PgPool, ConnectorError> {
        let timeout = self.config.connection_timeout_seconds.unwrap_or(30);

        let pool = PgPoolOptions::new()
            .max_connections(5)
            .acquire_timeout(std::time::Duration::from_secs(timeout))
            .connect(&self.connection_string())
            .await
            .map_err(|e| ConnectorError::ConnectionFailed(e.to_string()))?;

        Ok(pool)
    }
}

#[async_trait]
impl Connector for PostgreSQLConnector {
    async fn test_connection(&self) -> Result<ConnectionInfo, ConnectorError> {
        let pool = self.get_pool().await?;

        // 获取服务器版本
        let row: (String,) = sqlx::query_as("SELECT version()")
            .fetch_one(&pool)
            .await
            .map_err(|e| ConnectorError::QueryFailed(e.to_string()))?;

        Ok(ConnectionInfo {
            server_version: Some(row.0),
            database_name: Some(self.config.database.clone()),
            charset: Some("UTF8".to_string()),
        })
    }

    async fn execute_query(
        &self,
        sql: &str,
        _params: &[serde_json::Value],
    ) -> Result<QueryResult, ConnectorError> {
        let pool = self.get_pool().await?;

        // 执行查询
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
                nullable: true, // PostgreSQL 不容易从查询结果获取 nullable
            })
            .collect();

        // 转换行数据
        // 按优先级尝试不同的数据类型：
        // 1. Decimal (NUMERIC) - 优先处理，避免精度丢失
        // 2. i64 (BIGINT, INT)
        // 3. i32 (INT, SMALLINT)
        // 4. f64 (DOUBLE, REAL)
        // 5. bool (BOOLEAN)
        // 6. String (TEXT, VARCHAR)
        // 7. chrono 时间类型
        let result_rows: Vec<Vec<serde_json::Value>> = rows
            .iter()
            .map(|row| {
                (0..columns.len())
                    .map(|i| {
                        // 先尝试 Decimal 类型（PostgreSQL NUMERIC）
                        if let Ok(v) = row.try_get::<Decimal, _>(i) {
                            // 将 Decimal 转换为字符串以保持精度
                            serde_json::Value::String(v.to_string())
                        } else if let Ok(v) = row.try_get::<i64, _>(i) {
                            serde_json::Value::Number(v.into())
                        } else if let Ok(v) = row.try_get::<i32, _>(i) {
                            serde_json::Value::Number(v.into())
                        } else if let Ok(v) = row.try_get::<f64, _>(i) {
                            serde_json::json!(v)
                        } else if let Ok(v) = row.try_get::<f32, _>(i) {
                            serde_json::json!(v as f64)
                        } else if let Ok(v) = row.try_get::<bool, _>(i) {
                            serde_json::Value::Bool(v)
                        } else if let Ok(v) = row.try_get::<String, _>(i) {
                            serde_json::Value::String(v)
                        } else if let Ok(v) = row.try_get::<chrono::NaiveDateTime, _>(i) {
                            serde_json::Value::String(v.to_string())
                        } else if let Ok(v) = row.try_get::<chrono::DateTime<chrono::Utc>, _>(i) {
                            serde_json::Value::String(v.to_rfc3339())
                        } else if let Ok(v) = row.try_get::<chrono::NaiveDate, _>(i) {
                            serde_json::Value::String(v.to_string())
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
            SELECT schema_name,
                   schema_name IN ('pg_catalog', 'information_schema', 'pg_toast') as is_system
            FROM information_schema.schemata
            WHERE schema_name NOT LIKE 'pg_temp_%'
              AND schema_name NOT LIKE 'pg_toast_temp_%'
            ORDER BY schema_name
        "#;

        let rows = sqlx::query(sql)
            .fetch_all(&pool)
            .await
            .map_err(|e| ConnectorError::QueryFailed(e.to_string()))?;

        let schemas = rows
            .iter()
            .map(|row| SchemaMetadata {
                name: row.get("schema_name"),
                is_system: row.get("is_system"),
            })
            .collect();

        Ok(schemas)
    }

    async fn get_tables(&self, schema: &str) -> Result<Vec<TableMetadata>, ConnectorError> {
        let pool = self.get_pool().await?;

        let sql = r#"
            SELECT t.table_schema,
                   t.table_name,
                   t.table_type,
                   pg_catalog.obj_description(c.oid) as comment,
                   CASE
                       WHEN t.table_type = 'BASE TABLE' THEN
                           (SELECT reltuples::bigint FROM pg_class WHERE relname = t.table_name AND relnamespace = c.relnamespace)
                       ELSE NULL
                   END as row_count
            FROM information_schema.tables t
            LEFT JOIN pg_catalog.pg_class c ON c.relname = t.table_name
            LEFT JOIN pg_catalog.pg_namespace n ON n.oid = c.relnamespace AND n.nspname = t.table_schema
            WHERE t.table_schema = $1
            ORDER BY t.table_name
        "#;

        let rows = sqlx::query(sql)
            .bind(schema)
            .fetch_all(&pool)
            .await
            .map_err(|e| ConnectorError::QueryFailed(e.to_string()))?;

        let tables = rows
            .iter()
            .map(|row| TableMetadata {
                schema: row.get("table_schema"),
                name: row.get("table_name"),
                table_type: row.get("table_type"),
                row_count: row.try_get::<i64, _>("row_count").ok().map(|v| v as u64),
                comment: row.try_get("comment").ok(),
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
                c.column_name,
                c.ordinal_position::int,
                c.data_type,
                c.character_maximum_length::bigint,
                c.numeric_precision::int,
                c.numeric_scale::int,
                c.is_nullable = 'YES' as nullable,
                c.column_default,
                COALESCE(pk.is_pk, false) as is_primary_key,
                COALESCE(fk.is_fk, false) as is_foreign_key,
                pg_catalog.col_description(t.oid, c.ordinal_position::int) as comment
            FROM information_schema.columns c
            JOIN pg_catalog.pg_class t ON t.relname = c.table_name
            JOIN pg_catalog.pg_namespace n ON n.oid = t.relnamespace AND n.nspname = c.table_schema
            LEFT JOIN (
                SELECT kcu.column_name, true as is_pk
                FROM information_schema.table_constraints tc
                JOIN information_schema.key_column_usage kcu
                    ON tc.constraint_name = kcu.constraint_name
                    AND tc.table_schema = kcu.table_schema
                WHERE tc.constraint_type = 'PRIMARY KEY'
                    AND tc.table_schema = $1
                    AND tc.table_name = $2
            ) pk ON pk.column_name = c.column_name
            LEFT JOIN (
                SELECT kcu.column_name, true as is_fk
                FROM information_schema.table_constraints tc
                JOIN information_schema.key_column_usage kcu
                    ON tc.constraint_name = kcu.constraint_name
                    AND tc.table_schema = kcu.table_schema
                WHERE tc.constraint_type = 'FOREIGN KEY'
                    AND tc.table_schema = $1
                    AND tc.table_name = $2
            ) fk ON fk.column_name = c.column_name
            WHERE c.table_schema = $1 AND c.table_name = $2
            ORDER BY c.ordinal_position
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
                name: row.get("column_name"),
                ordinal_position: row.get::<i32, _>("ordinal_position") as u32,
                data_type: row.get("data_type"),
                character_maximum_length: row.try_get::<i64, _>("character_maximum_length").ok().map(|v| v as u64),
                numeric_precision: row.try_get::<i32, _>("numeric_precision").ok().map(|v| v as u32),
                numeric_scale: row.try_get::<i32, _>("numeric_scale").ok().map(|v| v as u32),
                nullable: row.get("nullable"),
                default_value: row.try_get("column_default").ok(),
                is_primary_key: row.get("is_primary_key"),
                is_foreign_key: row.get("is_foreign_key"),
                comment: row.try_get("comment").ok(),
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
            "SELECT * FROM \"{}\".\"{}\" LIMIT {}",
            schema, table, limit
        );

        self.execute_query(&sql, &[]).await
    }

    fn connector_type(&self) -> &'static str {
        "postgresql"
    }
}
