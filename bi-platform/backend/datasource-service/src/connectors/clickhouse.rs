//! ClickHouse 连接器
//!
//! 通过 HTTP 接口连接 ClickHouse，支持查询执行和 Schema 发现。
//! ClickHouse 是一个用于 OLAP 的列式数据库，广泛用于日志分析和实时分析场景。

use async_trait::async_trait;
use reqwest::Client;
use serde::Deserialize;
use std::time::Duration;

use super::{
    ColumnDetailMetadata, ColumnMetadata, ConnectionInfo, Connector, ConnectorError,
    QueryResult, SchemaMetadata, TableMetadata,
};

/// ClickHouse 连接配置
#[derive(Debug, Deserialize)]
pub struct ClickHouseConfig {
    /// ClickHouse 服务器主机
    pub host: String,
    /// HTTP 端口 (默认 8123)
    #[serde(default = "default_http_port")]
    pub port: u16,
    /// 数据库名称
    pub database: String,
    /// 用户名
    #[serde(default = "default_username")]
    pub username: String,
    /// 密码
    #[serde(default)]
    pub password: String,
    /// 是否使用 HTTPS
    #[serde(default)]
    pub secure: bool,
    /// 连接超时秒数
    #[serde(default = "default_timeout")]
    pub connection_timeout_seconds: u64,
    /// 查询超时秒数
    #[serde(default = "default_query_timeout")]
    pub query_timeout_seconds: u64,
}

fn default_http_port() -> u16 {
    8123
}

fn default_username() -> String {
    "default".to_string()
}

fn default_timeout() -> u64 {
    30
}

fn default_query_timeout() -> u64 {
    300
}

/// ClickHouse 查询响应 (JSONEachRow 格式)
#[derive(Debug, Deserialize)]
struct ClickHouseMetaColumn {
    name: String,
    #[serde(rename = "type")]
    data_type: String,
}

/// ClickHouse 连接器
pub struct ClickHouseConnector {
    config: ClickHouseConfig,
    client: Client,
}

impl ClickHouseConnector {
    /// 创建 ClickHouse 连接器
    pub fn new(config: &serde_json::Value) -> Result<Self, ConnectorError> {
        let config: ClickHouseConfig = serde_json::from_value(config.clone())
            .map_err(|e| ConnectorError::InvalidConfig(e.to_string()))?;

        let client = Client::builder()
            .timeout(Duration::from_secs(config.connection_timeout_seconds))
            .build()
            .map_err(|e| ConnectorError::ConnectionFailed(e.to_string()))?;

        Ok(Self { config, client })
    }

    /// 获取基础 URL
    fn base_url(&self) -> String {
        let protocol = if self.config.secure { "https" } else { "http" };
        format!("{}://{}:{}", protocol, self.config.host, self.config.port)
    }

    /// 执行 ClickHouse 查询
    async fn execute_raw_query(&self, sql: &str, format: &str) -> Result<String, ConnectorError> {
        let url = self.base_url();

        let mut request = self.client
            .post(&url)
            .header("X-ClickHouse-User", &self.config.username)
            .header("X-ClickHouse-Database", &self.config.database)
            .timeout(Duration::from_secs(self.config.query_timeout_seconds));

        if !self.config.password.is_empty() {
            request = request.header("X-ClickHouse-Key", &self.config.password);
        }

        // 添加格式后缀
        let query_with_format = format!("{} FORMAT {}", sql.trim().trim_end_matches(';'), format);

        let response = request
            .body(query_with_format)
            .send()
            .await
            .map_err(|e| {
                if e.is_timeout() {
                    ConnectorError::Timeout
                } else if e.is_connect() {
                    ConnectorError::ConnectionFailed(e.to_string())
                } else {
                    ConnectorError::QueryFailed(e.to_string())
                }
            })?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(ConnectorError::QueryFailed(error_text));
        }

        response
            .text()
            .await
            .map_err(|e| ConnectorError::QueryFailed(e.to_string()))
    }

    /// 解析 JSONCompactEachRowWithNamesAndTypes 格式
    /// 格式：第一行是列名数组，第二行是类型数组，后续行是数据
    fn parse_json_compact_response(&self, response: &str) -> Result<QueryResult, ConnectorError> {
        let lines: Vec<&str> = response.lines().collect();

        if lines.is_empty() {
            return Ok(QueryResult {
                columns: vec![],
                rows: vec![],
                row_count: 0,
                affected_rows: None,
            });
        }

        // 至少需要两行：列名和类型
        if lines.len() < 2 {
            return Err(ConnectorError::QueryFailed(
                "ClickHouse 响应格式不完整".to_string()
            ));
        }

        // 解析列名
        let column_names: Vec<String> = serde_json::from_str(lines[0])
            .map_err(|e| ConnectorError::QueryFailed(format!("解析列名失败: {}", e)))?;

        // 解析类型
        let column_types: Vec<String> = serde_json::from_str(lines[1])
            .map_err(|e| ConnectorError::QueryFailed(format!("解析列类型失败: {}", e)))?;

        // 构建列元数据
        let columns: Vec<ColumnMetadata> = column_names
            .iter()
            .zip(column_types.iter())
            .map(|(name, data_type)| ColumnMetadata {
                name: name.clone(),
                data_type: data_type.clone(),
                nullable: data_type.starts_with("Nullable("),
            })
            .collect();

        // 解析数据行
        let mut rows = Vec::new();
        for line in lines.iter().skip(2) {
            if line.is_empty() {
                continue;
            }
            let row: Vec<serde_json::Value> = serde_json::from_str(line)
                .map_err(|e| ConnectorError::QueryFailed(format!("解析数据行失败: {}", e)))?;
            rows.push(row);
        }

        let row_count = rows.len() as u64;

        Ok(QueryResult {
            columns,
            rows,
            row_count,
            affected_rows: None,
        })
    }
}

#[async_trait]
impl Connector for ClickHouseConnector {
    async fn test_connection(&self) -> Result<ConnectionInfo, ConnectorError> {
        // 使用 SELECT 1 测试连接，并获取版本信息
        let version_query = "SELECT version() AS version, currentDatabase() AS database";
        let response = self.execute_raw_query(version_query, "JSONCompactEachRowWithNamesAndTypes").await?;

        let result = self.parse_json_compact_response(&response)?;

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
        // ClickHouse HTTP 接口不直接支持参数化查询
        // 在生产环境中应使用参数转义来防止 SQL 注入
        let response = self.execute_raw_query(sql, "JSONCompactEachRowWithNamesAndTypes").await?;
        self.parse_json_compact_response(&response)
    }

    async fn get_schemas(&self) -> Result<Vec<SchemaMetadata>, ConnectorError> {
        // ClickHouse 中 database 等同于 schema
        let sql = r#"
            SELECT
                name,
                name IN ('system', 'INFORMATION_SCHEMA', 'information_schema') AS is_system
            FROM system.databases
            ORDER BY name
        "#;

        let response = self.execute_raw_query(sql, "JSONCompactEachRowWithNamesAndTypes").await?;
        let result = self.parse_json_compact_response(&response)?;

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
                    .or_else(|| row.get(1).and_then(|v| v.as_u64()).map(|n| n != 0))
                    .unwrap_or(false),
            })
            .collect();

        Ok(schemas)
    }

    async fn get_tables(&self, schema: &str) -> Result<Vec<TableMetadata>, ConnectorError> {
        // 使用 system.tables 获取表信息
        let sql = format!(
            r#"
            SELECT
                database AS schema,
                name,
                engine AS table_type,
                total_rows AS row_count,
                comment
            FROM system.tables
            WHERE database = '{}'
            ORDER BY name
            "#,
            escape_string(schema)
        );

        let response = self.execute_raw_query(&sql, "JSONCompactEachRowWithNamesAndTypes").await?;
        let result = self.parse_json_compact_response(&response)?;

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
        // 使用 system.columns 获取列信息
        let sql = format!(
            r#"
            SELECT
                name,
                position,
                type,
                is_in_primary_key,
                default_kind,
                default_expression,
                comment
            FROM system.columns
            WHERE database = '{}' AND table = '{}'
            ORDER BY position
            "#,
            escape_string(schema),
            escape_string(table)
        );

        let response = self.execute_raw_query(&sql, "JSONCompactEachRowWithNamesAndTypes").await?;
        let result = self.parse_json_compact_response(&response)?;

        let columns = result
            .rows
            .iter()
            .map(|row| {
                let data_type = row.get(2)
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();

                let nullable = data_type.starts_with("Nullable(");

                // 解析类型中的长度和精度信息
                let (char_max_len, num_precision, num_scale) = parse_clickhouse_type(&data_type);

                // 构建默认值
                let default_kind = row.get(4).and_then(|v| v.as_str()).unwrap_or("");
                let default_expr = row.get(5).and_then(|v| v.as_str()).unwrap_or("");
                let default_value = if !default_kind.is_empty() && !default_expr.is_empty() {
                    Some(format!("{}: {}", default_kind, default_expr))
                } else {
                    None
                };

                ColumnDetailMetadata {
                    name: row.first()
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    ordinal_position: row.get(1)
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0) as u32,
                    data_type,
                    character_maximum_length: char_max_len,
                    numeric_precision: num_precision,
                    numeric_scale: num_scale,
                    nullable,
                    default_value,
                    is_primary_key: row.get(3)
                        .and_then(|v| v.as_bool())
                        .or_else(|| row.get(3).and_then(|v| v.as_u64()).map(|n| n != 0))
                        .unwrap_or(false),
                    is_foreign_key: false, // ClickHouse 没有外键概念
                    comment: row.get(6)
                        .and_then(|v| v.as_str())
                        .filter(|s| !s.is_empty())
                        .map(String::from),
                }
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
            escape_string(schema),
            escape_string(table),
            limit
        );

        self.execute_query(&sql, &[]).await
    }

    fn connector_type(&self) -> &'static str {
        "clickhouse"
    }
}

/// 转义字符串以防止 SQL 注入
fn escape_string(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace('`', "\\`")
}

/// 解析 ClickHouse 类型以提取长度和精度信息
/// 返回 (character_max_length, numeric_precision, numeric_scale)
fn parse_clickhouse_type(data_type: &str) -> (Option<u64>, Option<u32>, Option<u32>) {
    // 去掉 Nullable() 包装
    let inner_type = if data_type.starts_with("Nullable(") {
        &data_type[9..data_type.len() - 1]
    } else {
        data_type
    };

    // FixedString(N)
    if inner_type.starts_with("FixedString(") {
        if let Some(len_str) = inner_type.strip_prefix("FixedString(").and_then(|s| s.strip_suffix(')')) {
            if let Ok(len) = len_str.parse::<u64>() {
                return (Some(len), None, None);
            }
        }
    }

    // Decimal(P, S) / Decimal32(S) / Decimal64(S) / Decimal128(S)
    if inner_type.starts_with("Decimal") {
        if let Some(params) = inner_type.find('(') {
            let params_str = &inner_type[params + 1..inner_type.len() - 1];
            let parts: Vec<&str> = params_str.split(',').map(|s| s.trim()).collect();

            if parts.len() == 2 {
                // Decimal(P, S)
                let precision = parts[0].parse::<u32>().ok();
                let scale = parts[1].parse::<u32>().ok();
                return (None, precision, scale);
            } else if parts.len() == 1 {
                // Decimal32/64/128(S) - precision 是固定的
                let scale = parts[0].parse::<u32>().ok();
                let precision = if inner_type.contains("32") {
                    Some(9)
                } else if inner_type.contains("64") {
                    Some(18)
                } else if inner_type.contains("128") {
                    Some(38)
                } else {
                    None
                };
                return (None, precision, scale);
            }
        }
    }

    // 整数类型的精度
    let precision = match inner_type {
        "Int8" | "UInt8" => Some(3),
        "Int16" | "UInt16" => Some(5),
        "Int32" | "UInt32" => Some(10),
        "Int64" | "UInt64" => Some(19),
        "Int128" | "UInt128" => Some(39),
        "Int256" | "UInt256" => Some(77),
        "Float32" => Some(7),
        "Float64" => Some(15),
        _ => None,
    };

    if precision.is_some() {
        return (None, precision, None);
    }

    (None, None, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_escape_string() {
        assert_eq!(escape_string("test"), "test");
        assert_eq!(escape_string("test'value"), "test\\'value");
        assert_eq!(escape_string("test`value"), "test\\`value");
    }

    #[test]
    fn test_parse_clickhouse_type() {
        // FixedString
        assert_eq!(parse_clickhouse_type("FixedString(100)"), (Some(100), None, None));

        // Decimal
        assert_eq!(parse_clickhouse_type("Decimal(10, 2)"), (None, Some(10), Some(2)));
        assert_eq!(parse_clickhouse_type("Decimal32(4)"), (None, Some(9), Some(4)));

        // Nullable
        assert_eq!(parse_clickhouse_type("Nullable(Int32)"), (None, Some(10), None));

        // Integer types
        assert_eq!(parse_clickhouse_type("Int64"), (None, Some(19), None));
        assert_eq!(parse_clickhouse_type("UInt32"), (None, Some(10), None));
    }

    #[test]
    fn test_config_parsing() {
        let config = serde_json::json!({
            "host": "localhost",
            "port": 8123,
            "database": "default",
            "username": "default",
            "password": ""
        });

        let connector = ClickHouseConnector::new(&config).unwrap();
        assert_eq!(connector.config.host, "localhost");
        assert_eq!(connector.config.port, 8123);
        assert_eq!(connector.config.database, "default");
    }

    #[test]
    fn test_base_url() {
        let config = serde_json::json!({
            "host": "localhost",
            "port": 8123,
            "database": "default",
            "secure": false
        });

        let connector = ClickHouseConnector::new(&config).unwrap();
        assert_eq!(connector.base_url(), "http://localhost:8123");

        let secure_config = serde_json::json!({
            "host": "localhost",
            "port": 8443,
            "database": "default",
            "secure": true
        });

        let secure_connector = ClickHouseConnector::new(&secure_config).unwrap();
        assert_eq!(secure_connector.base_url(), "https://localhost:8443");
    }
}
