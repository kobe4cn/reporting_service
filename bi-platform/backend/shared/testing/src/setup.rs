//! 测试环境配置
//!
//! 提供测试环境初始化和清理功能

use std::sync::Once;
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

static INIT: Once = Once::new();

/// 初始化测试环境
///
/// 配置日志、追踪等基础设施
pub fn init_test_env() {
    INIT.call_once(|| {
        // 配置日志
        let filter = EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| EnvFilter::new("info,insightflow=debug"));

        tracing_subscriber::registry()
            .with(filter)
            .with(fmt::layer().with_test_writer())
            .init();
    });
}

/// 测试数据库配置
#[derive(Debug, Clone)]
pub struct TestDbConfig {
    pub url: String,
    pub max_connections: u32,
    pub clean_on_setup: bool,
}

impl Default for TestDbConfig {
    fn default() -> Self {
        Self {
            url: std::env::var("TEST_DATABASE_URL")
                .unwrap_or_else(|_| "postgres://test:test@localhost:5432/insightflow_test".to_string()),
            max_connections: 5,
            clean_on_setup: true,
        }
    }
}

/// 测试 Redis 配置
#[derive(Debug, Clone)]
pub struct TestRedisConfig {
    pub url: String,
    pub clean_on_setup: bool,
}

impl Default for TestRedisConfig {
    fn default() -> Self {
        Self {
            url: std::env::var("TEST_REDIS_URL")
                .unwrap_or_else(|_| "redis://localhost:6379/15".to_string()),
            clean_on_setup: true,
        }
    }
}

/// 测试环境上下文
pub struct TestContext {
    pub db_config: TestDbConfig,
    pub redis_config: TestRedisConfig,
    cleanup_tasks: Vec<Box<dyn FnOnce() + Send>>,
}

impl TestContext {
    pub fn new() -> Self {
        init_test_env();
        Self {
            db_config: TestDbConfig::default(),
            redis_config: TestRedisConfig::default(),
            cleanup_tasks: Vec::new(),
        }
    }

    pub fn with_db_config(mut self, config: TestDbConfig) -> Self {
        self.db_config = config;
        self
    }

    pub fn with_redis_config(mut self, config: TestRedisConfig) -> Self {
        self.redis_config = config;
        self
    }

    /// 注册清理任务
    pub fn register_cleanup<F>(&mut self, task: F)
    where
        F: FnOnce() + Send + 'static,
    {
        self.cleanup_tasks.push(Box::new(task));
    }

    /// 执行清理
    pub fn cleanup(&mut self) {
        let tasks = std::mem::take(&mut self.cleanup_tasks);
        for task in tasks {
            task();
        }
    }
}

impl Default for TestContext {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for TestContext {
    fn drop(&mut self) {
        // 清理任务在 drop 时不会自动执行
        // 需要显式调用 cleanup()
    }
}

/// 测试隔离标记
///
/// 用于确保测试之间的数据隔离
pub struct TestIsolation {
    pub prefix: String,
    pub timestamp: i64,
}

impl TestIsolation {
    pub fn new() -> Self {
        let timestamp = chrono::Utc::now().timestamp_millis();
        Self {
            prefix: format!("test_{}", timestamp),
            timestamp,
        }
    }

    /// 生成隔离的表名
    pub fn table_name(&self, base: &str) -> String {
        format!("{}_{}", self.prefix, base)
    }

    /// 生成隔离的键名
    pub fn key(&self, base: &str) -> String {
        format!("{}:{}", self.prefix, base)
    }

    /// 生成隔离的 topic 名
    pub fn topic(&self, base: &str) -> String {
        format!("{}.{}", self.prefix, base)
    }
}

impl Default for TestIsolation {
    fn default() -> Self {
        Self::new()
    }
}

/// 测试超时配置
pub struct TestTimeouts {
    pub unit_test: std::time::Duration,
    pub integration_test: std::time::Duration,
    pub e2e_test: std::time::Duration,
}

impl Default for TestTimeouts {
    fn default() -> Self {
        Self {
            unit_test: std::time::Duration::from_secs(5),
            integration_test: std::time::Duration::from_secs(30),
            e2e_test: std::time::Duration::from_secs(120),
        }
    }
}

/// 检查是否在 CI 环境中运行
pub fn is_ci() -> bool {
    std::env::var("CI").is_ok() || std::env::var("GITHUB_ACTIONS").is_ok()
}

/// 跳过长时间测试（在 CI 中可能需要）
pub fn skip_slow_test() -> bool {
    std::env::var("SKIP_SLOW_TESTS").is_ok()
}

/// 获取测试资源路径
pub fn test_resource_path(relative: &str) -> std::path::PathBuf {
    let mut path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("test_resources");
    path.push(relative);
    path
}

/// 创建临时目录用于测试
pub fn create_temp_dir() -> tempfile::TempDir {
    tempfile::tempdir().expect("Failed to create temp directory")
}

/// 测试装饰器 trait
pub trait TestDecorator {
    fn setup(&self) {}
    fn teardown(&self) {}
}

/// 基础测试装饰器
pub struct BaseTestDecorator;

impl TestDecorator for BaseTestDecorator {
    fn setup(&self) {
        init_test_env();
    }
}

/// 数据库测试装饰器
pub struct DbTestDecorator {
    pub config: TestDbConfig,
}

impl DbTestDecorator {
    pub fn new() -> Self {
        Self {
            config: TestDbConfig::default(),
        }
    }
}

impl Default for DbTestDecorator {
    fn default() -> Self {
        Self::new()
    }
}

impl TestDecorator for DbTestDecorator {
    fn setup(&self) {
        init_test_env();
        // 实际实现中会清理数据库
        tracing::info!("Setting up database test environment");
    }

    fn teardown(&self) {
        tracing::info!("Cleaning up database test environment");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_init_test_env() {
        init_test_env();
        // 多次调用应该安全
        init_test_env();
    }

    #[test]
    fn test_test_context() {
        let ctx = TestContext::new();
        assert!(!ctx.db_config.url.is_empty());
        assert!(!ctx.redis_config.url.is_empty());
    }

    #[test]
    fn test_isolation() {
        let iso1 = TestIsolation::new();
        let iso2 = TestIsolation::new();

        // 确保不同隔离实例有不同前缀
        assert_ne!(iso1.prefix, iso2.prefix);

        let table = iso1.table_name("users");
        assert!(table.starts_with("test_"));
        assert!(table.ends_with("_users"));
    }

    #[test]
    fn test_temp_dir() {
        let dir = create_temp_dir();
        assert!(dir.path().exists());
        // 超出作用域后自动清理
    }
}
