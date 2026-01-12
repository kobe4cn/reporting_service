//! 增强数据告警模块
//!
//! 提供告警规则配置、条件评估、调度任务、多渠道通知等功能

use crate::models::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::RwLock;

/// 告警模块错误
#[derive(Debug, Error)]
pub enum AlertError {
    #[error("告警未找到: {0}")]
    NotFound(String),

    #[error("条件评估失败: {0}")]
    EvaluationFailed(String),

    #[error("无效条件: {0}")]
    InvalidCondition(String),

    #[error("调度错误: {0}")]
    ScheduleError(String),

    #[error("通知失败: {0}")]
    NotificationFailed(String),

    #[error("存储错误: {0}")]
    StorageError(String),
}

/// 告警规则
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertRule {
    pub id: String,
    pub tenant_id: String,
    pub name: String,
    pub description: Option<String>,
    /// 关联的数据源
    pub data_source: AlertDataSource,
    /// 告警条件列表（支持多条件组合）
    pub conditions: Vec<AlertConditionRule>,
    /// 条件组合方式
    pub condition_logic: ConditionLogic,
    /// 触发策略
    pub trigger_policy: TriggerPolicy,
    /// 调度配置
    pub schedule: AlertSchedule,
    /// 通知配置
    pub notification_config: AlertNotificationConfig,
    /// 是否启用
    pub enabled: bool,
    /// 创建者
    pub created_by: String,
    /// 创建时间
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// 更新时间
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// 告警数据源
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertDataSource {
    /// 数据源类型
    pub source_type: AlertDataSourceType,
    /// 资源 ID
    pub resource_id: String,
    /// 资源类型
    pub resource_type: ResourceType,
    /// 查询或指标
    pub query: Option<String>,
    /// 指标名称
    pub metric: Option<String>,
}

/// 数据源类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AlertDataSourceType {
    /// 数据集查询结果
    Dataset,
    /// 仪表盘指标
    Dashboard,
    /// 报表数据
    Report,
    /// 自定义查询
    Query,
}

/// 告警条件规则
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertConditionRule {
    pub id: String,
    /// 字段名
    pub field: String,
    /// 操作符
    pub operator: AlertOperator,
    /// 阈值
    pub threshold: ThresholdValue,
    /// 聚合方式（可选）
    pub aggregation: Option<AlertAggregation>,
    /// 时间窗口（用于聚合）
    pub time_window: Option<TimeWindow>,
}

/// 阈值类型
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ThresholdValue {
    /// 静态值
    Static { value: serde_json::Value },
    /// 百分比变化
    PercentageChange { baseline: f64, change_percent: f64 },
    /// 标准差
    StandardDeviation { sigma: f64 },
    /// 动态基线
    DynamicBaseline { days: i32, multiplier: f64 },
}

/// 时间窗口
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeWindow {
    pub duration_minutes: i32,
    pub offset_minutes: Option<i32>,
}

/// 条件组合逻辑
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ConditionLogic {
    /// 所有条件都满足
    And,
    /// 任一条件满足
    Or,
}

/// 触发策略
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TriggerPolicy {
    /// 连续触发次数要求
    pub consecutive_triggers: i32,
    /// 触发间隔（分钟）
    pub trigger_interval_minutes: i32,
    /// 恢复后重新触发的冷却时间（分钟）
    pub cooldown_minutes: i32,
    /// 最大通知次数（0=无限）
    pub max_notifications: i32,
}

impl Default for TriggerPolicy {
    fn default() -> Self {
        Self {
            consecutive_triggers: 1,
            trigger_interval_minutes: 5,
            cooldown_minutes: 60,
            max_notifications: 0,
        }
    }
}

/// 告警调度
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertSchedule {
    /// 调度类型
    pub schedule_type: ScheduleType,
    /// Cron 表达式（用于定时调度）
    pub cron_expression: Option<String>,
    /// 检查间隔（分钟，用于间隔调度）
    pub interval_minutes: Option<i32>,
    /// 时区
    pub timezone: String,
    /// 下次运行时间
    pub next_run_at: Option<chrono::DateTime<chrono::Utc>>,
    /// 上次运行时间
    pub last_run_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// 调度类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ScheduleType {
    /// 按间隔检查
    Interval,
    /// 按 Cron 表达式
    Cron,
    /// 实时（数据更新时检查）
    Realtime,
}

/// 告警通知配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertNotificationConfig {
    /// 通知渠道
    pub channels: Vec<AlertNotificationChannel>,
    /// 通知接收者
    pub recipients: Vec<AlertRecipient>,
    /// 通知模板
    pub template: Option<AlertNotificationTemplate>,
    /// 是否包含详细数据
    pub include_details: bool,
}

/// 告警通知渠道
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AlertNotificationChannel {
    /// 应用内通知
    InApp,
    /// 邮件
    Email { smtp_config_id: Option<String> },
    /// Slack
    Slack { webhook_url: String, channel: String },
    /// 企业微信
    WeChat { webhook_url: String },
    /// 钉钉
    DingTalk { webhook_url: String, secret: Option<String> },
    /// Webhook
    Webhook {
        url: String,
        method: String,
        headers: HashMap<String, String>,
    },
    /// PagerDuty
    PagerDuty { routing_key: String, severity: String },
}

/// 告警接收者
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertRecipient {
    pub recipient_type: RecipientType,
    pub recipient_id: String,
}

/// 接收者类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RecipientType {
    User,
    Group,
    Role,
    Email,
}

/// 告警通知模板
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertNotificationTemplate {
    pub title_template: String,
    pub body_template: String,
}

/// 告警执行结果
#[derive(Debug, Clone, Serialize)]
pub struct AlertExecutionResult {
    pub alert_id: String,
    pub execution_id: String,
    pub executed_at: chrono::DateTime<chrono::Utc>,
    pub triggered: bool,
    pub condition_results: Vec<ConditionResult>,
    pub actual_values: HashMap<String, serde_json::Value>,
    pub status: AlertExecutionStatus,
    pub error_message: Option<String>,
}

/// 条件结果
#[derive(Debug, Clone, Serialize)]
pub struct ConditionResult {
    pub condition_id: String,
    pub field: String,
    pub operator: AlertOperator,
    pub threshold: serde_json::Value,
    pub actual_value: serde_json::Value,
    pub satisfied: bool,
}

/// 执行状态
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AlertExecutionStatus {
    Success,
    Failed,
    Skipped,
    Timeout,
}

/// 告警状态
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertState {
    pub alert_id: String,
    pub current_status: AlertCurrentStatus,
    pub consecutive_trigger_count: i32,
    pub last_triggered_at: Option<chrono::DateTime<chrono::Utc>>,
    pub last_notification_at: Option<chrono::DateTime<chrono::Utc>>,
    pub notification_count: i32,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// 当前告警状态
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AlertCurrentStatus {
    /// 正常
    Ok,
    /// 警告中
    Alerting,
    /// 待确认
    Pending,
    /// 已静默
    Silenced,
    /// 已禁用
    Disabled,
}

/// 告警仓储
pub struct AlertRepository {
    rules: RwLock<HashMap<String, AlertRule>>,
    states: RwLock<HashMap<String, AlertState>>,
    history: RwLock<Vec<AlertHistory>>,
    executions: RwLock<Vec<AlertExecutionResult>>,
}

impl AlertRepository {
    pub fn new() -> Self {
        Self {
            rules: RwLock::new(HashMap::new()),
            states: RwLock::new(HashMap::new()),
            history: RwLock::new(Vec::new()),
            executions: RwLock::new(Vec::new()),
        }
    }

    /// 创建告警规则
    pub async fn create_rule(&self, rule: AlertRule) -> Result<AlertRule, AlertError> {
        let mut rules = self.rules.write().await;
        rules.insert(rule.id.clone(), rule.clone());

        // 初始化状态
        let state = AlertState {
            alert_id: rule.id.clone(),
            current_status: AlertCurrentStatus::Ok,
            consecutive_trigger_count: 0,
            last_triggered_at: None,
            last_notification_at: None,
            notification_count: 0,
            updated_at: chrono::Utc::now(),
        };
        let mut states = self.states.write().await;
        states.insert(rule.id.clone(), state);

        Ok(rule)
    }

    /// 获取告警规则
    pub async fn get_rule(&self, id: &str) -> Result<AlertRule, AlertError> {
        let rules = self.rules.read().await;
        rules
            .get(id)
            .cloned()
            .ok_or_else(|| AlertError::NotFound(id.to_string()))
    }

    /// 更新告警规则
    pub async fn update_rule(&self, rule: AlertRule) -> Result<AlertRule, AlertError> {
        let mut rules = self.rules.write().await;
        if !rules.contains_key(&rule.id) {
            return Err(AlertError::NotFound(rule.id));
        }
        rules.insert(rule.id.clone(), rule.clone());
        Ok(rule)
    }

    /// 删除告警规则
    pub async fn delete_rule(&self, id: &str) -> Result<(), AlertError> {
        let mut rules = self.rules.write().await;
        rules.remove(id);
        let mut states = self.states.write().await;
        states.remove(id);
        Ok(())
    }

    /// 列出所有告警规则
    pub async fn list_rules(&self, tenant_id: &str) -> Result<Vec<AlertRule>, AlertError> {
        let rules = self.rules.read().await;
        Ok(rules
            .values()
            .filter(|r| r.tenant_id == tenant_id)
            .cloned()
            .collect())
    }

    /// 列出启用的告警规则
    pub async fn list_enabled_rules(&self) -> Result<Vec<AlertRule>, AlertError> {
        let rules = self.rules.read().await;
        Ok(rules.values().filter(|r| r.enabled).cloned().collect())
    }

    /// 获取告警状态
    pub async fn get_state(&self, alert_id: &str) -> Result<AlertState, AlertError> {
        let states = self.states.read().await;
        states
            .get(alert_id)
            .cloned()
            .ok_or_else(|| AlertError::NotFound(alert_id.to_string()))
    }

    /// 更新告警状态
    pub async fn update_state(&self, state: AlertState) -> Result<(), AlertError> {
        let mut states = self.states.write().await;
        states.insert(state.alert_id.clone(), state);
        Ok(())
    }

    /// 记录执行结果
    pub async fn record_execution(&self, result: AlertExecutionResult) -> Result<(), AlertError> {
        let mut executions = self.executions.write().await;
        executions.push(result);
        Ok(())
    }

    /// 记录告警历史
    pub async fn record_history(&self, history: AlertHistory) -> Result<(), AlertError> {
        let mut hist = self.history.write().await;
        hist.push(history);
        Ok(())
    }

    /// 获取告警历史
    pub async fn get_history(&self, alert_id: &str, limit: usize) -> Result<Vec<AlertHistory>, AlertError> {
        let history = self.history.read().await;
        let mut result: Vec<AlertHistory> = history
            .iter()
            .filter(|h| h.alert_id == alert_id)
            .cloned()
            .collect();
        result.sort_by(|a, b| b.triggered_at.cmp(&a.triggered_at));
        Ok(result.into_iter().take(limit).collect())
    }

    /// 获取执行历史
    pub async fn get_executions(&self, alert_id: &str, limit: usize) -> Result<Vec<AlertExecutionResult>, AlertError> {
        let executions = self.executions.read().await;
        let mut result: Vec<AlertExecutionResult> = executions
            .iter()
            .filter(|e| e.alert_id == alert_id)
            .cloned()
            .collect();
        result.sort_by(|a, b| b.executed_at.cmp(&a.executed_at));
        Ok(result.into_iter().take(limit).collect())
    }
}

impl Default for AlertRepository {
    fn default() -> Self {
        Self::new()
    }
}

/// 告警服务
pub struct AlertService {
    repository: Arc<AlertRepository>,
}

impl AlertService {
    pub fn new(repository: Arc<AlertRepository>) -> Self {
        Self { repository }
    }

    /// 创建告警规则
    pub async fn create_alert_rule(&self, rule: AlertRule) -> Result<AlertRule, AlertError> {
        // 验证条件
        self.validate_conditions(&rule.conditions)?;
        self.repository.create_rule(rule).await
    }

    /// 获取告警规则
    pub async fn get_alert_rule(&self, id: &str) -> Result<AlertRule, AlertError> {
        self.repository.get_rule(id).await
    }

    /// 更新告警规则
    pub async fn update_alert_rule(&self, mut rule: AlertRule) -> Result<AlertRule, AlertError> {
        self.validate_conditions(&rule.conditions)?;
        rule.updated_at = chrono::Utc::now();
        self.repository.update_rule(rule).await
    }

    /// 删除告警规则
    pub async fn delete_alert_rule(&self, id: &str) -> Result<(), AlertError> {
        self.repository.delete_rule(id).await
    }

    /// 列出告警规则
    pub async fn list_alert_rules(&self, tenant_id: &str) -> Result<Vec<AlertRule>, AlertError> {
        self.repository.list_rules(tenant_id).await
    }

    /// 启用/禁用告警
    pub async fn toggle_alert(&self, id: &str, enabled: bool) -> Result<AlertRule, AlertError> {
        let mut rule = self.repository.get_rule(id).await?;
        rule.enabled = enabled;
        rule.updated_at = chrono::Utc::now();
        self.repository.update_rule(rule).await
    }

    /// 评估告警条件
    pub async fn evaluate_alert(
        &self,
        alert_id: &str,
        data: HashMap<String, serde_json::Value>,
    ) -> Result<AlertExecutionResult, AlertError> {
        let rule = self.repository.get_rule(alert_id).await?;

        if !rule.enabled {
            return Ok(AlertExecutionResult {
                alert_id: alert_id.to_string(),
                execution_id: uuid::Uuid::new_v4().to_string(),
                executed_at: chrono::Utc::now(),
                triggered: false,
                condition_results: vec![],
                actual_values: data,
                status: AlertExecutionStatus::Skipped,
                error_message: Some("告警已禁用".to_string()),
            });
        }

        let mut condition_results = Vec::new();
        let mut all_satisfied = true;
        let mut any_satisfied = false;

        for condition in &rule.conditions {
            let actual_value = data
                .get(&condition.field)
                .cloned()
                .unwrap_or(serde_json::Value::Null);

            let satisfied = self.evaluate_condition(condition, &actual_value)?;

            condition_results.push(ConditionResult {
                condition_id: condition.id.clone(),
                field: condition.field.clone(),
                operator: condition.operator,
                threshold: self.threshold_to_value(&condition.threshold),
                actual_value: actual_value.clone(),
                satisfied,
            });

            if satisfied {
                any_satisfied = true;
            } else {
                all_satisfied = false;
            }
        }

        let triggered = match rule.condition_logic {
            ConditionLogic::And => all_satisfied,
            ConditionLogic::Or => any_satisfied,
        };

        let result = AlertExecutionResult {
            alert_id: alert_id.to_string(),
            execution_id: uuid::Uuid::new_v4().to_string(),
            executed_at: chrono::Utc::now(),
            triggered,
            condition_results,
            actual_values: data,
            status: AlertExecutionStatus::Success,
            error_message: None,
        };

        // 记录执行结果
        self.repository.record_execution(result.clone()).await?;

        // 更新状态
        if triggered {
            self.handle_trigger(&rule, &result).await?;
        } else {
            self.handle_recovery(&rule).await?;
        }

        Ok(result)
    }

    /// 评估单个条件
    fn evaluate_condition(
        &self,
        condition: &AlertConditionRule,
        actual_value: &serde_json::Value,
    ) -> Result<bool, AlertError> {
        let threshold_value = match &condition.threshold {
            ThresholdValue::Static { value } => value.clone(),
            _ => {
                // 简化处理，复杂阈值类型需要额外逻辑
                return Err(AlertError::InvalidCondition("暂不支持此阈值类型".to_string()));
            }
        };

        match condition.operator {
            AlertOperator::Equals => Ok(actual_value == &threshold_value),
            AlertOperator::NotEquals => Ok(actual_value != &threshold_value),
            AlertOperator::GreaterThan => {
                self.compare_values(actual_value, &threshold_value, |a, b| a > b)
            }
            AlertOperator::GreaterThanOrEquals => {
                self.compare_values(actual_value, &threshold_value, |a, b| a >= b)
            }
            AlertOperator::LessThan => {
                self.compare_values(actual_value, &threshold_value, |a, b| a < b)
            }
            AlertOperator::LessThanOrEquals => {
                self.compare_values(actual_value, &threshold_value, |a, b| a <= b)
            }
            AlertOperator::Contains => {
                if let (Some(s1), Some(s2)) = (actual_value.as_str(), threshold_value.as_str()) {
                    Ok(s1.contains(s2))
                } else {
                    Ok(false)
                }
            }
            AlertOperator::IsNull => Ok(actual_value.is_null()),
            AlertOperator::IsNotNull => Ok(!actual_value.is_null()),
            AlertOperator::InRange | AlertOperator::OutOfRange => {
                // 需要阈值是数组 [min, max]
                if let Some(arr) = threshold_value.as_array() {
                    if arr.len() == 2 {
                        let min = arr[0].as_f64().unwrap_or(f64::MIN);
                        let max = arr[1].as_f64().unwrap_or(f64::MAX);
                        let actual = actual_value.as_f64().unwrap_or(0.0);

                        let in_range = actual >= min && actual <= max;
                        Ok(if condition.operator == AlertOperator::InRange {
                            in_range
                        } else {
                            !in_range
                        })
                    } else {
                        Ok(false)
                    }
                } else {
                    Ok(false)
                }
            }
        }
    }

    /// 比较数值
    fn compare_values<F>(
        &self,
        actual: &serde_json::Value,
        threshold: &serde_json::Value,
        compare: F,
    ) -> Result<bool, AlertError>
    where
        F: Fn(f64, f64) -> bool,
    {
        let actual_num = actual.as_f64().ok_or_else(|| {
            AlertError::EvaluationFailed("实际值不是数字".to_string())
        })?;
        let threshold_num = threshold.as_f64().ok_or_else(|| {
            AlertError::EvaluationFailed("阈值不是数字".to_string())
        })?;

        Ok(compare(actual_num, threshold_num))
    }

    /// 阈值转换为值
    fn threshold_to_value(&self, threshold: &ThresholdValue) -> serde_json::Value {
        match threshold {
            ThresholdValue::Static { value } => value.clone(),
            ThresholdValue::PercentageChange { baseline, change_percent } => {
                serde_json::json!({
                    "baseline": baseline,
                    "change_percent": change_percent
                })
            }
            ThresholdValue::StandardDeviation { sigma } => {
                serde_json::json!({ "sigma": sigma })
            }
            ThresholdValue::DynamicBaseline { days, multiplier } => {
                serde_json::json!({
                    "days": days,
                    "multiplier": multiplier
                })
            }
        }
    }

    /// 处理触发
    async fn handle_trigger(
        &self,
        rule: &AlertRule,
        result: &AlertExecutionResult,
    ) -> Result<(), AlertError> {
        let mut state = self.repository.get_state(&rule.id).await?;

        state.consecutive_trigger_count += 1;
        state.updated_at = chrono::Utc::now();

        // 检查是否满足连续触发要求
        if state.consecutive_trigger_count >= rule.trigger_policy.consecutive_triggers {
            // 检查冷却时间
            let should_notify = if let Some(last_notification) = state.last_notification_at {
                let cooldown = chrono::Duration::minutes(rule.trigger_policy.cooldown_minutes as i64);
                chrono::Utc::now() - last_notification > cooldown
            } else {
                true
            };

            // 检查最大通知次数
            let within_limit = rule.trigger_policy.max_notifications == 0
                || state.notification_count < rule.trigger_policy.max_notifications;

            if should_notify && within_limit {
                state.current_status = AlertCurrentStatus::Alerting;
                state.last_triggered_at = Some(chrono::Utc::now());
                state.last_notification_at = Some(chrono::Utc::now());
                state.notification_count += 1;

                // 记录历史
                let history = AlertHistory {
                    id: uuid::Uuid::new_v4().to_string(),
                    alert_id: rule.id.clone(),
                    triggered_at: chrono::Utc::now(),
                    condition_value: serde_json::json!(result.actual_values),
                    threshold_value: serde_json::json!(rule.conditions.iter().map(|c| {
                        self.threshold_to_value(&c.threshold)
                    }).collect::<Vec<_>>()),
                    status: AlertStatus::Triggered,
                    notified_users: rule.notification_config.recipients.iter()
                        .map(|r| r.recipient_id.clone())
                        .collect(),
                };
                self.repository.record_history(history).await?;
            }
        }

        self.repository.update_state(state).await
    }

    /// 处理恢复
    async fn handle_recovery(&self, rule: &AlertRule) -> Result<(), AlertError> {
        let mut state = self.repository.get_state(&rule.id).await?;

        if state.current_status == AlertCurrentStatus::Alerting {
            state.current_status = AlertCurrentStatus::Ok;

            // 记录恢复历史
            let history = AlertHistory {
                id: uuid::Uuid::new_v4().to_string(),
                alert_id: rule.id.clone(),
                triggered_at: chrono::Utc::now(),
                condition_value: serde_json::Value::Null,
                threshold_value: serde_json::Value::Null,
                status: AlertStatus::Resolved,
                notified_users: vec![],
            };
            self.repository.record_history(history).await?;
        }

        state.consecutive_trigger_count = 0;
        state.updated_at = chrono::Utc::now();

        self.repository.update_state(state).await
    }

    /// 静默告警
    pub async fn silence_alert(
        &self,
        alert_id: &str,
        duration_minutes: i32,
    ) -> Result<(), AlertError> {
        let mut state = self.repository.get_state(alert_id).await?;
        state.current_status = AlertCurrentStatus::Silenced;
        state.updated_at = chrono::Utc::now();
        self.repository.update_state(state).await
    }

    /// 确认告警
    pub async fn acknowledge_alert(&self, alert_id: &str, user_id: &str) -> Result<(), AlertError> {
        let mut state = self.repository.get_state(alert_id).await?;

        // 记录确认历史
        let history = AlertHistory {
            id: uuid::Uuid::new_v4().to_string(),
            alert_id: alert_id.to_string(),
            triggered_at: chrono::Utc::now(),
            condition_value: serde_json::Value::Null,
            threshold_value: serde_json::Value::Null,
            status: AlertStatus::Acknowledged,
            notified_users: vec![user_id.to_string()],
        };
        self.repository.record_history(history).await?;

        state.updated_at = chrono::Utc::now();
        self.repository.update_state(state).await
    }

    /// 获取告警状态
    pub async fn get_alert_status(&self, alert_id: &str) -> Result<AlertState, AlertError> {
        self.repository.get_state(alert_id).await
    }

    /// 获取告警历史
    pub async fn get_alert_history(&self, alert_id: &str, limit: usize) -> Result<Vec<AlertHistory>, AlertError> {
        self.repository.get_history(alert_id, limit).await
    }

    /// 获取执行历史
    pub async fn get_execution_history(
        &self,
        alert_id: &str,
        limit: usize,
    ) -> Result<Vec<AlertExecutionResult>, AlertError> {
        self.repository.get_executions(alert_id, limit).await
    }

    /// 验证条件
    fn validate_conditions(&self, conditions: &[AlertConditionRule]) -> Result<(), AlertError> {
        if conditions.is_empty() {
            return Err(AlertError::InvalidCondition("至少需要一个条件".to_string()));
        }

        for condition in conditions {
            if condition.field.is_empty() {
                return Err(AlertError::InvalidCondition("字段名不能为空".to_string()));
            }
        }

        Ok(())
    }

    /// 获取告警摘要
    pub async fn get_alert_summary(&self, tenant_id: &str) -> Result<AlertSummary, AlertError> {
        let rules = self.repository.list_rules(tenant_id).await?;

        let mut total = 0;
        let mut enabled = 0;
        let mut alerting = 0;
        let mut ok = 0;

        for rule in &rules {
            total += 1;
            if rule.enabled {
                enabled += 1;
                if let Ok(state) = self.repository.get_state(&rule.id).await {
                    match state.current_status {
                        AlertCurrentStatus::Alerting => alerting += 1,
                        AlertCurrentStatus::Ok => ok += 1,
                        _ => {}
                    }
                }
            }
        }

        Ok(AlertSummary {
            total_rules: total,
            enabled_rules: enabled,
            alerting_count: alerting,
            ok_count: ok,
        })
    }
}

/// 告警摘要
#[derive(Debug, Clone, Serialize)]
pub struct AlertSummary {
    pub total_rules: usize,
    pub enabled_rules: usize,
    pub alerting_count: usize,
    pub ok_count: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_service() -> AlertService {
        let repo = Arc::new(AlertRepository::new());
        AlertService::new(repo)
    }

    fn create_test_rule() -> AlertRule {
        AlertRule {
            id: uuid::Uuid::new_v4().to_string(),
            tenant_id: "tenant-1".to_string(),
            name: "测试告警".to_string(),
            description: Some("测试用告警规则".to_string()),
            data_source: AlertDataSource {
                source_type: AlertDataSourceType::Dataset,
                resource_id: "dataset-1".to_string(),
                resource_type: ResourceType::Dataset,
                query: None,
                metric: Some("sales".to_string()),
            },
            conditions: vec![AlertConditionRule {
                id: "cond-1".to_string(),
                field: "value".to_string(),
                operator: AlertOperator::GreaterThan,
                threshold: ThresholdValue::Static {
                    value: serde_json::json!(100),
                },
                aggregation: None,
                time_window: None,
            }],
            condition_logic: ConditionLogic::And,
            trigger_policy: TriggerPolicy::default(),
            schedule: AlertSchedule {
                schedule_type: ScheduleType::Interval,
                cron_expression: None,
                interval_minutes: Some(5),
                timezone: "Asia/Shanghai".to_string(),
                next_run_at: None,
                last_run_at: None,
            },
            notification_config: AlertNotificationConfig {
                channels: vec![AlertNotificationChannel::InApp],
                recipients: vec![AlertRecipient {
                    recipient_type: RecipientType::User,
                    recipient_id: "user-1".to_string(),
                }],
                template: None,
                include_details: true,
            },
            enabled: true,
            created_by: "user-1".to_string(),
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        }
    }

    #[tokio::test]
    async fn test_create_and_evaluate_alert() {
        let service = create_test_service();
        let rule = create_test_rule();

        // 创建告警
        let created = service.create_alert_rule(rule.clone()).await.unwrap();
        assert_eq!(created.name, "测试告警");

        // 评估（不触发）
        let mut data = HashMap::new();
        data.insert("value".to_string(), serde_json::json!(50));
        let result = service.evaluate_alert(&created.id, data).await.unwrap();
        assert!(!result.triggered);

        // 评估（触发）
        let mut data2 = HashMap::new();
        data2.insert("value".to_string(), serde_json::json!(150));
        let result2 = service.evaluate_alert(&created.id, data2).await.unwrap();
        assert!(result2.triggered);
    }

    #[tokio::test]
    async fn test_toggle_alert() {
        let service = create_test_service();
        let rule = create_test_rule();

        let created = service.create_alert_rule(rule).await.unwrap();
        assert!(created.enabled);

        // 禁用
        let disabled = service.toggle_alert(&created.id, false).await.unwrap();
        assert!(!disabled.enabled);

        // 评估禁用的告警
        let mut data = HashMap::new();
        data.insert("value".to_string(), serde_json::json!(150));
        let result = service.evaluate_alert(&created.id, data).await.unwrap();
        assert_eq!(result.status, AlertExecutionStatus::Skipped);
    }

    #[tokio::test]
    async fn test_alert_status() {
        let service = create_test_service();
        let rule = create_test_rule();

        let created = service.create_alert_rule(rule).await.unwrap();

        // 获取初始状态
        let state = service.get_alert_status(&created.id).await.unwrap();
        assert_eq!(state.current_status, AlertCurrentStatus::Ok);
        assert_eq!(state.consecutive_trigger_count, 0);

        // 触发告警
        let mut data = HashMap::new();
        data.insert("value".to_string(), serde_json::json!(150));
        service.evaluate_alert(&created.id, data).await.unwrap();

        // 检查状态更新
        let state2 = service.get_alert_status(&created.id).await.unwrap();
        assert_eq!(state2.current_status, AlertCurrentStatus::Alerting);
    }

    #[tokio::test]
    async fn test_multiple_conditions() {
        let service = create_test_service();
        let mut rule = create_test_rule();

        // 添加第二个条件
        rule.conditions.push(AlertConditionRule {
            id: "cond-2".to_string(),
            field: "count".to_string(),
            operator: AlertOperator::LessThan,
            threshold: ThresholdValue::Static {
                value: serde_json::json!(10),
            },
            aggregation: None,
            time_window: None,
        });
        rule.condition_logic = ConditionLogic::And;

        let created = service.create_alert_rule(rule).await.unwrap();

        // 只满足一个条件（不触发）
        let mut data1 = HashMap::new();
        data1.insert("value".to_string(), serde_json::json!(150));
        data1.insert("count".to_string(), serde_json::json!(20));
        let result1 = service.evaluate_alert(&created.id, data1).await.unwrap();
        assert!(!result1.triggered);

        // 满足所有条件（触发）
        let mut data2 = HashMap::new();
        data2.insert("value".to_string(), serde_json::json!(150));
        data2.insert("count".to_string(), serde_json::json!(5));
        let result2 = service.evaluate_alert(&created.id, data2).await.unwrap();
        assert!(result2.triggered);
    }
}
