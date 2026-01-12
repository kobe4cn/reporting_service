//! 服务代理模块
//!
//! 实现请求转发到后端微服务的功能。

use axum::{
    body::Body,
    extract::{Path, State},
    http::{header, Request, StatusCode, Uri},
    response::{IntoResponse, Response},
};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tracing::{error, info, warn};

/// 服务配置
#[derive(Debug, Clone, Deserialize)]
pub struct ServiceConfig {
    /// 服务名称
    pub name: String,
    /// 服务地址列表 (负载均衡)
    pub endpoints: Vec<String>,
    /// 超时时间 (秒)
    #[serde(default = "default_timeout")]
    pub timeout_secs: u64,
    /// 重试次数
    #[serde(default = "default_retries")]
    pub retries: u32,
    /// 健康检查路径
    #[serde(default = "default_health_path")]
    pub health_path: String,
}

fn default_timeout() -> u64 {
    30
}

fn default_retries() -> u32 {
    3
}

fn default_health_path() -> String {
    "/health".to_string()
}

/// 服务注册表
#[derive(Clone)]
pub struct ServiceRegistry {
    services: Arc<HashMap<String, ServiceConfig>>,
    client: Client,
}

impl ServiceRegistry {
    /// 从配置创建服务注册表
    pub fn new(services: Vec<ServiceConfig>) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(60))
            .pool_max_idle_per_host(10)
            .build()
            .expect("Failed to create HTTP client");

        let services_map: HashMap<String, ServiceConfig> = services
            .into_iter()
            .map(|s| (s.name.clone(), s))
            .collect();

        Self {
            services: Arc::new(services_map),
            client,
        }
    }

    /// 创建默认的服务注册表 (开发环境)
    pub fn with_defaults() -> Self {
        let base_port = 8081;
        let services = vec![
            ServiceConfig {
                name: "auth".to_string(),
                endpoints: vec![format!("http://localhost:{}", base_port)],
                timeout_secs: 30,
                retries: 3,
                health_path: "/health".to_string(),
            },
            ServiceConfig {
                name: "tenant".to_string(),
                endpoints: vec![format!("http://localhost:{}", base_port + 1)],
                timeout_secs: 30,
                retries: 3,
                health_path: "/health".to_string(),
            },
            ServiceConfig {
                name: "datasource".to_string(),
                endpoints: vec![format!("http://localhost:{}", base_port + 2)],
                timeout_secs: 60,
                retries: 3,
                health_path: "/health".to_string(),
            },
            ServiceConfig {
                name: "modeling".to_string(),
                endpoints: vec![format!("http://localhost:{}", base_port + 3)],
                timeout_secs: 30,
                retries: 3,
                health_path: "/health".to_string(),
            },
            ServiceConfig {
                name: "query".to_string(),
                endpoints: vec![format!("http://localhost:{}", base_port + 4)],
                timeout_secs: 120, // 查询可能需要更长时间
                retries: 2,
                health_path: "/health".to_string(),
            },
            ServiceConfig {
                name: "visualization".to_string(),
                endpoints: vec![format!("http://localhost:{}", base_port + 5)],
                timeout_secs: 30,
                retries: 3,
                health_path: "/health".to_string(),
            },
            ServiceConfig {
                name: "report".to_string(),
                endpoints: vec![format!("http://localhost:{}", base_port + 6)],
                timeout_secs: 60,
                retries: 3,
                health_path: "/health".to_string(),
            },
            ServiceConfig {
                name: "nlq".to_string(),
                endpoints: vec![format!("http://localhost:{}", base_port + 7)],
                timeout_secs: 60, // LLM 调用可能需要较长时间
                retries: 2,
                health_path: "/health".to_string(),
            },
            ServiceConfig {
                name: "analytics".to_string(),
                endpoints: vec![format!("http://localhost:{}", base_port + 8)],
                timeout_secs: 60,
                retries: 3,
                health_path: "/health".to_string(),
            },
            ServiceConfig {
                name: "collaboration".to_string(),
                endpoints: vec![format!("http://localhost:{}", base_port + 9)],
                timeout_secs: 30,
                retries: 3,
                health_path: "/health".to_string(),
            },
            ServiceConfig {
                name: "embedding".to_string(),
                endpoints: vec![format!("http://localhost:{}", base_port + 10)],
                timeout_secs: 30,
                retries: 3,
                health_path: "/health".to_string(),
            },
            ServiceConfig {
                name: "streaming".to_string(),
                endpoints: vec![format!("http://localhost:{}", base_port + 11)],
                timeout_secs: 60,
                retries: 2,
                health_path: "/health".to_string(),
            },
            ServiceConfig {
                name: "quality".to_string(),
                endpoints: vec![format!("http://localhost:{}", base_port + 12)],
                timeout_secs: 60,
                retries: 3,
                health_path: "/health".to_string(),
            },
            ServiceConfig {
                name: "governance".to_string(),
                endpoints: vec![format!("http://localhost:{}", base_port + 13)],
                timeout_secs: 30,
                retries: 3,
                health_path: "/health".to_string(),
            },
            ServiceConfig {
                name: "cache".to_string(),
                endpoints: vec![format!("http://localhost:{}", base_port + 14)],
                timeout_secs: 10,
                retries: 2,
                health_path: "/health".to_string(),
            },
            ServiceConfig {
                name: "performance".to_string(),
                endpoints: vec![format!("http://localhost:{}", base_port + 15)],
                timeout_secs: 30,
                retries: 3,
                health_path: "/health".to_string(),
            },
        ];

        Self::new(services)
    }

    /// 获取服务配置
    pub fn get_service(&self, name: &str) -> Option<&ServiceConfig> {
        self.services.get(name)
    }

    /// 简单轮询选择端点 (可扩展为更复杂的负载均衡策略)
    pub fn select_endpoint<'a>(&self, service: &'a ServiceConfig) -> Option<&'a str> {
        // 简单实现：取第一个端点
        // 生产环境应该实现健康检查 + 负载均衡
        service.endpoints.first().map(|s| s.as_str())
    }

    /// 代理请求到后端服务
    pub async fn proxy_request(
        &self,
        service_name: &str,
        path: &str,
        request: Request<Body>,
    ) -> Result<Response, ProxyError> {
        let service = self
            .get_service(service_name)
            .ok_or(ProxyError::ServiceNotFound(service_name.to_string()))?;

        let endpoint = self
            .select_endpoint(service)
            .ok_or(ProxyError::NoAvailableEndpoint(service_name.to_string()))?;

        let url = format!("{}{}", endpoint, path);
        info!(service = service_name, url = %url, "Proxying request");

        let method = request.method().clone();
        let headers = request.headers().clone();

        // 读取请求体
        let body_bytes = axum::body::to_bytes(request.into_body(), 10 * 1024 * 1024) // 10MB 限制
            .await
            .map_err(|e| ProxyError::RequestError(e.to_string()))?;

        // 构建代理请求
        let mut proxy_request = self
            .client
            .request(method.clone(), &url)
            .timeout(Duration::from_secs(service.timeout_secs));

        // 复制重要的请求头
        for (key, value) in headers.iter() {
            // 跳过 hop-by-hop 头
            if !is_hop_by_hop_header(key.as_str()) {
                proxy_request = proxy_request.header(key.clone(), value.clone());
            }
        }

        // 设置请求体
        if !body_bytes.is_empty() {
            proxy_request = proxy_request.body(body_bytes);
        }

        // 发送请求并重试
        let mut last_error = None;
        for attempt in 0..=service.retries {
            if attempt > 0 {
                warn!(
                    service = service_name,
                    attempt = attempt,
                    "Retrying request"
                );
                tokio::time::sleep(Duration::from_millis(100 * (attempt as u64))).await;
            }

            match proxy_request.try_clone() {
                Some(req) => match req.send().await {
                    Ok(response) => {
                        return convert_response(response).await;
                    }
                    Err(e) => {
                        last_error = Some(e);
                    }
                },
                None => {
                    return Err(ProxyError::RequestError("Failed to clone request".to_string()));
                }
            }
        }

        Err(ProxyError::RequestError(
            last_error
                .map(|e| e.to_string())
                .unwrap_or_else(|| "Unknown error".to_string()),
        ))
    }

    /// 检查服务健康状态
    pub async fn check_service_health(&self, service_name: &str) -> Result<bool, ProxyError> {
        let service = self
            .get_service(service_name)
            .ok_or(ProxyError::ServiceNotFound(service_name.to_string()))?;

        let endpoint = self
            .select_endpoint(service)
            .ok_or(ProxyError::NoAvailableEndpoint(service_name.to_string()))?;

        let url = format!("{}{}", endpoint, service.health_path);

        match self
            .client
            .get(&url)
            .timeout(Duration::from_secs(5))
            .send()
            .await
        {
            Ok(response) => Ok(response.status().is_success()),
            Err(_) => Ok(false),
        }
    }

    /// 获取所有服务的健康状态
    pub async fn get_all_health_status(&self) -> HashMap<String, bool> {
        let mut results = HashMap::new();
        for name in self.services.keys() {
            let healthy = self.check_service_health(name).await.unwrap_or(false);
            results.insert(name.clone(), healthy);
        }
        results
    }
}

/// 代理错误
#[derive(Debug, thiserror::Error)]
pub enum ProxyError {
    #[error("Service not found: {0}")]
    ServiceNotFound(String),
    #[error("No available endpoint for service: {0}")]
    NoAvailableEndpoint(String),
    #[error("Request error: {0}")]
    RequestError(String),
    #[error("Response error: {0}")]
    ResponseError(String),
}

impl IntoResponse for ProxyError {
    fn into_response(self) -> Response {
        let (status, message) = match &self {
            ProxyError::ServiceNotFound(_) => (StatusCode::NOT_FOUND, self.to_string()),
            ProxyError::NoAvailableEndpoint(_) => {
                (StatusCode::SERVICE_UNAVAILABLE, self.to_string())
            }
            ProxyError::RequestError(_) => (StatusCode::BAD_GATEWAY, self.to_string()),
            ProxyError::ResponseError(_) => (StatusCode::INTERNAL_SERVER_ERROR, self.to_string()),
        };

        let body = serde_json::json!({
            "error": message,
            "status": status.as_u16()
        });

        (status, axum::Json(body)).into_response()
    }
}

/// 判断是否为 hop-by-hop 头
fn is_hop_by_hop_header(header: &str) -> bool {
    matches!(
        header.to_lowercase().as_str(),
        "connection"
            | "keep-alive"
            | "proxy-authenticate"
            | "proxy-authorization"
            | "te"
            | "trailers"
            | "transfer-encoding"
            | "upgrade"
            | "host"
    )
}

/// 转换 reqwest 响应为 axum 响应
async fn convert_response(response: reqwest::Response) -> Result<Response, ProxyError> {
    let status = response.status();
    let headers = response.headers().clone();

    let body_bytes = response
        .bytes()
        .await
        .map_err(|e| ProxyError::ResponseError(e.to_string()))?;

    let mut builder = Response::builder().status(status);

    for (key, value) in headers.iter() {
        if !is_hop_by_hop_header(key.as_str()) {
            builder = builder.header(key.clone(), value.clone());
        }
    }

    builder
        .body(Body::from(body_bytes))
        .map_err(|e| ProxyError::ResponseError(e.to_string()))
}

/// 路由映射
pub struct RouteMapper;

impl RouteMapper {
    /// 根据 API 路径前缀确定目标服务
    pub fn map_route(path: &str) -> Option<(&'static str, String)> {
        // 移除 /api/v1 前缀
        let path = path.strip_prefix("/api/v1").unwrap_or(path);

        // 路由映射规则
        let (service, backend_path) = if path.starts_with("/auth") {
            ("auth", path.to_string())
        } else if path.starts_with("/tenants") {
            ("tenant", path.to_string())
        } else if path.starts_with("/datasources") {
            ("datasource", path.to_string())
        } else if path.starts_with("/datasets") || path.starts_with("/models") {
            ("modeling", path.to_string())
        } else if path.starts_with("/query") {
            ("query", path.to_string())
        } else if path.starts_with("/dashboards") || path.starts_with("/widgets") {
            ("visualization", path.to_string())
        } else if path.starts_with("/reports") || path.starts_with("/schedules") {
            ("report", path.to_string())
        } else if path.starts_with("/nlq") {
            ("nlq", path.to_string())
        } else if path.starts_with("/insights") || path.starts_with("/analytics") {
            ("analytics", path.to_string())
        } else if path.starts_with("/collaboration") || path.starts_with("/comments") {
            ("collaboration", path.to_string())
        } else if path.starts_with("/embed") {
            ("embedding", path.to_string())
        } else if path.starts_with("/streams") {
            ("streaming", path.to_string())
        } else if path.starts_with("/quality") {
            ("quality", path.to_string())
        } else if path.starts_with("/governance") || path.starts_with("/lineage") {
            ("governance", path.to_string())
        } else if path.starts_with("/cache") {
            ("cache", path.to_string())
        } else if path.starts_with("/materialized-views") || path.starts_with("/performance") {
            ("performance", path.to_string())
        } else {
            return None;
        };

        Some((service, backend_path))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_route_mapping() {
        assert_eq!(
            RouteMapper::map_route("/api/v1/auth/login"),
            Some(("auth", "/auth/login".to_string()))
        );
        assert_eq!(
            RouteMapper::map_route("/api/v1/datasources"),
            Some(("datasource", "/datasources".to_string()))
        );
        assert_eq!(
            RouteMapper::map_route("/api/v1/nlq/query"),
            Some(("nlq", "/nlq/query".to_string()))
        );
    }

    #[test]
    fn test_hop_by_hop_headers() {
        assert!(is_hop_by_hop_header("Connection"));
        assert!(is_hop_by_hop_header("transfer-encoding"));
        assert!(!is_hop_by_hop_header("Content-Type"));
        assert!(!is_hop_by_hop_header("Authorization"));
    }
}
