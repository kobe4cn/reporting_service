//! # Quality Service Repositories
//!
//! 数据访问层，提供质量规则、作业、问题、评分和剖析结果的持久化存储。

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::RwLock;

use crate::models::{
    IssueStatus, JobStatus, QualityIssue, QualityJob, QualityRule, QualityScore, TableProfile,
};

// ============================================================================
// Repository Errors
// ============================================================================

/// 仓库操作错误
#[derive(Debug, Error)]
pub enum RepositoryError {
    #[error("Entity not found: {0}")]
    NotFound(String),

    #[error("Duplicate entity: {0}")]
    Duplicate(String),

    #[error("Invalid data: {0}")]
    InvalidData(String),

    #[error("Storage error: {0}")]
    StorageError(String),

    #[error("Concurrency error: {0}")]
    ConcurrencyError(String),
}

// ============================================================================
// Rule Repository
// ============================================================================

/// 质量规则仓库 trait
#[async_trait]
pub trait RuleRepository: Send + Sync {
    /// 创建规则
    async fn create(&self, rule: QualityRule) -> Result<QualityRule, RepositoryError>;

    /// 根据 ID 获取规则
    async fn get(&self, id: &str) -> Result<Option<QualityRule>, RepositoryError>;

    /// 根据租户 ID 列出规则
    async fn list_by_tenant(&self, tenant_id: &str) -> Result<Vec<QualityRule>, RepositoryError>;

    /// 根据数据源列出规则
    async fn list_by_datasource(
        &self,
        tenant_id: &str,
        datasource_id: &str,
    ) -> Result<Vec<QualityRule>, RepositoryError>;

    /// 根据表名列出规则
    async fn list_by_table(
        &self,
        tenant_id: &str,
        datasource_id: &str,
        table_name: &str,
    ) -> Result<Vec<QualityRule>, RepositoryError>;

    /// 更新规则
    async fn update(&self, rule: QualityRule) -> Result<QualityRule, RepositoryError>;

    /// 删除规则
    async fn delete(&self, id: &str) -> Result<bool, RepositoryError>;

    /// 批量获取规则
    async fn get_many(&self, ids: &[String]) -> Result<Vec<QualityRule>, RepositoryError>;

    /// 统计租户规则数量
    async fn count_by_tenant(&self, tenant_id: &str) -> Result<usize, RepositoryError>;
}

/// 内存规则仓库实现
pub struct InMemoryRuleRepository {
    rules: Arc<RwLock<HashMap<String, QualityRule>>>,
}

impl InMemoryRuleRepository {
    pub fn new() -> Self {
        Self {
            rules: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

impl Default for InMemoryRuleRepository {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl RuleRepository for InMemoryRuleRepository {
    async fn create(&self, rule: QualityRule) -> Result<QualityRule, RepositoryError> {
        let mut rules = self.rules.write().await;
        if rules.contains_key(&rule.id) {
            return Err(RepositoryError::Duplicate(format!(
                "Rule already exists: {}",
                rule.id
            )));
        }
        rules.insert(rule.id.clone(), rule.clone());
        Ok(rule)
    }

    async fn get(&self, id: &str) -> Result<Option<QualityRule>, RepositoryError> {
        let rules = self.rules.read().await;
        Ok(rules.get(id).cloned())
    }

    async fn list_by_tenant(&self, tenant_id: &str) -> Result<Vec<QualityRule>, RepositoryError> {
        let rules = self.rules.read().await;
        let result: Vec<_> = rules
            .values()
            .filter(|r| r.tenant_id == tenant_id)
            .cloned()
            .collect();
        Ok(result)
    }

    async fn list_by_datasource(
        &self,
        tenant_id: &str,
        datasource_id: &str,
    ) -> Result<Vec<QualityRule>, RepositoryError> {
        let rules = self.rules.read().await;
        let result: Vec<_> = rules
            .values()
            .filter(|r| r.tenant_id == tenant_id && r.target.datasource_id == datasource_id)
            .cloned()
            .collect();
        Ok(result)
    }

    async fn list_by_table(
        &self,
        tenant_id: &str,
        datasource_id: &str,
        table_name: &str,
    ) -> Result<Vec<QualityRule>, RepositoryError> {
        let rules = self.rules.read().await;
        let result: Vec<_> = rules
            .values()
            .filter(|r| {
                r.tenant_id == tenant_id
                    && r.target.datasource_id == datasource_id
                    && r.target.table_name.as_deref() == Some(table_name)
            })
            .cloned()
            .collect();
        Ok(result)
    }

    async fn update(&self, rule: QualityRule) -> Result<QualityRule, RepositoryError> {
        let mut rules = self.rules.write().await;
        if !rules.contains_key(&rule.id) {
            return Err(RepositoryError::NotFound(format!(
                "Rule not found: {}",
                rule.id
            )));
        }
        rules.insert(rule.id.clone(), rule.clone());
        Ok(rule)
    }

    async fn delete(&self, id: &str) -> Result<bool, RepositoryError> {
        let mut rules = self.rules.write().await;
        Ok(rules.remove(id).is_some())
    }

    async fn get_many(&self, ids: &[String]) -> Result<Vec<QualityRule>, RepositoryError> {
        let rules = self.rules.read().await;
        let result: Vec<_> = ids.iter().filter_map(|id| rules.get(id).cloned()).collect();
        Ok(result)
    }

    async fn count_by_tenant(&self, tenant_id: &str) -> Result<usize, RepositoryError> {
        let rules = self.rules.read().await;
        let count = rules.values().filter(|r| r.tenant_id == tenant_id).count();
        Ok(count)
    }
}

// ============================================================================
// Job Repository
// ============================================================================

/// 质量作业仓库 trait
#[async_trait]
pub trait JobRepository: Send + Sync {
    /// 创建作业
    async fn create(&self, job: QualityJob) -> Result<QualityJob, RepositoryError>;

    /// 根据 ID 获取作业
    async fn get(&self, id: &str) -> Result<Option<QualityJob>, RepositoryError>;

    /// 根据租户 ID 列出作业
    async fn list_by_tenant(&self, tenant_id: &str) -> Result<Vec<QualityJob>, RepositoryError>;

    /// 列出已启用的作业
    async fn list_enabled(&self) -> Result<Vec<QualityJob>, RepositoryError>;

    /// 列出待执行的作业
    async fn list_pending(&self, before: DateTime<Utc>)
    -> Result<Vec<QualityJob>, RepositoryError>;

    /// 更新作业
    async fn update(&self, job: QualityJob) -> Result<QualityJob, RepositoryError>;

    /// 删除作业
    async fn delete(&self, id: &str) -> Result<bool, RepositoryError>;

    /// 更新作业状态
    async fn update_status(&self, id: &str, status: JobStatus) -> Result<(), RepositoryError>;

    /// 记录作业执行
    async fn record_execution(
        &self,
        id: &str,
        executed_at: DateTime<Utc>,
        next_run_at: Option<DateTime<Utc>>,
    ) -> Result<(), RepositoryError>;
}

/// 内存作业仓库实现
pub struct InMemoryJobRepository {
    jobs: Arc<RwLock<HashMap<String, QualityJob>>>,
}

impl InMemoryJobRepository {
    pub fn new() -> Self {
        Self {
            jobs: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

impl Default for InMemoryJobRepository {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl JobRepository for InMemoryJobRepository {
    async fn create(&self, job: QualityJob) -> Result<QualityJob, RepositoryError> {
        let mut jobs = self.jobs.write().await;
        if jobs.contains_key(&job.id) {
            return Err(RepositoryError::Duplicate(format!(
                "Job already exists: {}",
                job.id
            )));
        }
        jobs.insert(job.id.clone(), job.clone());
        Ok(job)
    }

    async fn get(&self, id: &str) -> Result<Option<QualityJob>, RepositoryError> {
        let jobs = self.jobs.read().await;
        Ok(jobs.get(id).cloned())
    }

    async fn list_by_tenant(&self, tenant_id: &str) -> Result<Vec<QualityJob>, RepositoryError> {
        let jobs = self.jobs.read().await;
        let result: Vec<_> = jobs
            .values()
            .filter(|j| j.tenant_id == tenant_id)
            .cloned()
            .collect();
        Ok(result)
    }

    async fn list_enabled(&self) -> Result<Vec<QualityJob>, RepositoryError> {
        let jobs = self.jobs.read().await;
        let result: Vec<_> = jobs.values().filter(|j| j.enabled).cloned().collect();
        Ok(result)
    }

    async fn list_pending(
        &self,
        before: DateTime<Utc>,
    ) -> Result<Vec<QualityJob>, RepositoryError> {
        let jobs = self.jobs.read().await;
        let result: Vec<_> = jobs
            .values()
            .filter(|j| {
                j.enabled
                    && j.status == JobStatus::Idle
                    && j.next_run_at.map_or(true, |t| t <= before)
            })
            .cloned()
            .collect();
        Ok(result)
    }

    async fn update(&self, job: QualityJob) -> Result<QualityJob, RepositoryError> {
        let mut jobs = self.jobs.write().await;
        if !jobs.contains_key(&job.id) {
            return Err(RepositoryError::NotFound(format!(
                "Job not found: {}",
                job.id
            )));
        }
        jobs.insert(job.id.clone(), job.clone());
        Ok(job)
    }

    async fn delete(&self, id: &str) -> Result<bool, RepositoryError> {
        let mut jobs = self.jobs.write().await;
        Ok(jobs.remove(id).is_some())
    }

    async fn update_status(&self, id: &str, status: JobStatus) -> Result<(), RepositoryError> {
        let mut jobs = self.jobs.write().await;
        if let Some(job) = jobs.get_mut(id) {
            job.status = status;
            job.updated_at = Utc::now();
            Ok(())
        } else {
            Err(RepositoryError::NotFound(format!("Job not found: {}", id)))
        }
    }

    async fn record_execution(
        &self,
        id: &str,
        executed_at: DateTime<Utc>,
        next_run_at: Option<DateTime<Utc>>,
    ) -> Result<(), RepositoryError> {
        let mut jobs = self.jobs.write().await;
        if let Some(job) = jobs.get_mut(id) {
            job.last_run_at = Some(executed_at);
            job.next_run_at = next_run_at;
            job.status = JobStatus::Idle;
            job.updated_at = Utc::now();
            Ok(())
        } else {
            Err(RepositoryError::NotFound(format!("Job not found: {}", id)))
        }
    }
}

// ============================================================================
// Issue Repository
// ============================================================================

/// 质量问题仓库 trait
#[async_trait]
pub trait IssueRepository: Send + Sync {
    /// 创建问题
    async fn create(&self, issue: QualityIssue) -> Result<QualityIssue, RepositoryError>;

    /// 根据 ID 获取问题
    async fn get(&self, id: &str) -> Result<Option<QualityIssue>, RepositoryError>;

    /// 根据租户 ID 列出问题
    async fn list_by_tenant(&self, tenant_id: &str) -> Result<Vec<QualityIssue>, RepositoryError>;

    /// 根据状态列出问题
    async fn list_by_status(
        &self,
        tenant_id: &str,
        status: IssueStatus,
    ) -> Result<Vec<QualityIssue>, RepositoryError>;

    /// 根据规则 ID 列出问题
    async fn list_by_rule(&self, rule_id: &str) -> Result<Vec<QualityIssue>, RepositoryError>;

    /// 根据数据源列出问题
    async fn list_by_datasource(
        &self,
        tenant_id: &str,
        datasource_id: &str,
    ) -> Result<Vec<QualityIssue>, RepositoryError>;

    /// 列出时间范围内的问题
    async fn list_by_time_range(
        &self,
        tenant_id: &str,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> Result<Vec<QualityIssue>, RepositoryError>;

    /// 更新问题
    async fn update(&self, issue: QualityIssue) -> Result<QualityIssue, RepositoryError>;

    /// 删除问题
    async fn delete(&self, id: &str) -> Result<bool, RepositoryError>;

    /// 统计开放问题数量
    async fn count_open(&self, tenant_id: &str) -> Result<usize, RepositoryError>;

    /// 批量创建问题
    async fn create_many(
        &self,
        issues: Vec<QualityIssue>,
    ) -> Result<Vec<QualityIssue>, RepositoryError>;
}

/// 内存问题仓库实现
pub struct InMemoryIssueRepository {
    issues: Arc<RwLock<HashMap<String, QualityIssue>>>,
}

impl InMemoryIssueRepository {
    pub fn new() -> Self {
        Self {
            issues: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

impl Default for InMemoryIssueRepository {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl IssueRepository for InMemoryIssueRepository {
    async fn create(&self, issue: QualityIssue) -> Result<QualityIssue, RepositoryError> {
        let mut issues = self.issues.write().await;
        if issues.contains_key(&issue.id) {
            return Err(RepositoryError::Duplicate(format!(
                "Issue already exists: {}",
                issue.id
            )));
        }
        issues.insert(issue.id.clone(), issue.clone());
        Ok(issue)
    }

    async fn get(&self, id: &str) -> Result<Option<QualityIssue>, RepositoryError> {
        let issues = self.issues.read().await;
        Ok(issues.get(id).cloned())
    }

    async fn list_by_tenant(&self, tenant_id: &str) -> Result<Vec<QualityIssue>, RepositoryError> {
        let issues = self.issues.read().await;
        let result: Vec<_> = issues
            .values()
            .filter(|i| i.tenant_id == tenant_id)
            .cloned()
            .collect();
        Ok(result)
    }

    async fn list_by_status(
        &self,
        tenant_id: &str,
        status: IssueStatus,
    ) -> Result<Vec<QualityIssue>, RepositoryError> {
        let issues = self.issues.read().await;
        let result: Vec<_> = issues
            .values()
            .filter(|i| i.tenant_id == tenant_id && i.status == status)
            .cloned()
            .collect();
        Ok(result)
    }

    async fn list_by_rule(&self, rule_id: &str) -> Result<Vec<QualityIssue>, RepositoryError> {
        let issues = self.issues.read().await;
        let result: Vec<_> = issues
            .values()
            .filter(|i| i.rule_id == rule_id)
            .cloned()
            .collect();
        Ok(result)
    }

    async fn list_by_datasource(
        &self,
        tenant_id: &str,
        datasource_id: &str,
    ) -> Result<Vec<QualityIssue>, RepositoryError> {
        let issues = self.issues.read().await;
        let result: Vec<_> = issues
            .values()
            .filter(|i| i.tenant_id == tenant_id && i.target.datasource_id == datasource_id)
            .cloned()
            .collect();
        Ok(result)
    }

    async fn list_by_time_range(
        &self,
        tenant_id: &str,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> Result<Vec<QualityIssue>, RepositoryError> {
        let issues = self.issues.read().await;
        let result: Vec<_> = issues
            .values()
            .filter(|i| i.tenant_id == tenant_id && i.created_at >= start && i.created_at <= end)
            .cloned()
            .collect();
        Ok(result)
    }

    async fn update(&self, issue: QualityIssue) -> Result<QualityIssue, RepositoryError> {
        let mut issues = self.issues.write().await;
        if !issues.contains_key(&issue.id) {
            return Err(RepositoryError::NotFound(format!(
                "Issue not found: {}",
                issue.id
            )));
        }
        issues.insert(issue.id.clone(), issue.clone());
        Ok(issue)
    }

    async fn delete(&self, id: &str) -> Result<bool, RepositoryError> {
        let mut issues = self.issues.write().await;
        Ok(issues.remove(id).is_some())
    }

    async fn count_open(&self, tenant_id: &str) -> Result<usize, RepositoryError> {
        let issues = self.issues.read().await;
        let count = issues
            .values()
            .filter(|i| i.tenant_id == tenant_id && i.status == IssueStatus::Open)
            .count();
        Ok(count)
    }

    async fn create_many(
        &self,
        new_issues: Vec<QualityIssue>,
    ) -> Result<Vec<QualityIssue>, RepositoryError> {
        let mut issues = self.issues.write().await;
        let mut created = Vec::new();
        for issue in new_issues {
            if !issues.contains_key(&issue.id) {
                issues.insert(issue.id.clone(), issue.clone());
                created.push(issue);
            }
        }
        Ok(created)
    }
}

// ============================================================================
// Score Repository
// ============================================================================

/// 质量评分仓库 trait
#[async_trait]
pub trait ScoreRepository: Send + Sync {
    /// 创建或更新评分
    async fn upsert(&self, score: QualityScore) -> Result<QualityScore, RepositoryError>;

    /// 根据 ID 获取评分
    async fn get(&self, id: &str) -> Result<Option<QualityScore>, RepositoryError>;

    /// 根据目标获取最新评分
    async fn get_latest_by_target(
        &self,
        target_id: &str,
    ) -> Result<Option<QualityScore>, RepositoryError>;

    /// 根据租户 ID 列出评分
    async fn list_by_tenant(&self, tenant_id: &str) -> Result<Vec<QualityScore>, RepositoryError>;

    /// 获取评分历史
    async fn get_history(
        &self,
        target_id: &str,
        limit: usize,
    ) -> Result<Vec<QualityScore>, RepositoryError>;

    /// 列出时间范围内的评分
    async fn list_by_time_range(
        &self,
        tenant_id: &str,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> Result<Vec<QualityScore>, RepositoryError>;

    /// 删除评分
    async fn delete(&self, id: &str) -> Result<bool, RepositoryError>;
}

/// 内存评分仓库实现
pub struct InMemoryScoreRepository {
    scores: Arc<RwLock<HashMap<String, QualityScore>>>,
}

impl InMemoryScoreRepository {
    pub fn new() -> Self {
        Self {
            scores: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

impl Default for InMemoryScoreRepository {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ScoreRepository for InMemoryScoreRepository {
    async fn upsert(&self, score: QualityScore) -> Result<QualityScore, RepositoryError> {
        let mut scores = self.scores.write().await;
        scores.insert(score.id.clone(), score.clone());
        Ok(score)
    }

    async fn get(&self, id: &str) -> Result<Option<QualityScore>, RepositoryError> {
        let scores = self.scores.read().await;
        Ok(scores.get(id).cloned())
    }

    async fn get_latest_by_target(
        &self,
        target_id: &str,
    ) -> Result<Option<QualityScore>, RepositoryError> {
        let scores = self.scores.read().await;
        let latest = scores
            .values()
            .filter(|s| s.target_id == target_id)
            .max_by_key(|s| s.calculated_at)
            .cloned();
        Ok(latest)
    }

    async fn list_by_tenant(&self, tenant_id: &str) -> Result<Vec<QualityScore>, RepositoryError> {
        let scores = self.scores.read().await;
        let result: Vec<_> = scores
            .values()
            .filter(|s| s.tenant_id == tenant_id)
            .cloned()
            .collect();
        Ok(result)
    }

    async fn get_history(
        &self,
        target_id: &str,
        limit: usize,
    ) -> Result<Vec<QualityScore>, RepositoryError> {
        let scores = self.scores.read().await;
        let mut history: Vec<_> = scores
            .values()
            .filter(|s| s.target_id == target_id)
            .cloned()
            .collect();
        history.sort_by(|a, b| b.calculated_at.cmp(&a.calculated_at));
        history.truncate(limit);
        Ok(history)
    }

    async fn list_by_time_range(
        &self,
        tenant_id: &str,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> Result<Vec<QualityScore>, RepositoryError> {
        let scores = self.scores.read().await;
        let result: Vec<_> = scores
            .values()
            .filter(|s| {
                s.tenant_id == tenant_id && s.calculated_at >= start && s.calculated_at <= end
            })
            .cloned()
            .collect();
        Ok(result)
    }

    async fn delete(&self, id: &str) -> Result<bool, RepositoryError> {
        let mut scores = self.scores.write().await;
        Ok(scores.remove(id).is_some())
    }
}

// ============================================================================
// Profile Repository
// ============================================================================

/// 数据剖析仓库 trait
#[async_trait]
pub trait ProfileRepository: Send + Sync {
    /// 创建或更新剖析结果
    async fn upsert(&self, profile: TableProfile) -> Result<TableProfile, RepositoryError>;

    /// 根据 ID 获取剖析结果
    async fn get(&self, id: &str) -> Result<Option<TableProfile>, RepositoryError>;

    /// 根据表获取最新剖析结果
    async fn get_latest_by_table(
        &self,
        datasource_id: &str,
        table_name: &str,
    ) -> Result<Option<TableProfile>, RepositoryError>;

    /// 根据租户 ID 列出剖析结果
    async fn list_by_tenant(&self, tenant_id: &str) -> Result<Vec<TableProfile>, RepositoryError>;

    /// 根据数据源列出剖析结果
    async fn list_by_datasource(
        &self,
        tenant_id: &str,
        datasource_id: &str,
    ) -> Result<Vec<TableProfile>, RepositoryError>;

    /// 获取剖析历史
    async fn get_history(
        &self,
        datasource_id: &str,
        table_name: &str,
        limit: usize,
    ) -> Result<Vec<TableProfile>, RepositoryError>;

    /// 删除剖析结果
    async fn delete(&self, id: &str) -> Result<bool, RepositoryError>;
}

/// 内存剖析仓库实现
pub struct InMemoryProfileRepository {
    profiles: Arc<RwLock<HashMap<String, TableProfile>>>,
}

impl InMemoryProfileRepository {
    pub fn new() -> Self {
        Self {
            profiles: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

impl Default for InMemoryProfileRepository {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ProfileRepository for InMemoryProfileRepository {
    async fn upsert(&self, profile: TableProfile) -> Result<TableProfile, RepositoryError> {
        let mut profiles = self.profiles.write().await;
        profiles.insert(profile.id.clone(), profile.clone());
        Ok(profile)
    }

    async fn get(&self, id: &str) -> Result<Option<TableProfile>, RepositoryError> {
        let profiles = self.profiles.read().await;
        Ok(profiles.get(id).cloned())
    }

    async fn get_latest_by_table(
        &self,
        datasource_id: &str,
        table_name: &str,
    ) -> Result<Option<TableProfile>, RepositoryError> {
        let profiles = self.profiles.read().await;
        let latest = profiles
            .values()
            .filter(|p| p.datasource_id == datasource_id && p.table_name == table_name)
            .max_by_key(|p| p.profiled_at)
            .cloned();
        Ok(latest)
    }

    async fn list_by_tenant(&self, tenant_id: &str) -> Result<Vec<TableProfile>, RepositoryError> {
        let profiles = self.profiles.read().await;
        let result: Vec<_> = profiles
            .values()
            .filter(|p| p.tenant_id == tenant_id)
            .cloned()
            .collect();
        Ok(result)
    }

    async fn list_by_datasource(
        &self,
        tenant_id: &str,
        datasource_id: &str,
    ) -> Result<Vec<TableProfile>, RepositoryError> {
        let profiles = self.profiles.read().await;
        let result: Vec<_> = profiles
            .values()
            .filter(|p| p.tenant_id == tenant_id && p.datasource_id == datasource_id)
            .cloned()
            .collect();
        Ok(result)
    }

    async fn get_history(
        &self,
        datasource_id: &str,
        table_name: &str,
        limit: usize,
    ) -> Result<Vec<TableProfile>, RepositoryError> {
        let profiles = self.profiles.read().await;
        let mut history: Vec<_> = profiles
            .values()
            .filter(|p| p.datasource_id == datasource_id && p.table_name == table_name)
            .cloned()
            .collect();
        history.sort_by(|a, b| b.profiled_at.cmp(&a.profiled_at));
        history.truncate(limit);
        Ok(history)
    }

    async fn delete(&self, id: &str) -> Result<bool, RepositoryError> {
        let mut profiles = self.profiles.write().await;
        Ok(profiles.remove(id).is_some())
    }
}

// ============================================================================
// Repository Factory
// ============================================================================

/// 仓库工厂，用于创建和管理仓库实例
pub struct RepositoryFactory {
    rule_repository: Arc<dyn RuleRepository>,
    job_repository: Arc<dyn JobRepository>,
    issue_repository: Arc<dyn IssueRepository>,
    score_repository: Arc<dyn ScoreRepository>,
    profile_repository: Arc<dyn ProfileRepository>,
}

impl RepositoryFactory {
    /// 创建内存仓库工厂
    pub fn in_memory() -> Self {
        Self {
            rule_repository: Arc::new(InMemoryRuleRepository::new()),
            job_repository: Arc::new(InMemoryJobRepository::new()),
            issue_repository: Arc::new(InMemoryIssueRepository::new()),
            score_repository: Arc::new(InMemoryScoreRepository::new()),
            profile_repository: Arc::new(InMemoryProfileRepository::new()),
        }
    }

    /// 获取规则仓库
    pub fn rules(&self) -> Arc<dyn RuleRepository> {
        self.rule_repository.clone()
    }

    /// 获取作业仓库
    pub fn jobs(&self) -> Arc<dyn JobRepository> {
        self.job_repository.clone()
    }

    /// 获取问题仓库
    pub fn issues(&self) -> Arc<dyn IssueRepository> {
        self.issue_repository.clone()
    }

    /// 获取评分仓库
    pub fn scores(&self) -> Arc<dyn ScoreRepository> {
        self.score_repository.clone()
    }

    /// 获取剖析仓库
    pub fn profiles(&self) -> Arc<dyn ProfileRepository> {
        self.profile_repository.clone()
    }
}

impl Default for RepositoryFactory {
    fn default() -> Self {
        Self::in_memory()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{IssueType, JobSchedule, RuleConfig, RuleTarget, RuleType, Severity};

    #[tokio::test]
    async fn test_rule_repository_crud() {
        let repo = InMemoryRuleRepository::new();

        let rule = QualityRule {
            id: "rule-1".to_string(),
            name: "Test Rule".to_string(),
            description: None,
            tenant_id: "tenant-1".to_string(),
            rule_type: RuleType::Completeness,
            target: RuleTarget {
                datasource_id: "ds-1".to_string(),
                table_name: Some("users".to_string()),
                column_name: Some("email".to_string()),
                schema_name: None,
            },
            config: RuleConfig::NotNull,
            severity: Severity::Error,
            enabled: true,
            tags: vec![],
            created_at: Utc::now(),
            updated_at: Utc::now(),
            created_by: "system".to_string(),
        };

        // Create
        let created = repo.create(rule.clone()).await.unwrap();
        assert_eq!(created.id, "rule-1");

        // Get
        let fetched = repo.get("rule-1").await.unwrap().unwrap();
        assert_eq!(fetched.name, "Test Rule");

        // List
        let list = repo.list_by_tenant("tenant-1").await.unwrap();
        assert_eq!(list.len(), 1);

        // Delete
        let deleted = repo.delete("rule-1").await.unwrap();
        assert!(deleted);

        let fetched = repo.get("rule-1").await.unwrap();
        assert!(fetched.is_none());
    }

    #[tokio::test]
    async fn test_job_repository_crud() {
        let repo = InMemoryJobRepository::new();

        let job = QualityJob {
            id: "job-1".to_string(),
            name: "Test Job".to_string(),
            description: None,
            tenant_id: "tenant-1".to_string(),
            rule_ids: vec!["rule-1".to_string()],
            schedule: JobSchedule::Cron {
                expression: "0 * * * *".to_string(),
            },
            enabled: true,
            notification_config: None,
            last_run_at: None,
            next_run_at: None,
            status: JobStatus::Idle,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };

        let created = repo.create(job.clone()).await.unwrap();
        assert_eq!(created.id, "job-1");

        let enabled = repo.list_enabled().await.unwrap();
        assert_eq!(enabled.len(), 1);
    }

    #[tokio::test]
    async fn test_issue_repository_crud() {
        let repo = InMemoryIssueRepository::new();

        let issue = QualityIssue {
            id: "issue-1".to_string(),
            tenant_id: "tenant-1".to_string(),
            rule_id: "rule-1".to_string(),
            execution_id: "exec-1".to_string(),
            issue_type: IssueType::MissingData,
            severity: Severity::Error,
            status: IssueStatus::Open,
            target: RuleTarget {
                datasource_id: "ds-1".to_string(),
                table_name: Some("users".to_string()),
                column_name: Some("email".to_string()),
                schema_name: None,
            },
            description: "Found 10 null values".to_string(),
            affected_records: 10,
            sample_data: vec![],
            resolution: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            resolved_at: None,
            assigned_to: None,
        };

        let created = repo.create(issue.clone()).await.unwrap();
        assert_eq!(created.id, "issue-1");

        let open_count = repo.count_open("tenant-1").await.unwrap();
        assert_eq!(open_count, 1);
    }

    #[tokio::test]
    async fn test_repository_factory() {
        let factory = RepositoryFactory::in_memory();

        let rules = factory.rules();
        let jobs = factory.jobs();
        let issues = factory.issues();
        let scores = factory.scores();
        let profiles = factory.profiles();

        // 验证所有仓库都可用
        assert!(rules.list_by_tenant("test").await.is_ok());
        assert!(jobs.list_by_tenant("test").await.is_ok());
        assert!(issues.list_by_tenant("test").await.is_ok());
        assert!(scores.list_by_tenant("test").await.is_ok());
        assert!(profiles.list_by_tenant("test").await.is_ok());
    }
}
