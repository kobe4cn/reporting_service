//! 报表业务逻辑服务层
//!
//! 提供报表生成、调度、分发等核心业务功能

use std::collections::HashMap;
use std::sync::Arc;

use crate::distribution::{DistributionContext, DistributionManager, DistributionResult};
use crate::exporters::{ExportContext, ExportResult, ExporterRegistry};
use crate::models::{
    ExportFormat, ExecutionStatus, ExecutionTrigger, Report, ReportConfig, ReportExecution,
    ReportStatus, ReportTemplate, ReportType, Subscription, SubscriptionChannel,
};
use crate::repositories::{
    ExecutionRepository, ReportRepository, ReportSearchQuery, ReportSearchResult,
    RepositoryError, SubscriptionRepository, TemplateRepository,
};
use crate::scheduler::{ReportScheduler, ScheduledTask, TaskExecutor, TaskResult};

/// 服务错误
#[derive(Debug, thiserror::Error)]
pub enum ServiceError {
    #[error("报表不存在: {0}")]
    ReportNotFound(String),
    #[error("模板不存在: {0}")]
    TemplateNotFound(String),
    #[error("执行不存在: {0}")]
    ExecutionNotFound(String),
    #[error("订阅不存在: {0}")]
    SubscriptionNotFound(String),
    #[error("验证错误: {0}")]
    ValidationError(String),
    #[error("导出错误: {0}")]
    ExportError(String),
    #[error("分发错误: {0}")]
    DistributionError(String),
    #[error("调度错误: {0}")]
    SchedulerError(String),
    #[error("存储错误: {0}")]
    RepositoryError(#[from] RepositoryError),
}

/// 报表服务
///
/// 提供报表的完整生命周期管理
pub struct ReportService {
    report_repo: Arc<ReportRepository>,
    execution_repo: Arc<ExecutionRepository>,
    template_repo: Arc<TemplateRepository>,
    subscription_repo: Arc<SubscriptionRepository>,
    exporter_registry: Arc<ExporterRegistry>,
    distribution_manager: Arc<DistributionManager>,
}

impl ReportService {
    pub fn new(
        report_repo: Arc<ReportRepository>,
        execution_repo: Arc<ExecutionRepository>,
        template_repo: Arc<TemplateRepository>,
        subscription_repo: Arc<SubscriptionRepository>,
        exporter_registry: Arc<ExporterRegistry>,
        distribution_manager: Arc<DistributionManager>,
    ) -> Self {
        Self {
            report_repo,
            execution_repo,
            template_repo,
            subscription_repo,
            exporter_registry,
            distribution_manager,
        }
    }

    // ==================== 报表管理 ====================

    /// 创建报表
    pub async fn create_report(&self, mut report: Report) -> Result<Report, ServiceError> {
        // 验证报表配置
        self.validate_report(&report)?;

        // 设置默认值
        let now = chrono::Utc::now();
        if report.id.is_empty() {
            report.id = uuid::Uuid::new_v4().to_string();
        }
        report.created_at = now;
        report.updated_at = now;

        // 保存报表
        let created = self.report_repo.create(report).await?;

        tracing::info!("创建报表: {}", created.id);
        Ok(created)
    }

    /// 获取报表
    pub async fn get_report(&self, id: &str) -> Result<Report, ServiceError> {
        self.report_repo
            .get(id)
            .await
            .map_err(|_| ServiceError::ReportNotFound(id.to_string()))
    }

    /// 更新报表
    pub async fn update_report(&self, mut report: Report) -> Result<Report, ServiceError> {
        // 验证报表配置
        self.validate_report(&report)?;

        // 检查报表是否存在
        self.report_repo
            .get(&report.id)
            .await
            .map_err(|_| ServiceError::ReportNotFound(report.id.clone()))?;

        report.updated_at = chrono::Utc::now();

        let updated = self.report_repo.update(report).await?;

        tracing::info!("更新报表: {}", updated.id);
        Ok(updated)
    }

    /// 删除报表
    pub async fn delete_report(&self, id: &str) -> Result<(), ServiceError> {
        self.report_repo
            .delete(id)
            .await
            .map_err(|_| ServiceError::ReportNotFound(id.to_string()))?;

        tracing::info!("删除报表: {}", id);
        Ok(())
    }

    /// 搜索报表
    pub async fn search_reports(&self, query: &ReportSearchQuery) -> ReportSearchResult {
        self.report_repo.search(query).await
    }

    /// 列出租户的报表
    pub async fn list_reports_by_tenant(&self, tenant_id: &str) -> Vec<Report> {
        self.report_repo.list_by_tenant(tenant_id).await
    }

    /// 更新报表状态
    pub async fn update_report_status(
        &self,
        id: &str,
        status: ReportStatus,
    ) -> Result<Report, ServiceError> {
        let report = self.report_repo.update_status(id, status).await?;
        tracing::info!("更新报表状态: {} -> {:?}", id, report.status);
        Ok(report)
    }

    /// 验证报表配置
    fn validate_report(&self, report: &Report) -> Result<(), ServiceError> {
        if report.name.is_empty() {
            return Err(ServiceError::ValidationError("报表名称不能为空".to_string()));
        }

        if report.tenant_id.is_empty() {
            return Err(ServiceError::ValidationError("租户ID不能为空".to_string()));
        }

        Ok(())
    }

    // ==================== 报表执行 ====================

    /// 执行报表
    pub async fn execute_report(
        &self,
        report_id: &str,
        triggered_by: ExecutionTrigger,
    ) -> Result<ReportExecution, ServiceError> {
        let report = self.get_report(report_id).await?;

        // 创建执行记录
        let execution_id = uuid::Uuid::new_v4().to_string();
        let mut execution = ReportExecution {
            id: execution_id.clone(),
            report_id: report_id.to_string(),
            status: ExecutionStatus::Running,
            started_at: chrono::Utc::now(),
            completed_at: None,
            duration_ms: None,
            output_path: None,
            output_size: None,
            error: None,
            triggered_by,
        };

        self.execution_repo.create(execution.clone()).await?;

        tracing::info!("开始执行报表: {} (执行ID: {})", report_id, execution_id);

        // 执行导出
        let export_result = match self.generate_report(&report).await {
            Ok(result) => result,
            Err(e) => {
                // 更新执行状态为失败
                self.execution_repo
                    .update_status(&execution_id, ExecutionStatus::Failed, Some(e.to_string()))
                    .await?;
                return Err(e);
            }
        };

        // 更新执行记录
        execution.status = ExecutionStatus::Completed;
        execution.completed_at = Some(chrono::Utc::now());
        execution.duration_ms = Some(
            (chrono::Utc::now() - execution.started_at).num_milliseconds() as u64,
        );
        execution.output_size = Some(export_result.size as u64);

        self.execution_repo.update(execution.clone()).await?;

        // 分发报表
        if let Some(ref distribution_config) = report.distribution {
            let context = DistributionContext {
                report_id: report_id.to_string(),
                report_name: report.name.clone(),
                execution_id: execution_id.clone(),
                export_result,
                parameters: report.config.parameters.clone(),
            };

            let results = self
                .distribution_manager
                .distribute(&context, distribution_config)
                .await;

            // 记录分发结果
            for result in &results {
                if result.success {
                    tracing::info!(
                        "报表分发成功: {} -> {}",
                        report_id,
                        result.channel_type
                    );
                } else {
                    tracing::warn!(
                        "报表分发失败: {} -> {}: {:?}",
                        report_id,
                        result.channel_type,
                        result.message
                    );
                }
            }
        }

        tracing::info!(
            "报表执行完成: {} (执行ID: {}, 耗时: {}ms)",
            report_id,
            execution_id,
            execution.duration_ms.unwrap_or(0)
        );

        Ok(execution)
    }

    /// 生成报表
    async fn generate_report(&self, report: &Report) -> Result<ExportResult, ServiceError> {
        // 获取导出器
        let exporter = self
            .exporter_registry
            .get_exporter(&report.config.format)
            .ok_or_else(|| {
                ServiceError::ExportError(format!(
                    "不支持的导出格式: {:?}",
                    report.config.format
                ))
            })?;

        // 构建导出上下文
        let context = ExportContext {
            report_id: report.id.clone(),
            report_name: report.name.clone(),
            format: report.config.format.clone(),
            data: self.fetch_report_data(report).await?,
            parameters: report.config.parameters.clone(),
            page_settings: report.config.page_settings.clone(),
        };

        // 执行导出
        exporter
            .export(&context)
            .await
            .map_err(|e| ServiceError::ExportError(e.to_string()))
    }

    /// 获取报表数据
    async fn fetch_report_data(
        &self,
        report: &Report,
    ) -> Result<serde_json::Value, ServiceError> {
        // TODO: 根据报表类型从不同数据源获取数据
        // 这里提供模拟实现
        match report.report_type {
            ReportType::DashboardSnapshot => {
                Ok(serde_json::json!({
                    "type": "dashboard_snapshot",
                    "dashboard_id": report.dashboard_id,
                    "widgets": []
                }))
            }
            ReportType::DataExport => {
                Ok(serde_json::json!({
                    "type": "data_export",
                    "columns": ["id", "name", "value"],
                    "rows": [
                        [1, "Item 1", 100],
                        [2, "Item 2", 200],
                        [3, "Item 3", 300]
                    ]
                }))
            }
            ReportType::Summary => {
                Ok(serde_json::json!({
                    "type": "summary",
                    "metrics": {
                        "total": 1000,
                        "average": 250,
                        "count": 4
                    }
                }))
            }
            ReportType::Custom => {
                Ok(serde_json::json!({
                    "type": "custom",
                    "template_id": report.template_id
                }))
            }
        }
    }

    /// 获取执行记录
    pub async fn get_execution(&self, id: &str) -> Result<ReportExecution, ServiceError> {
        self.execution_repo
            .get(id)
            .await
            .map_err(|_| ServiceError::ExecutionNotFound(id.to_string()))
    }

    /// 获取报表的执行历史
    pub async fn get_execution_history(
        &self,
        report_id: &str,
        limit: Option<usize>,
    ) -> Vec<ReportExecution> {
        self.execution_repo.get_by_report(report_id, limit).await
    }

    /// 获取最近的执行记录
    pub async fn get_recent_executions(&self, limit: usize) -> Vec<ReportExecution> {
        self.execution_repo.get_recent(limit).await
    }

    /// 取消执行
    pub async fn cancel_execution(&self, id: &str) -> Result<ReportExecution, ServiceError> {
        let execution = self
            .execution_repo
            .update_status(id, ExecutionStatus::Cancelled, None)
            .await?;

        tracing::info!("取消报表执行: {}", id);
        Ok(execution)
    }

    // ==================== 模板管理 ====================

    /// 创建模板
    pub async fn create_template(
        &self,
        mut template: ReportTemplate,
    ) -> Result<ReportTemplate, ServiceError> {
        if template.id.is_empty() {
            template.id = uuid::Uuid::new_v4().to_string();
        }
        template.created_at = chrono::Utc::now();

        let created = self.template_repo.create(template).await?;

        tracing::info!("创建模板: {}", created.id);
        Ok(created)
    }

    /// 获取模板
    pub async fn get_template(&self, id: &str) -> Result<ReportTemplate, ServiceError> {
        self.template_repo
            .get(id)
            .await
            .map_err(|_| ServiceError::TemplateNotFound(id.to_string()))
    }

    /// 更新模板
    pub async fn update_template(
        &self,
        template: ReportTemplate,
    ) -> Result<ReportTemplate, ServiceError> {
        let updated = self.template_repo.update(template).await?;

        tracing::info!("更新模板: {}", updated.id);
        Ok(updated)
    }

    /// 删除模板
    pub async fn delete_template(&self, id: &str) -> Result<(), ServiceError> {
        self.template_repo
            .delete(id)
            .await
            .map_err(|_| ServiceError::TemplateNotFound(id.to_string()))?;

        tracing::info!("删除模板: {}", id);
        Ok(())
    }

    /// 列出租户的模板
    pub async fn list_templates_by_tenant(&self, tenant_id: &str) -> Vec<ReportTemplate> {
        self.template_repo.list_by_tenant(tenant_id).await
    }

    /// 获取系统模板
    pub async fn get_system_templates(&self) -> Vec<ReportTemplate> {
        self.template_repo.get_system_templates().await
    }

    // ==================== 订阅管理 ====================

    /// 创建订阅
    pub async fn create_subscription(
        &self,
        mut subscription: Subscription,
    ) -> Result<Subscription, ServiceError> {
        // 验证报表存在
        self.get_report(&subscription.report_id).await?;

        if subscription.id.is_empty() {
            subscription.id = uuid::Uuid::new_v4().to_string();
        }
        subscription.created_at = chrono::Utc::now();

        let created = self.subscription_repo.create(subscription).await?;

        tracing::info!("创建订阅: {}", created.id);
        Ok(created)
    }

    /// 获取订阅
    pub async fn get_subscription(&self, id: &str) -> Result<Subscription, ServiceError> {
        self.subscription_repo
            .get(id)
            .await
            .map_err(|_| ServiceError::SubscriptionNotFound(id.to_string()))
    }

    /// 更新订阅
    pub async fn update_subscription(
        &self,
        subscription: Subscription,
    ) -> Result<Subscription, ServiceError> {
        let updated = self.subscription_repo.update(subscription).await?;

        tracing::info!("更新订阅: {}", updated.id);
        Ok(updated)
    }

    /// 删除订阅
    pub async fn delete_subscription(&self, id: &str) -> Result<(), ServiceError> {
        self.subscription_repo
            .delete(id)
            .await
            .map_err(|_| ServiceError::SubscriptionNotFound(id.to_string()))?;

        tracing::info!("删除订阅: {}", id);
        Ok(())
    }

    /// 获取报表的订阅列表
    pub async fn get_subscriptions_by_report(&self, report_id: &str) -> Vec<Subscription> {
        self.subscription_repo.get_by_report(report_id).await
    }

    /// 获取用户的订阅列表
    pub async fn get_subscriptions_by_user(&self, user_id: &str) -> Vec<Subscription> {
        self.subscription_repo.get_by_user(user_id).await
    }

    /// 切换订阅状态
    pub async fn toggle_subscription(&self, id: &str) -> Result<Subscription, ServiceError> {
        let subscription = self.subscription_repo.toggle(id).await?;

        tracing::info!(
            "切换订阅状态: {} -> {}",
            id,
            if subscription.enabled {
                "启用"
            } else {
                "禁用"
            }
        );

        Ok(subscription)
    }

    // ==================== 统计信息 ====================

    /// 获取报表执行统计
    pub async fn get_report_stats(
        &self,
        report_id: &str,
    ) -> Result<ReportStats, ServiceError> {
        // 验证报表存在
        let report = self.get_report(report_id).await?;
        let execution_stats = self.execution_repo.get_stats(report_id).await;
        let subscriptions = self.subscription_repo.get_by_report(report_id).await;

        Ok(ReportStats {
            report_id: report_id.to_string(),
            report_name: report.name,
            status: report.status,
            total_executions: execution_stats.total,
            successful_executions: execution_stats.completed,
            failed_executions: execution_stats.failed,
            avg_duration_ms: execution_stats.avg_duration_ms,
            last_execution: execution_stats.last_execution,
            subscription_count: subscriptions.len() as u64,
            active_subscriptions: subscriptions.iter().filter(|s| s.enabled).count() as u64,
        })
    }
}

/// 报表统计信息
#[derive(Debug, serde::Serialize)]
pub struct ReportStats {
    pub report_id: String,
    pub report_name: String,
    pub status: ReportStatus,
    pub total_executions: u64,
    pub successful_executions: u64,
    pub failed_executions: u64,
    pub avg_duration_ms: Option<u64>,
    pub last_execution: Option<chrono::DateTime<chrono::Utc>>,
    pub subscription_count: u64,
    pub active_subscriptions: u64,
}

/// 报表任务执行器
///
/// 实现 TaskExecutor trait，供调度器使用
pub struct ReportTaskExecutor {
    service: Arc<ReportService>,
}

impl ReportTaskExecutor {
    pub fn new(service: Arc<ReportService>) -> Self {
        Self { service }
    }
}

#[async_trait::async_trait]
impl TaskExecutor for ReportTaskExecutor {
    async fn execute(&self, report_id: &str) -> TaskResult {
        self.service
            .execute_report(report_id, ExecutionTrigger::Scheduled)
            .await
            .map_err(|e| crate::scheduler::SchedulerError::ExecutionError(e.to_string()))
    }
}

/// 创建默认的报表服务
pub fn create_report_service() -> ReportService {
    use crate::distribution::create_default_manager;
    use crate::exporters::create_default_registry;
    use crate::repositories::{
        ExecutionRepository, ReportRepository, SubscriptionRepository, TemplateRepository,
    };

    ReportService::new(
        Arc::new(ReportRepository::new()),
        Arc::new(ExecutionRepository::new(100)),
        Arc::new(TemplateRepository::new()),
        Arc::new(SubscriptionRepository::new()),
        Arc::new(create_default_registry()),
        Arc::new(create_default_manager()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{ExportFormat, ReportConfig};

    fn create_test_report() -> Report {
        Report {
            id: String::new(),
            name: "Test Report".to_string(),
            description: Some("Test description".to_string()),
            tenant_id: "tenant_1".to_string(),
            template_id: None,
            dashboard_id: None,
            report_type: ReportType::DataExport,
            config: ReportConfig {
                format: ExportFormat::Csv,
                page_settings: None,
                filters: vec![],
                parameters: HashMap::new(),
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
    async fn test_create_report() {
        let service = create_report_service();

        let report = create_test_report();
        let created = service.create_report(report).await.unwrap();

        assert!(!created.id.is_empty());
        assert_eq!(created.name, "Test Report");
    }

    #[tokio::test]
    async fn test_report_lifecycle() {
        let service = create_report_service();

        // Create
        let report = create_test_report();
        let created = service.create_report(report).await.unwrap();
        let id = created.id.clone();

        // Read
        let read = service.get_report(&id).await.unwrap();
        assert_eq!(read.name, "Test Report");

        // Update
        let mut updated = read.clone();
        updated.name = "Updated Report".to_string();
        let result = service.update_report(updated).await.unwrap();
        assert_eq!(result.name, "Updated Report");

        // Delete
        service.delete_report(&id).await.unwrap();
        assert!(service.get_report(&id).await.is_err());
    }

    #[tokio::test]
    async fn test_execute_report() {
        let service = create_report_service();

        // 创建报表
        let report = create_test_report();
        let created = service.create_report(report).await.unwrap();

        // 执行报表
        let execution = service
            .execute_report(
                &created.id,
                ExecutionTrigger::Manual {
                    user_id: "user_1".to_string(),
                },
            )
            .await
            .unwrap();

        assert_eq!(execution.report_id, created.id);
        assert!(matches!(execution.status, ExecutionStatus::Completed));
    }
}
