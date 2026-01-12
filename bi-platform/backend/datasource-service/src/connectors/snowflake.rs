//! Snowflake 连接器
//!
//! 通过 Snowflake REST API 连接 Snowflake 数据仓库。
//! Snowflake 支持标准 SQL 和独特的半结构化数据处理能力。

use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

use super::{
    ColumnDetailMetadata, ColumnMetadata, ConnectionInfo, Connector, ConnectorError,
    QueryResult, SchemaMetadata, TableMetadata,
};

/// Snowflake 连接配置
#[derive(Debug, Deserialize)]
pub struct SnowflakeConfig {
    /// 账户标识符 (例如: xy12345.us-east-1)
    pub account: String,
    /// 用户名
    pub username: String,
    /// 密码
    pub password: String,
    /// 数据库名称
    pub database: String,
    /// Schema 名称
    #[serde(default = "default_schema")]
    pub schema: String,
    /// 仓库名称
    pub warehouse: String,
    /// 角色 (可选)
    #[serde(default)]
    pub role: Option<String>,
    /// 连接超时秒数
    #[serde(default = "default_timeout")]
    pub connection_timeout_seconds: u64,
    /// 查询超时秒数
    #[serde(default = "default_query_timeout")]
    pub query_timeout_seconds: u64,
}

fn default_schema() -> String {
    "PUBLIC".to_string()
}

fn default_timeout() -> u64 {
    30
}

fn default_query_timeout() -> u64 {
    300
}

/// Snowflake 登录请求
#[derive(Serialize)]
struct LoginRequest<'a> {
    data: LoginData<'a>,
}

#[derive(Serialize)]
struct LoginData<'a> {
    #[serde(rename = "LOGIN_NAME")]
    login_name: &'a str,
    #[serde(rename = "PASSWORD")]
    password: &'a str,
    #[serde(rename = "ACCOUNT_NAME")]
    account_name: &'a str,
    #[serde(rename = "CLIENT_APP_ID")]
    client_app_id: &'a str,
    #[serde(rename = "CLIENT_APP_VERSION")]
    client_app_version: &'a str,
}

/// Snowflake 登录响应
#[derive(Deserialize)]
struct LoginResponse {
    success: bool,
    message: Option<String>,
    data: Option<LoginResponseData>,
}

#[derive(Deserialize)]
struct LoginResponseData {
    token: String,
    #[serde(rename = "masterToken")]
    master_token: String,
}

/// Snowflake 查询请求
#[derive(Serialize)]
struct QueryRequest<'a> {
    #[serde(rename = "sqlText")]
    sql_text: &'a str,
    #[serde(rename = "sequenceId")]
    sequence_id: u32,
    #[serde(rename = "queryContextDTO")]
    query_context: Option<QueryContext<'a>>,
}

#[derive(Serialize)]
struct QueryContext<'a> {
    database: &'a str,
    schema: &'a str,
    warehouse: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    role: Option<&'a str>,
}

/// Snowflake 查询响应
#[derive(Deserialize)]
struct QueryResponse {
    success: bool,
    message: Option<String>,
    data: Option<QueryResponseData>,
}

#[derive(Deserialize)]
struct QueryResponseData {
    #[serde(rename = "rowtype")]
    row_type: Option<Vec<SnowflakeColumn>>,
    rowset: Option<Vec<Vec<serde_json::Value>>>,
    total: Option<u64>,
}

#[derive(Deserialize)]
struct SnowflakeColumn {
    name: String,
    #[serde(rename = "type")]
    data_type: String,
    nullable: bool,
    precision: Option<u32>,
    scale: Option<u32>,
    #[serde(rename = "byteLength")]
    byte_length: Option<u64>,
}

/// Snowflake 连接器
pub struct SnowflakeConnector {
    config: SnowflakeConfig,
    client: Client,
}

impl SnowflakeConnector {
    /// 创建 Snowflake 连接器
    pub fn new(config: &serde_json::Value) -> Result<Self, ConnectorError> {
        let config: SnowflakeConfig = serde_json::from_value(config.clone())
            .map_err(|e| ConnectorError::InvalidConfig(e.to_string()))?;

        let client = Client::builder()
            .timeout(Duration::from_secs(config.connection_timeout_seconds))
            .build()
            .map_err(|e| ConnectorError::ConnectionFailed(e.to_string()))?;

        Ok(Self { config, client })
    }

    /// 获取 Snowflake API 基础 URL
    fn base_url(&self) -> String {
        format!("https://{}.snowflakecomputing.com", self.config.account)
    }

    /// 登录并获取会话 token
    async fn login(&self) -> Result<String, ConnectorError> {
        let url = format!("{}/session/v1/login-request", self.base_url());

        let login_req = LoginRequest {
            data: LoginData {
                login_name: &self.config.username,
                password: &self.config.password,
                account_name: &self.config.account,
                client_app_id: "InsightFlowBI",
                client_app_version: "0.1.0",
            },
        };

        let response = self.client
            .post(&url)
            .header("Content-Type", "application/json")
            .header("Accept", "application/json")
            .json(&login_req)
            .send()
            .await
            .map_err(|e| {
                if e.is_timeout() {
                    ConnectorError::Timeout
                } else if e.is_connect() {
                    ConnectorError::ConnectionFailed(e.to_string())
                } else {
                    ConnectorError::AuthenticationFailed(e.to_string())
                }
            })?;

        let login_resp: LoginResponse = response
            .json()
            .await
            .map_err(|e| ConnectorError::AuthenticationFailed(e.to_string()))?;

        if !login_resp.success {
            return Err(ConnectorError::AuthenticationFailed(
                login_resp.message.unwrap_or_else(|| "登录失败".to_string())
            ));
        }

        login_resp
            .data
            .map(|d| d.token)
            .ok_or_else(|| ConnectorError::AuthenticationFailed("未获取到会话 token".to_string()))
    }

    /// 执行 SQL 查询
    async fn execute_sql(&self, sql: &str) -> Result<QueryResponse, ConnectorError> {
        let token = self.login().await?;
        let url = format!("{}/queries/v1/query-request", self.base_url());

        let query_req = QueryRequest {
            sql_text: sql,
            sequence_id: 1,
            query_context: Some(QueryContext {
                database: &self.config.database,
                schema: &self.config.schema,
                warehouse: &self.config.warehouse,
                role: self.config.role.as_deref(),
            }),
        };

        let response = self.client
            .post(&url)
            .header("Content-Type", "application/json")
            .header("Accept", "application/json")
            .header("Authorization", format!("Snowflake Token=\"{}\"", token))
            .timeout(Duration::from_secs(self.config.query_timeout_seconds))
            .json(&query_req)
            .send()
            .await
            .map_err(|e| {
                if e.is_timeout() {
                    ConnectorError::Timeout
                } else {
                    ConnectorError::QueryFailed(e.to_string())
                }
            })?;

        let query_resp: QueryResponse = response
            .json()
            .await
            .map_err(|e| ConnectorError::QueryFailed(e.to_string()))?;

        if !query_resp.success {
            return Err(ConnectorError::QueryFailed(
                query_resp.message.unwrap_or_else(|| "查询失败".to_string())
            ));
        }

        Ok(query_resp)
    }

    /// 将 Snowflake 响应转换为 QueryResult
    fn convert_response(&self, resp: QueryResponse) -> QueryResult {
        let data = match resp.data {
            Some(d) => d,
            None => return QueryResult {
                columns: vec![],
                rows: vec![],
                row_count: 0,
                affected_rows: None,
            },
        };

        let columns: Vec<ColumnMetadata> = data
            .row_type
            .unwrap_or_default()
            .iter()
            .map(|col| ColumnMetadata {
                name: col.name.clone(),
                data_type: col.data_type.clone(),
                nullable: col.nullable,
            })
            .collect();

        let rows = data.rowset.unwrap_or_default();
        let row_count = data.total.unwrap_or(rows.len() as u64);

        QueryResult {
            columns,
            rows,
            row_count,
            affected_rows: None,
        }
    }
}

#[async_trait]
impl Connector for SnowflakeConnector {
    async fn test_connection(&self) -> Result<ConnectionInfo, ConnectorError> {
        let sql = "SELECT CURRENT_VERSION() AS version, CURRENT_DATABASE() AS database, CURRENT_SCHEMA() AS schema";
        let resp = self.execute_sql(sql).await?;
        let result = self.convert_response(resp);

        let (version, database) = if let Some(row) = result.rows.first() {
            (
                row.first().and_then(|v| v.as_str()).map(String::from),
                row.get(1).and_then(|v| v.as_str()).map(String::from),
            )
        } else {
            (None, Some(self.config.database.clone()))
        };

        Ok(ConnectionInfo {
            server_version: version,
            database_name: database,
            charset: Some("UTF8".to_string()),
        })
    }

    async fn execute_query(
        &self,
        sql: &str,
        _params: &[serde_json::Value],
    ) -> Result<QueryResult, ConnectorError> {
        // Snowflake REST API 不直接支持参数化查询
        // 在生产环境中应使用参数绑定语法 :1, :2 等
        let resp = self.execute_sql(sql).await?;
        Ok(self.convert_response(resp))
    }

    async fn get_schemas(&self) -> Result<Vec<SchemaMetadata>, ConnectorError> {
        let sql = format!(
            r#"
            SELECT
                SCHEMA_NAME AS name,
                CASE WHEN SCHEMA_NAME = 'INFORMATION_SCHEMA' THEN TRUE ELSE FALSE END AS is_system
            FROM {}.INFORMATION_SCHEMA.SCHEMATA
            ORDER BY SCHEMA_NAME
            "#,
            self.config.database
        );

        let resp = self.execute_sql(&sql).await?;
        let result = self.convert_response(resp);

        let schemas = result
            .rows
            .iter()
            .map(|row| SchemaMetadata {
                name: row.first()
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                is_system: row.get(1)
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false),
            })
            .collect();

        Ok(schemas)
    }

    async fn get_tables(&self, schema: &str) -> Result<Vec<TableMetadata>, ConnectorError> {
        let sql = format!(
            r#"
            SELECT
                TABLE_SCHEMA AS schema_name,
                TABLE_NAME AS table_name,
                TABLE_TYPE,
                ROW_COUNT,
                COMMENT
            FROM {}.INFORMATION_SCHEMA.TABLES
            WHERE TABLE_SCHEMA = '{}'
            ORDER BY TABLE_NAME
            "#,
            self.config.database,
            escape_string(schema)
        );

        let resp = self.execute_sql(&sql).await?;
        let result = self.convert_response(resp);

        let tables = result
            .rows
            .iter()
            .map(|row| TableMetadata {
                schema: row.first()
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                name: row.get(1)
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                table_type: row.get(2)
                    .and_then(|v| v.as_str())
                    .unwrap_or("TABLE")
                    .to_string(),
                row_count: row.get(3)
                    .and_then(|v| v.as_u64()),
                comment: row.get(4)
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.is_empty())
                    .map(String::from),
            })
            .collect();

        Ok(tables)
    }

    async fn get_columns(
        &self,
        schema: &str,
        table: &str,
    ) -> Result<Vec<ColumnDetailMetadata>, ConnectorError> {
        // 获取列信息和主键信息
        let sql = format!(
            r#"
            SELECT
                c.COLUMN_NAME,
                c.ORDINAL_POSITION,
                c.DATA_TYPE,
                c.CHARACTER_MAXIMUM_LENGTH,
                c.NUMERIC_PRECISION,
                c.NUMERIC_SCALE,
                c.IS_NULLABLE = 'YES' AS nullable,
                c.COLUMN_DEFAULT,
                COALESCE(pk.is_pk, FALSE) AS is_primary_key,
                c.COMMENT
            FROM {db}.INFORMATION_SCHEMA.COLUMNS c
            LEFT JOIN (
                SELECT COLUMN_NAME, TRUE AS is_pk
                FROM {db}.INFORMATION_SCHEMA.TABLE_CONSTRAINTS tc
                JOIN {db}.INFORMATION_SCHEMA.CONSTRAINT_COLUMN_USAGE ccu
                    ON tc.CONSTRAINT_NAME = ccu.CONSTRAINT_NAME
                WHERE tc.CONSTRAINT_TYPE = 'PRIMARY KEY'
                    AND tc.TABLE_SCHEMA = '{schema}'
                    AND tc.TABLE_NAME = '{table}'
            ) pk ON pk.COLUMN_NAME = c.COLUMN_NAME
            WHERE c.TABLE_SCHEMA = '{schema}' AND c.TABLE_NAME = '{table}'
            ORDER BY c.ORDINAL_POSITION
            "#,
            db = self.config.database,
            schema = escape_string(schema),
            table = escape_string(table)
        );

        let resp = self.execute_sql(&sql).await?;
        let result = self.convert_response(resp);

        let columns = result
            .rows
            .iter()
            .map(|row| ColumnDetailMetadata {
                name: row.first()
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                ordinal_position: row.get(1)
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0) as u32,
                data_type: row.get(2)
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                character_maximum_length: row.get(3)
                    .and_then(|v| v.as_u64()),
                numeric_precision: row.get(4)
                    .and_then(|v| v.as_u64())
                    .map(|v| v as u32),
                numeric_scale: row.get(5)
                    .and_then(|v| v.as_u64())
                    .map(|v| v as u32),
                nullable: row.get(6)
                    .and_then(|v| v.as_bool())
                    .unwrap_or(true),
                default_value: row.get(7)
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.is_empty())
                    .map(String::from),
                is_primary_key: row.get(8)
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false),
                is_foreign_key: false, // Snowflake 外键是信息性的，不强制执行
                comment: row.get(9)
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.is_empty())
                    .map(String::from),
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
            "SELECT * FROM \"{}\".\"{}\".\"{}\".\"{}\" LIMIT {}",
            self.config.database,
            escape_string(schema),
            escape_string(table),
            limit,
            limit
        );

        self.execute_query(&sql, &[]).await
    }

    fn connector_type(&self) -> &'static str {
        "snowflake"
    }
}

/// 转义字符串以防止 SQL 注入
fn escape_string(s: &str) -> String {
    s.replace('\'', "''")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_parsing() {
        let config = serde_json::json!({
            "account": "xy12345.us-east-1",
            "username": "user",
            "password": "password",
            "database": "MY_DB",
            "warehouse": "MY_WH"
        });

        let connector = SnowflakeConnector::new(&config).unwrap();
        assert_eq!(connector.config.account, "xy12345.us-east-1");
        assert_eq!(connector.config.database, "MY_DB");
        assert_eq!(connector.config.schema, "PUBLIC"); // default
    }

    #[test]
    fn test_base_url() {
        let config = serde_json::json!({
            "account": "xy12345.us-east-1",
            "username": "user",
            "password": "password",
            "database": "MY_DB",
            "warehouse": "MY_WH"
        });

        let connector = SnowflakeConnector::new(&config).unwrap();
        assert_eq!(
            connector.base_url(),
            "https://xy12345.us-east-1.snowflakecomputing.com"
        );
    }

    #[test]
    fn test_escape_string() {
        assert_eq!(escape_string("test"), "test");
        assert_eq!(escape_string("test'value"), "test''value");
    }
}
