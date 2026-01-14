//! REST API 数据源连接器
//!
//! 支持通过 HTTP/HTTPS 调用 REST API 获取数据。
//!
//! ## 特性
//!
//! - 多种认证方式：None、Basic、API Key、Bearer、OAuth2
//! - 灵活的分页策略：Offset、Cursor、Link Header
//! - JSONPath 字段映射
//! - 自动类型推断

use async_trait::async_trait;
use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use reqwest::{header, Client, Method, StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::time::Duration;

use super::{
    ColumnDetailMetadata, ColumnMetadata, ConnectionInfo, Connector, ConnectorError,
    QueryResult, SchemaMetadata, TableMetadata,
};

/// REST 连接器配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RestConnectorConfig {
    /// 基础 URL
    pub base_url: String,
    /// 认证配置
    #[serde(default)]
    pub auth: AuthConfig,
    /// 请求超时（秒）
    #[serde(default = "default_timeout")]
    pub timeout_seconds: u64,
    /// 默认请求头
    #[serde(default)]
    pub default_headers: HashMap<String, String>,
    /// 端点配置列表
    #[serde(default)]
    pub endpoints: Vec<EndpointConfig>,
    /// SSL 验证
    #[serde(default = "default_true")]
    pub verify_ssl: bool,
}

fn default_timeout() -> u64 {
    30
}

fn default_true() -> bool {
    true
}

/// 认证配置
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AuthConfig {
    /// 无认证
    #[default]
    None,
    /// Basic 认证
    Basic {
        username: String,
        password: String,
    },
    /// API Key 认证
    ApiKey {
        key: String,
        /// Header 名称，默认 "X-API-Key"
        #[serde(default = "default_api_key_header")]
        header_name: String,
        /// Key 前缀，如 "Bearer "
        #[serde(default)]
        prefix: Option<String>,
        /// 是否放在查询参数中
        #[serde(default)]
        in_query: bool,
        /// 查询参数名（当 in_query 为 true 时使用）
        #[serde(default)]
        query_param_name: Option<String>,
    },
    /// Bearer Token 认证
    Bearer {
        token: String,
    },
    /// OAuth2 Client Credentials 认证
    OAuth2 {
        client_id: String,
        client_secret: String,
        token_url: String,
        #[serde(default)]
        scope: Option<String>,
    },
}

fn default_api_key_header() -> String {
    "X-API-Key".to_string()
}

/// 端点配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EndpointConfig {
    /// 端点名称（作为虚拟表名）
    pub name: String,
    /// 端点路径
    pub path: String,
    /// HTTP 方法
    #[serde(default = "default_method")]
    pub method: String,
    /// 请求头
    #[serde(default)]
    pub headers: HashMap<String, String>,
    /// 查询参数
    #[serde(default)]
    pub query_params: HashMap<String, String>,
    /// 请求体（POST/PUT 等方法）
    #[serde(default)]
    pub body: Option<Value>,
    /// 响应数据路径（JSONPath）
    #[serde(default)]
    pub data_path: Option<String>,
    /// 字段映射配置
    #[serde(default)]
    pub field_mappings: Vec<FieldMapping>,
    /// 分页配置
    #[serde(default)]
    pub pagination: Option<PaginationConfig>,
}

fn default_method() -> String {
    "GET".to_string()
}

/// 字段映射
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldMapping {
    /// 源字段路径（JSONPath）
    pub source_path: String,
    /// 目标字段名
    pub target_name: String,
    /// 目标类型
    #[serde(default)]
    pub target_type: Option<String>,
}

/// 分页配置
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PaginationConfig {
    /// 无分页
    None,
    /// Offset 分页
    Offset {
        /// Offset 参数名
        #[serde(default = "default_offset_param")]
        offset_param: String,
        /// Limit 参数名
        #[serde(default = "default_limit_param")]
        limit_param: String,
        /// 每页大小
        #[serde(default = "default_page_size")]
        page_size: u32,
        /// 总数路径（JSONPath）
        #[serde(default)]
        total_path: Option<String>,
    },
    /// 页码分页
    Page {
        /// 页码参数名
        #[serde(default = "default_page_param")]
        page_param: String,
        /// 每页大小参数名
        #[serde(default = "default_per_page_param")]
        per_page_param: String,
        /// 每页大小
        #[serde(default = "default_page_size")]
        page_size: u32,
        /// 总页数路径（JSONPath）
        #[serde(default)]
        total_pages_path: Option<String>,
    },
    /// Cursor 分页
    Cursor {
        /// Cursor 参数名
        #[serde(default = "default_cursor_param")]
        cursor_param: String,
        /// 下一页 Cursor 路径（JSONPath）
        next_cursor_path: String,
        /// 每页大小
        #[serde(default = "default_page_size")]
        page_size: u32,
    },
    /// Link Header 分页（RFC 5988）
    LinkHeader,
}

fn default_offset_param() -> String {
    "offset".to_string()
}

fn default_limit_param() -> String {
    "limit".to_string()
}

fn default_page_param() -> String {
    "page".to_string()
}

fn default_per_page_param() -> String {
    "per_page".to_string()
}

fn default_cursor_param() -> String {
    "cursor".to_string()
}

fn default_page_size() -> u32 {
    100
}

/// REST API 连接器
pub struct RestConnector {
    config: RestConnectorConfig,
    client: Client,
    cached_token: tokio::sync::RwLock<Option<CachedToken>>,
}

/// 缓存的 OAuth2 Token
#[derive(Debug, Clone)]
struct CachedToken {
    access_token: String,
    expires_at: std::time::Instant,
}

impl RestConnector {
    /// 创建新的 REST 连接器
    pub fn new(config: &Value) -> Result<Self, ConnectorError> {
        let config: RestConnectorConfig = serde_json::from_value(config.clone())
            .map_err(|e| ConnectorError::InvalidConfig(format!("配置解析失败: {}", e)))?;

        let mut client_builder = Client::builder()
            .timeout(Duration::from_secs(config.timeout_seconds))
            .user_agent("InsightFlow-BI/1.0");

        if !config.verify_ssl {
            client_builder = client_builder
                .danger_accept_invalid_certs(true)
                .danger_accept_invalid_hostnames(true);
        }

        let client = client_builder
            .build()
            .map_err(|e| ConnectorError::ConnectionFailed(format!("创建 HTTP 客户端失败: {}", e)))?;

        Ok(Self {
            config,
            client,
            cached_token: tokio::sync::RwLock::new(None),
        })
    }

    /// 获取认证头
    async fn get_auth_header(&self) -> Result<Option<(String, String)>, ConnectorError> {
        match &self.config.auth {
            AuthConfig::None => Ok(None),
            AuthConfig::Basic { username, password } => {
                let credentials = BASE64.encode(format!("{}:{}", username, password));
                Ok(Some(("Authorization".to_string(), format!("Basic {}", credentials))))
            }
            AuthConfig::ApiKey {
                key,
                header_name,
                prefix,
                in_query: false,
                ..
            } => {
                let value = match prefix {
                    Some(p) => format!("{}{}", p, key),
                    None => key.clone(),
                };
                Ok(Some((header_name.clone(), value)))
            }
            AuthConfig::ApiKey { in_query: true, .. } => {
                // API Key 在查询参数中，不需要头部
                Ok(None)
            }
            AuthConfig::Bearer { token } => {
                Ok(Some(("Authorization".to_string(), format!("Bearer {}", token))))
            }
            AuthConfig::OAuth2 {
                client_id,
                client_secret,
                token_url,
                scope,
            } => {
                // 检查缓存的 token
                {
                    let cached = self.cached_token.read().await;
                    if let Some(ref token) = *cached {
                        if token.expires_at > std::time::Instant::now() {
                            return Ok(Some((
                                "Authorization".to_string(),
                                format!("Bearer {}", token.access_token),
                            )));
                        }
                    }
                }

                // 获取新 token
                let mut form = HashMap::new();
                form.insert("grant_type", "client_credentials");
                form.insert("client_id", client_id.as_str());
                form.insert("client_secret", client_secret.as_str());
                if let Some(s) = scope {
                    form.insert("scope", s.as_str());
                }

                let response = self
                    .client
                    .post(token_url)
                    .form(&form)
                    .send()
                    .await
                    .map_err(|e| ConnectorError::AuthenticationFailed(format!("OAuth2 请求失败: {}", e)))?;

                if !response.status().is_success() {
                    return Err(ConnectorError::AuthenticationFailed(format!(
                        "OAuth2 认证失败: {}",
                        response.status()
                    )));
                }

                let token_response: Value = response
                    .json()
                    .await
                    .map_err(|e| ConnectorError::AuthenticationFailed(format!("解析 token 响应失败: {}", e)))?;

                let access_token = token_response["access_token"]
                    .as_str()
                    .ok_or_else(|| ConnectorError::AuthenticationFailed("响应中没有 access_token".to_string()))?
                    .to_string();

                let expires_in = token_response["expires_in"].as_u64().unwrap_or(3600);
                let expires_at = std::time::Instant::now() + Duration::from_secs(expires_in.saturating_sub(60));

                // 缓存 token
                {
                    let mut cached = self.cached_token.write().await;
                    *cached = Some(CachedToken {
                        access_token: access_token.clone(),
                        expires_at,
                    });
                }

                Ok(Some(("Authorization".to_string(), format!("Bearer {}", access_token))))
            }
        }
    }

    /// 构建请求
    async fn build_request(
        &self,
        endpoint: &EndpointConfig,
        extra_params: &HashMap<String, String>,
    ) -> Result<reqwest::RequestBuilder, ConnectorError> {
        let url = format!("{}{}", self.config.base_url.trim_end_matches('/'), endpoint.path);

        let method = Method::from_bytes(endpoint.method.as_bytes())
            .map_err(|_| ConnectorError::InvalidConfig(format!("无效的 HTTP 方法: {}", endpoint.method)))?;

        let mut request = self.client.request(method, &url);

        // 添加默认头
        for (key, value) in &self.config.default_headers {
            request = request.header(key, value);
        }

        // 添加端点头
        for (key, value) in &endpoint.headers {
            request = request.header(key, value);
        }

        // 添加认证头
        if let Some((key, value)) = self.get_auth_header().await? {
            request = request.header(&key, &value);
        }

        // 构建查询参数
        let mut query_params = endpoint.query_params.clone();
        query_params.extend(extra_params.clone());

        // 如果 API Key 在查询参数中
        if let AuthConfig::ApiKey {
            key,
            in_query: true,
            query_param_name,
            ..
        } = &self.config.auth
        {
            let param_name = query_param_name.clone().unwrap_or_else(|| "api_key".to_string());
            query_params.insert(param_name, key.clone());
        }

        if !query_params.is_empty() {
            request = request.query(&query_params);
        }

        // 添加请求体
        if let Some(ref body) = endpoint.body {
            request = request.json(body);
        }

        Ok(request)
    }

    /// 执行请求并解析响应
    async fn execute_request(
        &self,
        endpoint: &EndpointConfig,
        extra_params: &HashMap<String, String>,
    ) -> Result<Value, ConnectorError> {
        let request = self.build_request(endpoint, extra_params).await?;

        let response = request
            .send()
            .await
            .map_err(|e| ConnectorError::QueryFailed(format!("请求失败: {}", e)))?;

        let status = response.status();

        if status == StatusCode::UNAUTHORIZED || status == StatusCode::FORBIDDEN {
            return Err(ConnectorError::AuthenticationFailed(format!("认证失败: {}", status)));
        }

        if !status.is_success() {
            let error_body = response.text().await.unwrap_or_default();
            return Err(ConnectorError::QueryFailed(format!(
                "请求失败 ({}): {}",
                status, error_body
            )));
        }

        let body: Value = response
            .json()
            .await
            .map_err(|e| ConnectorError::QueryFailed(format!("解析响应失败: {}", e)))?;

        Ok(body)
    }

    /// 从响应中提取数据
    fn extract_data(&self, response: &Value, data_path: &Option<String>) -> Vec<Value> {
        match data_path {
            Some(path) => {
                // 简单的点分隔路径解析
                let mut current = response;
                for part in path.split('.') {
                    if part.is_empty() {
                        continue;
                    }
                    // 处理数组索引
                    if let Some(idx) = part.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                        if let Ok(index) = idx.parse::<usize>() {
                            current = &current[index];
                            continue;
                        }
                    }
                    current = &current[part];
                }

                match current {
                    Value::Array(arr) => arr.clone(),
                    Value::Object(_) => vec![current.clone()],
                    Value::Null => vec![],
                    _ => vec![current.clone()],
                }
            }
            None => {
                // 尝试常见的数据路径
                if let Some(data) = response.get("data") {
                    if let Value::Array(arr) = data {
                        return arr.clone();
                    }
                }
                if let Some(results) = response.get("results") {
                    if let Value::Array(arr) = results {
                        return arr.clone();
                    }
                }
                if let Some(items) = response.get("items") {
                    if let Value::Array(arr) = items {
                        return arr.clone();
                    }
                }
                if let Value::Array(arr) = response {
                    return arr.clone();
                }
                vec![response.clone()]
            }
        }
    }

    /// 从数据推断列元数据
    fn infer_columns(&self, data: &[Value], mappings: &[FieldMapping]) -> Vec<ColumnMetadata> {
        if !mappings.is_empty() {
            // 使用字段映射
            return mappings
                .iter()
                .map(|m| ColumnMetadata {
                    name: m.target_name.clone(),
                    data_type: m.target_type.clone().unwrap_or_else(|| "string".to_string()),
                    nullable: true,
                })
                .collect();
        }

        // 从数据推断
        let mut columns: HashMap<String, String> = HashMap::new();

        for item in data.iter().take(10) {
            if let Value::Object(obj) = item {
                for (key, value) in obj {
                    if !columns.contains_key(key) {
                        let data_type = self.infer_type(value);
                        columns.insert(key.clone(), data_type);
                    }
                }
            }
        }

        let mut result: Vec<_> = columns
            .into_iter()
            .map(|(name, data_type)| ColumnMetadata {
                name,
                data_type,
                nullable: true,
            })
            .collect();

        result.sort_by(|a, b| a.name.cmp(&b.name));
        result
    }

    /// 推断值类型
    fn infer_type(&self, value: &Value) -> String {
        match value {
            Value::Null => "string".to_string(),
            Value::Bool(_) => "boolean".to_string(),
            Value::Number(n) => {
                if n.is_i64() {
                    "integer".to_string()
                } else {
                    "number".to_string()
                }
            }
            Value::String(s) => {
                // 尝试识别日期时间
                if s.parse::<chrono::DateTime<chrono::Utc>>().is_ok() {
                    "datetime".to_string()
                } else if s.parse::<chrono::NaiveDate>().is_ok() {
                    "date".to_string()
                } else {
                    "string".to_string()
                }
            }
            Value::Array(_) => "array".to_string(),
            Value::Object(_) => "object".to_string(),
        }
    }

    /// 将数据转换为行
    fn data_to_rows(&self, data: &[Value], columns: &[ColumnMetadata]) -> Vec<Vec<Value>> {
        data.iter()
            .map(|item| {
                columns
                    .iter()
                    .map(|col| {
                        if let Value::Object(obj) = item {
                            obj.get(&col.name).cloned().unwrap_or(Value::Null)
                        } else {
                            Value::Null
                        }
                    })
                    .collect()
            })
            .collect()
    }

    /// 获取指定端点
    fn get_endpoint(&self, name: &str) -> Option<&EndpointConfig> {
        self.config.endpoints.iter().find(|e| e.name == name)
    }
}

#[async_trait]
impl Connector for RestConnector {
    async fn test_connection(&self) -> Result<ConnectionInfo, ConnectorError> {
        // 使用第一个端点测试连接，或者直接请求 base_url
        let test_endpoint = self.config.endpoints.first().cloned().unwrap_or_else(|| EndpointConfig {
            name: "test".to_string(),
            path: "/".to_string(),
            method: "GET".to_string(),
            headers: HashMap::new(),
            query_params: HashMap::new(),
            body: None,
            data_path: None,
            field_mappings: vec![],
            pagination: None,
        });

        self.execute_request(&test_endpoint, &HashMap::new()).await?;

        Ok(ConnectionInfo {
            server_version: Some("REST API".to_string()),
            database_name: Some(self.config.base_url.clone()),
            charset: Some("UTF-8".to_string()),
        })
    }

    async fn execute_query(&self, sql: &str, _params: &[Value]) -> Result<QueryResult, ConnectorError> {
        // SQL 在 REST 连接器中被解释为端点名称
        let endpoint_name = sql.trim();

        let endpoint = self
            .get_endpoint(endpoint_name)
            .ok_or_else(|| ConnectorError::QueryFailed(format!("未找到端点: {}", endpoint_name)))?
            .clone();

        let response = self.execute_request(&endpoint, &HashMap::new()).await?;
        let data = self.extract_data(&response, &endpoint.data_path);
        let columns = self.infer_columns(&data, &endpoint.field_mappings);
        let rows = self.data_to_rows(&data, &columns);
        let row_count = rows.len() as u64;

        Ok(QueryResult {
            columns,
            rows,
            row_count,
            affected_rows: None,
        })
    }

    async fn get_schemas(&self) -> Result<Vec<SchemaMetadata>, ConnectorError> {
        // REST API 没有 schema 概念，返回一个默认的
        Ok(vec![SchemaMetadata {
            name: "default".to_string(),
            is_system: false,
        }])
    }

    async fn get_tables(&self, _schema: &str) -> Result<Vec<TableMetadata>, ConnectorError> {
        // 将配置的端点作为虚拟表返回
        Ok(self
            .config
            .endpoints
            .iter()
            .map(|e| TableMetadata {
                schema: "default".to_string(),
                name: e.name.clone(),
                table_type: "API_ENDPOINT".to_string(),
                row_count: None,
                comment: Some(format!("{} {}", e.method, e.path)),
            })
            .collect())
    }

    async fn get_columns(&self, _schema: &str, table: &str) -> Result<Vec<ColumnDetailMetadata>, ConnectorError> {
        let endpoint = self
            .get_endpoint(table)
            .ok_or_else(|| ConnectorError::QueryFailed(format!("未找到端点: {}", table)))?
            .clone();

        // 获取一条数据来推断列
        let response = self.execute_request(&endpoint, &HashMap::new()).await?;
        let data = self.extract_data(&response, &endpoint.data_path);
        let columns = self.infer_columns(&data, &endpoint.field_mappings);

        Ok(columns
            .into_iter()
            .enumerate()
            .map(|(i, c)| ColumnDetailMetadata {
                name: c.name,
                ordinal_position: i as u32 + 1,
                data_type: c.data_type,
                character_maximum_length: None,
                numeric_precision: None,
                numeric_scale: None,
                nullable: c.nullable,
                default_value: None,
                is_primary_key: false,
                is_foreign_key: false,
                comment: None,
            })
            .collect())
    }

    async fn preview_data(&self, _schema: &str, table: &str, limit: u32) -> Result<QueryResult, ConnectorError> {
        let endpoint = self
            .get_endpoint(table)
            .ok_or_else(|| ConnectorError::QueryFailed(format!("未找到端点: {}", table)))?
            .clone();

        // 添加 limit 参数（如果有分页配置）
        let mut extra_params = HashMap::new();
        if let Some(ref pagination) = endpoint.pagination {
            match pagination {
                PaginationConfig::Offset { limit_param, .. } => {
                    extra_params.insert(limit_param.clone(), limit.to_string());
                }
                PaginationConfig::Page { per_page_param, .. } => {
                    extra_params.insert(per_page_param.clone(), limit.to_string());
                }
                _ => {}
            }
        }

        let response = self.execute_request(&endpoint, &extra_params).await?;
        let data = self.extract_data(&response, &endpoint.data_path);
        let limited_data: Vec<_> = data.into_iter().take(limit as usize).collect();
        let columns = self.infer_columns(&limited_data, &endpoint.field_mappings);
        let rows = self.data_to_rows(&limited_data, &columns);
        let row_count = rows.len() as u64;

        Ok(QueryResult {
            columns,
            rows,
            row_count,
            affected_rows: None,
        })
    }

    fn connector_type(&self) -> &'static str {
        "rest"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ========================================================================
    // 辅助函数
    // ========================================================================

    fn create_test_connector(config: Value) -> RestConnector {
        RestConnector::new(&config).expect("应该能创建连接器")
    }

    fn create_minimal_config() -> Value {
        serde_json::json!({
            "base_url": "https://api.example.com",
            "endpoints": []
        })
    }

    // ========================================================================
    // 配置解析测试
    // ========================================================================

    mod config_parsing {
        use super::*;

        #[test]
        fn test_basic_config_parsing() {
            let config = serde_json::json!({
                "base_url": "https://api.example.com",
                "auth": {
                    "type": "bearer",
                    "token": "test-token"
                },
                "endpoints": [
                    {
                        "name": "users",
                        "path": "/v1/users",
                        "method": "GET",
                        "data_path": "data.users"
                    }
                ]
            });

            let connector = RestConnector::new(&config);
            assert!(connector.is_ok());
        }

        #[test]
        fn test_minimal_config() {
            let config = create_minimal_config();
            let connector = RestConnector::new(&config);
            assert!(connector.is_ok());
        }

        #[test]
        fn test_config_with_defaults() {
            let config = serde_json::json!({
                "base_url": "https://api.example.com"
            });

            let connector = RestConnector::new(&config).unwrap();
            assert_eq!(connector.config.timeout_seconds, 30);
            assert!(connector.config.verify_ssl);
            assert!(connector.config.endpoints.is_empty());
        }

        #[test]
        fn test_custom_timeout() {
            let config = serde_json::json!({
                "base_url": "https://api.example.com",
                "timeout_seconds": 60
            });

            let connector = RestConnector::new(&config).unwrap();
            assert_eq!(connector.config.timeout_seconds, 60);
        }

        #[test]
        fn test_ssl_verification_disabled() {
            let config = serde_json::json!({
                "base_url": "https://api.example.com",
                "verify_ssl": false
            });

            let connector = RestConnector::new(&config).unwrap();
            assert!(!connector.config.verify_ssl);
        }

        #[test]
        fn test_default_headers() {
            let config = serde_json::json!({
                "base_url": "https://api.example.com",
                "default_headers": {
                    "Content-Type": "application/json",
                    "Accept": "application/json"
                }
            });

            let connector = RestConnector::new(&config).unwrap();
            assert_eq!(connector.config.default_headers.len(), 2);
            assert_eq!(
                connector.config.default_headers.get("Content-Type"),
                Some(&"application/json".to_string())
            );
        }

        #[test]
        fn test_invalid_config_missing_base_url() {
            let config = serde_json::json!({
                "endpoints": []
            });

            let result = RestConnector::new(&config);
            assert!(result.is_err());
        }

        #[test]
        fn test_invalid_config_wrong_type() {
            let config = serde_json::json!({
                "base_url": 12345  // 应该是字符串
            });

            let result = RestConnector::new(&config);
            assert!(result.is_err());
        }
    }

    // ========================================================================
    // 认证配置测试
    // ========================================================================

    mod auth_config {
        use super::*;

        #[test]
        fn test_no_auth() {
            let config = serde_json::json!({
                "base_url": "https://api.example.com",
                "auth": { "type": "none" }
            });

            let connector = RestConnector::new(&config).unwrap();
            match &connector.config.auth {
                AuthConfig::None => (),
                _ => panic!("应该是 None 认证"),
            }
        }

        #[test]
        fn test_basic_auth() {
            let config = serde_json::json!({
                "base_url": "https://api.example.com",
                "auth": {
                    "type": "basic",
                    "username": "user",
                    "password": "pass"
                }
            });

            let connector = RestConnector::new(&config).unwrap();
            match &connector.config.auth {
                AuthConfig::Basic { username, password } => {
                    assert_eq!(username, "user");
                    assert_eq!(password, "pass");
                }
                _ => panic!("应该是 Basic 认证"),
            }
        }

        #[test]
        fn test_bearer_auth() {
            let config = serde_json::json!({
                "base_url": "https://api.example.com",
                "auth": {
                    "type": "bearer",
                    "token": "my-jwt-token"
                }
            });

            let connector = RestConnector::new(&config).unwrap();
            match &connector.config.auth {
                AuthConfig::Bearer { token } => {
                    assert_eq!(token, "my-jwt-token");
                }
                _ => panic!("应该是 Bearer 认证"),
            }
        }

        #[test]
        fn test_api_key_in_header() {
            let config = serde_json::json!({
                "base_url": "https://api.example.com",
                "auth": {
                    "type": "api_key",
                    "key": "my-api-key",
                    "header_name": "X-API-Key"
                }
            });

            let connector = RestConnector::new(&config).unwrap();
            match &connector.config.auth {
                AuthConfig::ApiKey {
                    key,
                    header_name,
                    in_query,
                    ..
                } => {
                    assert_eq!(key, "my-api-key");
                    assert_eq!(header_name, "X-API-Key");
                    assert!(!in_query);
                }
                _ => panic!("应该是 ApiKey 认证"),
            }
        }

        #[test]
        fn test_api_key_in_query() {
            let config = serde_json::json!({
                "base_url": "https://api.example.com",
                "auth": {
                    "type": "api_key",
                    "key": "my-api-key",
                    "in_query": true,
                    "query_param_name": "apikey"
                }
            });

            let connector = RestConnector::new(&config).unwrap();
            match &connector.config.auth {
                AuthConfig::ApiKey {
                    key,
                    in_query,
                    query_param_name,
                    ..
                } => {
                    assert_eq!(key, "my-api-key");
                    assert!(in_query);
                    assert_eq!(query_param_name, &Some("apikey".to_string()));
                }
                _ => panic!("应该是 ApiKey 认证"),
            }
        }

        #[test]
        fn test_api_key_with_prefix() {
            let config = serde_json::json!({
                "base_url": "https://api.example.com",
                "auth": {
                    "type": "api_key",
                    "key": "my-api-key",
                    "header_name": "Authorization",
                    "prefix": "ApiKey "
                }
            });

            let connector = RestConnector::new(&config).unwrap();
            match &connector.config.auth {
                AuthConfig::ApiKey { prefix, .. } => {
                    assert_eq!(prefix, &Some("ApiKey ".to_string()));
                }
                _ => panic!("应该是 ApiKey 认证"),
            }
        }

        #[test]
        fn test_oauth2_auth() {
            // serde rename_all="snake_case" 将 OAuth2 转换为 o_auth2
            let config = serde_json::json!({
                "base_url": "https://api.example.com",
                "auth": {
                    "type": "o_auth2",
                    "client_id": "my-client-id",
                    "client_secret": "my-client-secret",
                    "token_url": "https://auth.example.com/oauth/token",
                    "scope": "read write"
                }
            });

            let connector = RestConnector::new(&config).unwrap();
            match &connector.config.auth {
                AuthConfig::OAuth2 {
                    client_id,
                    client_secret,
                    token_url,
                    scope,
                } => {
                    assert_eq!(client_id, "my-client-id");
                    assert_eq!(client_secret, "my-client-secret");
                    assert_eq!(token_url, "https://auth.example.com/oauth/token");
                    assert_eq!(scope, &Some("read write".to_string()));
                }
                _ => panic!("应该是 OAuth2 认证"),
            }
        }

        #[test]
        fn test_oauth2_without_scope() {
            // serde rename_all="snake_case" 将 OAuth2 转换为 o_auth2
            let config = serde_json::json!({
                "base_url": "https://api.example.com",
                "auth": {
                    "type": "o_auth2",
                    "client_id": "client",
                    "client_secret": "secret",
                    "token_url": "https://auth.example.com/token"
                }
            });

            let connector = RestConnector::new(&config).unwrap();
            match &connector.config.auth {
                AuthConfig::OAuth2 { scope, .. } => {
                    assert!(scope.is_none());
                }
                _ => panic!("应该是 OAuth2 认证"),
            }
        }

        #[test]
        fn test_default_api_key_header() {
            let config = serde_json::json!({
                "base_url": "https://api.example.com",
                "auth": {
                    "type": "api_key",
                    "key": "my-key"
                }
            });

            let connector = RestConnector::new(&config).unwrap();
            match &connector.config.auth {
                AuthConfig::ApiKey { header_name, .. } => {
                    assert_eq!(header_name, "X-API-Key");
                }
                _ => panic!("应该是 ApiKey 认证"),
            }
        }
    }

    // ========================================================================
    // 分页配置测试
    // ========================================================================

    mod pagination_config {
        use super::*;

        #[test]
        fn test_no_pagination() {
            let config = serde_json::json!({
                "base_url": "https://api.example.com",
                "endpoints": [{
                    "name": "users",
                    "path": "/users",
                    "pagination": { "type": "none" }
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let endpoint = &connector.config.endpoints[0];
            match &endpoint.pagination {
                Some(PaginationConfig::None) => (),
                _ => panic!("应该是无分页"),
            }
        }

        #[test]
        fn test_offset_pagination() {
            let config = serde_json::json!({
                "base_url": "https://api.example.com",
                "endpoints": [{
                    "name": "users",
                    "path": "/users",
                    "pagination": {
                        "type": "offset",
                        "offset_param": "skip",
                        "limit_param": "take",
                        "page_size": 50,
                        "total_path": "meta.total"
                    }
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let endpoint = &connector.config.endpoints[0];
            match &endpoint.pagination {
                Some(PaginationConfig::Offset {
                    offset_param,
                    limit_param,
                    page_size,
                    total_path,
                }) => {
                    assert_eq!(offset_param, "skip");
                    assert_eq!(limit_param, "take");
                    assert_eq!(*page_size, 50);
                    assert_eq!(total_path, &Some("meta.total".to_string()));
                }
                _ => panic!("应该是 Offset 分页"),
            }
        }

        #[test]
        fn test_offset_pagination_defaults() {
            let config = serde_json::json!({
                "base_url": "https://api.example.com",
                "endpoints": [{
                    "name": "users",
                    "path": "/users",
                    "pagination": { "type": "offset" }
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let endpoint = &connector.config.endpoints[0];
            match &endpoint.pagination {
                Some(PaginationConfig::Offset {
                    offset_param,
                    limit_param,
                    page_size,
                    ..
                }) => {
                    assert_eq!(offset_param, "offset");
                    assert_eq!(limit_param, "limit");
                    assert_eq!(*page_size, 100);
                }
                _ => panic!("应该是 Offset 分页"),
            }
        }

        #[test]
        fn test_page_pagination() {
            let config = serde_json::json!({
                "base_url": "https://api.example.com",
                "endpoints": [{
                    "name": "users",
                    "path": "/users",
                    "pagination": {
                        "type": "page",
                        "page_param": "p",
                        "per_page_param": "size",
                        "page_size": 25,
                        "total_pages_path": "pagination.total_pages"
                    }
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let endpoint = &connector.config.endpoints[0];
            match &endpoint.pagination {
                Some(PaginationConfig::Page {
                    page_param,
                    per_page_param,
                    page_size,
                    total_pages_path,
                }) => {
                    assert_eq!(page_param, "p");
                    assert_eq!(per_page_param, "size");
                    assert_eq!(*page_size, 25);
                    assert_eq!(total_pages_path, &Some("pagination.total_pages".to_string()));
                }
                _ => panic!("应该是 Page 分页"),
            }
        }

        #[test]
        fn test_page_pagination_defaults() {
            let config = serde_json::json!({
                "base_url": "https://api.example.com",
                "endpoints": [{
                    "name": "users",
                    "path": "/users",
                    "pagination": { "type": "page" }
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let endpoint = &connector.config.endpoints[0];
            match &endpoint.pagination {
                Some(PaginationConfig::Page {
                    page_param,
                    per_page_param,
                    page_size,
                    ..
                }) => {
                    assert_eq!(page_param, "page");
                    assert_eq!(per_page_param, "per_page");
                    assert_eq!(*page_size, 100);
                }
                _ => panic!("应该是 Page 分页"),
            }
        }

        #[test]
        fn test_cursor_pagination() {
            let config = serde_json::json!({
                "base_url": "https://api.example.com",
                "endpoints": [{
                    "name": "users",
                    "path": "/users",
                    "pagination": {
                        "type": "cursor",
                        "cursor_param": "after",
                        "next_cursor_path": "paging.cursors.after",
                        "page_size": 50
                    }
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let endpoint = &connector.config.endpoints[0];
            match &endpoint.pagination {
                Some(PaginationConfig::Cursor {
                    cursor_param,
                    next_cursor_path,
                    page_size,
                }) => {
                    assert_eq!(cursor_param, "after");
                    assert_eq!(next_cursor_path, "paging.cursors.after");
                    assert_eq!(*page_size, 50);
                }
                _ => panic!("应该是 Cursor 分页"),
            }
        }

        #[test]
        fn test_link_header_pagination() {
            let config = serde_json::json!({
                "base_url": "https://api.github.com",
                "endpoints": [{
                    "name": "repos",
                    "path": "/repos",
                    "pagination": { "type": "link_header" }
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let endpoint = &connector.config.endpoints[0];
            match &endpoint.pagination {
                Some(PaginationConfig::LinkHeader) => (),
                _ => panic!("应该是 Link Header 分页"),
            }
        }
    }

    // ========================================================================
    // 端点配置测试
    // ========================================================================

    mod endpoint_config {
        use super::*;

        #[test]
        fn test_basic_endpoint() {
            let config = serde_json::json!({
                "base_url": "https://api.example.com",
                "endpoints": [{
                    "name": "users",
                    "path": "/v1/users"
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let endpoint = &connector.config.endpoints[0];
            assert_eq!(endpoint.name, "users");
            assert_eq!(endpoint.path, "/v1/users");
            assert_eq!(endpoint.method, "GET"); // 默认值
        }

        #[test]
        fn test_post_endpoint() {
            let config = serde_json::json!({
                "base_url": "https://api.example.com",
                "endpoints": [{
                    "name": "create_user",
                    "path": "/v1/users",
                    "method": "POST",
                    "body": { "role": "user" }
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let endpoint = &connector.config.endpoints[0];
            assert_eq!(endpoint.method, "POST");
            assert!(endpoint.body.is_some());
        }

        #[test]
        fn test_endpoint_with_headers() {
            let config = serde_json::json!({
                "base_url": "https://api.example.com",
                "endpoints": [{
                    "name": "users",
                    "path": "/users",
                    "headers": {
                        "X-Custom-Header": "custom-value"
                    }
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let endpoint = &connector.config.endpoints[0];
            assert_eq!(
                endpoint.headers.get("X-Custom-Header"),
                Some(&"custom-value".to_string())
            );
        }

        #[test]
        fn test_endpoint_with_query_params() {
            let config = serde_json::json!({
                "base_url": "https://api.example.com",
                "endpoints": [{
                    "name": "active_users",
                    "path": "/users",
                    "query_params": {
                        "status": "active",
                        "sort": "created_at"
                    }
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let endpoint = &connector.config.endpoints[0];
            assert_eq!(endpoint.query_params.get("status"), Some(&"active".to_string()));
            assert_eq!(endpoint.query_params.get("sort"), Some(&"created_at".to_string()));
        }

        #[test]
        fn test_endpoint_with_data_path() {
            let config = serde_json::json!({
                "base_url": "https://api.example.com",
                "endpoints": [{
                    "name": "users",
                    "path": "/users",
                    "data_path": "response.data.users"
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let endpoint = &connector.config.endpoints[0];
            assert_eq!(endpoint.data_path, Some("response.data.users".to_string()));
        }

        #[test]
        fn test_multiple_endpoints() {
            let config = serde_json::json!({
                "base_url": "https://api.example.com",
                "endpoints": [
                    { "name": "users", "path": "/users" },
                    { "name": "orders", "path": "/orders" },
                    { "name": "products", "path": "/products" }
                ]
            });

            let connector = RestConnector::new(&config).unwrap();
            assert_eq!(connector.config.endpoints.len(), 3);
            assert_eq!(connector.config.endpoints[0].name, "users");
            assert_eq!(connector.config.endpoints[1].name, "orders");
            assert_eq!(connector.config.endpoints[2].name, "products");
        }
    }

    // ========================================================================
    // 字段映射测试
    // ========================================================================

    mod field_mapping {
        use super::*;

        #[test]
        fn test_field_mappings() {
            let config = serde_json::json!({
                "base_url": "https://api.example.com",
                "endpoints": [{
                    "name": "users",
                    "path": "/users",
                    "field_mappings": [
                        { "source_path": "id", "target_name": "user_id", "target_type": "string" },
                        { "source_path": "email_address", "target_name": "email", "target_type": "string" },
                        { "source_path": "created_at", "target_name": "creation_date", "target_type": "datetime" }
                    ]
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let endpoint = &connector.config.endpoints[0];
            assert_eq!(endpoint.field_mappings.len(), 3);

            let mapping = &endpoint.field_mappings[0];
            assert_eq!(mapping.source_path, "id");
            assert_eq!(mapping.target_name, "user_id");
            assert_eq!(mapping.target_type, Some("string".to_string()));
        }

        #[test]
        fn test_field_mapping_without_type() {
            let config = serde_json::json!({
                "base_url": "https://api.example.com",
                "endpoints": [{
                    "name": "users",
                    "path": "/users",
                    "field_mappings": [
                        { "source_path": "name", "target_name": "full_name" }
                    ]
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let mapping = &connector.config.endpoints[0].field_mappings[0];
            assert!(mapping.target_type.is_none());
        }
    }

    // ========================================================================
    // 类型推断测试
    // ========================================================================

    mod type_inference {
        use super::*;

        #[test]
        fn test_infer_boolean_type() {
            let connector = create_test_connector(create_minimal_config());
            assert_eq!(connector.infer_type(&Value::Bool(true)), "boolean");
            assert_eq!(connector.infer_type(&Value::Bool(false)), "boolean");
        }

        #[test]
        fn test_infer_integer_type() {
            let connector = create_test_connector(create_minimal_config());
            assert_eq!(connector.infer_type(&Value::Number(42.into())), "integer");
            assert_eq!(connector.infer_type(&Value::Number((-100).into())), "integer");
            assert_eq!(connector.infer_type(&Value::Number(0.into())), "integer");
        }

        #[test]
        fn test_infer_number_type() {
            let connector = create_test_connector(create_minimal_config());
            assert_eq!(
                connector.infer_type(&Value::Number(serde_json::Number::from_f64(3.14).unwrap())),
                "number"
            );
            assert_eq!(
                connector.infer_type(&Value::Number(serde_json::Number::from_f64(-0.5).unwrap())),
                "number"
            );
        }

        #[test]
        fn test_infer_string_type() {
            let connector = create_test_connector(create_minimal_config());
            assert_eq!(connector.infer_type(&Value::String("hello".to_string())), "string");
            assert_eq!(connector.infer_type(&Value::String("".to_string())), "string");
        }

        #[test]
        fn test_infer_datetime_type() {
            let connector = create_test_connector(create_minimal_config());
            assert_eq!(
                connector.infer_type(&Value::String("2024-01-15T10:30:00Z".to_string())),
                "datetime"
            );
            assert_eq!(
                connector.infer_type(&Value::String("2024-01-15T10:30:00+08:00".to_string())),
                "datetime"
            );
        }

        #[test]
        fn test_infer_date_type() {
            let connector = create_test_connector(create_minimal_config());
            assert_eq!(
                connector.infer_type(&Value::String("2024-01-15".to_string())),
                "date"
            );
        }

        #[test]
        fn test_infer_array_type() {
            let connector = create_test_connector(create_minimal_config());
            assert_eq!(
                connector.infer_type(&Value::Array(vec![Value::Number(1.into())])),
                "array"
            );
        }

        #[test]
        fn test_infer_object_type() {
            let connector = create_test_connector(create_minimal_config());
            let obj = serde_json::json!({"key": "value"});
            assert_eq!(connector.infer_type(&obj), "object");
        }

        #[test]
        fn test_infer_null_type() {
            let connector = create_test_connector(create_minimal_config());
            assert_eq!(connector.infer_type(&Value::Null), "string");
        }
    }

    // ========================================================================
    // 数据提取测试
    // ========================================================================

    mod data_extraction {
        use super::*;

        #[test]
        fn test_extract_data_with_path() {
            let connector = create_test_connector(create_minimal_config());
            let response = serde_json::json!({
                "data": {
                    "users": [
                        {"id": 1, "name": "Alice"},
                        {"id": 2, "name": "Bob"}
                    ]
                }
            });

            let data = connector.extract_data(&response, &Some("data.users".to_string()));
            assert_eq!(data.len(), 2);
            assert_eq!(data[0]["id"], 1);
            assert_eq!(data[1]["name"], "Bob");
        }

        #[test]
        fn test_extract_data_auto_detect_data_key() {
            let connector = create_test_connector(create_minimal_config());
            let response = serde_json::json!({
                "data": [
                    {"id": 1},
                    {"id": 2}
                ]
            });

            let data = connector.extract_data(&response, &None);
            assert_eq!(data.len(), 2);
        }

        #[test]
        fn test_extract_data_auto_detect_results_key() {
            let connector = create_test_connector(create_minimal_config());
            let response = serde_json::json!({
                "results": [
                    {"id": 1},
                    {"id": 2}
                ]
            });

            let data = connector.extract_data(&response, &None);
            assert_eq!(data.len(), 2);
        }

        #[test]
        fn test_extract_data_auto_detect_items_key() {
            let connector = create_test_connector(create_minimal_config());
            let response = serde_json::json!({
                "items": [
                    {"id": 1}
                ]
            });

            let data = connector.extract_data(&response, &None);
            assert_eq!(data.len(), 1);
        }

        #[test]
        fn test_extract_data_root_array() {
            let connector = create_test_connector(create_minimal_config());
            let response = serde_json::json!([
                {"id": 1},
                {"id": 2},
                {"id": 3}
            ]);

            let data = connector.extract_data(&response, &None);
            assert_eq!(data.len(), 3);
        }

        #[test]
        fn test_extract_data_single_object() {
            let connector = create_test_connector(create_minimal_config());
            let response = serde_json::json!({
                "user": {"id": 1, "name": "Alice"}
            });

            let data = connector.extract_data(&response, &Some("user".to_string()));
            assert_eq!(data.len(), 1);
            assert_eq!(data[0]["id"], 1);
        }

        #[test]
        fn test_extract_data_empty_path() {
            let connector = create_test_connector(create_minimal_config());
            let response = serde_json::json!({
                "id": 1,
                "name": "Test"
            });

            let data = connector.extract_data(&response, &None);
            assert_eq!(data.len(), 1);
        }

        #[test]
        fn test_extract_data_nested_path() {
            let connector = create_test_connector(create_minimal_config());
            let response = serde_json::json!({
                "response": {
                    "body": {
                        "data": {
                            "list": [{"id": 1}]
                        }
                    }
                }
            });

            let data = connector.extract_data(&response, &Some("response.body.data.list".to_string()));
            assert_eq!(data.len(), 1);
        }

        #[test]
        fn test_extract_data_null_path() {
            let connector = create_test_connector(create_minimal_config());
            let response = serde_json::json!({
                "data": null
            });

            let data = connector.extract_data(&response, &Some("data".to_string()));
            assert!(data.is_empty());
        }
    }

    // ========================================================================
    // 列推断测试
    // ========================================================================

    mod column_inference {
        use super::*;

        #[test]
        fn test_infer_columns_from_data() {
            let connector = create_test_connector(create_minimal_config());
            let data = vec![
                serde_json::json!({"id": 1, "name": "Alice", "active": true}),
                serde_json::json!({"id": 2, "name": "Bob", "active": false}),
            ];

            let columns = connector.infer_columns(&data, &[]);
            assert_eq!(columns.len(), 3);

            // 列按名称排序
            let names: Vec<_> = columns.iter().map(|c| c.name.as_str()).collect();
            assert!(names.contains(&"id"));
            assert!(names.contains(&"name"));
            assert!(names.contains(&"active"));
        }

        #[test]
        fn test_infer_columns_with_mappings() {
            let connector = create_test_connector(create_minimal_config());
            let data = vec![serde_json::json!({"id": 1, "name": "Alice"})];
            let mappings = vec![
                FieldMapping {
                    source_path: "id".to_string(),
                    target_name: "user_id".to_string(),
                    target_type: Some("string".to_string()),
                },
                FieldMapping {
                    source_path: "name".to_string(),
                    target_name: "full_name".to_string(),
                    target_type: Some("string".to_string()),
                },
            ];

            let columns = connector.infer_columns(&data, &mappings);
            assert_eq!(columns.len(), 2);
            assert_eq!(columns[0].name, "user_id");
            assert_eq!(columns[1].name, "full_name");
        }

        #[test]
        fn test_infer_columns_empty_data() {
            let connector = create_test_connector(create_minimal_config());
            let columns = connector.infer_columns(&[], &[]);
            assert!(columns.is_empty());
        }

        #[test]
        fn test_infer_columns_nullable() {
            let connector = create_test_connector(create_minimal_config());
            let data = vec![serde_json::json!({"id": 1})];
            let columns = connector.infer_columns(&data, &[]);
            assert!(columns[0].nullable);
        }
    }

    // ========================================================================
    // 数据转换测试
    // ========================================================================

    mod data_conversion {
        use super::*;

        #[test]
        fn test_data_to_rows() {
            let connector = create_test_connector(create_minimal_config());
            let data = vec![
                serde_json::json!({"id": 1, "name": "Alice"}),
                serde_json::json!({"id": 2, "name": "Bob"}),
            ];
            let columns = vec![
                ColumnMetadata {
                    name: "id".to_string(),
                    data_type: "integer".to_string(),
                    nullable: true,
                },
                ColumnMetadata {
                    name: "name".to_string(),
                    data_type: "string".to_string(),
                    nullable: true,
                },
            ];

            let rows = connector.data_to_rows(&data, &columns);
            assert_eq!(rows.len(), 2);
            assert_eq!(rows[0].len(), 2);
            assert_eq!(rows[0][0], Value::Number(1.into()));
            assert_eq!(rows[0][1], Value::String("Alice".to_string()));
        }

        #[test]
        fn test_data_to_rows_missing_field() {
            let connector = create_test_connector(create_minimal_config());
            let data = vec![serde_json::json!({"id": 1})]; // 缺少 name 字段
            let columns = vec![
                ColumnMetadata {
                    name: "id".to_string(),
                    data_type: "integer".to_string(),
                    nullable: true,
                },
                ColumnMetadata {
                    name: "name".to_string(),
                    data_type: "string".to_string(),
                    nullable: true,
                },
            ];

            let rows = connector.data_to_rows(&data, &columns);
            assert_eq!(rows[0][1], Value::Null);
        }

        #[test]
        fn test_data_to_rows_empty_data() {
            let connector = create_test_connector(create_minimal_config());
            let columns = vec![ColumnMetadata {
                name: "id".to_string(),
                data_type: "integer".to_string(),
                nullable: true,
            }];

            let rows = connector.data_to_rows(&[], &columns);
            assert!(rows.is_empty());
        }
    }

    // ========================================================================
    // 端点查找测试
    // ========================================================================

    mod endpoint_lookup {
        use super::*;

        #[test]
        fn test_get_endpoint_found() {
            let config = serde_json::json!({
                "base_url": "https://api.example.com",
                "endpoints": [
                    { "name": "users", "path": "/users" },
                    { "name": "orders", "path": "/orders" }
                ]
            });

            let connector = RestConnector::new(&config).unwrap();
            let endpoint = connector.get_endpoint("users");
            assert!(endpoint.is_some());
            assert_eq!(endpoint.unwrap().path, "/users");
        }

        #[test]
        fn test_get_endpoint_not_found() {
            let config = serde_json::json!({
                "base_url": "https://api.example.com",
                "endpoints": [
                    { "name": "users", "path": "/users" }
                ]
            });

            let connector = RestConnector::new(&config).unwrap();
            let endpoint = connector.get_endpoint("products");
            assert!(endpoint.is_none());
        }
    }

    // ========================================================================
    // 连接器类型测试
    // ========================================================================

    #[test]
    fn test_connector_type() {
        let connector = create_test_connector(create_minimal_config());
        assert_eq!(connector.connector_type(), "rest");
    }

    // ========================================================================
    // 集成测试（使用 wiremock 模拟 HTTP 服务器）
    // ========================================================================

    mod integration_tests {
        use super::*;
        use wiremock::{MockServer, Mock, ResponseTemplate};
        use wiremock::matchers::{method, path, query_param, header};

        // --------------------------------------------------------------------
        // 基础连接测试
        // --------------------------------------------------------------------

        #[tokio::test]
        async fn test_connection_success() {
            let mock_server = MockServer::start().await;

            Mock::given(method("GET"))
                .and(path("/health"))
                .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                    "status": "ok"
                })))
                .mount(&mock_server)
                .await;

            let config = serde_json::json!({
                "base_url": mock_server.uri(),
                "endpoints": [{
                    "name": "health",
                    "path": "/health"
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let result = connector.test_connection().await;

            assert!(result.is_ok());
            let info = result.unwrap();
            assert_eq!(info.server_version, Some("REST API".to_string()));
        }

        #[tokio::test]
        async fn test_connection_server_error() {
            let mock_server = MockServer::start().await;

            Mock::given(method("GET"))
                .and(path("/"))
                .respond_with(ResponseTemplate::new(500).set_body_string("Internal Server Error"))
                .mount(&mock_server)
                .await;

            let config = serde_json::json!({
                "base_url": mock_server.uri(),
                "endpoints": []
            });

            let connector = RestConnector::new(&config).unwrap();
            let result = connector.test_connection().await;

            assert!(result.is_err());
        }

        // --------------------------------------------------------------------
        // 认证集成测试
        // --------------------------------------------------------------------

        #[tokio::test]
        async fn test_basic_auth_header() {
            let mock_server = MockServer::start().await;

            // 验证 Basic Auth header 格式正确
            Mock::given(method("GET"))
                .and(path("/users"))
                .and(header("Authorization", "Basic dXNlcjpwYXNz")) // base64("user:pass")
                .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                    "data": [{"id": 1, "name": "Test"}]
                })))
                .mount(&mock_server)
                .await;

            let config = serde_json::json!({
                "base_url": mock_server.uri(),
                "auth": {
                    "type": "basic",
                    "username": "user",
                    "password": "pass"
                },
                "endpoints": [{
                    "name": "users",
                    "path": "/users"
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let result = connector.execute_query("users", &[]).await;

            assert!(result.is_ok());
        }

        #[tokio::test]
        async fn test_bearer_auth_header() {
            let mock_server = MockServer::start().await;

            Mock::given(method("GET"))
                .and(path("/users"))
                .and(header("Authorization", "Bearer my-jwt-token"))
                .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                    "data": [{"id": 1}]
                })))
                .mount(&mock_server)
                .await;

            let config = serde_json::json!({
                "base_url": mock_server.uri(),
                "auth": {
                    "type": "bearer",
                    "token": "my-jwt-token"
                },
                "endpoints": [{
                    "name": "users",
                    "path": "/users"
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let result = connector.execute_query("users", &[]).await;

            assert!(result.is_ok());
        }

        #[tokio::test]
        async fn test_api_key_in_header() {
            let mock_server = MockServer::start().await;

            Mock::given(method("GET"))
                .and(path("/users"))
                .and(header("X-API-Key", "secret-key"))
                .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                    "data": []
                })))
                .mount(&mock_server)
                .await;

            let config = serde_json::json!({
                "base_url": mock_server.uri(),
                "auth": {
                    "type": "api_key",
                    "key": "secret-key",
                    "header_name": "X-API-Key"
                },
                "endpoints": [{
                    "name": "users",
                    "path": "/users"
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let result = connector.execute_query("users", &[]).await;

            assert!(result.is_ok());
        }

        #[tokio::test]
        async fn test_api_key_in_query() {
            let mock_server = MockServer::start().await;

            Mock::given(method("GET"))
                .and(path("/users"))
                .and(query_param("api_key", "secret-key"))
                .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                    "data": []
                })))
                .mount(&mock_server)
                .await;

            let config = serde_json::json!({
                "base_url": mock_server.uri(),
                "auth": {
                    "type": "api_key",
                    "key": "secret-key",
                    "in_query": true,
                    "query_param_name": "api_key"
                },
                "endpoints": [{
                    "name": "users",
                    "path": "/users"
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let result = connector.execute_query("users", &[]).await;

            assert!(result.is_ok());
        }

        #[tokio::test]
        async fn test_api_key_with_prefix() {
            let mock_server = MockServer::start().await;

            Mock::given(method("GET"))
                .and(path("/users"))
                .and(header("Authorization", "ApiKey my-key"))
                .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                    "data": []
                })))
                .mount(&mock_server)
                .await;

            let config = serde_json::json!({
                "base_url": mock_server.uri(),
                "auth": {
                    "type": "api_key",
                    "key": "my-key",
                    "header_name": "Authorization",
                    "prefix": "ApiKey "
                },
                "endpoints": [{
                    "name": "users",
                    "path": "/users"
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let result = connector.execute_query("users", &[]).await;

            assert!(result.is_ok());
        }

        #[tokio::test]
        async fn test_auth_failure_401() {
            let mock_server = MockServer::start().await;

            Mock::given(method("GET"))
                .and(path("/users"))
                .respond_with(ResponseTemplate::new(401).set_body_string("Unauthorized"))
                .mount(&mock_server)
                .await;

            let config = serde_json::json!({
                "base_url": mock_server.uri(),
                "auth": {
                    "type": "bearer",
                    "token": "invalid-token"
                },
                "endpoints": [{
                    "name": "users",
                    "path": "/users"
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let result = connector.execute_query("users", &[]).await;

            assert!(result.is_err());
            match result.unwrap_err() {
                ConnectorError::AuthenticationFailed(_) => (),
                e => panic!("应该是认证失败错误，而不是: {:?}", e),
            }
        }

        // --------------------------------------------------------------------
        // 查询执行测试
        // --------------------------------------------------------------------

        #[tokio::test]
        async fn test_execute_query_returns_data() {
            let mock_server = MockServer::start().await;

            Mock::given(method("GET"))
                .and(path("/users"))
                .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                    "data": [
                        {"id": 1, "name": "Alice", "email": "alice@example.com"},
                        {"id": 2, "name": "Bob", "email": "bob@example.com"},
                        {"id": 3, "name": "Charlie", "email": "charlie@example.com"}
                    ]
                })))
                .mount(&mock_server)
                .await;

            let config = serde_json::json!({
                "base_url": mock_server.uri(),
                "endpoints": [{
                    "name": "users",
                    "path": "/users"
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let result = connector.execute_query("users", &[]).await.unwrap();

            assert_eq!(result.row_count, 3);
            assert!(result.columns.iter().any(|c| c.name == "id"));
            assert!(result.columns.iter().any(|c| c.name == "name"));
            assert!(result.columns.iter().any(|c| c.name == "email"));
        }

        #[tokio::test]
        async fn test_execute_query_with_data_path() {
            let mock_server = MockServer::start().await;

            Mock::given(method("GET"))
                .and(path("/api/v1/users"))
                .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                    "response": {
                        "data": {
                            "users": [
                                {"id": 1, "name": "Test User"}
                            ]
                        }
                    }
                })))
                .mount(&mock_server)
                .await;

            let config = serde_json::json!({
                "base_url": mock_server.uri(),
                "endpoints": [{
                    "name": "users",
                    "path": "/api/v1/users",
                    "data_path": "response.data.users"
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let result = connector.execute_query("users", &[]).await.unwrap();

            assert_eq!(result.row_count, 1);
        }

        #[tokio::test]
        async fn test_execute_query_root_array() {
            let mock_server = MockServer::start().await;

            Mock::given(method("GET"))
                .and(path("/items"))
                .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([
                    {"id": 1, "value": 100},
                    {"id": 2, "value": 200}
                ])))
                .mount(&mock_server)
                .await;

            let config = serde_json::json!({
                "base_url": mock_server.uri(),
                "endpoints": [{
                    "name": "items",
                    "path": "/items"
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let result = connector.execute_query("items", &[]).await.unwrap();

            assert_eq!(result.row_count, 2);
        }

        #[tokio::test]
        async fn test_execute_query_endpoint_not_found() {
            let config = serde_json::json!({
                "base_url": "https://api.example.com",
                "endpoints": [{
                    "name": "users",
                    "path": "/users"
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let result = connector.execute_query("products", &[]).await;

            assert!(result.is_err());
        }

        // --------------------------------------------------------------------
        // 元数据测试
        // --------------------------------------------------------------------

        #[tokio::test]
        async fn test_get_schemas() {
            let config = serde_json::json!({
                "base_url": "https://api.example.com",
                "endpoints": []
            });

            let connector = RestConnector::new(&config).unwrap();
            let schemas = connector.get_schemas().await.unwrap();

            assert_eq!(schemas.len(), 1);
            assert_eq!(schemas[0].name, "default");
            assert!(!schemas[0].is_system);
        }

        #[tokio::test]
        async fn test_get_tables() {
            let config = serde_json::json!({
                "base_url": "https://api.example.com",
                "endpoints": [
                    {"name": "users", "path": "/users", "method": "GET"},
                    {"name": "orders", "path": "/orders", "method": "GET"},
                    {"name": "products", "path": "/products", "method": "POST"}
                ]
            });

            let connector = RestConnector::new(&config).unwrap();
            let tables = connector.get_tables("default").await.unwrap();

            assert_eq!(tables.len(), 3);
            assert_eq!(tables[0].name, "users");
            assert_eq!(tables[0].table_type, "API_ENDPOINT");
            assert_eq!(tables[0].comment, Some("GET /users".to_string()));
            assert_eq!(tables[2].comment, Some("POST /products".to_string()));
        }

        #[tokio::test]
        async fn test_get_columns() {
            let mock_server = MockServer::start().await;

            Mock::given(method("GET"))
                .and(path("/users"))
                .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                    "data": [
                        {"id": 1, "name": "Alice", "active": true, "score": 95.5}
                    ]
                })))
                .mount(&mock_server)
                .await;

            let config = serde_json::json!({
                "base_url": mock_server.uri(),
                "endpoints": [{
                    "name": "users",
                    "path": "/users"
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let columns = connector.get_columns("default", "users").await.unwrap();

            assert_eq!(columns.len(), 4);

            let id_col = columns.iter().find(|c| c.name == "id").unwrap();
            assert_eq!(id_col.data_type, "integer");

            let name_col = columns.iter().find(|c| c.name == "name").unwrap();
            assert_eq!(name_col.data_type, "string");

            let active_col = columns.iter().find(|c| c.name == "active").unwrap();
            assert_eq!(active_col.data_type, "boolean");

            let score_col = columns.iter().find(|c| c.name == "score").unwrap();
            assert_eq!(score_col.data_type, "number");
        }

        // --------------------------------------------------------------------
        // 数据预览测试
        // --------------------------------------------------------------------

        #[tokio::test]
        async fn test_preview_data() {
            let mock_server = MockServer::start().await;

            Mock::given(method("GET"))
                .and(path("/users"))
                .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                    "data": [
                        {"id": 1, "name": "User 1"},
                        {"id": 2, "name": "User 2"},
                        {"id": 3, "name": "User 3"},
                        {"id": 4, "name": "User 4"},
                        {"id": 5, "name": "User 5"}
                    ]
                })))
                .mount(&mock_server)
                .await;

            let config = serde_json::json!({
                "base_url": mock_server.uri(),
                "endpoints": [{
                    "name": "users",
                    "path": "/users"
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let result = connector.preview_data("default", "users", 3).await.unwrap();

            // 应该只返回前3条
            assert_eq!(result.row_count, 3);
        }

        #[tokio::test]
        async fn test_preview_data_with_pagination_param() {
            let mock_server = MockServer::start().await;

            Mock::given(method("GET"))
                .and(path("/users"))
                .and(query_param("limit", "5"))
                .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                    "data": [
                        {"id": 1},
                        {"id": 2},
                        {"id": 3},
                        {"id": 4},
                        {"id": 5}
                    ]
                })))
                .mount(&mock_server)
                .await;

            let config = serde_json::json!({
                "base_url": mock_server.uri(),
                "endpoints": [{
                    "name": "users",
                    "path": "/users",
                    "pagination": {
                        "type": "offset",
                        "limit_param": "limit"
                    }
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let result = connector.preview_data("default", "users", 5).await.unwrap();

            assert_eq!(result.row_count, 5);
        }

        // --------------------------------------------------------------------
        // 请求头测试
        // --------------------------------------------------------------------

        #[tokio::test]
        async fn test_default_headers() {
            let mock_server = MockServer::start().await;

            Mock::given(method("GET"))
                .and(path("/users"))
                .and(header("Content-Type", "application/json"))
                .and(header("Accept", "application/json"))
                .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                    "data": []
                })))
                .mount(&mock_server)
                .await;

            let config = serde_json::json!({
                "base_url": mock_server.uri(),
                "default_headers": {
                    "Content-Type": "application/json",
                    "Accept": "application/json"
                },
                "endpoints": [{
                    "name": "users",
                    "path": "/users"
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let result = connector.execute_query("users", &[]).await;

            assert!(result.is_ok());
        }

        #[tokio::test]
        async fn test_endpoint_headers() {
            let mock_server = MockServer::start().await;

            Mock::given(method("GET"))
                .and(path("/users"))
                .and(header("X-Custom-Header", "custom-value"))
                .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                    "data": []
                })))
                .mount(&mock_server)
                .await;

            let config = serde_json::json!({
                "base_url": mock_server.uri(),
                "endpoints": [{
                    "name": "users",
                    "path": "/users",
                    "headers": {
                        "X-Custom-Header": "custom-value"
                    }
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let result = connector.execute_query("users", &[]).await;

            assert!(result.is_ok());
        }

        // --------------------------------------------------------------------
        // 查询参数测试
        // --------------------------------------------------------------------

        #[tokio::test]
        async fn test_endpoint_query_params() {
            let mock_server = MockServer::start().await;

            Mock::given(method("GET"))
                .and(path("/users"))
                .and(query_param("status", "active"))
                .and(query_param("sort", "name"))
                .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                    "data": []
                })))
                .mount(&mock_server)
                .await;

            let config = serde_json::json!({
                "base_url": mock_server.uri(),
                "endpoints": [{
                    "name": "users",
                    "path": "/users",
                    "query_params": {
                        "status": "active",
                        "sort": "name"
                    }
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let result = connector.execute_query("users", &[]).await;

            assert!(result.is_ok());
        }

        // --------------------------------------------------------------------
        // HTTP 方法测试
        // --------------------------------------------------------------------

        #[tokio::test]
        async fn test_post_method() {
            let mock_server = MockServer::start().await;

            Mock::given(method("POST"))
                .and(path("/search"))
                .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                    "results": [{"id": 1}]
                })))
                .mount(&mock_server)
                .await;

            let config = serde_json::json!({
                "base_url": mock_server.uri(),
                "endpoints": [{
                    "name": "search",
                    "path": "/search",
                    "method": "POST",
                    "body": {"query": "test"}
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let result = connector.execute_query("search", &[]).await;

            assert!(result.is_ok());
        }

        // --------------------------------------------------------------------
        // 字段映射测试
        // --------------------------------------------------------------------

        #[tokio::test]
        async fn test_field_mappings_in_query() {
            let mock_server = MockServer::start().await;

            Mock::given(method("GET"))
                .and(path("/users"))
                .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                    "data": [
                        {"user_id": 1, "full_name": "Alice Smith"}
                    ]
                })))
                .mount(&mock_server)
                .await;

            let config = serde_json::json!({
                "base_url": mock_server.uri(),
                "endpoints": [{
                    "name": "users",
                    "path": "/users",
                    "field_mappings": [
                        {"source_path": "user_id", "target_name": "id", "target_type": "integer"},
                        {"source_path": "full_name", "target_name": "name", "target_type": "string"}
                    ]
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let result = connector.execute_query("users", &[]).await.unwrap();

            assert_eq!(result.columns.len(), 2);
            assert_eq!(result.columns[0].name, "id");
            assert_eq!(result.columns[1].name, "name");
        }

        // --------------------------------------------------------------------
        // 类型推断测试
        // --------------------------------------------------------------------

        #[tokio::test]
        async fn test_type_inference_in_response() {
            let mock_server = MockServer::start().await;

            Mock::given(method("GET"))
                .and(path("/items"))
                .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                    "data": [
                        {
                            "id": 1,
                            "name": "Test",
                            "active": true,
                            "price": 19.99,
                            "created_at": "2024-01-15T10:30:00Z",
                            "date_only": "2024-01-15",
                            "tags": ["a", "b"],
                            "metadata": {"key": "value"}
                        }
                    ]
                })))
                .mount(&mock_server)
                .await;

            let config = serde_json::json!({
                "base_url": mock_server.uri(),
                "endpoints": [{
                    "name": "items",
                    "path": "/items"
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let columns = connector.get_columns("default", "items").await.unwrap();

            let type_map: std::collections::HashMap<_, _> = columns
                .iter()
                .map(|c| (c.name.as_str(), c.data_type.as_str()))
                .collect();

            assert_eq!(type_map.get("id"), Some(&"integer"));
            assert_eq!(type_map.get("name"), Some(&"string"));
            assert_eq!(type_map.get("active"), Some(&"boolean"));
            assert_eq!(type_map.get("price"), Some(&"number"));
            assert_eq!(type_map.get("created_at"), Some(&"datetime"));
            assert_eq!(type_map.get("date_only"), Some(&"date"));
            assert_eq!(type_map.get("tags"), Some(&"array"));
            assert_eq!(type_map.get("metadata"), Some(&"object"));
        }

        // --------------------------------------------------------------------
        // 错误处理测试
        // --------------------------------------------------------------------

        #[tokio::test]
        async fn test_handle_404_error() {
            let mock_server = MockServer::start().await;

            Mock::given(method("GET"))
                .and(path("/users"))
                .respond_with(ResponseTemplate::new(404).set_body_string("Not Found"))
                .mount(&mock_server)
                .await;

            let config = serde_json::json!({
                "base_url": mock_server.uri(),
                "endpoints": [{
                    "name": "users",
                    "path": "/users"
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let result = connector.execute_query("users", &[]).await;

            assert!(result.is_err());
        }

        #[tokio::test]
        async fn test_handle_empty_response() {
            let mock_server = MockServer::start().await;

            Mock::given(method("GET"))
                .and(path("/users"))
                .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                    "data": []
                })))
                .mount(&mock_server)
                .await;

            let config = serde_json::json!({
                "base_url": mock_server.uri(),
                "endpoints": [{
                    "name": "users",
                    "path": "/users"
                }]
            });

            let connector = RestConnector::new(&config).unwrap();
            let result = connector.execute_query("users", &[]).await.unwrap();

            assert_eq!(result.row_count, 0);
            assert!(result.rows.is_empty());
        }
    }
}
