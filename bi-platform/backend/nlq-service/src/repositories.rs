//! NLQ 服务数据访问层
//!
//! 提供会话、缓存、反馈等数据的持久化存储

use crate::models::*;
use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// 会话仓储 trait
#[async_trait]
pub trait SessionRepository: Send + Sync {
    async fn create(&self, session: NlqSession) -> Result<NlqSession, RepositoryError>;
    async fn get(&self, id: &str) -> Result<Option<NlqSession>, RepositoryError>;
    async fn update(&self, session: NlqSession) -> Result<NlqSession, RepositoryError>;
    async fn delete(&self, id: &str) -> Result<(), RepositoryError>;
    async fn list_by_user(&self, tenant_id: &str, user_id: &str) -> Result<Vec<NlqSession>, RepositoryError>;
    async fn cleanup_expired(&self) -> Result<i64, RepositoryError>;
}

/// 查询缓存仓储 trait
#[async_trait]
pub trait QueryCacheRepository: Send + Sync {
    async fn get(&self, key: &QueryCacheKey) -> Result<Option<QueryCacheEntry>, RepositoryError>;
    async fn set(&self, entry: QueryCacheEntry) -> Result<(), RepositoryError>;
    async fn invalidate(&self, key: &QueryCacheKey) -> Result<(), RepositoryError>;
    async fn invalidate_by_dataset(&self, dataset_id: &str) -> Result<i64, RepositoryError>;
    async fn get_stats(&self) -> Result<CacheStats, RepositoryError>;
    async fn cleanup(&self, max_age_hours: i64) -> Result<i64, RepositoryError>;
}

/// 反馈仓储 trait
#[async_trait]
pub trait FeedbackRepository: Send + Sync {
    async fn save(&self, feedback: FeedbackRecord) -> Result<FeedbackRecord, RepositoryError>;
    async fn get_by_session(&self, session_id: &str) -> Result<Vec<FeedbackRecord>, RepositoryError>;
    async fn get_aggregated_stats(&self, tenant_id: &str) -> Result<FeedbackStats, RepositoryError>;
    async fn export_for_training(&self, limit: i64) -> Result<Vec<TrainingData>, RepositoryError>;
}

/// 模型上下文仓储 trait
#[async_trait]
pub trait ModelContextRepository: Send + Sync {
    async fn save(&self, context: DataModelContext) -> Result<(), RepositoryError>;
    async fn get(&self, dataset_id: &str) -> Result<Option<DataModelContext>, RepositoryError>;
    async fn delete(&self, dataset_id: &str) -> Result<(), RepositoryError>;
    async fn list(&self, tenant_id: &str) -> Result<Vec<DataModelContext>, RepositoryError>;
}

/// 仓储错误
#[derive(Debug, thiserror::Error)]
pub enum RepositoryError {
    #[error("未找到: {0}")]
    NotFound(String),

    #[error("数据库错误: {0}")]
    DatabaseError(String),

    #[error("序列化错误: {0}")]
    SerializationError(String),

    #[error("连接错误: {0}")]
    ConnectionError(String),
}

/// 缓存统计
#[derive(Debug, Clone, Default)]
pub struct CacheStats {
    pub total_entries: i64,
    pub total_hits: i64,
    pub total_misses: i64,
    pub hit_rate: f64,
    pub avg_response_time_ms: f64,
    pub memory_usage_bytes: i64,
}

/// 反馈记录
#[derive(Debug, Clone)]
pub struct FeedbackRecord {
    pub id: String,
    pub session_id: String,
    pub exchange_index: usize,
    pub question: String,
    pub generated_sql: String,
    pub feedback: UserFeedback,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// 反馈统计
#[derive(Debug, Clone, Default)]
pub struct FeedbackStats {
    pub total_feedback: i64,
    pub positive_count: i64,
    pub negative_count: i64,
    pub neutral_count: i64,
    pub avg_rating: f64,
    pub correction_count: i64,
}

/// 训练数据（用于模型微调）
#[derive(Debug, Clone)]
pub struct TrainingData {
    pub question: String,
    pub sql: String,
    pub schema_context: String,
    pub rating: i32,
    pub is_corrected: bool,
}

// ==================== 内存实现 ====================

/// 内存会话仓储
pub struct InMemorySessionRepository {
    sessions: Arc<RwLock<HashMap<String, NlqSession>>>,
}

impl InMemorySessionRepository {
    pub fn new() -> Self {
        Self {
            sessions: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

impl Default for InMemorySessionRepository {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl SessionRepository for InMemorySessionRepository {
    async fn create(&self, session: NlqSession) -> Result<NlqSession, RepositoryError> {
        let mut sessions = self.sessions.write().await;
        sessions.insert(session.id.clone(), session.clone());
        Ok(session)
    }

    async fn get(&self, id: &str) -> Result<Option<NlqSession>, RepositoryError> {
        let sessions = self.sessions.read().await;
        Ok(sessions.get(id).cloned())
    }

    async fn update(&self, session: NlqSession) -> Result<NlqSession, RepositoryError> {
        let mut sessions = self.sessions.write().await;
        if sessions.contains_key(&session.id) {
            sessions.insert(session.id.clone(), session.clone());
            Ok(session)
        } else {
            Err(RepositoryError::NotFound(session.id))
        }
    }

    async fn delete(&self, id: &str) -> Result<(), RepositoryError> {
        let mut sessions = self.sessions.write().await;
        sessions.remove(id);
        Ok(())
    }

    async fn list_by_user(&self, tenant_id: &str, user_id: &str) -> Result<Vec<NlqSession>, RepositoryError> {
        let sessions = self.sessions.read().await;
        let result: Vec<NlqSession> = sessions
            .values()
            .filter(|s| s.tenant_id == tenant_id && s.user_id == user_id)
            .cloned()
            .collect();
        Ok(result)
    }

    async fn cleanup_expired(&self) -> Result<i64, RepositoryError> {
        let mut sessions = self.sessions.write().await;
        let now = chrono::Utc::now();
        let before_count = sessions.len();
        sessions.retain(|_, s| s.expires_at > now);
        Ok((before_count - sessions.len()) as i64)
    }
}

/// 内存查询缓存仓储
pub struct InMemoryQueryCacheRepository {
    cache: Arc<RwLock<HashMap<QueryCacheKey, QueryCacheEntry>>>,
    hits: Arc<RwLock<i64>>,
    misses: Arc<RwLock<i64>>,
}

impl InMemoryQueryCacheRepository {
    pub fn new() -> Self {
        Self {
            cache: Arc::new(RwLock::new(HashMap::new())),
            hits: Arc::new(RwLock::new(0)),
            misses: Arc::new(RwLock::new(0)),
        }
    }
}

impl Default for InMemoryQueryCacheRepository {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl QueryCacheRepository for InMemoryQueryCacheRepository {
    async fn get(&self, key: &QueryCacheKey) -> Result<Option<QueryCacheEntry>, RepositoryError> {
        let mut cache = self.cache.write().await;
        if let Some(entry) = cache.get_mut(key) {
            entry.hit_count += 1;
            entry.last_accessed_at = chrono::Utc::now();

            let mut hits = self.hits.write().await;
            *hits += 1;

            Ok(Some(entry.clone()))
        } else {
            let mut misses = self.misses.write().await;
            *misses += 1;

            Ok(None)
        }
    }

    async fn set(&self, entry: QueryCacheEntry) -> Result<(), RepositoryError> {
        let mut cache = self.cache.write().await;
        cache.insert(entry.key.clone(), entry);
        Ok(())
    }

    async fn invalidate(&self, key: &QueryCacheKey) -> Result<(), RepositoryError> {
        let mut cache = self.cache.write().await;
        cache.remove(key);
        Ok(())
    }

    async fn invalidate_by_dataset(&self, dataset_id: &str) -> Result<i64, RepositoryError> {
        let mut cache = self.cache.write().await;
        let before_count = cache.len();
        cache.retain(|k, _| k.dataset_id != dataset_id);
        Ok((before_count - cache.len()) as i64)
    }

    async fn get_stats(&self) -> Result<CacheStats, RepositoryError> {
        let cache = self.cache.read().await;
        let hits = *self.hits.read().await;
        let misses = *self.misses.read().await;

        let total_requests = hits + misses;
        let hit_rate = if total_requests > 0 {
            hits as f64 / total_requests as f64
        } else {
            0.0
        };

        let total_hits: i64 = cache.values().map(|e| e.hit_count).sum();

        Ok(CacheStats {
            total_entries: cache.len() as i64,
            total_hits,
            total_misses: misses,
            hit_rate,
            avg_response_time_ms: 0.0, // 需要额外跟踪
            memory_usage_bytes: 0, // 估算内存使用
        })
    }

    async fn cleanup(&self, max_age_hours: i64) -> Result<i64, RepositoryError> {
        let mut cache = self.cache.write().await;
        let cutoff = chrono::Utc::now() - chrono::Duration::hours(max_age_hours);
        let before_count = cache.len();
        cache.retain(|_, e| e.created_at > cutoff);
        Ok((before_count - cache.len()) as i64)
    }
}

/// 内存反馈仓储
pub struct InMemoryFeedbackRepository {
    feedback: Arc<RwLock<Vec<FeedbackRecord>>>,
}

impl InMemoryFeedbackRepository {
    pub fn new() -> Self {
        Self {
            feedback: Arc::new(RwLock::new(Vec::new())),
        }
    }
}

impl Default for InMemoryFeedbackRepository {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl FeedbackRepository for InMemoryFeedbackRepository {
    async fn save(&self, feedback: FeedbackRecord) -> Result<FeedbackRecord, RepositoryError> {
        let mut records = self.feedback.write().await;
        records.push(feedback.clone());
        Ok(feedback)
    }

    async fn get_by_session(&self, session_id: &str) -> Result<Vec<FeedbackRecord>, RepositoryError> {
        let records = self.feedback.read().await;
        let result: Vec<FeedbackRecord> = records
            .iter()
            .filter(|f| f.session_id == session_id)
            .cloned()
            .collect();
        Ok(result)
    }

    async fn get_aggregated_stats(&self, _tenant_id: &str) -> Result<FeedbackStats, RepositoryError> {
        let records = self.feedback.read().await;

        let total = records.len() as i64;
        let positive = records.iter().filter(|f| f.feedback.rating >= 4).count() as i64;
        let negative = records.iter().filter(|f| f.feedback.rating <= 2).count() as i64;
        let neutral = total - positive - negative;
        let correction_count = records.iter().filter(|f| f.feedback.correct_sql.is_some()).count() as i64;

        let avg_rating = if total > 0 {
            records.iter().map(|f| f.feedback.rating as f64).sum::<f64>() / total as f64
        } else {
            0.0
        };

        Ok(FeedbackStats {
            total_feedback: total,
            positive_count: positive,
            negative_count: negative,
            neutral_count: neutral,
            avg_rating,
            correction_count,
        })
    }

    async fn export_for_training(&self, limit: i64) -> Result<Vec<TrainingData>, RepositoryError> {
        let records = self.feedback.read().await;

        // 导出高评分或有修正的数据用于训练
        let result: Vec<TrainingData> = records
            .iter()
            .filter(|f| f.feedback.rating >= 4 || f.feedback.correct_sql.is_some())
            .take(limit as usize)
            .map(|f| TrainingData {
                question: f.question.clone(),
                sql: f.feedback.correct_sql.clone().unwrap_or_else(|| f.generated_sql.clone()),
                schema_context: String::new(),
                rating: f.feedback.rating,
                is_corrected: f.feedback.correct_sql.is_some(),
            })
            .collect();

        Ok(result)
    }
}

/// 内存模型上下文仓储
pub struct InMemoryModelContextRepository {
    contexts: Arc<RwLock<HashMap<String, DataModelContext>>>,
}

impl InMemoryModelContextRepository {
    pub fn new() -> Self {
        Self {
            contexts: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

impl Default for InMemoryModelContextRepository {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ModelContextRepository for InMemoryModelContextRepository {
    async fn save(&self, context: DataModelContext) -> Result<(), RepositoryError> {
        let mut contexts = self.contexts.write().await;
        contexts.insert(context.dataset_id.clone(), context);
        Ok(())
    }

    async fn get(&self, dataset_id: &str) -> Result<Option<DataModelContext>, RepositoryError> {
        let contexts = self.contexts.read().await;
        Ok(contexts.get(dataset_id).cloned())
    }

    async fn delete(&self, dataset_id: &str) -> Result<(), RepositoryError> {
        let mut contexts = self.contexts.write().await;
        contexts.remove(dataset_id);
        Ok(())
    }

    async fn list(&self, _tenant_id: &str) -> Result<Vec<DataModelContext>, RepositoryError> {
        let contexts = self.contexts.read().await;
        Ok(contexts.values().cloned().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_session_repository() {
        let repo = InMemorySessionRepository::new();

        let session = NlqSession {
            id: "session-1".to_string(),
            tenant_id: "tenant-1".to_string(),
            user_id: "user-1".to_string(),
            dataset_id: Some("sales".to_string()),
            history: vec![],
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            expires_at: chrono::Utc::now() + chrono::Duration::hours(24),
        };

        // Create
        let created = repo.create(session.clone()).await.unwrap();
        assert_eq!(created.id, "session-1");

        // Get
        let fetched = repo.get("session-1").await.unwrap();
        assert!(fetched.is_some());

        // List by user
        let sessions = repo.list_by_user("tenant-1", "user-1").await.unwrap();
        assert_eq!(sessions.len(), 1);

        // Delete
        repo.delete("session-1").await.unwrap();
        let deleted = repo.get("session-1").await.unwrap();
        assert!(deleted.is_none());
    }

    #[tokio::test]
    async fn test_cache_repository() {
        let repo = InMemoryQueryCacheRepository::new();

        let key = QueryCacheKey {
            question_normalized: "total sales".to_string(),
            dataset_id: "sales".to_string(),
            tenant_id: "tenant-1".to_string(),
        };

        let response = NlqResponse {
            request_id: "req-1".to_string(),
            sql: "SELECT SUM(amount) FROM sales".to_string(),
            confidence: 0.95,
            interpretation: QueryInterpretation {
                intent: QueryIntent::Aggregate,
                entities: vec![],
                time_range: None,
                aggregations: vec![],
                filters: vec![],
                sort: None,
                limit: None,
            },
            explanation: None,
            visualization_suggestion: None,
            follow_up_questions: vec![],
            metadata: NlqMetadata {
                processing_time_ms: 100,
                llm_model: "gpt-4".to_string(),
                tokens_used: 500,
                cache_hit: false,
            },
        };

        let entry = QueryCacheEntry {
            key: key.clone(),
            response,
            hit_count: 0,
            created_at: chrono::Utc::now(),
            last_accessed_at: chrono::Utc::now(),
        };

        // Set
        repo.set(entry).await.unwrap();

        // Get (should hit)
        let cached = repo.get(&key).await.unwrap();
        assert!(cached.is_some());
        assert_eq!(cached.unwrap().hit_count, 1);

        // Stats
        let stats = repo.get_stats().await.unwrap();
        assert_eq!(stats.total_entries, 1);
    }
}
