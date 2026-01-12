//! 报表数据访问层
//!
//! 提供报表、模板、执行记录的持久化存储

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::models::{
    Report, ReportExecution, ReportStatus, ReportTemplate, Subscription, ExecutionStatus,
};

/// 仓库错误
#[derive(Debug, thiserror::Error)]
pub enum RepositoryError {
    #[error("记录不存在: {0}")]
    NotFound(String),
    #[error("记录已存在: {0}")]
    AlreadyExists(String),
    #[error("数据库错误: {0}")]
    DatabaseError(String),
    #[error("验证错误: {0}")]
    ValidationError(String),
}

/// 报表仓库
pub struct ReportRepository {
    storage: RwLock<HashMap<String, Report>>,
}

impl ReportRepository {
    pub fn new() -> Self {
        Self {
            storage: RwLock::new(HashMap::new()),
        }
    }

    /// 创建报表
    pub async fn create(&self, report: Report) -> Result<Report, RepositoryError> {
        let mut storage = self.storage.write().await;

        if storage.contains_key(&report.id) {
            return Err(RepositoryError::AlreadyExists(report.id));
        }

        storage.insert(report.id.clone(), report.clone());
        Ok(report)
    }

    /// 获取报表
    pub async fn get(&self, id: &str) -> Result<Report, RepositoryError> {
        let storage = self.storage.read().await;
        storage
            .get(id)
            .cloned()
            .ok_or_else(|| RepositoryError::NotFound(id.to_string()))
    }

    /// 更新报表
    pub async fn update(&self, report: Report) -> Result<Report, RepositoryError> {
        let mut storage = self.storage.write().await;

        if !storage.contains_key(&report.id) {
            return Err(RepositoryError::NotFound(report.id));
        }

        storage.insert(report.id.clone(), report.clone());
        Ok(report)
    }

    /// 删除报表
    pub async fn delete(&self, id: &str) -> Result<(), RepositoryError> {
        let mut storage = self.storage.write().await;

        if storage.remove(id).is_none() {
            return Err(RepositoryError::NotFound(id.to_string()));
        }

        Ok(())
    }

    /// 列出租户的所有报表
    pub async fn list_by_tenant(&self, tenant_id: &str) -> Vec<Report> {
        let storage = self.storage.read().await;
        storage
            .values()
            .filter(|r| r.tenant_id == tenant_id)
            .cloned()
            .collect()
    }

    /// 搜索报表
    pub async fn search(&self, query: &ReportSearchQuery) -> ReportSearchResult {
        let storage = self.storage.read().await;

        let mut reports: Vec<Report> = storage
            .values()
            .filter(|r| {
                // 租户过滤
                if let Some(ref tenant_id) = query.tenant_id {
                    if r.tenant_id != *tenant_id {
                        return false;
                    }
                }

                // 名称搜索
                if let Some(ref name) = query.name {
                    if !r.name.to_lowercase().contains(&name.to_lowercase()) {
                        return false;
                    }
                }

                // 状态过滤
                if let Some(ref status) = query.status {
                    if !matches!(
                        (&r.status, status),
                        (ReportStatus::Draft, ReportStatus::Draft)
                            | (ReportStatus::Active, ReportStatus::Active)
                            | (ReportStatus::Paused, ReportStatus::Paused)
                            | (ReportStatus::Archived, ReportStatus::Archived)
                    ) {
                        return false;
                    }
                }

                // 创建者过滤
                if let Some(ref created_by) = query.created_by {
                    if r.created_by != *created_by {
                        return false;
                    }
                }

                true
            })
            .cloned()
            .collect();

        let total = reports.len() as u64;

        // 排序
        match query.sort_by.as_deref() {
            Some("name") => reports.sort_by(|a, b| a.name.cmp(&b.name)),
            Some("created_at") => reports.sort_by(|a, b| b.created_at.cmp(&a.created_at)),
            Some("updated_at") => reports.sort_by(|a, b| b.updated_at.cmp(&a.updated_at)),
            _ => reports.sort_by(|a, b| b.created_at.cmp(&a.created_at)),
        }

        if query.sort_desc {
            reports.reverse();
        }

        // 分页
        let page = query.page.unwrap_or(1).max(1);
        let page_size = query.page_size.unwrap_or(20).min(100);
        let start = ((page - 1) * page_size) as usize;
        let end = (start + page_size as usize).min(reports.len());

        let items = if start < reports.len() {
            reports[start..end].to_vec()
        } else {
            vec![]
        };

        ReportSearchResult {
            items,
            total,
            page,
            page_size,
            total_pages: ((total as f64) / (page_size as f64)).ceil() as u32,
        }
    }

    /// 获取需要调度的报表
    pub async fn get_scheduled_reports(&self) -> Vec<Report> {
        let storage = self.storage.read().await;
        storage
            .values()
            .filter(|r| {
                matches!(r.status, ReportStatus::Active)
                    && r.schedule.as_ref().map(|s| s.enabled).unwrap_or(false)
            })
            .cloned()
            .collect()
    }

    /// 更新报表状态
    pub async fn update_status(
        &self,
        id: &str,
        status: ReportStatus,
    ) -> Result<Report, RepositoryError> {
        let mut storage = self.storage.write().await;

        let report = storage
            .get_mut(id)
            .ok_or_else(|| RepositoryError::NotFound(id.to_string()))?;

        report.status = status;
        report.updated_at = chrono::Utc::now();

        Ok(report.clone())
    }
}

impl Default for ReportRepository {
    fn default() -> Self {
        Self::new()
    }
}

/// 报表搜索查询
#[derive(Debug, Default)]
pub struct ReportSearchQuery {
    pub tenant_id: Option<String>,
    pub name: Option<String>,
    pub status: Option<ReportStatus>,
    pub created_by: Option<String>,
    pub sort_by: Option<String>,
    pub sort_desc: bool,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

/// 报表搜索结果
#[derive(Debug)]
pub struct ReportSearchResult {
    pub items: Vec<Report>,
    pub total: u64,
    pub page: u32,
    pub page_size: u32,
    pub total_pages: u32,
}

/// 执行记录仓库
pub struct ExecutionRepository {
    storage: RwLock<HashMap<String, ReportExecution>>,
    by_report: RwLock<HashMap<String, Vec<String>>>,
    max_per_report: usize,
}

impl ExecutionRepository {
    pub fn new(max_per_report: usize) -> Self {
        Self {
            storage: RwLock::new(HashMap::new()),
            by_report: RwLock::new(HashMap::new()),
            max_per_report,
        }
    }

    /// 创建执行记录
    pub async fn create(&self, execution: ReportExecution) -> Result<ReportExecution, RepositoryError> {
        let mut storage = self.storage.write().await;
        let mut by_report = self.by_report.write().await;

        if storage.contains_key(&execution.id) {
            return Err(RepositoryError::AlreadyExists(execution.id));
        }

        // 添加到按报表索引
        let report_executions = by_report
            .entry(execution.report_id.clone())
            .or_insert_with(Vec::new);

        report_executions.push(execution.id.clone());

        // 限制每个报表的执行记录数
        while report_executions.len() > self.max_per_report {
            if let Some(old_id) = report_executions.first().cloned() {
                report_executions.remove(0);
                storage.remove(&old_id);
            }
        }

        storage.insert(execution.id.clone(), execution.clone());
        Ok(execution)
    }

    /// 获取执行记录
    pub async fn get(&self, id: &str) -> Result<ReportExecution, RepositoryError> {
        let storage = self.storage.read().await;
        storage
            .get(id)
            .cloned()
            .ok_or_else(|| RepositoryError::NotFound(id.to_string()))
    }

    /// 更新执行记录
    pub async fn update(&self, execution: ReportExecution) -> Result<ReportExecution, RepositoryError> {
        let mut storage = self.storage.write().await;

        if !storage.contains_key(&execution.id) {
            return Err(RepositoryError::NotFound(execution.id));
        }

        storage.insert(execution.id.clone(), execution.clone());
        Ok(execution)
    }

    /// 获取报表的执行记录
    pub async fn get_by_report(
        &self,
        report_id: &str,
        limit: Option<usize>,
    ) -> Vec<ReportExecution> {
        let storage = self.storage.read().await;
        let by_report = self.by_report.read().await;

        let execution_ids = match by_report.get(report_id) {
            Some(ids) => ids,
            None => return vec![],
        };

        let mut executions: Vec<ReportExecution> = execution_ids
            .iter()
            .filter_map(|id| storage.get(id).cloned())
            .collect();

        // 按时间倒序
        executions.sort_by(|a, b| b.started_at.cmp(&a.started_at));

        // 限制数量
        if let Some(limit) = limit {
            executions.truncate(limit);
        }

        executions
    }

    /// 获取最近的执行记录
    pub async fn get_recent(&self, limit: usize) -> Vec<ReportExecution> {
        let storage = self.storage.read().await;

        let mut executions: Vec<ReportExecution> = storage.values().cloned().collect();
        executions.sort_by(|a, b| b.started_at.cmp(&a.started_at));
        executions.truncate(limit);

        executions
    }

    /// 获取正在运行的执行
    pub async fn get_running(&self) -> Vec<ReportExecution> {
        let storage = self.storage.read().await;

        storage
            .values()
            .filter(|e| matches!(e.status, ExecutionStatus::Running | ExecutionStatus::Pending))
            .cloned()
            .collect()
    }

    /// 更新执行状态
    pub async fn update_status(
        &self,
        id: &str,
        status: ExecutionStatus,
        error: Option<String>,
    ) -> Result<ReportExecution, RepositoryError> {
        let mut storage = self.storage.write().await;

        let execution = storage
            .get_mut(id)
            .ok_or_else(|| RepositoryError::NotFound(id.to_string()))?;

        execution.status = status;
        execution.error = error;

        if matches!(
            execution.status,
            ExecutionStatus::Completed | ExecutionStatus::Failed | ExecutionStatus::Cancelled
        ) {
            let now = chrono::Utc::now();
            execution.completed_at = Some(now);
            execution.duration_ms = Some(
                (now - execution.started_at).num_milliseconds() as u64,
            );
        }

        Ok(execution.clone())
    }

    /// 统计报表执行情况
    pub async fn get_stats(&self, report_id: &str) -> ExecutionStats {
        let storage = self.storage.read().await;
        let by_report = self.by_report.read().await;

        let execution_ids = match by_report.get(report_id) {
            Some(ids) => ids,
            None => {
                return ExecutionStats {
                    total: 0,
                    completed: 0,
                    failed: 0,
                    avg_duration_ms: None,
                    last_execution: None,
                };
            }
        };

        let executions: Vec<&ReportExecution> = execution_ids
            .iter()
            .filter_map(|id| storage.get(id))
            .collect();

        let total = executions.len() as u64;
        let completed = executions
            .iter()
            .filter(|e| matches!(e.status, ExecutionStatus::Completed))
            .count() as u64;
        let failed = executions
            .iter()
            .filter(|e| matches!(e.status, ExecutionStatus::Failed))
            .count() as u64;

        let durations: Vec<u64> = executions
            .iter()
            .filter_map(|e| e.duration_ms)
            .collect();

        let avg_duration_ms = if durations.is_empty() {
            None
        } else {
            Some(durations.iter().sum::<u64>() / durations.len() as u64)
        };

        let last_execution = executions
            .iter()
            .max_by_key(|e| e.started_at)
            .map(|e| e.started_at);

        ExecutionStats {
            total,
            completed,
            failed,
            avg_duration_ms,
            last_execution,
        }
    }
}

impl Default for ExecutionRepository {
    fn default() -> Self {
        Self::new(100)
    }
}

/// 执行统计
#[derive(Debug)]
pub struct ExecutionStats {
    pub total: u64,
    pub completed: u64,
    pub failed: u64,
    pub avg_duration_ms: Option<u64>,
    pub last_execution: Option<chrono::DateTime<chrono::Utc>>,
}

/// 模板仓库
pub struct TemplateRepository {
    storage: RwLock<HashMap<String, ReportTemplate>>,
}

impl TemplateRepository {
    pub fn new() -> Self {
        Self {
            storage: RwLock::new(HashMap::new()),
        }
    }

    /// 创建模板
    pub async fn create(&self, template: ReportTemplate) -> Result<ReportTemplate, RepositoryError> {
        let mut storage = self.storage.write().await;

        if storage.contains_key(&template.id) {
            return Err(RepositoryError::AlreadyExists(template.id));
        }

        storage.insert(template.id.clone(), template.clone());
        Ok(template)
    }

    /// 获取模板
    pub async fn get(&self, id: &str) -> Result<ReportTemplate, RepositoryError> {
        let storage = self.storage.read().await;
        storage
            .get(id)
            .cloned()
            .ok_or_else(|| RepositoryError::NotFound(id.to_string()))
    }

    /// 更新模板
    pub async fn update(&self, template: ReportTemplate) -> Result<ReportTemplate, RepositoryError> {
        let mut storage = self.storage.write().await;

        if !storage.contains_key(&template.id) {
            return Err(RepositoryError::NotFound(template.id));
        }

        storage.insert(template.id.clone(), template.clone());
        Ok(template)
    }

    /// 删除模板
    pub async fn delete(&self, id: &str) -> Result<(), RepositoryError> {
        let mut storage = self.storage.write().await;

        if storage.remove(id).is_none() {
            return Err(RepositoryError::NotFound(id.to_string()));
        }

        Ok(())
    }

    /// 列出租户的所有模板
    pub async fn list_by_tenant(&self, tenant_id: &str) -> Vec<ReportTemplate> {
        let storage = self.storage.read().await;
        storage
            .values()
            .filter(|t| t.tenant_id == tenant_id || t.is_system)
            .cloned()
            .collect()
    }

    /// 获取系统模板
    pub async fn get_system_templates(&self) -> Vec<ReportTemplate> {
        let storage = self.storage.read().await;
        storage.values().filter(|t| t.is_system).cloned().collect()
    }
}

impl Default for TemplateRepository {
    fn default() -> Self {
        Self::new()
    }
}

/// 订阅仓库
pub struct SubscriptionRepository {
    storage: RwLock<HashMap<String, Subscription>>,
}

impl SubscriptionRepository {
    pub fn new() -> Self {
        Self {
            storage: RwLock::new(HashMap::new()),
        }
    }

    /// 创建订阅
    pub async fn create(&self, subscription: Subscription) -> Result<Subscription, RepositoryError> {
        let mut storage = self.storage.write().await;

        if storage.contains_key(&subscription.id) {
            return Err(RepositoryError::AlreadyExists(subscription.id));
        }

        storage.insert(subscription.id.clone(), subscription.clone());
        Ok(subscription)
    }

    /// 获取订阅
    pub async fn get(&self, id: &str) -> Result<Subscription, RepositoryError> {
        let storage = self.storage.read().await;
        storage
            .get(id)
            .cloned()
            .ok_or_else(|| RepositoryError::NotFound(id.to_string()))
    }

    /// 更新订阅
    pub async fn update(&self, subscription: Subscription) -> Result<Subscription, RepositoryError> {
        let mut storage = self.storage.write().await;

        if !storage.contains_key(&subscription.id) {
            return Err(RepositoryError::NotFound(subscription.id));
        }

        storage.insert(subscription.id.clone(), subscription.clone());
        Ok(subscription)
    }

    /// 删除订阅
    pub async fn delete(&self, id: &str) -> Result<(), RepositoryError> {
        let mut storage = self.storage.write().await;

        if storage.remove(id).is_none() {
            return Err(RepositoryError::NotFound(id.to_string()));
        }

        Ok(())
    }

    /// 获取报表的订阅列表
    pub async fn get_by_report(&self, report_id: &str) -> Vec<Subscription> {
        let storage = self.storage.read().await;
        storage
            .values()
            .filter(|s| s.report_id == report_id)
            .cloned()
            .collect()
    }

    /// 获取用户的订阅列表
    pub async fn get_by_user(&self, user_id: &str) -> Vec<Subscription> {
        let storage = self.storage.read().await;
        storage
            .values()
            .filter(|s| s.user_id == user_id)
            .cloned()
            .collect()
    }

    /// 获取报表的活跃订阅
    pub async fn get_active_by_report(&self, report_id: &str) -> Vec<Subscription> {
        let storage = self.storage.read().await;
        storage
            .values()
            .filter(|s| s.report_id == report_id && s.enabled)
            .cloned()
            .collect()
    }

    /// 切换订阅状态
    pub async fn toggle(&self, id: &str) -> Result<Subscription, RepositoryError> {
        let mut storage = self.storage.write().await;

        let subscription = storage
            .get_mut(id)
            .ok_or_else(|| RepositoryError::NotFound(id.to_string()))?;

        subscription.enabled = !subscription.enabled;

        Ok(subscription.clone())
    }
}

impl Default for SubscriptionRepository {
    fn default() -> Self {
        Self::new()
    }
}

/// 仓库集合
pub struct Repositories {
    pub reports: Arc<ReportRepository>,
    pub executions: Arc<ExecutionRepository>,
    pub templates: Arc<TemplateRepository>,
    pub subscriptions: Arc<SubscriptionRepository>,
}

impl Repositories {
    pub fn new() -> Self {
        Self {
            reports: Arc::new(ReportRepository::new()),
            executions: Arc::new(ExecutionRepository::new(100)),
            templates: Arc::new(TemplateRepository::new()),
            subscriptions: Arc::new(SubscriptionRepository::new()),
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
    use crate::models::{ReportConfig, ReportType, ExportFormat, ExecutionTrigger};

    fn create_test_report(id: &str, tenant_id: &str) -> Report {
        Report {
            id: id.to_string(),
            name: format!("Report {}", id),
            description: None,
            tenant_id: tenant_id.to_string(),
            template_id: None,
            dashboard_id: None,
            report_type: ReportType::DataExport,
            config: ReportConfig {
                format: ExportFormat::Pdf,
                page_settings: None,
                filters: vec![],
                parameters: std::collections::HashMap::new(),
                included_widgets: None,
                time_range: None,
            },
            schedule: None,
            distribution: None,
            status: ReportStatus::Draft,
            created_by: "user_1".to_string(),
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        }
    }

    #[tokio::test]
    async fn test_report_crud() {
        let repo = ReportRepository::new();

        // Create
        let report = create_test_report("r1", "tenant_1");
        let created = repo.create(report.clone()).await.unwrap();
        assert_eq!(created.id, "r1");

        // Read
        let read = repo.get("r1").await.unwrap();
        assert_eq!(read.name, "Report r1");

        // Update
        let mut updated = read.clone();
        updated.name = "Updated Report".to_string();
        let result = repo.update(updated).await.unwrap();
        assert_eq!(result.name, "Updated Report");

        // Delete
        repo.delete("r1").await.unwrap();
        assert!(repo.get("r1").await.is_err());
    }

    #[tokio::test]
    async fn test_report_search() {
        let repo = ReportRepository::new();

        // 创建测试数据
        for i in 1..=10 {
            let report = create_test_report(&format!("r{}", i), "tenant_1");
            repo.create(report).await.unwrap();
        }

        // 搜索
        let query = ReportSearchQuery {
            tenant_id: Some("tenant_1".to_string()),
            page: Some(1),
            page_size: Some(5),
            ..Default::default()
        };

        let result = repo.search(&query).await;
        assert_eq!(result.total, 10);
        assert_eq!(result.items.len(), 5);
        assert_eq!(result.total_pages, 2);
    }

    #[tokio::test]
    async fn test_execution_repository() {
        let repo = ExecutionRepository::new(5);

        // 创建执行记录
        for i in 1..=10 {
            let execution = ReportExecution {
                id: format!("e{}", i),
                report_id: "r1".to_string(),
                status: ExecutionStatus::Completed,
                started_at: chrono::Utc::now(),
                completed_at: Some(chrono::Utc::now()),
                duration_ms: Some(100),
                output_path: None,
                output_size: None,
                error: None,
                triggered_by: ExecutionTrigger::Scheduled,
            };
            repo.create(execution).await.unwrap();
        }

        // 检查限制
        let executions = repo.get_by_report("r1", None).await;
        assert_eq!(executions.len(), 5);

        // 获取统计
        let stats = repo.get_stats("r1").await;
        assert_eq!(stats.total, 5);
        assert_eq!(stats.completed, 5);
    }
}
