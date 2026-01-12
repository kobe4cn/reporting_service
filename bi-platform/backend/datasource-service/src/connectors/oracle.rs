//! Oracle 连接器
//!
//! 使用 JDBC 方式连接 Oracle 数据库。需要 Oracle Instant Client。
//!
//! ## 环境要求
//!
//! 1. 安装 Oracle Instant Client
//! 2. 设置 LD_LIBRARY_PATH 指向 Oracle client 库
//! 3. 设置 TNS_ADMIN 指向 tnsnames.ora
//!
//! ## 连接方式
//!
//! - 简单连接：host:port/service
//! - TNS 别名：service_name
//! - JDBC URL：jdbc:oracle:thin:@...

use async_trait::async_trait;
use serde::Deserialize;
use std::time::Duration;

use super::{
    ColumnDetailMetadata, ColumnMetadata, ConnectionInfo, Connector, ConnectorError,
    QueryResult, SchemaMetadata, TableMetadata,
};

/// Oracle 连接配置
#[derive(Debug, Deserialize)]
pub struct OracleConfig {
    /// 主机地址 (格式: host:port/service 或 TNS 别名)
    #[serde(rename = "connection_string")]
    pub connection_string: String,
    /// 用户名
    pub username: String,
    /// 密码
    pub password: String,
    /// 连接超时秒数
    #[serde(default = "default_timeout")]
    pub connection_timeout_seconds: u64,
}

fn default_timeout() -> u64 {
    30
}

/// Oracle 连接器
///
/// 注意：此实现为简化版本，生产环境建议使用：
/// - [sibyl](https://github.com/krojew/sibyl) - 纯 Rust Oracle driver
/// - 通过 ODBC/JDBC 桥接
pub struct OracleConnector {
    config: OracleConfig,
}

impl OracleConnector {
    /// 创建 Oracle 连接器
    pub fn new(config: &serde_json::Value) -> Result<Self, ConnectorError> {
        let config: OracleConfig = serde_json::from_value(config.clone())
            .map_err(|e| ConnectorError::InvalidConfig(e.to_string()))?;

        Ok(Self { config })
    }

    /// 执行系统命令查询 Oracle (通过 sqlplus)
    #[allow(dead_code)]
    async fn execute_oracle_command(&self, sql: &str) -> Result<String, ConnectorError> {
        use tokio::process::Command;
        use std::process::Stdio;
        use tokio::io::AsyncReadExt;

        // 构建 sqlplus 命令
        let command = format!(
            "sqlplus -S {}/{}@{} <<'EOF'\nSET HEADSEP OFF\nSET PAGESIZE 0\n{}\nEXIT\nEOF'\n",
            self.config.username,
            self.config.password,
            self.config.connection_string,
            sql
        );

        let mut child = Command::new("sh")
            .arg("-c")
            .arg(&command)
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|e| ConnectorError::ConnectionFailed(e.to_string()))?;

        let output = if let Some(mut stdout) = child.stdout.take() {
            let mut output = Vec::new();
            let _ = stdout.read_to_end(&mut output).await;
            String::from_utf8_lossy(&output).to_string()
        } else {
            String::new()
        };

        let status = child.wait().await
            .map_err(|e| ConnectorError::QueryFailed(e.to_string()))?;

        if !status.success() {
            return Err(ConnectorError::QueryFailed(
                format!("Oracle command failed with status: {}", status)
            ));
        }

        Ok(output)
    }
}

#[async_trait]
impl Connector for OracleConnector {
    async fn test_connection(&self) -> Result<ConnectionInfo, ConnectorError> {
        // 尝试查询 Oracle 版本
        let sql = "SELECT * FROM v$version WHERE banner LIKE 'Oracle%'";
        let output = self.execute_oracle_command(sql).await?;

        // 解析输出获取版本信息
        let version = output
            .lines()
            .find(|line| line.contains("Oracle"))
            .and_then(|line| line.trim().split_whitespace().next())
            .map(String::from)
            .unwrap_or_else(|| "Unknown".to_string());

        Ok(ConnectionInfo {
            server_version: Some(version),
            database_name: None, // Oracle 使用多数据库结构
            charset: Some("UTF8".to_string()),
        })
    }

    async fn execute_query(
        &self,
        sql: &str,
        _params: &[serde_json::Value],
    ) -> Result<QueryResult, ConnectorError> {
        // 格式化 SQL (移除多余空格)
        let formatted_sql = sql.split_whitespace().collect::<Vec<_>>().join(" ");

        let output = self.execute_oracle_command(&formatted_sql).await?;

        // 解析输出
        let lines: Vec<&str> = output.lines().collect();

        if lines.is_empty() || lines.iter().all(|l| l.trim().is_empty()) {
            return Ok(QueryResult {
                columns: vec![],
                rows: vec![],
                row_count: 0,
                affected_rows: None,
            });
        }

        // 找到列头（通常第一行）
        let header_line = lines.get(0)
            .map(|s| *s)
            .unwrap_or("");

        let columns: Vec<ColumnMetadata> = header_line
            .split_whitespace()
            .enumerate()
            .map(|(i, name)| ColumnMetadata {
                name: name.to_string(),
                data_type: "VARCHAR".to_string(), // 简化处理
                nullable: true,
            })
            .collect();

        // 解析数据行
        let mut result_rows = Vec::new();
        for line in lines.iter().skip(1) {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }

            let values: Vec<serde_json::Value> = trimmed
                .split_whitespace()
                .map(|v| {
                    // 尝试解析为数字
                    if let Ok(num) = v.parse::<i64>() {
                        serde_json::Value::Number(num.into())
                    } else if let Ok(num) = v.parse::<f64>() {
                        serde_json::json!(num)
                    } else {
                        serde_json::Value::String(v.to_string())
                    }
                })
                .collect();

            result_rows.push(values);
        }

        let row_count = result_rows.len() as u64;

        Ok(QueryResult {
            columns,
            rows: result_rows,
            row_count,
            affected_rows: None,
        })
    }

    async fn get_schemas(&self) -> Result<Vec<SchemaMetadata>, ConnectorError> {
        // Oracle 使用 user 作为 schema
        let sql = "SELECT DISTINCT username AS schema_name, 0 AS is_system FROM all_users ORDER BY username";
        let output = self.execute_oracle_command(sql).await?;

        let schemas: Vec<SchemaMetadata> = output
            .lines()
            .filter(|line| !line.trim().is_empty() && !line.starts_with("SQL"))
            .map(|line| SchemaMetadata {
                name: line.trim().to_string(),
                is_system: false, // 简化处理，实际应该判断系统用户
            })
            .collect();

        Ok(schemas)
    }

    async fn get_tables(&self, schema: &str) -> Result<Vec<TableMetadata>, ConnectorError> {
        let sql = format!(
            "SELECT owner AS schema_name, table_name, table_type, num_rows AS row_count, comments AS comment FROM all_tables WHERE owner = UPPER('{}') ORDER BY table_name",
            schema
        );
        let output = self.execute_oracle_command(&sql).await?;

        let tables: Vec<TableMetadata> = output
            .lines()
            .filter(|line| !line.trim().is_empty() && !line.starts_with("SQL"))
            .map(|line| {
                let parts: Vec<&str> = line.split_whitespace().collect();
                TableMetadata {
                    schema: parts.get(0).map(|s| s.to_string()).unwrap_or_default(),
                    name: parts.get(1).map(|s| s.to_string()).unwrap_or_default(),
                    table_type: parts.get(2).map(|s| s.to_string()).unwrap_or_default(),
                    row_count: parts.get(3).and_then(|s| s.parse::<u64>().ok()),
                    comment: parts.get(4).map(|s| s.to_string()),
                }
            })
            .collect();

        Ok(tables)
    }

    async fn get_columns(
        &self,
        schema: &str,
        table: &str,
    ) -> Result<Vec<ColumnDetailMetadata>, ConnectorError> {
        let sql = format!(
            "SELECT
                c.column_name,
                c.column_id AS ordinal_position,
                c.data_type,
                c.char_length AS character_maximum_length,
                c.data_precision AS numeric_precision,
                c.data_scale AS numeric_scale,
                c.nullable AS nullable,
                c.data_default,
                CASE WHEN pk.column_name IS NOT NULL THEN 1 ELSE 0 END AS is_primary_key,
                CASE WHEN fk.column_name IS NOT NULL THEN 1 ELSE 0 END AS is_foreign_key
            FROM all_tab_columns c
            LEFT JOIN (
                SELECT cc.column_name
                FROM all_constraints con
                JOIN all_cons_columns cc ON con.constraint_name = cc.constraint_name
                WHERE con.owner = cc.owner
                  AND con.table_name = cc.table_name
                  AND con.constraint_type = 'P'
                  AND cc.owner = UPPER('{}')
                  AND cc.table_name = UPPER('{}')
            ) pk ON pk.column_name = c.column_name
            LEFT JOIN (
                SELECT cc.column_name
                FROM all_constraints con
                JOIN all_cons_columns cc ON con.constraint_name = cc.constraint_name
                WHERE con.owner = cc.owner
                  AND con.table_name = cc.table_name
                  AND con.constraint_type = 'R'
                  AND cc.owner = UPPER('{}')
                  AND cc.table_name = UPPER('{}')
            ) fk ON fk.column_name = c.column_name
            WHERE c.owner = UPPER('{}')
              AND c.table_name = UPPER('{}')
            ORDER BY c.column_id",
            schema, table, schema, table, schema, table
        );
        let output = self.execute_oracle_command(&sql).await?;

        let columns: Vec<ColumnDetailMetadata> = output
            .lines()
            .filter(|line| !line.trim().is_empty() && !line.starts_with("SQL"))
            .map(|line| {
                let parts: Vec<&str> = line.split_whitespace().collect();
                ColumnDetailMetadata {
                    name: parts.get(0).map(|s| s.to_string()).unwrap_or_default(),
                    ordinal_position: parts.get(1).and_then(|s| s.parse::<u32>().ok()).unwrap_or(0),
                    data_type: parts.get(2).map(|s| s.to_string()).unwrap_or_default(),
                    character_maximum_length: parts.get(3).and_then(|s| s.parse::<u64>().ok()),
                    numeric_precision: parts.get(4).and_then(|s| s.parse::<u32>().ok()),
                    numeric_scale: parts.get(5).and_then(|s| s.parse::<u32>().ok()),
                    nullable: parts.get(6).and_then(|s| s.parse::<u8>().ok()).unwrap_or(1) == 1,
                    default_value: parts.get(7).map(|s| s.to_string()),
                    is_primary_key: parts.get(8).and_then(|s| s.parse::<u8>().ok()).unwrap_or(0) == 1,
                    is_foreign_key: parts.get(9).and_then(|s| s.parse::<u8>().ok()).unwrap_or(0) == 1,
                    comment: None, // Oracle 列注释需要额外查询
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
        // Oracle 使用 ROWNUM 实现分页
        let sql = format!(
            "SELECT * FROM {}.{} WHERE ROWNUM <= {}",
            schema, table, limit
        );
        self.execute_query(&sql, &[]).await
    }

    fn connector_type(&self) -> &'static str {
        "oracle"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_parsing() {
        let config = serde_json::json!({
            "connection_string": "localhost:1521/orcl",
            "username": "scott",
            "password": "tiger"
        });

        let connector = OracleConnector::new(&config).unwrap();
        assert_eq!(connector.config.connection_string, "localhost:1521/orcl");
        assert_eq!(connector.config.username, "scott");
    }

    #[test]
    fn test_connection_string() {
        let config = serde_json::json!({
            "connection_string": "prod_db",
            "username": "scott",
            "password": "tiger"
        });

        let connector = OracleConnector::new(&config).unwrap();
        assert_eq!(connector.config.connection_string, "prod_db");
    }
}
