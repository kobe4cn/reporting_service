//! InsightFlow API Gateway
//!
//! 提供统一的 API 入口，包括路由、认证、限流、日志等功能。
//!
//! ## 核心功能
//!
//! - **路由转发**: 将请求转发到后端微服务
//! - **认证授权**: JWT 验证和权限检查
//! - **限流控制**: 基于令牌桶的请求限流
//! - **请求日志**: 结构化日志记录
//! - **CORS 支持**: 跨域资源共享配置
//! - **健康检查**: 服务和依赖健康状态监控

use axum::{
    body::Body,
    extract::{Request, State},
    http::{header, Method, StatusCode, Uri},
    middleware,
    response::{IntoResponse, Response},
    routing::{any, get},
    Json, Router,
};
use insightflow_auth_service::{AuthService, SeaOrmUserRepository};
use insightflow_common::{
    config::AppConfig,
    telemetry::{init_telemetry, shutdown_telemetry},
};
use sea_orm::{Database, DatabaseConnection};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use tower::ServiceBuilder;
use tower_http::{
    compression::CompressionLayer,
    cors::{Any, CorsLayer},
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    trace::TraceLayer,
};
use tracing::{error, info, warn};

mod auth;
pub mod dashboard;
pub mod dataset;
pub mod datasource;
mod error;
pub mod etl;
#[path = "middleware/mod.rs"]
mod app_middleware;
pub mod nlq;
mod proxy;
pub mod rbac;
pub mod report;
mod routes;

use app_middleware::{RateLimitConfig, RateLimitState};
use auth::decode_token;
use proxy::{RouteMapper, ServiceRegistry};
use rbac::{RbacService, repository::RbacRepository};

/// 应用状态
#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub service_registry: Arc<ServiceRegistry>,
    pub rate_limiter: Arc<RateLimitState>,
    pub db: Arc<DatabaseConnection>,
    pub auth_service: Arc<RwLock<AuthService>>,
    pub rbac_service: Arc<RbacService>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 加载配置
    dotenvy::dotenv().ok();
    let config = AppConfig::load()?;

    // 初始化遥测
    init_telemetry(&config.telemetry)?;

    info!(
        service = "api-gateway",
        version = env!("CARGO_PKG_VERSION"),
        "Starting InsightFlow API Gateway"
    );

    // 初始化数据库连接
    info!("Connecting to database...");
    let db = Database::connect(&config.database.url).await?;
    let db = Arc::new(db);
    info!("Database connected successfully");

    // 初始化 Redis 连接
    info!("Connecting to Redis...");
    let redis_client = redis::Client::open(config.redis.url.as_str())?;
    let redis_conn = redis_client.get_multiplexed_async_connection().await?;
    info!("Redis connected successfully");

    // 创建认证服务
    let user_repo = Arc::new(SeaOrmUserRepository::new(db.clone()));
    let auth_service = AuthService::new(user_repo, redis_conn);
    let auth_service = Arc::new(RwLock::new(auth_service));

    // 创建服务注册表
    let service_registry = ServiceRegistry::with_defaults();

    // 创建限流状态 (可从配置读取，这里使用默认值)
    let rate_limiter = RateLimitState::new(RateLimitConfig {
        requests_per_minute: 1000,
        burst_size: 100,
    });

    // 创建 RBAC 服务
    let rbac_repository = Arc::new(RbacRepository::new(db.clone()));
    let rbac_service = Arc::new(RbacService::new(rbac_repository));
    info!("RBAC service initialized");

    // 构建应用状态
    let state = AppState {
        config: Arc::new(config.clone()),
        service_registry: Arc::new(service_registry),
        rate_limiter: Arc::new(rate_limiter),
        db,
        auth_service,
        rbac_service,
    };

    // 构建路由
    let app = build_router(state, &config);

    // 启动服务器
    let addr = format!("{}:{}", config.server.host, config.server.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    info!(address = %addr, "Server listening");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    // 清理资源
    shutdown_telemetry();
    info!("Server shutdown complete");

    Ok(())
}

/// 构建路由器
fn build_router(state: AppState, config: &AppConfig) -> Router {
    // CORS 配置
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
            Method::PATCH,
            Method::OPTIONS,
        ])
        .allow_headers(Any)
        .max_age(Duration::from_secs(3600));

    // 请求 ID
    let request_id_layer = ServiceBuilder::new()
        .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
        .layer(PropagateRequestIdLayer::x_request_id());

    // 构建中间件栈
    let middleware_stack = ServiceBuilder::new()
        .layer(request_id_layer)
        .layer(TraceLayer::new_for_http())
        .layer(CompressionLayer::new())
        .layer(cors);

    // 健康检查路由 (不需要代理)
    let health_routes = Router::new()
        .route("/health", get(health_check))
        .route("/ready", get(readiness_check))
        .route("/services/health", get(services_health_check));

    // 公开路由 - 不需要认证
    let public_routes = Router::new()
        .nest("/auth", routes::auth_routes())
        .nest("/embed", routes::embed_routes());  // 嵌入路由有自己的 token 验证

    // 受保护路由 - 需要认证和限流
    let protected_routes = Router::new()
        .nest("/tenants", routes::tenant_routes())
        .nest("/datasources", routes::datasource_routes())
        .nest("/datasets", routes::dataset_routes())
        .nest("/dashboards", routes::dashboard_routes())
        .nest("/reports", routes::report_routes())
        .nest("/nlq", routes::nlq_routes())
        .nest("/insights", routes::insights_routes())
        .nest("/streams", routes::stream_routes())
        .nest("/materialized-views", routes::mv_routes())
        .nest("/quality", routes::quality_routes())
        .nest("/cache", routes::cache_routes())
        .nest("/governance", routes::governance_routes())
        .nest("/collaboration", routes::collaboration_routes())
        .nest("/analytics", routes::analytics_routes())
        .nest("/query", routes::query_routes())
        .nest("/roles", routes::roles_routes())
        .nest("/permissions", routes::permissions_routes())
        .nest("/users", routes::users_routes())
        .nest("/etl", routes::etl_routes())
        .layer(middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            rate_limit_middleware,
        ));

    // API v1 路由
    let api_routes = Router::new()
        .merge(public_routes)
        .merge(protected_routes);

    // 通配代理路由 - 处理未明确定义的路由
    let proxy_route = Router::new()
        .route("/{*path}", any(proxy_handler));

    // 组合所有路由
    Router::new()
        .nest("/api/v1", api_routes)
        .nest("/proxy", proxy_route)
        .merge(health_routes)
        .layer(middleware_stack)
        .with_state(state)
}

/// 认证中间件 - 验证 JWT token 并注入用户信息
async fn auth_middleware(
    State(state): State<AppState>,
    mut request: Request<Body>,
    next: middleware::Next,
) -> Result<Response, StatusCode> {
    // 获取 Authorization header
    let auth_header = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok());

    let token = match auth_header {
        Some(header) if header.starts_with("Bearer ") => &header[7..],
        _ => {
            warn!("Missing or invalid Authorization header");
            return Err(StatusCode::UNAUTHORIZED);
        }
    };

    // 验证 JWT token
    let secret = std::env::var("JWT_SECRET").unwrap_or_else(|_| "secret".to_string());
    let claims = match decode_token(token, &secret) {
        Ok(claims) => claims,
        Err(e) => {
            warn!(error = %e, "Invalid JWT token");
            return Err(StatusCode::UNAUTHORIZED);
        }
    };

    // 验证 token 是否过期
    let now = chrono::Utc::now().timestamp();
    if claims.exp < now {
        warn!(exp = claims.exp, now = now, "Token expired");
        return Err(StatusCode::UNAUTHORIZED);
    }

    // 将用户信息注入请求扩展
    request.extensions_mut().insert(claims.clone());

    // 将 tenant_id 和 user_id 添加到请求头，供后端服务使用
    let headers = request.headers_mut();
    if let Ok(tenant_header) = claims.tenant_id.parse() {
        headers.insert("x-tenant-id", tenant_header);
    }
    if let Ok(user_header) = claims.sub.parse() {
        headers.insert("x-user-id", user_header);
    }
    if let Ok(role_header) = claims.role.parse() {
        headers.insert("x-user-role", role_header);
    }

    Ok(next.run(request).await)
}

/// 限流中间件 - 基于租户的请求限流
async fn rate_limit_middleware(
    State(state): State<AppState>,
    request: Request<Body>,
    next: middleware::Next,
) -> Result<Response, StatusCode> {
    // 从请求头获取租户 ID 作为限流键
    let tenant_id = request
        .headers()
        .get("x-tenant-id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("anonymous");

    // 检查限流
    if !state.rate_limiter.check_limit(tenant_id).await {
        warn!(tenant_id = tenant_id, "Rate limit exceeded");
        return Err(StatusCode::TOO_MANY_REQUESTS);
    }

    Ok(next.run(request).await)
}

/// 代理处理函数
async fn proxy_handler(
    State(state): State<AppState>,
    uri: Uri,
    request: Request<Body>,
) -> impl IntoResponse {
    let path = uri.path();

    match RouteMapper::map_route(path) {
        Some((service, backend_path)) => {
            match state
                .service_registry
                .proxy_request(service, &backend_path, request)
                .await
            {
                Ok(response) => response,
                Err(e) => {
                    error!(service = service, path = path, error = %e, "Proxy request failed");
                    e.into_response()
                }
            }
        }
        None => {
            warn!(path = path, "No route mapping found");
            (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({
                    "error": "Route not found",
                    "path": path
                })),
            )
                .into_response()
        }
    }
}

/// 健康检查端点
async fn health_check() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "healthy",
        "service": "api-gateway",
        "version": env!("CARGO_PKG_VERSION"),
        "timestamp": chrono::Utc::now().to_rfc3339()
    }))
}

/// 就绪检查端点
async fn readiness_check(State(state): State<AppState>) -> impl IntoResponse {
    // 检查核心依赖服务
    let auth_healthy = state
        .service_registry
        .check_service_health("auth")
        .await
        .unwrap_or(false);

    let status = if auth_healthy { "ready" } else { "degraded" };

    Json(serde_json::json!({
        "status": status,
        "checks": {
            "auth_service": if auth_healthy { "ok" } else { "unavailable" }
        },
        "timestamp": chrono::Utc::now().to_rfc3339()
    }))
}

/// 所有服务健康状态检查
async fn services_health_check(State(state): State<AppState>) -> impl IntoResponse {
    let health_status = state.service_registry.get_all_health_status().await;

    let all_healthy = health_status.values().all(|&v| v);
    let status = if all_healthy {
        "healthy"
    } else if health_status.values().any(|&v| v) {
        "degraded"
    } else {
        "unhealthy"
    };

    Json(serde_json::json!({
        "status": status,
        "services": health_status,
        "timestamp": chrono::Utc::now().to_rfc3339()
    }))
}

/// 优雅关闭信号
async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("Failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("Failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => info!("Received Ctrl+C signal"),
        _ = terminate => info!("Received terminate signal"),
    }
}
