//! Mock 服务实现
//!
//! 提供常用服务的 mock 实现用于测试

use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

// ==================== 缓存 Mock ====================

/// Mock 缓存服务
#[derive(Debug, Clone, Default)]
pub struct MockCache {
    data: Arc<RwLock<HashMap<String, Vec<u8>>>>,
}

impl MockCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn get(&self, key: &str) -> Option<Vec<u8>> {
        let data = self.data.read().await;
        data.get(key).cloned()
    }

    pub async fn set(&self, key: &str, value: Vec<u8>, _ttl: Option<u64>) {
        let mut data = self.data.write().await;
        data.insert(key.to_string(), value);
    }

    pub async fn delete(&self, key: &str) {
        let mut data = self.data.write().await;
        data.remove(key);
    }

    pub async fn exists(&self, key: &str) -> bool {
        let data = self.data.read().await;
        data.contains_key(key)
    }

    pub async fn clear(&self) {
        let mut data = self.data.write().await;
        data.clear();
    }

    /// 获取缓存项数量
    pub async fn len(&self) -> usize {
        let data = self.data.read().await;
        data.len()
    }

    pub async fn is_empty(&self) -> bool {
        self.len().await == 0
    }
}

// ==================== 消息队列 Mock ====================

/// Mock 消息队列
#[derive(Debug, Clone, Default)]
pub struct MockMessageQueue {
    messages: Arc<RwLock<HashMap<String, Vec<Vec<u8>>>>>,
}

impl MockMessageQueue {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn publish(&self, topic: &str, message: Vec<u8>) {
        let mut messages = self.messages.write().await;
        messages
            .entry(topic.to_string())
            .or_default()
            .push(message);
    }

    pub async fn subscribe(&self, topic: &str) -> Vec<Vec<u8>> {
        let messages = self.messages.read().await;
        messages.get(topic).cloned().unwrap_or_default()
    }

    pub async fn consume(&self, topic: &str) -> Option<Vec<u8>> {
        let mut messages = self.messages.write().await;
        messages.get_mut(topic)?.pop()
    }

    pub async fn clear(&self, topic: &str) {
        let mut messages = self.messages.write().await;
        messages.remove(topic);
    }

    pub async fn message_count(&self, topic: &str) -> usize {
        let messages = self.messages.read().await;
        messages.get(topic).map(|v| v.len()).unwrap_or(0)
    }
}

// ==================== 存储 Mock ====================

/// Mock 对象存储
#[derive(Debug, Clone, Default)]
pub struct MockObjectStorage {
    objects: Arc<RwLock<HashMap<String, Vec<u8>>>>,
}

impl MockObjectStorage {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn put(&self, key: &str, data: Vec<u8>) -> Result<(), String> {
        let mut objects = self.objects.write().await;
        objects.insert(key.to_string(), data);
        Ok(())
    }

    pub async fn get(&self, key: &str) -> Result<Vec<u8>, String> {
        let objects = self.objects.read().await;
        objects
            .get(key)
            .cloned()
            .ok_or_else(|| format!("Object not found: {}", key))
    }

    pub async fn delete(&self, key: &str) -> Result<(), String> {
        let mut objects = self.objects.write().await;
        objects.remove(key);
        Ok(())
    }

    pub async fn exists(&self, key: &str) -> bool {
        let objects = self.objects.read().await;
        objects.contains_key(key)
    }

    pub async fn list(&self, prefix: &str) -> Vec<String> {
        let objects = self.objects.read().await;
        objects
            .keys()
            .filter(|k| k.starts_with(prefix))
            .cloned()
            .collect()
    }
}

// ==================== HTTP 客户端 Mock ====================

/// Mock HTTP 响应
#[derive(Debug, Clone)]
pub struct MockHttpResponse {
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub body: Vec<u8>,
}

impl MockHttpResponse {
    pub fn ok(body: impl Into<Vec<u8>>) -> Self {
        Self {
            status: 200,
            headers: HashMap::new(),
            body: body.into(),
        }
    }

    pub fn json<T: serde::Serialize>(data: &T) -> Self {
        let body = serde_json::to_vec(data).unwrap_or_default();
        Self {
            status: 200,
            headers: HashMap::from([
                ("content-type".to_string(), "application/json".to_string()),
            ]),
            body,
        }
    }

    pub fn not_found() -> Self {
        Self {
            status: 404,
            headers: HashMap::new(),
            body: b"Not Found".to_vec(),
        }
    }

    pub fn error(status: u16, message: &str) -> Self {
        Self {
            status,
            headers: HashMap::new(),
            body: message.as_bytes().to_vec(),
        }
    }
}

/// Mock HTTP 客户端
#[derive(Debug, Clone, Default)]
pub struct MockHttpClient {
    responses: Arc<RwLock<HashMap<String, MockHttpResponse>>>,
    requests: Arc<RwLock<Vec<(String, String, Vec<u8>)>>>, // (method, url, body)
}

impl MockHttpClient {
    pub fn new() -> Self {
        Self::default()
    }

    /// 注册 mock 响应
    pub async fn mock_response(&self, url: &str, response: MockHttpResponse) {
        let mut responses = self.responses.write().await;
        responses.insert(url.to_string(), response);
    }

    /// 发送请求
    pub async fn request(
        &self,
        method: &str,
        url: &str,
        body: Vec<u8>,
    ) -> Result<MockHttpResponse, String> {
        // 记录请求
        let mut requests = self.requests.write().await;
        requests.push((method.to_string(), url.to_string(), body));
        drop(requests);

        // 返回 mock 响应
        let responses = self.responses.read().await;
        responses
            .get(url)
            .cloned()
            .ok_or_else(|| format!("No mock response for URL: {}", url))
    }

    /// 获取所有请求记录
    pub async fn get_requests(&self) -> Vec<(String, String, Vec<u8>)> {
        let requests = self.requests.read().await;
        requests.clone()
    }

    /// 验证是否调用了指定 URL
    pub async fn was_called(&self, url: &str) -> bool {
        let requests = self.requests.read().await;
        requests.iter().any(|(_, u, _)| u == url)
    }

    /// 清除请求记录
    pub async fn clear_requests(&self) {
        let mut requests = self.requests.write().await;
        requests.clear();
    }
}

// ==================== 数据库 Mock ====================

/// Mock 数据库连接
#[derive(Debug, Clone, Default)]
pub struct MockDatabase {
    tables: Arc<RwLock<HashMap<String, Vec<HashMap<String, serde_json::Value>>>>>,
}

impl MockDatabase {
    pub fn new() -> Self {
        Self::default()
    }

    /// 插入数据
    pub async fn insert(
        &self,
        table: &str,
        row: HashMap<String, serde_json::Value>,
    ) -> Result<(), String> {
        let mut tables = self.tables.write().await;
        tables.entry(table.to_string()).or_default().push(row);
        Ok(())
    }

    /// 查询数据
    pub async fn select(
        &self,
        table: &str,
        predicate: impl Fn(&HashMap<String, serde_json::Value>) -> bool,
    ) -> Vec<HashMap<String, serde_json::Value>> {
        let tables = self.tables.read().await;
        tables
            .get(table)
            .map(|rows| rows.iter().filter(|r| predicate(r)).cloned().collect())
            .unwrap_or_default()
    }

    /// 获取所有数据
    pub async fn select_all(&self, table: &str) -> Vec<HashMap<String, serde_json::Value>> {
        let tables = self.tables.read().await;
        tables.get(table).cloned().unwrap_or_default()
    }

    /// 删除数据
    pub async fn delete(
        &self,
        table: &str,
        predicate: impl Fn(&HashMap<String, serde_json::Value>) -> bool,
    ) -> usize {
        let mut tables = self.tables.write().await;
        if let Some(rows) = tables.get_mut(table) {
            let original_len = rows.len();
            rows.retain(|r| !predicate(r));
            original_len - rows.len()
        } else {
            0
        }
    }

    /// 清空表
    pub async fn truncate(&self, table: &str) {
        let mut tables = self.tables.write().await;
        tables.remove(table);
    }

    /// 获取表行数
    pub async fn count(&self, table: &str) -> usize {
        let tables = self.tables.read().await;
        tables.get(table).map(|v| v.len()).unwrap_or(0)
    }
}

// ==================== 认证 Mock ====================

/// Mock 认证上下文
#[derive(Debug, Clone)]
pub struct MockAuthContext {
    pub user_id: String,
    pub tenant_id: String,
    pub roles: Vec<String>,
    pub permissions: Vec<String>,
}

impl MockAuthContext {
    pub fn user(user_id: &str, tenant_id: &str) -> Self {
        Self {
            user_id: user_id.to_string(),
            tenant_id: tenant_id.to_string(),
            roles: vec!["user".to_string()],
            permissions: vec!["read".to_string()],
        }
    }

    pub fn admin(user_id: &str, tenant_id: &str) -> Self {
        Self {
            user_id: user_id.to_string(),
            tenant_id: tenant_id.to_string(),
            roles: vec!["admin".to_string(), "user".to_string()],
            permissions: vec!["read".to_string(), "write".to_string(), "delete".to_string(), "admin".to_string()],
        }
    }

    pub fn has_role(&self, role: &str) -> bool {
        self.roles.contains(&role.to_string())
    }

    pub fn has_permission(&self, permission: &str) -> bool {
        self.permissions.contains(&permission.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_mock_cache() {
        let cache = MockCache::new();

        cache.set("key1", b"value1".to_vec(), None).await;
        assert!(cache.exists("key1").await);

        let value = cache.get("key1").await.unwrap();
        assert_eq!(value, b"value1");

        cache.delete("key1").await;
        assert!(!cache.exists("key1").await);
    }

    #[tokio::test]
    async fn test_mock_message_queue() {
        let mq = MockMessageQueue::new();

        mq.publish("topic1", b"message1".to_vec()).await;
        mq.publish("topic1", b"message2".to_vec()).await;

        assert_eq!(mq.message_count("topic1").await, 2);

        let msg = mq.consume("topic1").await.unwrap();
        assert_eq!(msg, b"message2");
    }

    #[tokio::test]
    async fn test_mock_http_client() {
        let client = MockHttpClient::new();

        client
            .mock_response("http://api.test/users", MockHttpResponse::json(&vec!["user1", "user2"]))
            .await;

        let response = client
            .request("GET", "http://api.test/users", vec![])
            .await
            .unwrap();

        assert_eq!(response.status, 200);
        assert!(client.was_called("http://api.test/users").await);
    }

    #[tokio::test]
    async fn test_mock_database() {
        let db = MockDatabase::new();

        db.insert(
            "users",
            HashMap::from([
                ("id".to_string(), serde_json::json!(1)),
                ("name".to_string(), serde_json::json!("Alice")),
            ]),
        )
        .await
        .unwrap();

        let users = db.select_all("users").await;
        assert_eq!(users.len(), 1);

        let deleted = db.delete("users", |r| r.get("id") == Some(&serde_json::json!(1))).await;
        assert_eq!(deleted, 1);
    }
}
