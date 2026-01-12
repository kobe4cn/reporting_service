//! # Governance Service Configuration
//!
//! 配置管理，支持环境变量和默认值。

use serde::Deserialize;
use std::env;

/// Governance 服务配置
#[derive(Debug, Clone, Deserialize)]
pub struct GovernanceConfig {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub redis: RedisConfig,
    pub nats: NatsConfig,
    pub catalog: CatalogConfig,
    pub lineage: LineageConfig,
    pub policy: PolicyConfig,
    pub audit: AuditConfig,
    pub compliance: ComplianceConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub workers: usize,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseConfig {
    pub url: String,
    pub max_connections: u32,
    pub min_connections: u32,
    pub connect_timeout_secs: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RedisConfig {
    pub url: String,
    pub pool_size: u32,
    pub default_ttl_secs: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NatsConfig {
    pub url: String,
    pub audit_subject: String,
    pub lineage_subject: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CatalogConfig {
    /// 资产搜索结果最大数量
    pub max_search_results: usize,
    /// 分类规则置信度阈值
    pub classification_confidence_threshold: f64,
    /// 是否启用自动分类
    pub auto_classification_enabled: bool,
    /// 术语表缓存 TTL（秒）
    pub glossary_cache_ttl_secs: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LineageConfig {
    /// 血缘追踪最大深度
    pub max_depth: i32,
    /// 影响分析最大节点数
    pub max_impact_nodes: usize,
    /// 血缘图缓存 TTL（秒）
    pub graph_cache_ttl_secs: u64,
    /// 是否启用自动血缘发现
    pub auto_discovery_enabled: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PolicyConfig {
    /// 策略缓存 TTL（秒）
    pub cache_ttl_secs: u64,
    /// 策略评估超时（毫秒）
    pub evaluation_timeout_ms: u64,
    /// 最大策略条件数
    pub max_conditions_per_policy: usize,
    /// 是否启用策略模拟模式
    pub simulation_mode: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AuditConfig {
    /// 审计日志保留天数
    pub retention_days: i32,
    /// 批量写入大小
    pub batch_size: usize,
    /// 批量写入间隔（毫秒）
    pub batch_interval_ms: u64,
    /// 是否记录敏感字段访问
    pub log_sensitive_access: bool,
    /// 异常检测阈值
    pub anomaly_threshold: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ComplianceConfig {
    /// 评估报告保留天数
    pub assessment_retention_days: i32,
    /// 自动评估周期（天）
    pub auto_assessment_interval_days: i32,
    /// 发现项默认截止天数
    pub default_finding_due_days: i32,
    /// 是否启用实时合规检查
    pub realtime_check_enabled: bool,
}

impl GovernanceConfig {
    /// 从环境变量加载配置
    pub fn from_env() -> Self {
        Self {
            server: ServerConfig {
                host: env::var("SERVER_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
                port: env::var("SERVER_PORT")
                    .ok()
                    .and_then(|p| p.parse().ok())
                    .unwrap_or(8090),
                workers: env::var("SERVER_WORKERS")
                    .ok()
                    .and_then(|w| w.parse().ok())
                    .unwrap_or(4),
            },
            database: DatabaseConfig {
                url: env::var("DATABASE_URL")
                    .unwrap_or_else(|_| "postgres://localhost/governance".to_string()),
                max_connections: env::var("DATABASE_MAX_CONNECTIONS")
                    .ok()
                    .and_then(|c| c.parse().ok())
                    .unwrap_or(20),
                min_connections: env::var("DATABASE_MIN_CONNECTIONS")
                    .ok()
                    .and_then(|c| c.parse().ok())
                    .unwrap_or(5),
                connect_timeout_secs: env::var("DATABASE_CONNECT_TIMEOUT")
                    .ok()
                    .and_then(|t| t.parse().ok())
                    .unwrap_or(30),
            },
            redis: RedisConfig {
                url: env::var("REDIS_URL").unwrap_or_else(|_| "redis://localhost:6379".to_string()),
                pool_size: env::var("REDIS_POOL_SIZE")
                    .ok()
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(10),
                default_ttl_secs: env::var("REDIS_DEFAULT_TTL")
                    .ok()
                    .and_then(|t| t.parse().ok())
                    .unwrap_or(3600),
            },
            nats: NatsConfig {
                url: env::var("NATS_URL").unwrap_or_else(|_| "nats://localhost:4222".to_string()),
                audit_subject: env::var("NATS_AUDIT_SUBJECT")
                    .unwrap_or_else(|_| "governance.audit".to_string()),
                lineage_subject: env::var("NATS_LINEAGE_SUBJECT")
                    .unwrap_or_else(|_| "governance.lineage".to_string()),
            },
            catalog: CatalogConfig {
                max_search_results: env::var("CATALOG_MAX_SEARCH_RESULTS")
                    .ok()
                    .and_then(|r| r.parse().ok())
                    .unwrap_or(1000),
                classification_confidence_threshold: env::var("CATALOG_CLASSIFICATION_THRESHOLD")
                    .ok()
                    .and_then(|t| t.parse().ok())
                    .unwrap_or(0.8),
                auto_classification_enabled: env::var("CATALOG_AUTO_CLASSIFICATION")
                    .map(|v| v == "true")
                    .unwrap_or(true),
                glossary_cache_ttl_secs: env::var("CATALOG_GLOSSARY_CACHE_TTL")
                    .ok()
                    .and_then(|t| t.parse().ok())
                    .unwrap_or(1800),
            },
            lineage: LineageConfig {
                max_depth: env::var("LINEAGE_MAX_DEPTH")
                    .ok()
                    .and_then(|d| d.parse().ok())
                    .unwrap_or(10),
                max_impact_nodes: env::var("LINEAGE_MAX_IMPACT_NODES")
                    .ok()
                    .and_then(|n| n.parse().ok())
                    .unwrap_or(500),
                graph_cache_ttl_secs: env::var("LINEAGE_GRAPH_CACHE_TTL")
                    .ok()
                    .and_then(|t| t.parse().ok())
                    .unwrap_or(600),
                auto_discovery_enabled: env::var("LINEAGE_AUTO_DISCOVERY")
                    .map(|v| v == "true")
                    .unwrap_or(true),
            },
            policy: PolicyConfig {
                cache_ttl_secs: env::var("POLICY_CACHE_TTL")
                    .ok()
                    .and_then(|t| t.parse().ok())
                    .unwrap_or(300),
                evaluation_timeout_ms: env::var("POLICY_EVALUATION_TIMEOUT")
                    .ok()
                    .and_then(|t| t.parse().ok())
                    .unwrap_or(1000),
                max_conditions_per_policy: env::var("POLICY_MAX_CONDITIONS")
                    .ok()
                    .and_then(|c| c.parse().ok())
                    .unwrap_or(20),
                simulation_mode: env::var("POLICY_SIMULATION_MODE")
                    .map(|v| v == "true")
                    .unwrap_or(false),
            },
            audit: AuditConfig {
                retention_days: env::var("AUDIT_RETENTION_DAYS")
                    .ok()
                    .and_then(|d| d.parse().ok())
                    .unwrap_or(365),
                batch_size: env::var("AUDIT_BATCH_SIZE")
                    .ok()
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(100),
                batch_interval_ms: env::var("AUDIT_BATCH_INTERVAL")
                    .ok()
                    .and_then(|i| i.parse().ok())
                    .unwrap_or(5000),
                log_sensitive_access: env::var("AUDIT_LOG_SENSITIVE")
                    .map(|v| v == "true")
                    .unwrap_or(true),
                anomaly_threshold: env::var("AUDIT_ANOMALY_THRESHOLD")
                    .ok()
                    .and_then(|t| t.parse().ok())
                    .unwrap_or(3.0),
            },
            compliance: ComplianceConfig {
                assessment_retention_days: env::var("COMPLIANCE_ASSESSMENT_RETENTION")
                    .ok()
                    .and_then(|d| d.parse().ok())
                    .unwrap_or(730),
                auto_assessment_interval_days: env::var("COMPLIANCE_AUTO_ASSESSMENT_INTERVAL")
                    .ok()
                    .and_then(|d| d.parse().ok())
                    .unwrap_or(30),
                default_finding_due_days: env::var("COMPLIANCE_FINDING_DUE_DAYS")
                    .ok()
                    .and_then(|d| d.parse().ok())
                    .unwrap_or(30),
                realtime_check_enabled: env::var("COMPLIANCE_REALTIME_CHECK")
                    .map(|v| v == "true")
                    .unwrap_or(false),
            },
        }
    }
}

impl Default for GovernanceConfig {
    fn default() -> Self {
        Self::from_env()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = GovernanceConfig::default();
        assert_eq!(config.server.port, 8090);
        assert_eq!(config.lineage.max_depth, 10);
        assert_eq!(config.policy.max_conditions_per_policy, 20);
    }
}
