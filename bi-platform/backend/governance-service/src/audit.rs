//! # Audit Service
//!
//! 审计日志服务，记录所有数据访问和操作事件，支持合规审计和安全分析。

use async_trait::async_trait;
use chrono::{DateTime, Duration, Timelike, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, warn};

use crate::config::AuditConfig;
use crate::error::{GovernanceError, Result};
use crate::models::{
    ActorSummary, ActorType, AuditEvent, AuditEventType, AuditReport, AuditReportType,
    EventStatus, TargetSummary,
};

/// 审计服务 trait
#[async_trait]
pub trait AuditService: Send + Sync {
    /// 记录审计事件
    async fn log_event(&self, event: AuditEvent) -> Result<String>;

    /// 批量记录审计事件
    async fn log_events(&self, events: Vec<AuditEvent>) -> Result<Vec<String>>;

    /// 查询审计事件
    async fn query_events(&self, query: AuditQuery) -> Result<AuditQueryResult>;

    /// 获取单个审计事件
    async fn get_event(&self, tenant_id: &str, event_id: &str) -> Result<AuditEvent>;

    /// 生成审计报告
    async fn generate_report(&self, request: ReportRequest) -> Result<AuditReport>;

    /// 获取操作者活动摘要
    async fn get_actor_activity(&self, tenant_id: &str, actor_id: &str) -> Result<ActorActivity>;

    /// 获取资产访问历史
    async fn get_asset_access_history(
        &self,
        tenant_id: &str,
        asset_id: &str,
    ) -> Result<Vec<AuditEvent>>;

    /// 检测异常访问模式
    async fn detect_anomalies(&self, tenant_id: &str) -> Result<Vec<AnomalyAlert>>;

    /// 清理过期审计日志
    async fn cleanup_expired(&self, tenant_id: &str, before: DateTime<Utc>) -> Result<i64>;

    /// 导出审计日志
    async fn export_events(&self, request: ExportRequest) -> Result<ExportResult>;

    /// 记录查询审计（专门用于 SQL 查询）
    async fn log_query(&self, query_audit: QueryAudit) -> Result<String>;

    /// 获取查询审计历史
    async fn get_query_history(&self, tenant_id: &str, query_params: QueryHistoryParams) -> Result<Vec<QueryAudit>>;

    /// 获取数据访问统计
    async fn get_access_statistics(&self, tenant_id: &str, period: StatisticsPeriod) -> Result<AccessStatistics>;
}

/// 导出请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportRequest {
    pub tenant_id: String,
    pub format: ExportFormat,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<AuditQuery>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<DateTime<Utc>>,
    /// 是否包含敏感信息
    pub include_sensitive: bool,
}

/// 导出格式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportFormat {
    Json,
    Csv,
    Parquet,
}

/// 导出结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportResult {
    pub export_id: String,
    pub format: ExportFormat,
    pub total_records: i64,
    pub file_size_bytes: i64,
    /// 导出内容（对于小数据直接返回，大数据返回文件路径）
    pub content: ExportContent,
    pub exported_at: DateTime<Utc>,
}

/// 导出内容
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ExportContent {
    /// 内联数据
    Inline { data: String },
    /// 文件引用
    File { path: String, download_url: Option<String> },
}

/// 查询审计
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryAudit {
    pub id: String,
    pub tenant_id: String,
    pub user_id: String,
    pub user_name: Option<String>,
    /// SQL 查询语句
    pub query_text: String,
    /// 查询类型：SELECT, INSERT, UPDATE, DELETE 等
    pub query_type: QueryType,
    /// 涉及的数据源
    pub datasource_id: String,
    /// 涉及的表
    pub tables: Vec<String>,
    /// 涉及的列
    pub columns: Vec<String>,
    /// 过滤条件数量
    pub filter_count: i32,
    /// 返回的行数
    pub rows_returned: Option<i64>,
    /// 受影响的行数（对于写操作）
    pub rows_affected: Option<i64>,
    /// 执行时间（毫秒）
    pub execution_time_ms: i64,
    /// 是否成功
    pub success: bool,
    /// 错误信息
    pub error_message: Option<String>,
    /// 客户端 IP
    pub client_ip: Option<String>,
    /// 应用来源
    pub application: Option<String>,
    /// 查询时间
    pub executed_at: DateTime<Utc>,
}

/// 查询类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QueryType {
    Select,
    Insert,
    Update,
    Delete,
    CreateTable,
    AlterTable,
    DropTable,
    Other,
}

/// 查询历史参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryHistoryParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub datasource_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query_type: Option<QueryType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_time: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub success_only: Option<bool>,
    #[serde(default = "default_page")]
    pub page: i32,
    #[serde(default = "default_page_size")]
    pub page_size: i32,
}

/// 统计时间段
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatisticsPeriod {
    Today,
    Week,
    Month,
    Quarter,
    Year,
}

/// 访问统计
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessStatistics {
    pub tenant_id: String,
    pub period: StatisticsPeriod,
    pub period_start: DateTime<Utc>,
    pub period_end: DateTime<Utc>,
    /// 总查询数
    pub total_queries: i64,
    /// 成功查询数
    pub successful_queries: i64,
    /// 失败查询数
    pub failed_queries: i64,
    /// 按查询类型统计
    pub by_query_type: HashMap<QueryType, i64>,
    /// 按数据源统计
    pub by_datasource: HashMap<String, i64>,
    /// 按用户统计（前 10）
    pub top_users: Vec<UserQueryStat>,
    /// 按表统计（前 10）
    pub top_tables: Vec<TableAccessStat>,
    /// 平均执行时间（毫秒）
    pub avg_execution_time_ms: f64,
    /// 最长查询
    pub slowest_queries: Vec<SlowQueryInfo>,
    /// 生成时间
    pub generated_at: DateTime<Utc>,
}

/// 用户查询统计
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserQueryStat {
    pub user_id: String,
    pub user_name: Option<String>,
    pub query_count: i64,
    pub avg_execution_time_ms: f64,
}

/// 表访问统计
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableAccessStat {
    pub table_name: String,
    pub access_count: i64,
    pub unique_users: i32,
}

/// 慢查询信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SlowQueryInfo {
    pub query_id: String,
    pub query_text: String,
    pub user_id: String,
    pub execution_time_ms: i64,
    pub executed_at: DateTime<Utc>,
}

/// 审计查询参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditQuery {
    pub tenant_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_types: Option<Vec<AuditEventType>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actor_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actor_type: Option<ActorType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<EventStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_time: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_time: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search_text: Option<String>,
    #[serde(default = "default_page")]
    pub page: i32,
    #[serde(default = "default_page_size")]
    pub page_size: i32,
}

fn default_page() -> i32 {
    1
}
fn default_page_size() -> i32 {
    50
}

/// 审计查询结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditQueryResult {
    pub events: Vec<AuditEvent>,
    pub total: i64,
    pub page: i32,
    pub page_size: i32,
    pub has_more: bool,
}

/// 报告生成请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportRequest {
    pub tenant_id: String,
    pub report_type: AuditReportType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_types: Option<Vec<AuditEventType>>,
}

/// 操作者活动
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActorActivity {
    pub actor_id: String,
    pub actor_type: ActorType,
    pub total_events: i64,
    pub events_by_type: HashMap<AuditEventType, i64>,
    pub events_by_status: HashMap<EventStatus, i64>,
    pub recent_events: Vec<AuditEvent>,
    pub first_activity: DateTime<Utc>,
    pub last_activity: DateTime<Utc>,
    pub accessed_assets: Vec<String>,
}

/// 异常告警
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnomalyAlert {
    pub id: String,
    pub alert_type: AnomalyType,
    pub severity: AlertSeverity,
    pub description: String,
    pub actor_id: Option<String>,
    pub target_id: Option<String>,
    pub details: HashMap<String, serde_json::Value>,
    pub detected_at: DateTime<Utc>,
}

/// 异常类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnomalyType {
    UnusualAccessTime,
    HighVolumeAccess,
    SensitiveDataAccess,
    FailedAccessAttempts,
    UnauthorizedAccess,
    DataExfiltration,
    PrivilegeEscalation,
}

/// 告警严重程度
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AlertSeverity {
    Critical,
    High,
    Medium,
    Low,
}

/// 审计服务实现
pub struct AuditServiceImpl {
    config: AuditConfig,
    events: Arc<RwLock<HashMap<String, Vec<AuditEvent>>>>,
    event_buffer: Arc<RwLock<Vec<AuditEvent>>>,
    query_audits: Arc<RwLock<HashMap<String, Vec<QueryAudit>>>>,
}

impl AuditServiceImpl {
    pub fn new(config: AuditConfig) -> Self {
        Self {
            config,
            events: Arc::new(RwLock::new(HashMap::new())),
            event_buffer: Arc::new(RwLock::new(Vec::new())),
            query_audits: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// 计算统计时间范围
    fn calculate_statistics_range(period: StatisticsPeriod) -> (DateTime<Utc>, DateTime<Utc>) {
        let now = Utc::now();
        let start = match period {
            StatisticsPeriod::Today => now - Duration::days(1),
            StatisticsPeriod::Week => now - Duration::weeks(1),
            StatisticsPeriod::Month => now - Duration::days(30),
            StatisticsPeriod::Quarter => now - Duration::days(90),
            StatisticsPeriod::Year => now - Duration::days(365),
        };
        (start, now)
    }

    /// 将事件添加到缓冲区，达到批量大小时写入存储
    async fn buffer_event(&self, event: AuditEvent) -> Result<()> {
        let mut buffer = self.event_buffer.write().await;
        buffer.push(event);

        if buffer.len() >= self.config.batch_size {
            let events_to_flush: Vec<AuditEvent> = buffer.drain(..).collect();
            drop(buffer);
            self.flush_events(events_to_flush).await?;
        }

        Ok(())
    }

    /// 将缓冲的事件写入存储
    async fn flush_events(&self, events: Vec<AuditEvent>) -> Result<()> {
        let mut storage = self.events.write().await;

        for event in events {
            storage
                .entry(event.tenant_id.clone())
                .or_default()
                .push(event);
        }

        info!("Flushed {} audit events to storage", storage.len());
        Ok(())
    }

    /// 计算时间范围
    fn calculate_time_range(report_type: &AuditReportType) -> (DateTime<Utc>, DateTime<Utc>) {
        let now = Utc::now();
        let start = match report_type {
            AuditReportType::Daily => now - Duration::days(1),
            AuditReportType::Weekly => now - Duration::weeks(1),
            AuditReportType::Monthly => now - Duration::days(30),
            AuditReportType::Quarterly => now - Duration::days(90),
            AuditReportType::Annual => now - Duration::days(365),
            AuditReportType::Custom => now - Duration::days(30),
        };
        (start, now)
    }

    /// 检测单个操作者的异常行为
    async fn detect_actor_anomalies(
        &self,
        _tenant_id: &str,
        actor_id: &str,
        events: &[AuditEvent],
    ) -> Vec<AnomalyAlert> {
        let mut alerts = Vec::new();
        let now = Utc::now();

        // 检测高频访问
        let recent_events: Vec<_> = events
            .iter()
            .filter(|e| e.timestamp > now - Duration::hours(1))
            .collect();

        if recent_events.len() > 100 {
            alerts.push(AnomalyAlert {
                id: uuid::Uuid::new_v4().to_string(),
                alert_type: AnomalyType::HighVolumeAccess,
                severity: AlertSeverity::Medium,
                description: format!(
                    "Actor {} performed {} operations in the last hour",
                    actor_id,
                    recent_events.len()
                ),
                actor_id: Some(actor_id.to_string()),
                target_id: None,
                details: HashMap::new(),
                detected_at: now,
            });
        }

        // 检测失败访问尝试
        let failed_attempts: Vec<_> = recent_events
            .iter()
            .filter(|e| matches!(e.status, EventStatus::Failure | EventStatus::Denied))
            .collect();

        if failed_attempts.len() > 10 {
            alerts.push(AnomalyAlert {
                id: uuid::Uuid::new_v4().to_string(),
                alert_type: AnomalyType::FailedAccessAttempts,
                severity: AlertSeverity::High,
                description: format!(
                    "Actor {} had {} failed access attempts in the last hour",
                    actor_id,
                    failed_attempts.len()
                ),
                actor_id: Some(actor_id.to_string()),
                target_id: None,
                details: HashMap::new(),
                detected_at: now,
            });
        }

        // 检测异常访问时间（非工作时间）
        let off_hours_events: Vec<_> = recent_events
            .iter()
            .filter(|e| {
                let hour = e.timestamp.hour();
                hour < 6 || hour > 22
            })
            .collect();

        if off_hours_events.len() > 5 {
            alerts.push(AnomalyAlert {
                id: uuid::Uuid::new_v4().to_string(),
                alert_type: AnomalyType::UnusualAccessTime,
                severity: AlertSeverity::Low,
                description: format!(
                    "Actor {} performed {} operations outside normal hours",
                    actor_id,
                    off_hours_events.len()
                ),
                actor_id: Some(actor_id.to_string()),
                target_id: None,
                details: HashMap::new(),
                detected_at: now,
            });
        }

        alerts
    }
}

#[async_trait]
impl AuditService for AuditServiceImpl {
    async fn log_event(&self, event: AuditEvent) -> Result<String> {
        let event_id = event.id.clone();
        self.buffer_event(event).await?;
        Ok(event_id)
    }

    async fn log_events(&self, events: Vec<AuditEvent>) -> Result<Vec<String>> {
        let ids: Vec<String> = events.iter().map(|e| e.id.clone()).collect();

        for event in events {
            self.buffer_event(event).await?;
        }

        Ok(ids)
    }

    async fn query_events(&self, query: AuditQuery) -> Result<AuditQueryResult> {
        let storage = self.events.read().await;
        let tenant_events = storage.get(&query.tenant_id).cloned().unwrap_or_default();

        let filtered: Vec<AuditEvent> = tenant_events
            .into_iter()
            .filter(|e| {
                // 事件类型过滤
                if let Some(ref types) = query.event_types {
                    if !types.contains(&e.event_type) {
                        return false;
                    }
                }

                // 操作者过滤
                if let Some(ref actor_id) = query.actor_id {
                    if &e.actor_id != actor_id {
                        return false;
                    }
                }

                // 目标过滤
                if let Some(ref target_id) = query.target_id {
                    if e.target_id.as_ref() != Some(target_id) {
                        return false;
                    }
                }

                // 状态过滤
                if let Some(ref status) = query.status {
                    if &e.status != status {
                        return false;
                    }
                }

                // 时间范围过滤
                if let Some(start) = query.start_time {
                    if e.timestamp < start {
                        return false;
                    }
                }
                if let Some(end) = query.end_time {
                    if e.timestamp > end {
                        return false;
                    }
                }

                true
            })
            .collect();

        let total = filtered.len() as i64;
        let start = ((query.page - 1) * query.page_size) as usize;
        let events: Vec<AuditEvent> = filtered
            .into_iter()
            .skip(start)
            .take(query.page_size as usize)
            .collect();

        let has_more = (query.page * query.page_size) < total as i32;

        Ok(AuditQueryResult {
            events,
            total,
            page: query.page,
            page_size: query.page_size,
            has_more,
        })
    }

    async fn get_event(&self, tenant_id: &str, event_id: &str) -> Result<AuditEvent> {
        let storage = self.events.read().await;

        storage
            .get(tenant_id)
            .and_then(|events| events.iter().find(|e| e.id == event_id))
            .cloned()
            .ok_or_else(|| GovernanceError::AuditEventNotFound(event_id.to_string()))
    }

    async fn generate_report(&self, request: ReportRequest) -> Result<AuditReport> {
        let (start, end) = match (request.start_date, request.end_date) {
            (Some(s), Some(e)) => (s, e),
            _ => Self::calculate_time_range(&request.report_type),
        };

        let query = AuditQuery {
            tenant_id: request.tenant_id.clone(),
            event_types: request.event_types,
            start_time: Some(start),
            end_time: Some(end),
            page: 1,
            page_size: 10000,
            ..Default::default()
        };

        let result = self.query_events(query).await?;

        // 按类型统计
        let mut events_by_type: HashMap<AuditEventType, i64> = HashMap::new();
        let mut events_by_status: HashMap<EventStatus, i64> = HashMap::new();
        let mut actor_counts: HashMap<String, (ActorType, i64, DateTime<Utc>)> = HashMap::new();
        let mut target_counts: HashMap<String, (String, String, i64, DateTime<Utc>)> =
            HashMap::new();

        for event in &result.events {
            *events_by_type.entry(event.event_type).or_default() += 1;
            *events_by_status.entry(event.status).or_default() += 1;

            let actor_entry = actor_counts
                .entry(event.actor_id.clone())
                .or_insert((event.actor_type, 0, event.timestamp));
            actor_entry.1 += 1;
            if event.timestamp > actor_entry.2 {
                actor_entry.2 = event.timestamp;
            }

            if let (Some(target_id), Some(target_type), Some(target_name)) = (
                &event.target_id,
                &event.target_type,
                &event.target_name,
            ) {
                let target_entry = target_counts
                    .entry(target_id.clone())
                    .or_insert((target_type.clone(), target_name.clone(), 0, event.timestamp));
                target_entry.2 += 1;
                if event.timestamp > target_entry.3 {
                    target_entry.3 = event.timestamp;
                }
            }
        }

        // Top actors
        let mut top_actors: Vec<ActorSummary> = actor_counts
            .into_iter()
            .map(|(id, (actor_type, count, last))| ActorSummary {
                actor_id: id,
                actor_type,
                event_count: count,
                last_activity: last,
            })
            .collect();
        top_actors.sort_by(|a, b| b.event_count.cmp(&a.event_count));
        top_actors.truncate(10);

        // Top targets
        let mut top_targets: Vec<TargetSummary> = target_counts
            .into_iter()
            .map(|(id, (t_type, name, count, last))| TargetSummary {
                target_id: id,
                target_type: t_type,
                target_name: name,
                access_count: count,
                last_accessed: last,
            })
            .collect();
        top_targets.sort_by(|a, b| b.access_count.cmp(&a.access_count));
        top_targets.truncate(10);

        Ok(AuditReport {
            id: uuid::Uuid::new_v4().to_string(),
            tenant_id: request.tenant_id,
            report_type: request.report_type,
            period_start: start,
            period_end: end,
            total_events: result.total,
            events_by_type,
            events_by_status,
            top_actors,
            top_targets,
            generated_at: Utc::now(),
        })
    }

    async fn get_actor_activity(&self, tenant_id: &str, actor_id: &str) -> Result<ActorActivity> {
        let query = AuditQuery {
            tenant_id: tenant_id.to_string(),
            actor_id: Some(actor_id.to_string()),
            page: 1,
            page_size: 1000,
            ..Default::default()
        };

        let result = self.query_events(query).await?;

        if result.events.is_empty() {
            return Err(GovernanceError::AuditEventNotFound(format!(
                "No events found for actor {}",
                actor_id
            )));
        }

        let mut events_by_type: HashMap<AuditEventType, i64> = HashMap::new();
        let mut events_by_status: HashMap<EventStatus, i64> = HashMap::new();
        let mut accessed_assets: Vec<String> = Vec::new();
        let mut first_activity = result.events[0].timestamp;
        let mut last_activity = result.events[0].timestamp;
        let actor_type = result.events[0].actor_type;

        for event in &result.events {
            *events_by_type.entry(event.event_type).or_default() += 1;
            *events_by_status.entry(event.status).or_default() += 1;

            if let Some(ref target_id) = event.target_id {
                if !accessed_assets.contains(target_id) {
                    accessed_assets.push(target_id.clone());
                }
            }

            if event.timestamp < first_activity {
                first_activity = event.timestamp;
            }
            if event.timestamp > last_activity {
                last_activity = event.timestamp;
            }
        }

        let recent_events: Vec<AuditEvent> = result
            .events
            .into_iter()
            .rev()
            .take(10)
            .collect();

        Ok(ActorActivity {
            actor_id: actor_id.to_string(),
            actor_type,
            total_events: result.total,
            events_by_type,
            events_by_status,
            recent_events,
            first_activity,
            last_activity,
            accessed_assets,
        })
    }

    async fn get_asset_access_history(
        &self,
        tenant_id: &str,
        asset_id: &str,
    ) -> Result<Vec<AuditEvent>> {
        let query = AuditQuery {
            tenant_id: tenant_id.to_string(),
            target_id: Some(asset_id.to_string()),
            page: 1,
            page_size: 100,
            ..Default::default()
        };

        let result = self.query_events(query).await?;
        Ok(result.events)
    }

    async fn detect_anomalies(&self, tenant_id: &str) -> Result<Vec<AnomalyAlert>> {
        let storage = self.events.read().await;
        let tenant_events = storage.get(tenant_id).cloned().unwrap_or_default();

        let mut alerts = Vec::new();

        // 按操作者分组检测
        let mut events_by_actor: HashMap<String, Vec<AuditEvent>> = HashMap::new();
        for event in tenant_events {
            events_by_actor
                .entry(event.actor_id.clone())
                .or_default()
                .push(event);
        }

        for (actor_id, events) in events_by_actor {
            let actor_alerts = self
                .detect_actor_anomalies(tenant_id, &actor_id, &events)
                .await;
            alerts.extend(actor_alerts);
        }

        // 按严重程度排序
        alerts.sort_by(|a, b| {
            let severity_order = |s: &AlertSeverity| match s {
                AlertSeverity::Critical => 0,
                AlertSeverity::High => 1,
                AlertSeverity::Medium => 2,
                AlertSeverity::Low => 3,
            };
            severity_order(&a.severity).cmp(&severity_order(&b.severity))
        });

        info!(
            "Detected {} anomalies for tenant {}",
            alerts.len(),
            tenant_id
        );
        Ok(alerts)
    }

    async fn cleanup_expired(&self, tenant_id: &str, before: DateTime<Utc>) -> Result<i64> {
        let mut storage = self.events.write().await;

        if let Some(events) = storage.get_mut(tenant_id) {
            let original_len = events.len();
            events.retain(|e| e.timestamp >= before);
            let removed = (original_len - events.len()) as i64;
            warn!(
                "Cleaned up {} expired audit events for tenant {}",
                removed, tenant_id
            );
            Ok(removed)
        } else {
            Ok(0)
        }
    }

    async fn export_events(&self, request: ExportRequest) -> Result<ExportResult> {
        // 构建查询
        let query = request.query.unwrap_or(AuditQuery {
            tenant_id: request.tenant_id.clone(),
            start_time: request.start_date,
            end_time: request.end_date,
            page: 1,
            page_size: 100000,
            ..Default::default()
        });

        let result = self.query_events(query).await?;

        // 根据格式导出
        let (data, file_size) = match request.format {
            ExportFormat::Json => {
                let json = serde_json::to_string_pretty(&result.events)
                    .map_err(|e| GovernanceError::ValidationError(e.to_string()))?;
                let size = json.len() as i64;
                (json, size)
            }
            ExportFormat::Csv => {
                // 简化的 CSV 导出
                let mut csv = String::from("id,tenant_id,event_type,action,actor_id,target_id,status,timestamp\n");
                for event in &result.events {
                    csv.push_str(&format!(
                        "{},{},{:?},{},{},{:?},{:?},{}\n",
                        event.id,
                        event.tenant_id,
                        event.event_type,
                        event.action,
                        event.actor_id,
                        event.target_id,
                        event.status,
                        event.timestamp
                    ));
                }
                let size = csv.len() as i64;
                (csv, size)
            }
            ExportFormat::Parquet => {
                // Parquet 格式需要额外的库支持，这里返回 JSON 作为占位
                let json = serde_json::to_string(&result.events)
                    .map_err(|e| GovernanceError::ValidationError(e.to_string()))?;
                let size = json.len() as i64;
                (json, size)
            }
        };

        info!(
            "Exported {} audit events in {:?} format",
            result.total, request.format
        );

        Ok(ExportResult {
            export_id: uuid::Uuid::new_v4().to_string(),
            format: request.format,
            total_records: result.total,
            file_size_bytes: file_size,
            content: ExportContent::Inline { data },
            exported_at: Utc::now(),
        })
    }

    async fn log_query(&self, query_audit: QueryAudit) -> Result<String> {
        let query_id = query_audit.id.clone();
        let tenant_id = query_audit.tenant_id.clone();

        let mut storage = self.query_audits.write().await;
        storage.entry(tenant_id).or_default().push(query_audit);

        info!("Logged query audit: {}", query_id);
        Ok(query_id)
    }

    async fn get_query_history(&self, tenant_id: &str, params: QueryHistoryParams) -> Result<Vec<QueryAudit>> {
        let storage = self.query_audits.read().await;
        let mut queries = storage.get(tenant_id).cloned().unwrap_or_default();

        // 过滤
        if let Some(ref user_id) = params.user_id {
            queries.retain(|q| &q.user_id == user_id);
        }
        if let Some(ref datasource_id) = params.datasource_id {
            queries.retain(|q| &q.datasource_id == datasource_id);
        }
        if let Some(ref query_type) = params.query_type {
            queries.retain(|q| &q.query_type == query_type);
        }
        if let Some(start) = params.start_time {
            queries.retain(|q| q.executed_at >= start);
        }
        if let Some(end) = params.end_time {
            queries.retain(|q| q.executed_at <= end);
        }
        if params.success_only == Some(true) {
            queries.retain(|q| q.success);
        }

        // 按时间倒序排序
        queries.sort_by(|a, b| b.executed_at.cmp(&a.executed_at));

        // 分页
        let start = ((params.page - 1) * params.page_size) as usize;
        let queries: Vec<_> = queries.into_iter().skip(start).take(params.page_size as usize).collect();

        Ok(queries)
    }

    async fn get_access_statistics(&self, tenant_id: &str, period: StatisticsPeriod) -> Result<AccessStatistics> {
        let (period_start, period_end) = Self::calculate_statistics_range(period);

        let storage = self.query_audits.read().await;
        let queries: Vec<_> = storage
            .get(tenant_id)
            .map(|q| q.iter().filter(|q| q.executed_at >= period_start && q.executed_at <= period_end).collect())
            .unwrap_or_default();

        let total_queries = queries.len() as i64;
        let successful_queries = queries.iter().filter(|q| q.success).count() as i64;
        let failed_queries = total_queries - successful_queries;

        // 按查询类型统计
        let mut by_query_type: HashMap<QueryType, i64> = HashMap::new();
        for query in &queries {
            *by_query_type.entry(query.query_type).or_default() += 1;
        }

        // 按数据源统计
        let mut by_datasource: HashMap<String, i64> = HashMap::new();
        for query in &queries {
            *by_datasource.entry(query.datasource_id.clone()).or_default() += 1;
        }

        // 按用户统计
        let mut user_stats: HashMap<String, (Option<String>, i64, i64)> = HashMap::new();
        for query in &queries {
            let entry = user_stats.entry(query.user_id.clone()).or_insert((query.user_name.clone(), 0, 0));
            entry.1 += 1;
            entry.2 += query.execution_time_ms;
        }
        let mut top_users: Vec<UserQueryStat> = user_stats
            .into_iter()
            .map(|(user_id, (user_name, count, total_time))| UserQueryStat {
                user_id,
                user_name,
                query_count: count,
                avg_execution_time_ms: if count > 0 { total_time as f64 / count as f64 } else { 0.0 },
            })
            .collect();
        top_users.sort_by(|a, b| b.query_count.cmp(&a.query_count));
        top_users.truncate(10);

        // 按表统计
        let mut table_stats: HashMap<String, (i64, std::collections::HashSet<String>)> = HashMap::new();
        for query in &queries {
            for table in &query.tables {
                let entry = table_stats.entry(table.clone()).or_insert((0, std::collections::HashSet::new()));
                entry.0 += 1;
                entry.1.insert(query.user_id.clone());
            }
        }
        let mut top_tables: Vec<TableAccessStat> = table_stats
            .into_iter()
            .map(|(table_name, (count, users))| TableAccessStat {
                table_name,
                access_count: count,
                unique_users: users.len() as i32,
            })
            .collect();
        top_tables.sort_by(|a, b| b.access_count.cmp(&a.access_count));
        top_tables.truncate(10);

        // 计算平均执行时间
        let total_execution_time: i64 = queries.iter().map(|q| q.execution_time_ms).sum();
        let avg_execution_time_ms = if total_queries > 0 {
            total_execution_time as f64 / total_queries as f64
        } else {
            0.0
        };

        // 最慢查询
        let mut sorted_queries: Vec<_> = queries.iter().collect();
        sorted_queries.sort_by(|a, b| b.execution_time_ms.cmp(&a.execution_time_ms));
        let slowest_queries: Vec<SlowQueryInfo> = sorted_queries
            .into_iter()
            .take(10)
            .map(|q| SlowQueryInfo {
                query_id: q.id.clone(),
                query_text: q.query_text.clone(),
                user_id: q.user_id.clone(),
                execution_time_ms: q.execution_time_ms,
                executed_at: q.executed_at,
            })
            .collect();

        Ok(AccessStatistics {
            tenant_id: tenant_id.to_string(),
            period,
            period_start,
            period_end,
            total_queries,
            successful_queries,
            failed_queries,
            by_query_type,
            by_datasource,
            top_users,
            top_tables,
            avg_execution_time_ms,
            slowest_queries,
            generated_at: Utc::now(),
        })
    }
}

impl Default for AuditQuery {
    fn default() -> Self {
        Self {
            tenant_id: String::new(),
            event_types: None,
            actor_id: None,
            actor_type: None,
            target_type: None,
            target_id: None,
            status: None,
            start_time: None,
            end_time: None,
            search_text: None,
            page: 1,
            page_size: 50,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_event(tenant_id: &str, actor_id: &str) -> AuditEvent {
        AuditEvent {
            id: uuid::Uuid::new_v4().to_string(),
            tenant_id: tenant_id.to_string(),
            event_type: AuditEventType::DataAccess,
            action: "SELECT".to_string(),
            actor_id: actor_id.to_string(),
            actor_type: ActorType::User,
            target_type: Some("table".to_string()),
            target_id: Some("table_1".to_string()),
            target_name: Some("users".to_string()),
            details: HashMap::new(),
            ip_address: Some("127.0.0.1".to_string()),
            user_agent: None,
            status: EventStatus::Success,
            error_message: None,
            timestamp: Utc::now(),
        }
    }

    #[tokio::test]
    async fn test_log_and_query_events() {
        let config = AuditConfig {
            retention_days: 30,
            batch_size: 1,
            batch_interval_ms: 1000,
            log_sensitive_access: true,
            anomaly_threshold: 3.0,
        };

        let service = AuditServiceImpl::new(config);

        let event = create_test_event("tenant_1", "user_1");
        service.log_event(event).await.unwrap();

        let query = AuditQuery {
            tenant_id: "tenant_1".to_string(),
            ..Default::default()
        };

        let result = service.query_events(query).await.unwrap();
        assert_eq!(result.total, 1);
    }

    #[tokio::test]
    async fn test_generate_report() {
        let config = AuditConfig {
            retention_days: 30,
            batch_size: 1,
            batch_interval_ms: 1000,
            log_sensitive_access: true,
            anomaly_threshold: 3.0,
        };

        let service = AuditServiceImpl::new(config);

        for i in 0..5 {
            let event = create_test_event("tenant_1", &format!("user_{}", i % 2));
            service.log_event(event).await.unwrap();
        }

        let request = ReportRequest {
            tenant_id: "tenant_1".to_string(),
            report_type: AuditReportType::Daily,
            start_date: None,
            end_date: None,
            event_types: None,
        };

        let report = service.generate_report(request).await.unwrap();
        assert_eq!(report.total_events, 5);
    }
}
