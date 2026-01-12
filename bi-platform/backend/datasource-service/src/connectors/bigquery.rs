//! Google BigQuery 连接器
//!
//! 通过 BigQuery REST API 连接 Google BigQuery 数据仓库。
//! 支持标准 SQL 查询和 Schema 发现。

use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

use super::{
    ColumnDetailMetadata, ColumnMetadata, ConnectionInfo, Connector, ConnectorError,
    QueryResult, SchemaMetadata, TableMetadata,
};

/// BigQuery 连接配置
#[derive(Debug, Deserialize)]
pub struct BigQueryConfig {
    /// GCP 项目 ID
    pub project_id: String,
    /// 服务账户 JSON 密钥 (完整 JSON 或 Base64 编码)
    pub credentials_json: String,
    /// 默认数据集 (可选)
    #[serde(default)]
    pub default_dataset: Option<String>,
    /// 位置 (例如: US, EU)
    #[serde(default = "default_location")]
    pub location: String,
    /// 查询超时秒数
    #[serde(default = "default_query_timeout")]
    pub query_timeout_seconds: u64,
    /// 最大结果行数
    #[serde(default = "default_max_results")]
    pub max_results: u32,
}

fn default_location() -> String {
    "US".to_string()
}

fn default_query_timeout() -> u64 {
    300
}

fn default_max_results() -> u32 {
    10000
}

/// 服务账户凭据
#[derive(Debug, Deserialize)]
struct ServiceAccountCredentials {
    client_email: String,
    private_key: String,
    token_uri: String,
}

/// OAuth2 Token 响应
#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    expires_in: u64,
    token_type: String,
}

/// BigQuery 查询请求
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct QueryRequest<'a> {
    query: &'a str,
    use_legacy_sql: bool,
    location: &'a str,
    max_results: u32,
    timeout_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    default_dataset: Option<DatasetReference<'a>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DatasetReference<'a> {
    project_id: &'a str,
    dataset_id: &'a str,
}

/// BigQuery 查询响应
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct QueryResponse {
    job_complete: bool,
    schema: Option<TableSchema>,
    rows: Option<Vec<TableRow>>,
    total_rows: Option<String>,
    page_token: Option<String>,
    errors: Option<Vec<ErrorProto>>,
}

#[derive(Deserialize)]
struct TableSchema {
    fields: Vec<TableFieldSchema>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TableFieldSchema {
    name: String,
    #[serde(rename = "type")]
    field_type: String,
    mode: Option<String>,
    description: Option<String>,
    precision: Option<String>,
    scale: Option<String>,
    max_length: Option<String>,
}

#[derive(Deserialize)]
struct TableRow {
    f: Vec<TableCell>,
}

#[derive(Deserialize)]
struct TableCell {
    v: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct ErrorProto {
    message: String,
}

/// BigQuery 连接器
pub struct BigQueryConnector {
    config: BigQueryConfig,
    client: Client,
    credentials: ServiceAccountCredentials,
}

impl BigQueryConnector {
    /// 创建 BigQuery 连接器
    pub fn new(config: &serde_json::Value) -> Result<Self, ConnectorError> {
        let config: BigQueryConfig = serde_json::from_value(config.clone())
            .map_err(|e| ConnectorError::InvalidConfig(e.to_string()))?;

        // 解析服务账户凭据
        let credentials_json = if config.credentials_json.starts_with('{') {
            config.credentials_json.clone()
        } else {
            // Base64 解码
            let decoded = base64::Engine::decode(
                &base64::engine::general_purpose::STANDARD,
                &config.credentials_json,
            )
            .map_err(|e| ConnectorError::InvalidConfig(format!("无效的 Base64 凭据: {}", e)))?;

            String::from_utf8(decoded)
                .map_err(|e| ConnectorError::InvalidConfig(format!("无效的 UTF-8 凭据: {}", e)))?
        };

        let credentials: ServiceAccountCredentials = serde_json::from_str(&credentials_json)
            .map_err(|e| ConnectorError::InvalidConfig(format!("无效的服务账户凭据: {}", e)))?;

        let client = Client::builder()
            .timeout(Duration::from_secs(config.query_timeout_seconds))
            .build()
            .map_err(|e| ConnectorError::ConnectionFailed(e.to_string()))?;

        Ok(Self {
            config,
            client,
            credentials,
        })
    }

    /// 获取 OAuth2 访问令牌
    async fn get_access_token(&self) -> Result<String, ConnectorError> {
        // 创建 JWT assertion
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let claims = serde_json::json!({
            "iss": self.credentials.client_email,
            "scope": "https://www.googleapis.com/auth/bigquery",
            "aud": self.credentials.token_uri,
            "iat": now,
            "exp": now + 3600,
        });

        // 使用 RS256 签名 JWT
        // 注意：完整实现需要使用 jsonwebtoken 或 ring crate 进行 RSA 签名
        // 这里提供一个简化版本的实现框架
        let jwt = self.create_signed_jwt(&claims)?;

        // 交换 JWT 获取访问令牌
        let response = self.client
            .post(&self.credentials.token_uri)
            .form(&[
                ("grant_type", "urn:ietf:params:oauth:grant-type:jwt-bearer"),
                ("assertion", &jwt),
            ])
            .send()
            .await
            .map_err(|e| ConnectorError::AuthenticationFailed(e.to_string()))?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(ConnectorError::AuthenticationFailed(error_text));
        }

        let token_resp: TokenResponse = response
            .json()
            .await
            .map_err(|e| ConnectorError::AuthenticationFailed(e.to_string()))?;

        Ok(token_resp.access_token)
    }

    /// 创建签名的 JWT
    ///
    /// 注意：完整实现需要使用 jsonwebtoken crate
    fn create_signed_jwt(&self, _claims: &serde_json::Value) -> Result<String, ConnectorError> {
        // TODO: 使用 jsonwebtoken crate 实现 RS256 签名
        //
        // 示例代码:
        // ```rust
        // use jsonwebtoken::{encode, Header, Algorithm, EncodingKey};
        //
        // let header = Header::new(Algorithm::RS256);
        // let key = EncodingKey::from_rsa_pem(self.credentials.private_key.as_bytes())?;
        // let token = encode(&header, claims, &key)?;
        // ```

        Err(ConnectorError::UnsupportedOperation(
            "BigQuery JWT 签名需要添加 jsonwebtoken 依赖".to_string()
        ))
    }

    /// 执行 BigQuery 查询
    async fn execute_bq_query(&self, sql: &str) -> Result<QueryResponse, ConnectorError> {
        let access_token = self.get_access_token().await?;

        let url = format!(
            "https://bigquery.googleapis.com/bigquery/v2/projects/{}/queries",
            self.config.project_id
        );

        let query_req = QueryRequest {
            query: sql,
            use_legacy_sql: false,
            location: &self.config.location,
            max_results: self.config.max_results,
            timeout_ms: self.config.query_timeout_seconds * 1000,
            default_dataset: self.config.default_dataset.as_ref().map(|ds| DatasetReference {
                project_id: &self.config.project_id,
                dataset_id: ds,
            }),
        };

        let response = self.client
            .post(&url)
            .header("Authorization", format!("Bearer {}", access_token))
            .header("Content-Type", "application/json")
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

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(ConnectorError::QueryFailed(error_text));
        }

        let query_resp: QueryResponse = response
            .json()
            .await
            .map_err(|e| ConnectorError::QueryFailed(e.to_string()))?;

        if let Some(errors) = &query_resp.errors {
            if !errors.is_empty() {
                return Err(ConnectorError::QueryFailed(
                    errors.iter().map(|e| e.message.clone()).collect::<Vec<_>>().join("; ")
                ));
            }
        }

        if !query_resp.job_complete {
            // TODO: 实现异步查询结果轮询
            return Err(ConnectorError::QueryFailed(
                "查询未完成，需要实现结果轮询".to_string()
            ));
        }

        Ok(query_resp)
    }

    /// 将 BigQuery 响应转换为 QueryResult
    fn convert_response(&self, resp: QueryResponse) -> QueryResult {
        let columns: Vec<ColumnMetadata> = resp
            .schema
            .map(|s| {
                s.fields
                    .iter()
                    .map(|f| ColumnMetadata {
                        name: f.name.clone(),
                        data_type: f.field_type.clone(),
                        nullable: f.mode.as_deref() != Some("REQUIRED"),
                    })
                    .collect()
            })
            .unwrap_or_default();

        let rows: Vec<Vec<serde_json::Value>> = resp
            .rows
            .map(|rows| {
                rows.iter()
                    .map(|row| {
                        row.f
                            .iter()
                            .map(|cell| cell.v.clone().unwrap_or(serde_json::Value::Null))
                            .collect()
                    })
                    .collect()
            })
            .unwrap_or_default();

        let row_count = resp
            .total_rows
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(rows.len() as u64);

        QueryResult {
            columns,
            rows,
            row_count,
            affected_rows: None,
        }
    }
}

#[async_trait]
impl Connector for BigQueryConnector {
    async fn test_connection(&self) -> Result<ConnectionInfo, ConnectorError> {
        // 执行简单查询测试连接
        let sql = "SELECT 1 AS test";

        // 由于 JWT 签名未实现，返回占位符错误
        // 实际实现中应该执行查询并返回连接信息
        Err(ConnectorError::UnsupportedOperation(
            "BigQuery 连接器需要完整实现 JWT 签名。请添加 jsonwebtoken 依赖。".to_string()
        ))
    }

    async fn execute_query(
        &self,
        sql: &str,
        _params: &[serde_json::Value],
    ) -> Result<QueryResult, ConnectorError> {
        // BigQuery 支持参数化查询，但需要特殊处理
        let resp = self.execute_bq_query(sql).await?;
        Ok(self.convert_response(resp))
    }

    async fn get_schemas(&self) -> Result<Vec<SchemaMetadata>, ConnectorError> {
        // BigQuery 中 dataset 等同于 schema
        let sql = format!(
            r#"
            SELECT
                schema_name,
                FALSE AS is_system
            FROM `{}`.INFORMATION_SCHEMA.SCHEMATA
            ORDER BY schema_name
            "#,
            self.config.project_id
        );

        let resp = self.execute_bq_query(&sql).await?;
        let result = self.convert_response(resp);

        let schemas = result
            .rows
            .iter()
            .map(|row| SchemaMetadata {
                name: row.first()
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                is_system: false,
            })
            .collect();

        Ok(schemas)
    }

    async fn get_tables(&self, schema: &str) -> Result<Vec<TableMetadata>, ConnectorError> {
        let sql = format!(
            r#"
            SELECT
                table_schema,
                table_name,
                table_type,
                row_count,
                NULL AS comment
            FROM `{}`.`{}`.INFORMATION_SCHEMA.TABLES
            ORDER BY table_name
            "#,
            self.config.project_id,
            escape_string(schema)
        );

        let resp = self.execute_bq_query(&sql).await?;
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
                comment: None,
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
            r#"
            SELECT
                column_name,
                ordinal_position,
                data_type,
                character_maximum_length,
                numeric_precision,
                numeric_scale,
                is_nullable = 'YES' AS nullable,
                column_default,
                FALSE AS is_primary_key,
                FALSE AS is_foreign_key
            FROM `{}`.`{}`.INFORMATION_SCHEMA.COLUMNS
            WHERE table_name = '{}'
            ORDER BY ordinal_position
            "#,
            self.config.project_id,
            escape_string(schema),
            escape_string(table)
        );

        let resp = self.execute_bq_query(&sql).await?;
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
                is_primary_key: false, // BigQuery 没有主键概念
                is_foreign_key: false,
                comment: None,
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
            "SELECT * FROM `{}`.`{}`.`{}` LIMIT {}",
            self.config.project_id,
            escape_string(schema),
            escape_string(table),
            limit
        );

        self.execute_query(&sql, &[]).await
    }

    fn connector_type(&self) -> &'static str {
        "bigquery"
    }
}

/// 转义字符串 (BigQuery 使用反引号)
fn escape_string(s: &str) -> String {
    s.replace('`', "\\`")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_parsing() {
        let config = serde_json::json!({
            "project_id": "my-project",
            "credentials_json": "{\"client_email\":\"test@test.iam.gserviceaccount.com\",\"private_key\":\"-----BEGIN RSA PRIVATE KEY-----\\ntest\\n-----END RSA PRIVATE KEY-----\\n\",\"token_uri\":\"https://oauth2.googleapis.com/token\"}",
            "default_dataset": "my_dataset"
        });

        let connector = BigQueryConnector::new(&config).unwrap();
        assert_eq!(connector.config.project_id, "my-project");
        assert_eq!(connector.config.default_dataset, Some("my_dataset".to_string()));
        assert_eq!(connector.config.location, "US"); // default
    }

    #[test]
    fn test_escape_string() {
        assert_eq!(escape_string("test"), "test");
        assert_eq!(escape_string("test`table"), "test\\`table");
    }
}
