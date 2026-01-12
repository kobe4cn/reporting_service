//! 报表调度器
//!
//! 基于 Cron 表达式的定时任务调度

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};
use tokio::time::{interval, Duration};
use chrono::Datelike;

use crate::models::{Report, ReportExecution, ExecutionStatus, ExecutionTrigger, ScheduleConfig, ScheduleType};

/// 调度器错误
#[derive(Debug, thiserror::Error)]
pub enum SchedulerError {
    #[error("报表不存在: {0}")]
    ReportNotFound(String),
    #[error("调度配置无效: {0}")]
    InvalidSchedule(String),
    #[error("执行错误: {0}")]
    ExecutionError(String),
    #[error("调度器已停止")]
    SchedulerStopped,
}

/// 调度任务
#[derive(Debug, Clone)]
pub struct ScheduledTask {
    pub report_id: String,
    pub next_run: chrono::DateTime<chrono::Utc>,
    pub schedule: ScheduleConfig,
}

/// 任务执行结果
pub type TaskResult = Result<ReportExecution, SchedulerError>;

/// 任务执行器
#[async_trait::async_trait]
pub trait TaskExecutor: Send + Sync {
    async fn execute(&self, report_id: &str) -> TaskResult;
}

/// 报表调度器
pub struct ReportScheduler {
    /// 调度任务列表
    tasks: Arc<RwLock<HashMap<String, ScheduledTask>>>,
    /// 任务执行器
    executor: Arc<dyn TaskExecutor>,
    /// 停止信号
    stop_tx: Option<mpsc::Sender<()>>,
    /// 是否运行中
    running: Arc<RwLock<bool>>,
}

impl ReportScheduler {
    /// 创建调度器
    pub fn new(executor: Arc<dyn TaskExecutor>) -> Self {
        Self {
            tasks: Arc::new(RwLock::new(HashMap::new())),
            executor,
            stop_tx: None,
            running: Arc::new(RwLock::new(false)),
        }
    }

    /// 启动调度器
    pub async fn start(&mut self) {
        let (stop_tx, mut stop_rx) = mpsc::channel::<()>(1);
        self.stop_tx = Some(stop_tx);

        let tasks = self.tasks.clone();
        let executor = self.executor.clone();
        let running = self.running.clone();

        *running.write().await = true;

        tokio::spawn(async move {
            let mut check_interval = interval(Duration::from_secs(60));

            loop {
                tokio::select! {
                    _ = check_interval.tick() => {
                        Self::check_and_run_tasks(&tasks, &executor).await;
                    }
                    _ = stop_rx.recv() => {
                        tracing::info!("调度器收到停止信号");
                        break;
                    }
                }
            }

            *running.write().await = false;
            tracing::info!("调度器已停止");
        });
    }

    /// 停止调度器
    pub async fn stop(&mut self) {
        if let Some(tx) = self.stop_tx.take() {
            let _ = tx.send(()).await;
        }
    }

    /// 检查并执行到期任务
    async fn check_and_run_tasks(
        tasks: &Arc<RwLock<HashMap<String, ScheduledTask>>>,
        executor: &Arc<dyn TaskExecutor>,
    ) {
        let now = chrono::Utc::now();
        let mut to_execute = Vec::new();

        {
            let tasks_read = tasks.read().await;
            for (id, task) in tasks_read.iter() {
                if task.schedule.enabled && task.next_run <= now {
                    to_execute.push(id.clone());
                }
            }
        }

        for report_id in to_execute {
            tracing::info!("执行定时报表: {}", report_id);

            match executor.execute(&report_id).await {
                Ok(execution) => {
                    tracing::info!(
                        "报表 {} 执行完成, 执行ID: {}",
                        report_id,
                        execution.id
                    );

                    // 更新下次执行时间
                    let mut tasks_write = tasks.write().await;
                    if let Some(task) = tasks_write.get_mut(&report_id) {
                        task.next_run = calculate_next_run(&task.schedule);
                    }
                }
                Err(e) => {
                    tracing::error!("报表 {} 执行失败: {}", report_id, e);
                }
            }
        }
    }

    /// 添加调度任务
    pub async fn schedule(&self, report: &Report) -> Result<(), SchedulerError> {
        let schedule = report
            .schedule
            .as_ref()
            .ok_or_else(|| SchedulerError::InvalidSchedule("报表未配置调度".to_string()))?;

        let next_run = calculate_next_run(schedule);

        let task = ScheduledTask {
            report_id: report.id.clone(),
            next_run,
            schedule: schedule.clone(),
        };

        let mut tasks = self.tasks.write().await;
        tasks.insert(report.id.clone(), task);

        tracing::info!(
            "已添加调度任务: {}, 下次执行时间: {}",
            report.id,
            next_run
        );

        Ok(())
    }

    /// 移除调度任务
    pub async fn unschedule(&self, report_id: &str) -> bool {
        let mut tasks = self.tasks.write().await;
        tasks.remove(report_id).is_some()
    }

    /// 更新调度任务
    pub async fn reschedule(&self, report: &Report) -> Result<(), SchedulerError> {
        self.unschedule(&report.id).await;
        self.schedule(report).await
    }

    /// 获取所有调度任务
    pub async fn list_tasks(&self) -> Vec<ScheduledTask> {
        let tasks = self.tasks.read().await;
        tasks.values().cloned().collect()
    }

    /// 获取任务状态
    pub async fn get_task(&self, report_id: &str) -> Option<ScheduledTask> {
        let tasks = self.tasks.read().await;
        tasks.get(report_id).cloned()
    }

    /// 立即执行任务
    pub async fn run_now(&self, report_id: &str) -> TaskResult {
        self.executor.execute(report_id).await
    }

    /// 是否运行中
    pub async fn is_running(&self) -> bool {
        *self.running.read().await
    }
}

/// 计算下次执行时间
fn calculate_next_run(schedule: &ScheduleConfig) -> chrono::DateTime<chrono::Utc> {
    let now = chrono::Utc::now();

    match &schedule.schedule_type {
        ScheduleType::Once { run_at } => *run_at,
        ScheduleType::Cron { expression } => {
            // TODO: 使用 cron 库解析表达式
            // 简化实现：每小时执行一次
            let _ = expression;
            now + chrono::Duration::hours(1)
        }
        ScheduleType::Daily { time } => {
            let today = now.date_naive();
            let next = today.and_time(*time);
            let next_utc = chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(
                next,
                chrono::Utc,
            );

            if next_utc > now {
                next_utc
            } else {
                next_utc + chrono::Duration::days(1)
            }
        }
        ScheduleType::Weekly { days, time } => {
            // 简化实现：取第一个配置的日期
            let _ = days;
            let today = now.date_naive();
            let next = today.and_time(*time);
            let next_utc = chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(
                next,
                chrono::Utc,
            );

            if next_utc > now {
                next_utc
            } else {
                next_utc + chrono::Duration::weeks(1)
            }
        }
        ScheduleType::Monthly { day, time } => {
            let today = now.date_naive();
            let year = today.year();
            let month = today.month();

            // 尝试创建当月的执行日期
            if let Some(date) = chrono::NaiveDate::from_ymd_opt(year, month, *day as u32) {
                let next = date.and_time(*time);
                let next_utc = chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(
                    next,
                    chrono::Utc,
                );

                if next_utc > now {
                    return next_utc;
                }
            }

            // 下个月执行
            let next_month = if month == 12 { 1 } else { month + 1 };
            let next_year = if month == 12 { year + 1 } else { year };

            if let Some(date) = chrono::NaiveDate::from_ymd_opt(next_year, next_month, *day as u32) {
                let next = date.and_time(*time);
                chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(next, chrono::Utc)
            } else {
                now + chrono::Duration::days(30)
            }
        }
    }
}

/// 默认任务执行器
pub struct DefaultTaskExecutor;

#[async_trait::async_trait]
impl TaskExecutor for DefaultTaskExecutor {
    async fn execute(&self, report_id: &str) -> TaskResult {
        // TODO: 实际实现中调用报表生成服务
        let execution = ReportExecution {
            id: uuid::Uuid::new_v4().to_string(),
            report_id: report_id.to_string(),
            status: ExecutionStatus::Completed,
            started_at: chrono::Utc::now(),
            completed_at: Some(chrono::Utc::now()),
            duration_ms: Some(100),
            output_path: None,
            output_size: None,
            error: None,
            triggered_by: ExecutionTrigger::Scheduled,
        };

        Ok(execution)
    }
}

/// 执行历史记录
pub struct ExecutionHistory {
    records: Arc<RwLock<Vec<ReportExecution>>>,
    max_records: usize,
}

impl ExecutionHistory {
    pub fn new(max_records: usize) -> Self {
        Self {
            records: Arc::new(RwLock::new(Vec::new())),
            max_records,
        }
    }

    pub async fn add(&self, execution: ReportExecution) {
        let mut records = self.records.write().await;
        records.push(execution);

        // 保持最大记录数
        while records.len() > self.max_records {
            records.remove(0);
        }
    }

    pub async fn get_by_report(&self, report_id: &str) -> Vec<ReportExecution> {
        let records = self.records.read().await;
        records
            .iter()
            .filter(|r| r.report_id == report_id)
            .cloned()
            .collect()
    }

    pub async fn get_recent(&self, limit: usize) -> Vec<ReportExecution> {
        let records = self.records.read().await;
        records.iter().rev().take(limit).cloned().collect()
    }

    pub async fn get_by_id(&self, execution_id: &str) -> Option<ReportExecution> {
        let records = self.records.read().await;
        records.iter().find(|r| r.id == execution_id).cloned()
    }
}

impl Default for ExecutionHistory {
    fn default() -> Self {
        Self::new(1000)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Weekday;

    #[test]
    fn test_calculate_next_run_daily() {
        let schedule = ScheduleConfig {
            enabled: true,
            schedule_type: ScheduleType::Daily {
                time: chrono::NaiveTime::from_hms_opt(9, 0, 0).unwrap(),
            },
            timezone: "UTC".to_string(),
            start_date: None,
            end_date: None,
            next_run: None,
        };

        let next = calculate_next_run(&schedule);
        assert!(next > chrono::Utc::now());
    }

    #[test]
    fn test_calculate_next_run_weekly() {
        let schedule = ScheduleConfig {
            enabled: true,
            schedule_type: ScheduleType::Weekly {
                days: vec![Weekday::Monday],
                time: chrono::NaiveTime::from_hms_opt(9, 0, 0).unwrap(),
            },
            timezone: "UTC".to_string(),
            start_date: None,
            end_date: None,
            next_run: None,
        };

        let next = calculate_next_run(&schedule);
        assert!(next > chrono::Utc::now());
    }

    #[tokio::test]
    async fn test_execution_history() {
        let history = ExecutionHistory::new(10);

        let execution = ReportExecution {
            id: "exec_1".to_string(),
            report_id: "report_1".to_string(),
            status: ExecutionStatus::Completed,
            started_at: chrono::Utc::now(),
            completed_at: Some(chrono::Utc::now()),
            duration_ms: Some(100),
            output_path: None,
            output_size: None,
            error: None,
            triggered_by: ExecutionTrigger::Manual {
                user_id: "user_1".to_string(),
            },
        };

        history.add(execution.clone()).await;

        let records = history.get_by_report("report_1").await;
        assert_eq!(records.len(), 1);

        let found = history.get_by_id("exec_1").await;
        assert!(found.is_some());
    }
}
