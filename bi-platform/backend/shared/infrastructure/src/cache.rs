//! Redis 缓存客户端
//!
//! 提供 Redis 连接池和常用缓存操作。

use insightflow_common::config::RedisConfig;
use redis::{aio::ConnectionManager, AsyncCommands, Client, RedisError};
use serde::{de::DeserializeOwned, Serialize};
use std::time::Duration;
use tracing::{debug, info, instrument};

/// 缓存管理器
#[derive(Clone)]
pub struct Cache {
    conn: ConnectionManager,
    default_ttl: Duration,
}

impl Cache {
    /// 创建缓存连接
    #[instrument(skip(config))]
    pub async fn connect(config: &RedisConfig) -> Result<Self, RedisError> {
        let client = Client::open(config.url.as_str())?;
        let conn = ConnectionManager::new(client).await?;

        info!("Redis connection established");

        Ok(Self {
            conn,
            default_ttl: Duration::from_secs(300), // 默认 5 分钟
        })
    }

    /// 设置默认 TTL
    pub fn with_default_ttl(mut self, ttl: Duration) -> Self {
        self.default_ttl = ttl;
        self
    }

    /// 获取缓存值
    #[instrument(skip(self))]
    pub async fn get<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>, CacheError> {
        let mut conn = self.conn.clone();
        let value: Option<String> = conn.get(key).await?;

        match value {
            Some(v) => {
                let parsed: T = serde_json::from_str(&v)?;
                debug!(key = %key, "Cache hit");
                Ok(Some(parsed))
            }
            None => {
                debug!(key = %key, "Cache miss");
                Ok(None)
            }
        }
    }

    /// 设置缓存值
    #[instrument(skip(self, value))]
    pub async fn set<T: Serialize>(&self, key: &str, value: &T) -> Result<(), CacheError> {
        self.set_with_ttl(key, value, self.default_ttl).await
    }

    /// 设置带 TTL 的缓存值
    #[instrument(skip(self, value))]
    pub async fn set_with_ttl<T: Serialize>(
        &self,
        key: &str,
        value: &T,
        ttl: Duration,
    ) -> Result<(), CacheError> {
        let mut conn = self.conn.clone();
        let json = serde_json::to_string(value)?;
        let _: () = conn.set_ex(key, json, ttl.as_secs()).await?;
        debug!(key = %key, ttl_secs = ttl.as_secs(), "Cache set");
        Ok(())
    }

    /// 删除缓存值
    #[instrument(skip(self))]
    pub async fn delete(&self, key: &str) -> Result<bool, CacheError> {
        let mut conn = self.conn.clone();
        let deleted: i64 = conn.del(key).await?;
        debug!(key = %key, deleted = deleted > 0, "Cache delete");
        Ok(deleted > 0)
    }

    /// 批量删除缓存（模式匹配）
    #[instrument(skip(self))]
    pub async fn delete_pattern(&self, pattern: &str) -> Result<u64, CacheError> {
        let mut conn = self.conn.clone();
        let keys: Vec<String> = conn.keys(pattern).await?;

        if keys.is_empty() {
            return Ok(0);
        }

        let count = keys.len() as u64;
        for key in keys {
            conn.del::<_, ()>(&key).await?;
        }

        debug!(pattern = %pattern, count = count, "Cache pattern delete");
        Ok(count)
    }

    /// 检查键是否存在
    pub async fn exists(&self, key: &str) -> Result<bool, CacheError> {
        let mut conn = self.conn.clone();
        let exists: bool = conn.exists(key).await?;
        Ok(exists)
    }

    /// 设置过期时间
    pub async fn expire(&self, key: &str, ttl: Duration) -> Result<bool, CacheError> {
        let mut conn = self.conn.clone();
        let result: bool = conn.expire(key, ttl.as_secs() as i64).await?;
        Ok(result)
    }

    /// 获取或设置（缓存穿透保护）
    pub async fn get_or_set<T, F, Fut>(
        &self,
        key: &str,
        ttl: Duration,
        f: F,
    ) -> Result<T, CacheError>
    where
        T: Serialize + DeserializeOwned,
        F: FnOnce() -> Fut,
        Fut: std::future::Future<Output = Result<T, CacheError>>,
    {
        if let Some(cached) = self.get(key).await? {
            return Ok(cached);
        }

        let value = f().await?;
        self.set_with_ttl(key, &value, ttl).await?;
        Ok(value)
    }

    /// 递增计数器
    pub async fn incr(&self, key: &str) -> Result<i64, CacheError> {
        let mut conn = self.conn.clone();
        let value: i64 = conn.incr(key, 1).await?;
        Ok(value)
    }

    /// 递增计数器并设置过期
    pub async fn incr_with_ttl(&self, key: &str, ttl: Duration) -> Result<i64, CacheError> {
        let mut conn = self.conn.clone();
        let value: i64 = conn.incr(key, 1).await?;

        // 只在第一次创建时设置过期
        if value == 1 {
            conn.expire::<_, ()>(key, ttl.as_secs() as i64).await?;
        }

        Ok(value)
    }

    /// 健康检查
    pub async fn health_check(&self) -> Result<(), CacheError> {
        let mut conn = self.conn.clone();
        let _: String = redis::cmd("PING").query_async(&mut conn).await?;
        Ok(())
    }
}

/// 缓存键生成器
pub struct CacheKey;

impl CacheKey {
    /// 生成查询缓存键
    pub fn query(dataset_id: &str, query_hash: &str) -> String {
        format!("query:{}:{}", dataset_id, query_hash)
    }

    /// 生成用户会话键
    pub fn session(session_id: &str) -> String {
        format!("session:{}", session_id)
    }

    /// 生成权限缓存键
    pub fn permission(user_id: &str) -> String {
        format!("perm:{}", user_id)
    }

    /// 生成租户配置键
    pub fn tenant_config(tenant_id: &str) -> String {
        format!("tenant:config:{}", tenant_id)
    }

    /// 生成仪表板缓存键
    pub fn dashboard(dashboard_id: &str) -> String {
        format!("dashboard:{}", dashboard_id)
    }

    /// 生成限流键
    pub fn rate_limit(tenant_id: &str, endpoint: &str) -> String {
        format!("rate:{}:{}", tenant_id, endpoint)
    }
}

/// 缓存错误
#[derive(Debug, thiserror::Error)]
pub enum CacheError {
    #[error("Redis error: {0}")]
    Redis(#[from] RedisError),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Cache operation failed: {0}")]
    Operation(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cache_key_generation() {
        assert_eq!(
            CacheKey::query("ds-1", "abc123"),
            "query:ds-1:abc123"
        );
        assert_eq!(CacheKey::session("sess-1"), "session:sess-1");
        assert_eq!(CacheKey::permission("user-1"), "perm:user-1");
    }
}
