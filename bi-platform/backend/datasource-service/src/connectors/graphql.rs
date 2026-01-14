//! GraphQL 数据源连接器
//!
//! 提供 GraphQL API 的连接和查询能力。
//!
//! ## 功能特性
//!
//! - GraphQL 查询执行
//! - 变量传递
//! - 响应解析
//! - 认证支持（Bearer Token、API Key）
//!
//! ## 使用示例
//!
//! ```rust,ignore
//! let config = serde_json::json!({
//!     "endpoint": "https://api.example.com/graphql",
//!     "auth": {
//!         "type": "bearer",
//!         "token": "your-token"
//!     }
//! });
//!
//! let connector = GraphQLConnector::new(&config)?;
//! let result = connector.execute_query(
//!     "query GetUsers { users { id name } }",
//!     &[]
//! ).await?;
//! ```

use async_trait::async_trait;
use reqwest::{Client, header};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::time::Duration;

use super::{
    ColumnDetailMetadata, ColumnMetadata, ConnectionInfo, Connector, ConnectorError,
    QueryResult, SchemaMetadata, TableMetadata,
};

// ============================================================================
// 配置结构
// ============================================================================

/// GraphQL 连接器配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphQLConnectorConfig {
    /// GraphQL 端点 URL
    pub endpoint: String,

    /// 认证配置
    #[serde(default)]
    pub auth: GraphQLAuthConfig,

    /// 请求超时（秒）
    #[serde(default = "default_timeout")]
    pub timeout_seconds: u64,

    /// 自定义请求头
    #[serde(default)]
    pub headers: HashMap<String, String>,

    /// 内省查询（用于获取 schema）
    #[serde(default = "default_introspection")]
    pub enable_introspection: bool,
}

fn default_timeout() -> u64 {
    30
}

fn default_introspection() -> bool {
    true
}

/// 认证配置
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum GraphQLAuthConfig {
    /// 无认证
    #[default]
    None,

    /// Bearer Token
    Bearer {
        token: String,
    },

    /// API Key
    ApiKey {
        key: String,
        #[serde(default = "default_api_key_header")]
        header: String,
    },

    /// Basic Auth
    Basic {
        username: String,
        password: String,
    },
}

fn default_api_key_header() -> String {
    "X-API-Key".to_string()
}

// ============================================================================
// GraphQL 请求/响应结构
// ============================================================================

/// GraphQL 请求体
#[derive(Debug, Serialize)]
struct GraphQLRequest {
    query: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    variables: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    operation_name: Option<String>,
}

/// GraphQL 响应
#[derive(Debug, Deserialize)]
struct GraphQLResponse {
    data: Option<Value>,
    errors: Option<Vec<GraphQLError>>,
}

/// GraphQL 错误
#[derive(Debug, Deserialize)]
struct GraphQLError {
    message: String,
    #[serde(default)]
    locations: Vec<ErrorLocation>,
    #[serde(default)]
    path: Vec<Value>,
}

#[derive(Debug, Deserialize)]
struct ErrorLocation {
    line: u32,
    column: u32,
}

// ============================================================================
// 内省查询
// ============================================================================

/// 内省查询 - 获取类型列表
const INTROSPECTION_TYPES_QUERY: &str = r#"
query IntrospectionQuery {
  __schema {
    types {
      name
      kind
      description
      fields {
        name
        type {
          name
          kind
          ofType {
            name
            kind
          }
        }
      }
    }
  }
}
"#;

/// 内省查询 - 获取单个类型的字段
const INTROSPECTION_TYPE_QUERY: &str = r#"
query TypeQuery($typeName: String!) {
  __type(name: $typeName) {
    name
    kind
    description
    fields {
      name
      description
      type {
        name
        kind
        ofType {
          name
          kind
          ofType {
            name
            kind
          }
        }
      }
    }
  }
}
"#;

// ============================================================================
// GraphQL 连接器实现
// ============================================================================

/// GraphQL 连接器
pub struct GraphQLConnector {
    config: GraphQLConnectorConfig,
    client: Client,
}

impl GraphQLConnector {
    /// 创建新的 GraphQL 连接器
    pub fn new(config: &Value) -> Result<Self, ConnectorError> {
        let config: GraphQLConnectorConfig = serde_json::from_value(config.clone())
            .map_err(|e| ConnectorError::InvalidConfig(format!("配置解析失败: {}", e)))?;

        // 验证配置
        if config.endpoint.is_empty() {
            return Err(ConnectorError::InvalidConfig("endpoint 不能为空".to_string()));
        }

        // 创建 HTTP 客户端
        let client = Client::builder()
            .timeout(Duration::from_secs(config.timeout_seconds))
            .build()
            .map_err(|e| ConnectorError::ConnectionFailed(format!("创建 HTTP 客户端失败: {}", e)))?;

        Ok(Self { config, client })
    }

    /// 构建请求头
    fn build_headers(&self) -> Result<header::HeaderMap, ConnectorError> {
        let mut headers = header::HeaderMap::new();

        // Content-Type
        headers.insert(
            header::CONTENT_TYPE,
            header::HeaderValue::from_static("application/json"),
        );

        // 认证头
        match &self.config.auth {
            GraphQLAuthConfig::None => {}
            GraphQLAuthConfig::Bearer { token } => {
                let value = format!("Bearer {}", token);
                headers.insert(
                    header::AUTHORIZATION,
                    header::HeaderValue::from_str(&value)
                        .map_err(|e| ConnectorError::InvalidConfig(format!("无效的 token: {}", e)))?,
                );
            }
            GraphQLAuthConfig::ApiKey { key, header: header_name } => {
                headers.insert(
                    header::HeaderName::from_bytes(header_name.as_bytes())
                        .map_err(|e| ConnectorError::InvalidConfig(format!("无效的 header 名称: {}", e)))?,
                    header::HeaderValue::from_str(key)
                        .map_err(|e| ConnectorError::InvalidConfig(format!("无效的 API Key: {}", e)))?,
                );
            }
            GraphQLAuthConfig::Basic { username, password } => {
                use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
                let credentials = format!("{}:{}", username, password);
                let encoded = BASE64.encode(credentials.as_bytes());
                let value = format!("Basic {}", encoded);
                headers.insert(
                    header::AUTHORIZATION,
                    header::HeaderValue::from_str(&value)
                        .map_err(|e| ConnectorError::InvalidConfig(format!("无效的认证信息: {}", e)))?,
                );
            }
        }

        // 自定义头
        for (name, value) in &self.config.headers {
            headers.insert(
                header::HeaderName::from_bytes(name.as_bytes())
                    .map_err(|e| ConnectorError::InvalidConfig(format!("无效的 header 名称 {}: {}", name, e)))?,
                header::HeaderValue::from_str(value)
                    .map_err(|e| ConnectorError::InvalidConfig(format!("无效的 header 值 {}: {}", name, e)))?,
            );
        }

        Ok(headers)
    }

    /// 执行 GraphQL 查询
    async fn execute_graphql(
        &self,
        query: &str,
        variables: Option<Value>,
        operation_name: Option<String>,
    ) -> Result<Value, ConnectorError> {
        let headers = self.build_headers()?;

        let request_body = GraphQLRequest {
            query: query.to_string(),
            variables,
            operation_name,
        };

        let response = self
            .client
            .post(&self.config.endpoint)
            .headers(headers)
            .json(&request_body)
            .send()
            .await
            .map_err(|e| {
                if e.is_timeout() {
                    ConnectorError::Timeout
                } else {
                    ConnectorError::ConnectionFailed(format!("请求失败: {}", e))
                }
            })?;

        let status = response.status();
        if !status.is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(ConnectorError::QueryFailed(format!(
                "HTTP {}: {}",
                status, error_text
            )));
        }

        let graphql_response: GraphQLResponse = response
            .json()
            .await
            .map_err(|e| ConnectorError::QueryFailed(format!("解析响应失败: {}", e)))?;

        // 检查 GraphQL 错误
        if let Some(errors) = graphql_response.errors {
            if !errors.is_empty() {
                let error_messages: Vec<String> = errors.iter().map(|e| e.message.clone()).collect();
                return Err(ConnectorError::QueryFailed(format!(
                    "GraphQL 错误: {}",
                    error_messages.join("; ")
                )));
            }
        }

        graphql_response
            .data
            .ok_or_else(|| ConnectorError::QueryFailed("响应中没有数据".to_string()))
    }

    /// 从 GraphQL 类型推断 SQL 类型
    fn graphql_type_to_sql(type_info: &Value) -> String {
        let kind = type_info.get("kind").and_then(|v| v.as_str()).unwrap_or("");
        let name = type_info.get("name").and_then(|v| v.as_str()).unwrap_or("");

        match kind {
            "SCALAR" => match name {
                "Int" => "INTEGER".to_string(),
                "Float" => "DOUBLE".to_string(),
                "String" | "ID" => "VARCHAR".to_string(),
                "Boolean" => "BOOLEAN".to_string(),
                "DateTime" | "Date" => "TIMESTAMP".to_string(),
                _ => "VARCHAR".to_string(),
            },
            "NON_NULL" | "LIST" => {
                if let Some(of_type) = type_info.get("ofType") {
                    Self::graphql_type_to_sql(of_type)
                } else {
                    "VARCHAR".to_string()
                }
            }
            _ => "VARCHAR".to_string(),
        }
    }

    /// 将 GraphQL 数据转换为表格行
    fn data_to_rows(data: &Value, columns: &[ColumnMetadata]) -> Vec<Vec<Value>> {
        let mut rows = Vec::new();

        // 处理数组数据
        if let Some(arr) = data.as_array() {
            for item in arr {
                let row: Vec<Value> = columns
                    .iter()
                    .map(|col| {
                        item.get(&col.name).cloned().unwrap_or(Value::Null)
                    })
                    .collect();
                rows.push(row);
            }
        } else if data.is_object() {
            // 单个对象
            let row: Vec<Value> = columns
                .iter()
                .map(|col| {
                    data.get(&col.name).cloned().unwrap_or(Value::Null)
                })
                .collect();
            rows.push(row);
        }

        rows
    }
}

#[async_trait]
impl Connector for GraphQLConnector {
    async fn test_connection(&self) -> Result<ConnectionInfo, ConnectorError> {
        // 执行简单的内省查询测试连接
        let test_query = r#"
            query {
                __schema {
                    queryType {
                        name
                    }
                }
            }
        "#;

        let data = self.execute_graphql(test_query, None, None).await?;

        let query_type_name = data
            .pointer("/__schema/queryType/name")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        Ok(ConnectionInfo {
            server_version: Some("GraphQL".to_string()),
            database_name: query_type_name,
            charset: Some("UTF-8".to_string()),
        })
    }

    async fn execute_query(
        &self,
        query: &str,
        params: &[Value],
    ) -> Result<QueryResult, ConnectorError> {
        // 将参数转换为 GraphQL 变量
        let variables = if params.is_empty() {
            None
        } else {
            // 假设参数是一个 JSON 对象
            params.first().cloned()
        };

        let data = self.execute_graphql(query, variables, None).await?;

        // 尝试找到数据数组
        let (data_array, columns) = if let Some(obj) = data.as_object() {
            // 获取第一个非空字段作为数据
            if let Some((key, value)) = obj.iter().next() {
                let arr = if value.is_array() {
                    value.clone()
                } else {
                    Value::Array(vec![value.clone()])
                };

                // 从第一个元素推断列
                let cols = if let Some(first) = arr.as_array().and_then(|a| a.first()) {
                    if let Some(obj) = first.as_object() {
                        obj.keys()
                            .map(|k| ColumnMetadata {
                                name: k.clone(),
                                data_type: "VARCHAR".to_string(),
                                nullable: true,
                            })
                            .collect()
                    } else {
                        vec![ColumnMetadata {
                            name: key.clone(),
                            data_type: "VARCHAR".to_string(),
                            nullable: true,
                        }]
                    }
                } else {
                    vec![]
                };

                (arr, cols)
            } else {
                (Value::Array(vec![]), vec![])
            }
        } else {
            (data, vec![])
        };

        let rows = Self::data_to_rows(&data_array, &columns);
        let row_count = rows.len() as u64;

        Ok(QueryResult {
            columns,
            rows,
            row_count,
            affected_rows: None,
        })
    }

    async fn get_schemas(&self) -> Result<Vec<SchemaMetadata>, ConnectorError> {
        // GraphQL 没有 schema 概念，返回默认的 "graphql"
        Ok(vec![SchemaMetadata {
            name: "graphql".to_string(),
            is_system: false,
        }])
    }

    async fn get_tables(&self, _schema: &str) -> Result<Vec<TableMetadata>, ConnectorError> {
        if !self.config.enable_introspection {
            return Ok(vec![]);
        }

        // 使用内省获取所有类型
        let data = self
            .execute_graphql(INTROSPECTION_TYPES_QUERY, None, None)
            .await?;

        let types = data
            .pointer("/__schema/types")
            .and_then(|v| v.as_array())
            .ok_or_else(|| ConnectorError::QueryFailed("无法获取类型列表".to_string()))?;

        let tables: Vec<TableMetadata> = types
            .iter()
            .filter_map(|t| {
                let name = t.get("name")?.as_str()?;
                let kind = t.get("kind")?.as_str()?;

                // 只返回 OBJECT 类型，排除内置类型
                if kind == "OBJECT" && !name.starts_with("__") {
                    Some(TableMetadata {
                        schema: "graphql".to_string(),
                        name: name.to_string(),
                        table_type: "OBJECT".to_string(),
                        row_count: None,
                        comment: t.get("description").and_then(|v| v.as_str()).map(|s| s.to_string()),
                    })
                } else {
                    None
                }
            })
            .collect();

        Ok(tables)
    }

    async fn get_columns(
        &self,
        _schema: &str,
        table: &str,
    ) -> Result<Vec<ColumnDetailMetadata>, ConnectorError> {
        if !self.config.enable_introspection {
            return Ok(vec![]);
        }

        // 使用内省获取类型字段
        let variables = serde_json::json!({
            "typeName": table
        });

        let data = self
            .execute_graphql(INTROSPECTION_TYPE_QUERY, Some(variables), None)
            .await?;

        let fields = data
            .pointer("/__type/fields")
            .and_then(|v| v.as_array())
            .ok_or_else(|| ConnectorError::QueryFailed(format!("类型 {} 不存在或没有字段", table)))?;

        let columns: Vec<ColumnDetailMetadata> = fields
            .iter()
            .enumerate()
            .filter_map(|(i, f)| {
                let name = f.get("name")?.as_str()?;
                let type_info = f.get("type")?;
                let kind = type_info.get("kind")?.as_str()?;

                let (data_type, nullable) = if kind == "NON_NULL" {
                    (Self::graphql_type_to_sql(type_info), false)
                } else {
                    (Self::graphql_type_to_sql(type_info), true)
                };

                Some(ColumnDetailMetadata {
                    name: name.to_string(),
                    ordinal_position: (i + 1) as u32,
                    data_type,
                    character_maximum_length: None,
                    numeric_precision: None,
                    numeric_scale: None,
                    nullable,
                    default_value: None,
                    is_primary_key: name == "id",
                    is_foreign_key: false,
                    comment: f.get("description").and_then(|v| v.as_str()).map(|s| s.to_string()),
                })
            })
            .collect();

        Ok(columns)
    }

    async fn preview_data(
        &self,
        _schema: &str,
        table: &str,
        limit: u32,
    ) -> Result<QueryResult, ConnectorError> {
        // 构建简单的查询
        // 注意：这是一个简化实现，实际 GraphQL 查询需要知道可用的字段
        let query = format!(
            r#"
            query {{
                {} {{
                    id
                }}
            }}
            "#,
            to_camel_case(table)
        );

        // 执行查询
        match self.execute_query(&query, &[]).await {
            Ok(mut result) => {
                // 限制行数
                if result.rows.len() > limit as usize {
                    result.rows.truncate(limit as usize);
                    result.row_count = limit as u64;
                }
                Ok(result)
            }
            Err(_) => {
                // 如果查询失败，返回空结果
                Ok(QueryResult {
                    columns: vec![],
                    rows: vec![],
                    row_count: 0,
                    affected_rows: None,
                })
            }
        }
    }

    fn connector_type(&self) -> &'static str {
        "graphql"
    }
}

/// 将 PascalCase 转换为 camelCase
fn to_camel_case(s: &str) -> String {
    let mut result = String::new();
    let mut chars = s.chars();

    if let Some(first) = chars.next() {
        result.push(first.to_ascii_lowercase());
    }

    for c in chars {
        result.push(c);
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_parsing() {
        let config = serde_json::json!({
            "endpoint": "https://api.example.com/graphql",
            "auth": {
                "type": "bearer",
                "token": "test-token"
            }
        });

        let connector = GraphQLConnector::new(&config);
        assert!(connector.is_ok());
    }

    #[test]
    fn test_invalid_config() {
        let config = serde_json::json!({
            "endpoint": ""
        });

        let connector = GraphQLConnector::new(&config);
        assert!(connector.is_err());
    }

    #[test]
    fn test_to_camel_case() {
        assert_eq!(to_camel_case("User"), "user");
        assert_eq!(to_camel_case("ProductCategory"), "productCategory");
    }
}
