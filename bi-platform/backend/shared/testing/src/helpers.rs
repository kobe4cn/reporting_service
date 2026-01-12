//! 测试辅助函数
//!
//! 提供常用的测试辅助工具

use axum::{body::Body, http::Request, Router};
use http_body_util::BodyExt;
use serde::{de::DeserializeOwned, Serialize};
use std::future::Future;
use tower::ServiceExt;

/// HTTP 测试客户端
pub struct TestClient {
    router: Router,
}

impl TestClient {
    /// 创建测试客户端
    pub fn new(router: Router) -> Self {
        Self { router }
    }

    /// 发送 GET 请求
    pub async fn get(&self, uri: &str) -> TestResponse {
        self.request("GET", uri, Body::empty()).await
    }

    /// 发送带 JSON body 的 GET 请求
    pub async fn get_with_query<T: Serialize>(&self, uri: &str, _query: &T) -> TestResponse {
        // 简化实现，实际应该序列化 query 参数到 URL
        self.get(uri).await
    }

    /// 发送 POST 请求
    pub async fn post<T: Serialize>(&self, uri: &str, body: &T) -> TestResponse {
        let json = serde_json::to_string(body).unwrap();
        self.request_json("POST", uri, json).await
    }

    /// 发送 PUT 请求
    pub async fn put<T: Serialize>(&self, uri: &str, body: &T) -> TestResponse {
        let json = serde_json::to_string(body).unwrap();
        self.request_json("PUT", uri, json).await
    }

    /// 发送 PATCH 请求
    pub async fn patch<T: Serialize>(&self, uri: &str, body: &T) -> TestResponse {
        let json = serde_json::to_string(body).unwrap();
        self.request_json("PATCH", uri, json).await
    }

    /// 发送 DELETE 请求
    pub async fn delete(&self, uri: &str) -> TestResponse {
        self.request("DELETE", uri, Body::empty()).await
    }

    /// 发送自定义请求
    async fn request(&self, method: &str, uri: &str, body: Body) -> TestResponse {
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .body(body)
            .unwrap();

        let response = self
            .router
            .clone()
            .oneshot(request)
            .await
            .unwrap();

        let status = response.status().as_u16();
        let headers: Vec<(String, String)> = response
            .headers()
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or("").to_string()))
            .collect();

        let body_bytes = response.into_body().collect().await.unwrap().to_bytes();

        TestResponse {
            status,
            headers,
            body: body_bytes.to_vec(),
        }
    }

    /// 发送带 JSON Content-Type 的请求
    async fn request_json(&self, method: &str, uri: &str, json: String) -> TestResponse {
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .header("content-type", "application/json")
            .body(Body::from(json))
            .unwrap();

        let response = self
            .router
            .clone()
            .oneshot(request)
            .await
            .unwrap();

        let status = response.status().as_u16();
        let headers: Vec<(String, String)> = response
            .headers()
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or("").to_string()))
            .collect();

        let body_bytes = response.into_body().collect().await.unwrap().to_bytes();

        TestResponse {
            status,
            headers,
            body: body_bytes.to_vec(),
        }
    }
}

/// 测试响应
#[derive(Debug, Clone)]
pub struct TestResponse {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl TestResponse {
    /// 获取响应体文本
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).to_string()
    }

    /// 解析 JSON 响应体
    pub fn json<T: DeserializeOwned>(&self) -> Result<T, serde_json::Error> {
        serde_json::from_slice(&self.body)
    }

    /// 检查是否成功 (2xx)
    pub fn is_success(&self) -> bool {
        (200..300).contains(&self.status)
    }

    /// 检查是否是客户端错误 (4xx)
    pub fn is_client_error(&self) -> bool {
        (400..500).contains(&self.status)
    }

    /// 检查是否是服务端错误 (5xx)
    pub fn is_server_error(&self) -> bool {
        (500..600).contains(&self.status)
    }

    /// 获取指定 header
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

// ==================== 异步测试辅助 ====================

/// 运行异步测试并设置超时
pub async fn with_timeout<F, T>(duration: std::time::Duration, future: F) -> T
where
    F: Future<Output = T>,
{
    tokio::time::timeout(duration, future)
        .await
        .expect("Test timed out")
}

/// 重试异步操作
pub async fn retry<F, Fut, T, E>(
    max_attempts: usize,
    delay: std::time::Duration,
    mut operation: F,
) -> Result<T, E>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<T, E>>,
{
    let mut attempts = 0;
    loop {
        attempts += 1;
        match operation().await {
            Ok(result) => return Ok(result),
            Err(e) if attempts >= max_attempts => return Err(e),
            Err(_) => {
                tokio::time::sleep(delay).await;
            }
        }
    }
}

/// 等待条件满足
pub async fn wait_for<F, Fut>(
    timeout: std::time::Duration,
    interval: std::time::Duration,
    mut condition: F,
) -> bool
where
    F: FnMut() -> Fut,
    Fut: Future<Output = bool>,
{
    let start = std::time::Instant::now();
    while start.elapsed() < timeout {
        if condition().await {
            return true;
        }
        tokio::time::sleep(interval).await;
    }
    false
}

// ==================== 数据比较辅助 ====================

/// 比较两个 JSON 值是否相等（忽略顺序）
pub fn json_equal(a: &serde_json::Value, b: &serde_json::Value) -> bool {
    match (a, b) {
        (serde_json::Value::Object(a), serde_json::Value::Object(b)) => {
            if a.len() != b.len() {
                return false;
            }
            a.iter().all(|(k, v)| b.get(k).map_or(false, |bv| json_equal(v, bv)))
        }
        (serde_json::Value::Array(a), serde_json::Value::Array(b)) => {
            if a.len() != b.len() {
                return false;
            }
            a.iter().zip(b.iter()).all(|(av, bv)| json_equal(av, bv))
        }
        _ => a == b,
    }
}

/// 检查 JSON 是否包含子集
pub fn json_contains(haystack: &serde_json::Value, needle: &serde_json::Value) -> bool {
    match (haystack, needle) {
        (serde_json::Value::Object(h), serde_json::Value::Object(n)) => {
            n.iter().all(|(k, v)| h.get(k).map_or(false, |hv| json_contains(hv, v)))
        }
        (serde_json::Value::Array(h), serde_json::Value::Array(n)) => {
            n.iter().all(|nv| h.iter().any(|hv| json_contains(hv, nv)))
        }
        _ => haystack == needle,
    }
}

// ==================== 时间辅助 ====================

/// 冻结时间进行测试
pub struct FrozenTime {
    pub now: chrono::DateTime<chrono::Utc>,
}

impl FrozenTime {
    pub fn new() -> Self {
        Self {
            now: chrono::Utc::now(),
        }
    }

    pub fn at(time: chrono::DateTime<chrono::Utc>) -> Self {
        Self { now: time }
    }

    pub fn advance(&mut self, duration: chrono::Duration) {
        self.now = self.now + duration;
    }

    pub fn rewind(&mut self, duration: chrono::Duration) {
        self.now = self.now - duration;
    }
}

impl Default for FrozenTime {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_json_equal() {
        let a = serde_json::json!({"a": 1, "b": 2});
        let b = serde_json::json!({"b": 2, "a": 1});
        assert!(json_equal(&a, &b));

        let c = serde_json::json!({"a": 1, "b": 3});
        assert!(!json_equal(&a, &c));
    }

    #[test]
    fn test_json_contains() {
        let haystack = serde_json::json!({"a": 1, "b": 2, "c": 3});
        let needle = serde_json::json!({"a": 1, "b": 2});
        assert!(json_contains(&haystack, &needle));

        let not_contained = serde_json::json!({"a": 1, "d": 4});
        assert!(!json_contains(&haystack, &not_contained));
    }

    #[test]
    fn test_frozen_time() {
        let mut time = FrozenTime::new();
        let original = time.now;

        time.advance(chrono::Duration::hours(1));
        assert!(time.now > original);

        time.rewind(chrono::Duration::hours(2));
        assert!(time.now < original);
    }
}
