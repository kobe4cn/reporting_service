//! 质量服务业务逻辑层
//!
//! 协调规则执行、剖析、评分和问题管理

use crate::models::*;
use crate::profiling::{DataProfiler, ProfilingError};
use crate::rules::{RuleEngine, RuleError};
use crate::scoring::{QualityScorer, ScoringError};
use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::RwLock;

/// 质量服务错误
#[derive(Debug, Error)]
pub enum QualityError {
    #[error("规则未找到: {0}")]
    RuleNotFound(String),

    #[error("作业未找到: {0}")]
    JobNotFound(String),

    #[error("问题未找到: {0}")]
    IssueNotFound(String),

    #[error("规则执行失败: {0}")]
    RuleExecutionError(#[from] RuleError),

    #[error("剖析失败: {0}")]
    ProfilingError(#[from] ProfilingError),

    #[error("评分失败: {0}")]
    ScoringError(#[from] ScoringError),

    #[error("无效操作: {0}")]
    InvalidOperation(String),
}

/// 质量服务
pub struct QualityService {
    rules: Arc<RwLock<HashMap<String, QualityRule>>>,
    jobs: Arc<RwLock<HashMap<String, QualityJob>>>,
    issues: Arc<RwLock<HashMap<String, QualityIssue>>>,
    scores: Arc<RwLock<HashMap<String, QualityScore>>>,
    profiles: Arc<RwLock<HashMap<String, TableProfile>>>,
    rule_engine: RuleEngine,
    profiler: DataProfiler,
    scorer: QualityScorer,
}

impl QualityService {
    pub fn new() -> Self {
        Self {
            rules: Arc::new(RwLock::new(HashMap::new())),
            jobs: Arc::new(RwLock::new(HashMap::new())),
            issues: Arc::new(RwLock::new(HashMap::new())),
            scores: Arc::new(RwLock::new(HashMap::new())),
            profiles: Arc::new(RwLock::new(HashMap::new())),
            rule_engine: RuleEngine::new(),
            profiler: DataProfiler::new(),
            scorer: QualityScorer::default(),
        }
    }

    // ==================== 规则管理 ====================

    /// 创建规则
    pub async fn create_rule(&self, rule: QualityRule) -> Result<QualityRule, QualityError> {
        // 验证规则配置
        self.rule_engine.validate_rule(&rule)?;

        let mut rules = self.rules.write().await;
        rules.insert(rule.id.clone(), rule.clone());

        Ok(rule)
    }

    /// 获取规则
    pub async fn get_rule(&self, id: &str) -> Result<Option<QualityRule>, QualityError> {
        let rules = self.rules.read().await;
        Ok(rules.get(id).cloned())
    }

    /// 列出规则
    pub async fn list_rules(&self, tenant_id: &str) -> Result<Vec<QualityRule>, QualityError> {
        let rules = self.rules.read().await;
        Ok(rules
            .values()
            .filter(|r| r.tenant_id == tenant_id)
            .cloned()
            .collect())
    }

    /// 更新规则
    pub async fn update_rule(&self, rule: QualityRule) -> Result<QualityRule, QualityError> {
        let mut rules = self.rules.write().await;
        let id = &rule.id;
        if !rules.contains_key(id) {
            return Err(QualityError::RuleNotFound(id.to_string()));
        }
        rules.insert(id.clone(), rule.clone());
        Ok(rule)
    }

    /// 删除规则
    pub async fn delete_rule(&self, id: &str) -> Result<bool, QualityError> {
        let mut rules = self.rules.write().await;
        Ok(rules.remove(id).is_some())
    }

    /// 启用规则
    pub async fn enable_rule(&self, id: &str) -> Result<QualityRule, QualityError> {
        let mut rules = self.rules.write().await;
        let rule = rules
            .get_mut(id)
            .ok_or_else(|| QualityError::RuleNotFound(id.to_string()))?;
        rule.enabled = true;
        rule.updated_at = chrono::Utc::now();
        Ok(rule.clone())
    }

    /// 禁用规则
    pub async fn disable_rule(&self, id: &str) -> Result<QualityRule, QualityError> {
        let mut rules = self.rules.write().await;
        let rule = rules
            .get_mut(id)
            .ok_or_else(|| QualityError::RuleNotFound(id.to_string()))?;
        rule.enabled = false;
        rule.updated_at = chrono::Utc::now();
        Ok(rule.clone())
    }

    /// 验证规则配置
    pub fn validate_rule_config(&self, _config: &RuleConfig) -> bool {
        // 基本验证，实际实现中可以添加更多验证逻辑
        true
    }

    // ==================== 规则执行 ====================

    /// 执行规则
    pub async fn execute_rules(
        &self,
        rule_ids: &[String],
        data: &[serde_json::Value],
    ) -> Result<Vec<RuleExecutionResult>, QualityError> {
        let rules = self.rules.read().await;

        let rules_to_execute: Vec<QualityRule> = rule_ids
            .iter()
            .filter_map(|id| rules.get(id).cloned())
            .filter(|r| r.enabled)
            .collect();

        drop(rules);

        let results = self
            .rule_engine
            .execute_rules(&rules_to_execute, data, false)
            .await;

        // 处理结果，创建问题
        let mut execution_results = Vec::new();
        for result in results {
            match result {
                Ok(exec_result) => {
                    if !exec_result.passed {
                        // 查找规则以获取完整信息
                        if let Some(rule) = rules_to_execute
                            .iter()
                            .find(|r| r.id == exec_result.rule_id)
                        {
                            self.create_issue_from_result(&exec_result, rule).await?;
                        }
                    }
                    execution_results.push(exec_result);
                }
                Err(e) => return Err(e.into()),
            }
        }

        Ok(execution_results)
    }

    /// 从执行结果创建问题
    async fn create_issue_from_result(
        &self,
        result: &RuleExecutionResult,
        rule: &QualityRule,
    ) -> Result<QualityIssue, QualityError> {
        let issue_type = match rule.rule_type {
            RuleType::Completeness => IssueType::MissingData,
            RuleType::Uniqueness => IssueType::DuplicateData,
            RuleType::Validity => IssueType::InvalidFormat,
            RuleType::Consistency => IssueType::ReferenceViolation,
            RuleType::Timeliness => IssueType::StaleData,
            RuleType::Accuracy => IssueType::Anomaly,
            RuleType::Custom => IssueType::Custom,
        };

        let now = chrono::Utc::now();
        let issue = QualityIssue {
            id: uuid::Uuid::new_v4().to_string(),
            tenant_id: rule.tenant_id.clone(),
            rule_id: rule.id.clone(),
            execution_id: result.execution_id.clone(),
            issue_type,
            severity: rule.severity,
            status: IssueStatus::Open,
            target: rule.target.clone(),
            description: format!(
                "Rule '{}' failed with {:.2}% pass rate ({} of {} records failed)",
                rule.name, result.pass_rate, result.failed_records, result.total_records
            ),
            affected_records: result.failed_records,
            sample_data: result.failed_samples.clone(),
            resolution: None,
            created_at: now,
            updated_at: now,
            resolved_at: None,
            assigned_to: None,
        };

        let mut issues = self.issues.write().await;
        issues.insert(issue.id.clone(), issue.clone());

        Ok(issue)
    }

    // ==================== 数据剖析 ====================

    /// 执行数据剖析
    pub async fn profile_table(
        &self,
        config: ProfilingConfig,
        data: &[serde_json::Value],
    ) -> Result<TableProfile, QualityError> {
        let columns = config.columns.as_deref();
        let profile = self.profiler.profile_table(
            &config.datasource_id,
            &config.table_name,
            data,
            columns,
        )?;

        // 缓存剖析结果
        let mut profiles = self.profiles.write().await;
        profiles.insert(profile.profile_id.clone(), profile.clone());

        Ok(profile)
    }

    /// 生成质量报告
    pub async fn generate_report(
        &self,
        tenant_id: &str,
        period_start: chrono::DateTime<chrono::Utc>,
        period_end: chrono::DateTime<chrono::Utc>,
    ) -> Result<QualityReport, QualityError> {
        let scores = self.scores.read().await;
        let issues = self.issues.read().await;

        let tenant_scores: Vec<QualityScore> = scores.values().cloned().collect();
        let tenant_issues: Vec<QualityIssue> = issues
            .values()
            .filter(|i| i.tenant_id == tenant_id)
            .cloned()
            .collect();

        drop(scores);
        drop(issues);

        Ok(self.scorer.generate_report(
            tenant_id,
            &tenant_scores,
            &tenant_issues,
            period_start,
            period_end,
        ))
    }

    // ==================== 问题管理 ====================

    /// 获取问题
    pub async fn get_issue(&self, id: &str) -> Result<Option<QualityIssue>, QualityError> {
        let issues = self.issues.read().await;
        Ok(issues.get(id).cloned())
    }

    /// 列出问题
    pub async fn list_issues(&self, tenant_id: &str) -> Result<Vec<QualityIssue>, QualityError> {
        let issues = self.issues.read().await;
        Ok(issues
            .values()
            .filter(|i| i.tenant_id == tenant_id)
            .cloned()
            .collect())
    }

    /// 更新问题
    pub async fn update_issue(&self, issue: QualityIssue) -> Result<QualityIssue, QualityError> {
        let mut issues = self.issues.write().await;
        let id = &issue.id;
        if !issues.contains_key(id) {
            return Err(QualityError::IssueNotFound(id.to_string()));
        }
        issues.insert(id.clone(), issue.clone());
        Ok(issue)
    }

    // ==================== 作业管理 ====================

    /// 创建作业
    pub async fn create_job(&self, job: QualityJob) -> Result<QualityJob, QualityError> {
        let mut jobs = self.jobs.write().await;
        jobs.insert(job.id.clone(), job.clone());
        Ok(job)
    }

    /// 获取作业
    pub async fn get_job(&self, id: &str) -> Result<Option<QualityJob>, QualityError> {
        let jobs = self.jobs.read().await;
        Ok(jobs.get(id).cloned())
    }

    /// 列出作业
    pub async fn list_jobs(&self, tenant_id: &str) -> Result<Vec<QualityJob>, QualityError> {
        let jobs = self.jobs.read().await;
        Ok(jobs
            .values()
            .filter(|j| j.tenant_id == tenant_id)
            .cloned()
            .collect())
    }

    /// 删除作业
    pub async fn delete_job(&self, id: &str) -> Result<bool, QualityError> {
        let mut jobs = self.jobs.write().await;
        Ok(jobs.remove(id).is_some())
    }

    /// 更新作业
    pub async fn update_job(&self, job: QualityJob) -> Result<QualityJob, QualityError> {
        let mut jobs = self.jobs.write().await;
        let id = &job.id;
        if !jobs.contains_key(id) {
            return Err(QualityError::JobNotFound(id.to_string()));
        }
        jobs.insert(id.clone(), job.clone());
        Ok(job)
    }

    /// 启用作业
    pub async fn enable_job(&self, id: &str) -> Result<QualityJob, QualityError> {
        let mut jobs = self.jobs.write().await;
        let job = jobs
            .get_mut(id)
            .ok_or_else(|| QualityError::JobNotFound(id.to_string()))?;
        job.enabled = true;
        job.updated_at = chrono::Utc::now();
        Ok(job.clone())
    }

    /// 禁用作业
    pub async fn disable_job(&self, id: &str) -> Result<QualityJob, QualityError> {
        let mut jobs = self.jobs.write().await;
        let job = jobs
            .get_mut(id)
            .ok_or_else(|| QualityError::JobNotFound(id.to_string()))?;
        job.enabled = false;
        job.updated_at = chrono::Utc::now();
        Ok(job.clone())
    }

    // ==================== 问题管理 ====================

    /// 创建问题
    pub async fn create_issue(&self, issue: QualityIssue) -> Result<QualityIssue, QualityError> {
        let mut issues = self.issues.write().await;
        issues.insert(issue.id.clone(), issue.clone());
        Ok(issue)
    }

    /// 删除问题
    pub async fn delete_issue(&self, id: &str) -> Result<bool, QualityError> {
        let mut issues = self.issues.write().await;
        Ok(issues.remove(id).is_some())
    }

    /// 确认问题
    pub async fn acknowledge_issue(&self, id: &str) -> Result<QualityIssue, QualityError> {
        let mut issues = self.issues.write().await;
        let issue = issues
            .get_mut(id)
            .ok_or_else(|| QualityError::IssueNotFound(id.to_string()))?;
        issue.status = IssueStatus::Acknowledged;
        issue.updated_at = chrono::Utc::now();
        Ok(issue.clone())
    }

    /// 解决问题
    pub async fn resolve_issue(
        &self,
        id: &str,
        resolution: Option<String>,
    ) -> Result<QualityIssue, QualityError> {
        let mut issues = self.issues.write().await;
        let issue = issues
            .get_mut(id)
            .ok_or_else(|| QualityError::IssueNotFound(id.to_string()))?;
        issue.status = IssueStatus::Resolved;
        if let Some(desc) = resolution {
            issue.resolution = Some(IssueResolution {
                resolution_type: ResolutionType::DataFixed,
                description: desc,
                resolved_by: "system".to_string(),
                resolved_at: chrono::Utc::now(),
            });
        }
        issue.resolved_at = Some(chrono::Utc::now());
        issue.updated_at = chrono::Utc::now();
        Ok(issue.clone())
    }

    /// 重新打开问题
    pub async fn reopen_issue(&self, id: &str) -> Result<QualityIssue, QualityError> {
        let mut issues = self.issues.write().await;
        let issue = issues
            .get_mut(id)
            .ok_or_else(|| QualityError::IssueNotFound(id.to_string()))?;
        issue.status = IssueStatus::Open;
        issue.resolution = None;
        issue.resolved_at = None;
        issue.updated_at = chrono::Utc::now();
        Ok(issue.clone())
    }

    // ==================== 数据剖析 ====================

    /// 剖析数据
    pub async fn profile_data(
        &self,
        tenant_id: &str,
        datasource_id: &str,
        table_name: &str,
        columns: Option<&[String]>,
        data: &[serde_json::Value],
    ) -> Result<TableProfile, QualityError> {
        let config = ProfilingConfig {
            datasource_id: datasource_id.to_string(),
            table_name: table_name.to_string(),
            columns: columns.map(|c| c.to_vec()),
            sample_size: None,
            include_stats: true,
            include_patterns: true,
            include_distribution: true,
        };
        let mut profile = self.profiler.profile_table(
            &config.datasource_id,
            &config.table_name,
            data,
            config.columns.as_deref(),
        )?;
        profile.tenant_id = tenant_id.to_string();

        // 缓存剖析结果
        let mut profiles = self.profiles.write().await;
        profiles.insert(profile.profile_id.clone(), profile.clone());

        Ok(profile)
    }

    /// 获取剖析结果
    pub async fn get_profile(
        &self,
        profile_id: &str,
    ) -> Result<Option<TableProfile>, QualityError> {
        let profiles = self.profiles.read().await;
        Ok(profiles.get(profile_id).cloned())
    }

    /// 列出剖析结果
    pub async fn list_profiles(&self, tenant_id: &str) -> Result<Vec<TableProfile>, QualityError> {
        let profiles = self.profiles.read().await;
        Ok(profiles
            .values()
            .filter(|p| p.tenant_id == tenant_id)
            .cloned()
            .collect())
    }

    // ==================== 评分管理 ====================

    /// 获取评分
    pub async fn get_score(&self, score_id: &str) -> Result<Option<QualityScore>, QualityError> {
        let scores = self.scores.read().await;
        Ok(scores.get(score_id).cloned())
    }

    /// 列出评分
    pub async fn list_scores(&self, tenant_id: &str) -> Result<Vec<QualityScore>, QualityError> {
        let scores = self.scores.read().await;
        Ok(scores
            .values()
            .filter(|s| s.tenant_id == tenant_id)
            .cloned()
            .collect())
    }

    /// 运行作业 (不带数据，使用空数据执行)
    pub async fn run_job(&self, id: &str) -> Result<Vec<RuleExecutionResult>, QualityError> {
        let mut jobs = self.jobs.write().await;
        let job = jobs
            .get_mut(id)
            .ok_or_else(|| QualityError::JobNotFound(id.to_string()))?;

        let started_at = chrono::Utc::now();
        job.last_run_at = Some(started_at);
        job.status = JobStatus::Running;
        let rule_ids = job.rule_ids.clone();
        drop(jobs);

        // 执行规则（使用空数据）
        let results = self.execute_rules(&rule_ids, &[]).await?;

        // 更新作业状态
        let mut jobs = self.jobs.write().await;
        if let Some(job) = jobs.get_mut(id) {
            job.status = JobStatus::Idle;
        }

        Ok(results)
    }

    /// 计算评分（带完整参数）
    pub async fn calculate_score(
        &self,
        tenant_id: &str,
        target_id: &str,
        target_type: ScoreTargetType,
        rule_ids: &[String],
        data: &[serde_json::Value],
    ) -> Result<QualityScore, QualityError> {
        // 执行规则获取结果
        let execution_results = self.execute_rules(rule_ids, data).await?;

        let rules = self.rules.read().await;
        let rules_vec: Vec<QualityRule> = rules.values().cloned().collect();
        drop(rules);

        // 获取之前的评分
        let scores = self.scores.read().await;
        let previous_score = scores.get(target_id);

        let mut score = self.scorer.calculate_score(
            target_id,
            target_type,
            &execution_results,
            &rules_vec,
            previous_score,
        )?;
        score.tenant_id = tenant_id.to_string();

        drop(scores);

        // 保存评分
        let mut scores = self.scores.write().await;
        scores.insert(score.id.clone(), score.clone());

        Ok(score)
    }
}

impl Default for QualityService {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_create_rule() {
        let service = QualityService::new();

        let rule = QualityRule {
            id: uuid::Uuid::new_v4().to_string(),
            tenant_id: "tenant-1".to_string(),
            name: "Test Rule".to_string(),
            description: Some("A test rule".to_string()),
            rule_type: RuleType::Completeness,
            target: RuleTarget {
                datasource_id: "ds-1".to_string(),
                table_name: Some("users".to_string()),
                column_name: Some("name".to_string()),
                schema_name: None,
            },
            config: RuleConfig::NotNull,
            severity: Severity::Error,
            enabled: true,
            tags: vec![],
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            created_by: "user-1".to_string(),
        };

        let created = service.create_rule(rule).await.unwrap();

        assert_eq!(created.name, "Test Rule");
        assert!(created.enabled);

        let fetched = service.get_rule(&created.id).await.unwrap();
        assert!(fetched.is_some());
    }

    #[tokio::test]
    async fn test_execute_rules() {
        let service = QualityService::new();

        let rule = QualityRule {
            id: uuid::Uuid::new_v4().to_string(),
            tenant_id: "tenant-1".to_string(),
            name: "Completeness Check".to_string(),
            description: None,
            rule_type: RuleType::Completeness,
            target: RuleTarget {
                datasource_id: "ds-1".to_string(),
                table_name: Some("users".to_string()),
                column_name: Some("name".to_string()),
                schema_name: None,
            },
            config: RuleConfig::NotNull,
            severity: Severity::Error,
            enabled: true,
            tags: vec![],
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            created_by: "user-1".to_string(),
        };

        let created = service.create_rule(rule).await.unwrap();

        let data = vec![
            serde_json::json!({"name": "Alice"}),
            serde_json::json!({"name": "Bob"}),
            serde_json::json!({"name": null}),
        ];

        let rule_ids = vec![created.id];
        let results = service.execute_rules(&rule_ids, &data).await.unwrap();
        assert_eq!(results.len(), 1);
        assert!(!results[0].passed);
    }

    #[tokio::test]
    async fn test_profile_data() {
        let service = QualityService::new();

        let data = vec![
            serde_json::json!({"id": 1, "name": "Alice", "age": 25}),
            serde_json::json!({"id": 2, "name": "Bob", "age": 30}),
        ];

        let profile = service
            .profile_data("tenant-1", "ds-1", "users", None, &data)
            .await
            .unwrap();
        assert_eq!(profile.row_count, 2);
        assert_eq!(profile.column_count, 3);
    }
}
