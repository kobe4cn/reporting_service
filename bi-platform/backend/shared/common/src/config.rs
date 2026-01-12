//! 配置管理模块
//!
//! 支持从环境变量、配置文件加载配置，提供类型安全的配置访问。

use config::{Config, ConfigError, Environment, File};
use serde::Deserialize;
use std::env;
use std::sync::OnceLock;

static CONFIG: OnceLock<AppConfig> = OnceLock::new();

/// 应用配置
#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub redis: RedisConfig,
    pub nats: NatsConfig,
    pub jwt: JwtConfig,
    pub telemetry: TelemetryConfig,
    #[serde(default)]
    pub features: FeatureFlags,
}

/// 服务器配置
#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    #[serde(default = "default_workers")]
    pub workers: usize,
    #[serde(default = "default_request_timeout")]
    pub request_timeout_secs: u64,
    #[serde(default = "default_body_limit")]
    pub body_limit_mb: usize,
}

fn default_workers() -> usize {
    num_cpus::get()
}

fn default_request_timeout() -> u64 {
    30
}

fn default_body_limit() -> usize {
    10
}

/// 数据库配置
#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseConfig {
    pub url: String,
    #[serde(default = "default_pool_size")]
    pub max_connections: u32,
    #[serde(default = "default_min_connections")]
    pub min_connections: u32,
    #[serde(default = "default_connect_timeout")]
    pub connect_timeout_secs: u64,
    #[serde(default = "default_idle_timeout")]
    pub idle_timeout_secs: u64,
}

fn default_pool_size() -> u32 {
    10
}

fn default_min_connections() -> u32 {
    2
}

fn default_connect_timeout() -> u64 {
    10
}

fn default_idle_timeout() -> u64 {
    300
}

/// Redis 配置
#[derive(Debug, Clone, Deserialize)]
pub struct RedisConfig {
    pub url: String,
    #[serde(default = "default_redis_pool")]
    pub pool_size: u32,
    #[serde(default)]
    pub cluster_mode: bool,
}

fn default_redis_pool() -> u32 {
    10
}

/// NATS 配置
#[derive(Debug, Clone, Deserialize)]
pub struct NatsConfig {
    pub url: String,
    #[serde(default)]
    pub cluster_urls: Vec<String>,
    #[serde(default)]
    pub credentials_path: Option<String>,
}

/// JWT 配置
#[derive(Debug, Clone, Deserialize)]
pub struct JwtConfig {
    pub secret: String,
    #[serde(default = "default_access_token_expiry")]
    pub access_token_expiry_secs: u64,
    #[serde(default = "default_refresh_token_expiry")]
    pub refresh_token_expiry_secs: u64,
    pub issuer: String,
}

fn default_access_token_expiry() -> u64 {
    3600 // 1 小时
}

fn default_refresh_token_expiry() -> u64 {
    604800 // 7 天
}

/// 遥测配置
#[derive(Debug, Clone, Deserialize)]
pub struct TelemetryConfig {
    #[serde(default = "default_log_level")]
    pub log_level: String,
    #[serde(default)]
    pub log_format: LogFormat,
    #[serde(default)]
    pub otlp_endpoint: Option<String>,
    pub service_name: String,
}

fn default_log_level() -> String {
    "info".to_string()
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogFormat {
    #[default]
    Json,
    Pretty,
    Compact,
}

/// 功能开关
#[derive(Debug, Clone, Default, Deserialize)]
pub struct FeatureFlags {
    #[serde(default)]
    pub nlq_enabled: bool,
    #[serde(default)]
    pub streaming_enabled: bool,
    #[serde(default)]
    pub clickhouse_enabled: bool,
}

impl AppConfig {
    /// 从配置文件和环境变量加载配置
    pub fn load() -> Result<Self, ConfigError> {
        let run_mode = env::var("RUN_MODE").unwrap_or_else(|_| "development".into());
        let config_dir = env::var("CONFIG_DIR").unwrap_or_else(|_| "config".into());

        let s = Config::builder()
            // 加载默认配置
            .add_source(File::with_name(&format!("{}/default", config_dir)).required(false))
            // 加载环境特定配置
            .add_source(File::with_name(&format!("{}/{}", config_dir, run_mode)).required(false))
            // 加载本地覆盖配置（不提交到版本控制）
            .add_source(File::with_name(&format!("{}/local", config_dir)).required(false))
            // 从环境变量加载（前缀 APP_，例如 APP_SERVER__PORT）
            .add_source(
                Environment::with_prefix("APP")
                    .separator("__")
                    .try_parsing(true),
            )
            .build()?;

        s.try_deserialize()
    }

    /// 获取全局配置单例
    pub fn global() -> &'static AppConfig {
        CONFIG.get_or_init(|| Self::load().expect("Failed to load configuration"))
    }

    /// 初始化全局配置
    pub fn init() -> Result<&'static AppConfig, ConfigError> {
        let config = Self::load()?;
        CONFIG
            .set(config)
            .map_err(|_| ConfigError::Message("Configuration already initialized".into()))?;
        Ok(CONFIG.get().unwrap())
    }

    /// 判断是否为开发环境
    pub fn is_development(&self) -> bool {
        env::var("RUN_MODE")
            .map(|m| m == "development")
            .unwrap_or(true)
    }

    /// 判断是否为生产环境
    pub fn is_production(&self) -> bool {
        env::var("RUN_MODE")
            .map(|m| m == "production")
            .unwrap_or(false)
    }
}

// 外部依赖声明（用于 default_workers）
mod num_cpus {
    pub fn get() -> usize {
        std::thread::available_parallelism()
            .map(|p| p.get())
            .unwrap_or(4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_values() {
        assert_eq!(default_workers(), std::thread::available_parallelism().map(|p| p.get()).unwrap_or(4));
        assert_eq!(default_pool_size(), 10);
        assert_eq!(default_access_token_expiry(), 3600);
    }
}
