//! 分析服务数据访问层
//!
//! 提供分析任务和结果的持久化存储

use crate::models::{AnalysisTask, AnalysisTaskType, TaskStatus};
use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::RwLock;

/// 仓储错误
#[derive(Debug, Error)]
pub enum RepositoryError {
    #[error("任务未找到: {0}")]
    TaskNotFound(String),

    #[error("重复的任务 ID: {0}")]
    DuplicateTaskId(String),

    #[error("存储错误: {0}")]
    StorageError(String),
}

/// 分析任务仓储
pub struct AnalysisTaskRepository {
    tasks: RwLock<HashMap<String, AnalysisTask>>,
}

impl AnalysisTaskRepository {
    pub fn new() -> Self {
        Self {
            tasks: RwLock::new(HashMap::new()),
        }
    }

    /// 创建任务
    pub async fn create(&self, task: AnalysisTask) -> Result<AnalysisTask, RepositoryError> {
        let mut tasks = self.tasks.write().await;

        if tasks.contains_key(&task.id) {
            return Err(RepositoryError::DuplicateTaskId(task.id.clone()));
        }

        tasks.insert(task.id.clone(), task.clone());
        Ok(task)
    }

    /// 获取任务
    pub async fn get(&self, id: &str) -> Result<AnalysisTask, RepositoryError> {
        let tasks = self.tasks.read().await;
        tasks
            .get(id)
            .cloned()
            .ok_or_else(|| RepositoryError::TaskNotFound(id.to_string()))
    }

    /// 更新任务
    pub async fn update(&self, task: AnalysisTask) -> Result<AnalysisTask, RepositoryError> {
        let mut tasks = self.tasks.write().await;

        if !tasks.contains_key(&task.id) {
            return Err(RepositoryError::TaskNotFound(task.id.clone()));
        }

        tasks.insert(task.id.clone(), task.clone());
        Ok(task)
    }

    /// 删除任务
    pub async fn delete(&self, id: &str) -> Result<(), RepositoryError> {
        let mut tasks = self.tasks.write().await;

        if tasks.remove(id).is_none() {
            return Err(RepositoryError::TaskNotFound(id.to_string()));
        }

        Ok(())
    }

    /// 按租户列出任务
    pub async fn list_by_tenant(
        &self,
        tenant_id: &str,
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> Result<Vec<AnalysisTask>, RepositoryError> {
        let tasks = self.tasks.read().await;

        let mut result: Vec<AnalysisTask> = tasks
            .values()
            .filter(|t| t.tenant_id == tenant_id)
            .cloned()
            .collect();

        // 按创建时间倒序排序
        result.sort_by(|a, b| b.created_at.cmp(&a.created_at));

        let offset = offset.unwrap_or(0);
        let limit = limit.unwrap_or(50);

        Ok(result.into_iter().skip(offset).take(limit).collect())
    }

    /// 按状态列出任务
    pub async fn list_by_status(
        &self,
        tenant_id: &str,
        status: TaskStatus,
    ) -> Result<Vec<AnalysisTask>, RepositoryError> {
        let tasks = self.tasks.read().await;

        let mut result: Vec<AnalysisTask> = tasks
            .values()
            .filter(|t| t.tenant_id == tenant_id && matches!(t.status, s if std::mem::discriminant(&s) == std::mem::discriminant(&status)))
            .cloned()
            .collect();

        result.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        Ok(result)
    }

    /// 按类型列出任务
    pub async fn list_by_type(
        &self,
        tenant_id: &str,
        task_type: AnalysisTaskType,
    ) -> Result<Vec<AnalysisTask>, RepositoryError> {
        let tasks = self.tasks.read().await;

        let mut result: Vec<AnalysisTask> = tasks
            .values()
            .filter(|t| t.tenant_id == tenant_id && matches!(t.task_type, tt if std::mem::discriminant(&tt) == std::mem::discriminant(&task_type)))
            .cloned()
            .collect();

        result.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        Ok(result)
    }

    /// 更新任务状态
    pub async fn update_status(
        &self,
        id: &str,
        status: TaskStatus,
    ) -> Result<AnalysisTask, RepositoryError> {
        let mut tasks = self.tasks.write().await;

        let task = tasks
            .get_mut(id)
            .ok_or_else(|| RepositoryError::TaskNotFound(id.to_string()))?;

        task.status = status;

        match task.status {
            TaskStatus::Running => {
                task.started_at = Some(chrono::Utc::now());
            }
            TaskStatus::Completed | TaskStatus::Failed | TaskStatus::Cancelled => {
                task.completed_at = Some(chrono::Utc::now());
            }
            _ => {}
        }

        Ok(task.clone())
    }

    /// 设置任务结果
    pub async fn set_result(
        &self,
        id: &str,
        result: serde_json::Value,
    ) -> Result<AnalysisTask, RepositoryError> {
        let mut tasks = self.tasks.write().await;

        let task = tasks
            .get_mut(id)
            .ok_or_else(|| RepositoryError::TaskNotFound(id.to_string()))?;

        task.result = Some(result);
        task.status = TaskStatus::Completed;
        task.completed_at = Some(chrono::Utc::now());

        Ok(task.clone())
    }

    /// 设置任务错误
    pub async fn set_error(
        &self,
        id: &str,
        error: String,
    ) -> Result<AnalysisTask, RepositoryError> {
        let mut tasks = self.tasks.write().await;

        let task = tasks
            .get_mut(id)
            .ok_or_else(|| RepositoryError::TaskNotFound(id.to_string()))?;

        task.error = Some(error);
        task.status = TaskStatus::Failed;
        task.completed_at = Some(chrono::Utc::now());

        Ok(task.clone())
    }

    /// 获取待处理任务
    pub async fn get_pending_tasks(&self, limit: usize) -> Result<Vec<AnalysisTask>, RepositoryError> {
        let tasks = self.tasks.read().await;

        let mut result: Vec<AnalysisTask> = tasks
            .values()
            .filter(|t| matches!(t.status, TaskStatus::Pending))
            .cloned()
            .collect();

        result.sort_by(|a, b| a.created_at.cmp(&b.created_at));
        Ok(result.into_iter().take(limit).collect())
    }

    /// 获取正在运行的任务
    pub async fn get_running_tasks(&self) -> Result<Vec<AnalysisTask>, RepositoryError> {
        let tasks = self.tasks.read().await;

        let result: Vec<AnalysisTask> = tasks
            .values()
            .filter(|t| matches!(t.status, TaskStatus::Running))
            .cloned()
            .collect();

        Ok(result)
    }

    /// 清理旧任务
    pub async fn cleanup_old_tasks(
        &self,
        tenant_id: &str,
        older_than: chrono::DateTime<chrono::Utc>,
    ) -> Result<usize, RepositoryError> {
        let mut tasks = self.tasks.write().await;

        let ids_to_remove: Vec<String> = tasks
            .iter()
            .filter(|(_, t)| {
                t.tenant_id == tenant_id
                    && t.created_at < older_than
                    && matches!(t.status, TaskStatus::Completed | TaskStatus::Failed | TaskStatus::Cancelled)
            })
            .map(|(id, _)| id.clone())
            .collect();

        let count = ids_to_remove.len();
        for id in ids_to_remove {
            tasks.remove(&id);
        }

        Ok(count)
    }

    /// 获取任务统计
    pub async fn get_statistics(
        &self,
        tenant_id: &str,
    ) -> Result<TaskStatistics, RepositoryError> {
        let tasks = self.tasks.read().await;

        let tenant_tasks: Vec<&AnalysisTask> = tasks
            .values()
            .filter(|t| t.tenant_id == tenant_id)
            .collect();

        let total = tenant_tasks.len();
        let pending = tenant_tasks
            .iter()
            .filter(|t| matches!(t.status, TaskStatus::Pending))
            .count();
        let running = tenant_tasks
            .iter()
            .filter(|t| matches!(t.status, TaskStatus::Running))
            .count();
        let completed = tenant_tasks
            .iter()
            .filter(|t| matches!(t.status, TaskStatus::Completed))
            .count();
        let failed = tenant_tasks
            .iter()
            .filter(|t| matches!(t.status, TaskStatus::Failed))
            .count();
        let cancelled = tenant_tasks
            .iter()
            .filter(|t| matches!(t.status, TaskStatus::Cancelled))
            .count();

        // 按类型统计
        let mut by_type: HashMap<String, usize> = HashMap::new();
        for task in &tenant_tasks {
            let type_name = match task.task_type {
                AnalysisTaskType::DescriptiveStats => "descriptive_stats",
                AnalysisTaskType::Correlation => "correlation",
                AnalysisTaskType::Regression => "regression",
                AnalysisTaskType::HypothesisTest => "hypothesis_test",
                AnalysisTaskType::Forecast => "forecast",
                AnalysisTaskType::AnomalyDetection => "anomaly_detection",
                AnalysisTaskType::Clustering => "clustering",
            };
            *by_type.entry(type_name.to_string()).or_insert(0) += 1;
        }

        // 计算平均执行时间
        let completed_tasks: Vec<&AnalysisTask> = tenant_tasks
            .iter()
            .filter(|t| matches!(t.status, TaskStatus::Completed))
            .filter(|t| t.started_at.is_some() && t.completed_at.is_some())
            .copied()
            .collect();

        let avg_execution_time = if !completed_tasks.is_empty() {
            let total_time: i64 = completed_tasks
                .iter()
                .map(|t| {
                    let start = t.started_at.unwrap();
                    let end = t.completed_at.unwrap();
                    (end - start).num_milliseconds()
                })
                .sum();
            Some(total_time as f64 / completed_tasks.len() as f64)
        } else {
            None
        };

        Ok(TaskStatistics {
            total,
            pending,
            running,
            completed,
            failed,
            cancelled,
            by_type,
            avg_execution_time_ms: avg_execution_time,
        })
    }

    /// 搜索任务
    pub async fn search(
        &self,
        query: &TaskSearchQuery,
    ) -> Result<Vec<AnalysisTask>, RepositoryError> {
        let tasks = self.tasks.read().await;

        let mut result: Vec<AnalysisTask> = tasks
            .values()
            .filter(|t| {
                // 租户过滤
                if let Some(ref tenant_id) = query.tenant_id {
                    if t.tenant_id != *tenant_id {
                        return false;
                    }
                }

                // 状态过滤
                if let Some(ref status) = query.status {
                    if std::mem::discriminant(&t.status) != std::mem::discriminant(status) {
                        return false;
                    }
                }

                // 类型过滤
                if let Some(ref task_type) = query.task_type {
                    if std::mem::discriminant(&t.task_type) != std::mem::discriminant(task_type) {
                        return false;
                    }
                }

                // 名称搜索
                if let Some(ref name) = query.name {
                    if !t.name.to_lowercase().contains(&name.to_lowercase()) {
                        return false;
                    }
                }

                // 创建者过滤
                if let Some(ref created_by) = query.created_by {
                    if t.created_by != *created_by {
                        return false;
                    }
                }

                // 时间范围过滤
                if let Some(start) = query.created_after {
                    if t.created_at < start {
                        return false;
                    }
                }

                if let Some(end) = query.created_before {
                    if t.created_at > end {
                        return false;
                    }
                }

                true
            })
            .cloned()
            .collect();

        // 排序
        match query.sort_by.as_deref() {
            Some("name") => result.sort_by(|a, b| a.name.cmp(&b.name)),
            Some("status") => result.sort_by(|a, b| {
                format!("{:?}", a.status).cmp(&format!("{:?}", b.status))
            }),
            _ => result.sort_by(|a, b| b.created_at.cmp(&a.created_at)),
        }

        if query.sort_desc.unwrap_or(true) && query.sort_by.as_deref() != Some("created_at") {
            // created_at 默认已经是倒序
        }

        let offset = query.offset.unwrap_or(0);
        let limit = query.limit.unwrap_or(50);

        Ok(result.into_iter().skip(offset).take(limit).collect())
    }
}

impl Default for AnalysisTaskRepository {
    fn default() -> Self {
        Self::new()
    }
}

/// 任务统计
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TaskStatistics {
    pub total: usize,
    pub pending: usize,
    pub running: usize,
    pub completed: usize,
    pub failed: usize,
    pub cancelled: usize,
    pub by_type: HashMap<String, usize>,
    pub avg_execution_time_ms: Option<f64>,
}

/// 任务搜索查询
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TaskSearchQuery {
    pub tenant_id: Option<String>,
    pub status: Option<TaskStatus>,
    pub task_type: Option<AnalysisTaskType>,
    pub name: Option<String>,
    pub created_by: Option<String>,
    pub created_after: Option<chrono::DateTime<chrono::Utc>>,
    pub created_before: Option<chrono::DateTime<chrono::Utc>>,
    pub sort_by: Option<String>,
    pub sort_desc: Option<bool>,
    pub limit: Option<usize>,
    pub offset: Option<usize>,
}

/// 分析结果缓存仓储
pub struct AnalysisResultCache {
    cache: RwLock<HashMap<String, CachedResult>>,
    max_size: usize,
}

#[derive(Debug, Clone)]
struct CachedResult {
    key: String,
    result: serde_json::Value,
    created_at: chrono::DateTime<chrono::Utc>,
    expires_at: chrono::DateTime<chrono::Utc>,
    access_count: usize,
    last_accessed: chrono::DateTime<chrono::Utc>,
}

impl AnalysisResultCache {
    pub fn new(max_size: usize) -> Self {
        Self {
            cache: RwLock::new(HashMap::new()),
            max_size,
        }
    }

    /// 生成缓存键
    pub fn generate_key(
        tenant_id: &str,
        task_type: &AnalysisTaskType,
        config_hash: &str,
    ) -> String {
        format!("{}:{}:{}", tenant_id, format!("{:?}", task_type), config_hash)
    }

    /// 获取缓存结果
    pub async fn get(&self, key: &str) -> Option<serde_json::Value> {
        let mut cache = self.cache.write().await;

        if let Some(entry) = cache.get_mut(key) {
            if entry.expires_at > chrono::Utc::now() {
                entry.access_count += 1;
                entry.last_accessed = chrono::Utc::now();
                return Some(entry.result.clone());
            } else {
                // 已过期，删除
                cache.remove(key);
            }
        }

        None
    }

    /// 设置缓存结果
    pub async fn set(
        &self,
        key: &str,
        result: serde_json::Value,
        ttl_seconds: i64,
    ) -> Result<(), RepositoryError> {
        let mut cache = self.cache.write().await;

        // 如果缓存已满，删除最旧的条目
        if cache.len() >= self.max_size && !cache.contains_key(key) {
            self.evict_oldest(&mut cache);
        }

        let now = chrono::Utc::now();
        let entry = CachedResult {
            key: key.to_string(),
            result,
            created_at: now,
            expires_at: now + chrono::Duration::seconds(ttl_seconds),
            access_count: 0,
            last_accessed: now,
        };

        cache.insert(key.to_string(), entry);
        Ok(())
    }

    /// 删除缓存
    pub async fn invalidate(&self, key: &str) -> bool {
        let mut cache = self.cache.write().await;
        cache.remove(key).is_some()
    }

    /// 清除租户缓存
    pub async fn invalidate_tenant(&self, tenant_id: &str) -> usize {
        let mut cache = self.cache.write().await;

        let keys_to_remove: Vec<String> = cache
            .keys()
            .filter(|k| k.starts_with(&format!("{}:", tenant_id)))
            .cloned()
            .collect();

        let count = keys_to_remove.len();
        for key in keys_to_remove {
            cache.remove(&key);
        }

        count
    }

    /// 清除过期缓存
    pub async fn cleanup_expired(&self) -> usize {
        let mut cache = self.cache.write().await;
        let now = chrono::Utc::now();

        let keys_to_remove: Vec<String> = cache
            .iter()
            .filter(|(_, v)| v.expires_at <= now)
            .map(|(k, _)| k.clone())
            .collect();

        let count = keys_to_remove.len();
        for key in keys_to_remove {
            cache.remove(&key);
        }

        count
    }

    /// 删除最旧的条目
    fn evict_oldest(&self, cache: &mut HashMap<String, CachedResult>) {
        if let Some((oldest_key, _)) = cache
            .iter()
            .min_by_key(|(_, v)| v.last_accessed)
            .map(|(k, v)| (k.clone(), v.clone()))
        {
            cache.remove(&oldest_key);
        }
    }

    /// 获取缓存统计
    pub async fn get_stats(&self) -> CacheStats {
        let cache = self.cache.read().await;
        let now = chrono::Utc::now();

        let total = cache.len();
        let expired = cache.values().filter(|v| v.expires_at <= now).count();
        let active = total - expired;

        let total_access = cache.values().map(|v| v.access_count).sum();

        CacheStats {
            total_entries: total,
            active_entries: active,
            expired_entries: expired,
            max_size: self.max_size,
            total_access_count: total_access,
        }
    }
}

impl Default for AnalysisResultCache {
    fn default() -> Self {
        Self::new(1000)
    }
}

/// 缓存统计
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CacheStats {
    pub total_entries: usize,
    pub active_entries: usize,
    pub expired_entries: usize,
    pub max_size: usize,
    pub total_access_count: usize,
}

/// 仓储集合
pub struct Repositories {
    pub tasks: Arc<AnalysisTaskRepository>,
    pub cache: Arc<AnalysisResultCache>,
}

impl Repositories {
    pub fn new() -> Self {
        Self {
            tasks: Arc::new(AnalysisTaskRepository::new()),
            cache: Arc::new(AnalysisResultCache::new(1000)),
        }
    }

    pub fn with_cache_size(cache_size: usize) -> Self {
        Self {
            tasks: Arc::new(AnalysisTaskRepository::new()),
            cache: Arc::new(AnalysisResultCache::new(cache_size)),
        }
    }
}

impl Default for Repositories {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_task(id: &str, tenant_id: &str) -> AnalysisTask {
        AnalysisTask {
            id: id.to_string(),
            tenant_id: tenant_id.to_string(),
            name: format!("Test Task {}", id),
            task_type: AnalysisTaskType::DescriptiveStats,
            status: TaskStatus::Pending,
            config: serde_json::json!({}),
            result: None,
            error: None,
            created_by: "test_user".to_string(),
            created_at: chrono::Utc::now(),
            started_at: None,
            completed_at: None,
        }
    }

    #[tokio::test]
    async fn test_task_crud() {
        let repo = AnalysisTaskRepository::new();

        // Create
        let task = create_test_task("task-1", "tenant-1");
        let created = repo.create(task.clone()).await.unwrap();
        assert_eq!(created.id, "task-1");

        // Read
        let fetched = repo.get("task-1").await.unwrap();
        assert_eq!(fetched.name, "Test Task task-1");

        // Update
        let mut updated_task = fetched.clone();
        updated_task.name = "Updated Task".to_string();
        let updated = repo.update(updated_task).await.unwrap();
        assert_eq!(updated.name, "Updated Task");

        // Delete
        repo.delete("task-1").await.unwrap();
        assert!(repo.get("task-1").await.is_err());
    }

    #[tokio::test]
    async fn test_task_status_update() {
        let repo = AnalysisTaskRepository::new();

        let task = create_test_task("task-1", "tenant-1");
        repo.create(task).await.unwrap();

        // Update to running
        let running = repo
            .update_status("task-1", TaskStatus::Running)
            .await
            .unwrap();
        assert!(matches!(running.status, TaskStatus::Running));
        assert!(running.started_at.is_some());

        // Update to completed
        let completed = repo
            .update_status("task-1", TaskStatus::Completed)
            .await
            .unwrap();
        assert!(matches!(completed.status, TaskStatus::Completed));
        assert!(completed.completed_at.is_some());
    }

    #[tokio::test]
    async fn test_cache() {
        let cache = AnalysisResultCache::new(10);

        let key = "tenant-1:DescriptiveStats:hash123";
        let result = serde_json::json!({"mean": 42.0});

        // Set
        cache.set(key, result.clone(), 3600).await.unwrap();

        // Get
        let cached = cache.get(key).await;
        assert!(cached.is_some());
        assert_eq!(cached.unwrap(), result);

        // Invalidate
        assert!(cache.invalidate(key).await);
        assert!(cache.get(key).await.is_none());
    }

    #[tokio::test]
    async fn test_task_statistics() {
        let repo = AnalysisTaskRepository::new();

        for i in 0..5 {
            let mut task = create_test_task(&format!("task-{}", i), "tenant-1");
            if i < 2 {
                task.status = TaskStatus::Completed;
            } else if i < 3 {
                task.status = TaskStatus::Running;
            }
            repo.create(task).await.unwrap();
        }

        let stats = repo.get_statistics("tenant-1").await.unwrap();
        assert_eq!(stats.total, 5);
        assert_eq!(stats.completed, 2);
        assert_eq!(stats.running, 1);
        assert_eq!(stats.pending, 2);
    }
}
