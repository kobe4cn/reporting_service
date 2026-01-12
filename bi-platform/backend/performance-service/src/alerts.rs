//! # Alert Management
//!
//! 告警规则管理、告警检测和通知模块。

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::RwLock;

use crate::models::{
    AlertCondition, AlertInstance, AlertRule, AlertSeverity, AlertStatus, MetricDataPoint,
};

// ============================================================================
// Errors
// ============================================================================

/// 告警操作错误
#[derive(Debug, Error)]
pub enum AlertError {
    #[error("Alert rule not found: {0}")]
    RuleNotFound(String),

    #[error("Alert instance not found: {0}")]
    InstanceNotFound(String),

    #[error("Invalid alert configuration: {0}")]
    InvalidConfig(String),

    #[error("Notification error: {0}")]
    NotificationError(String),

    #[error("Evaluation error: {0}")]
    EvaluationError(String),
}

// ============================================================================
// Alert Evaluator
// ============================================================================

/// 告警评估器
pub struct AlertEvaluator;

impl AlertEvaluator {
    pub fn new() -> Self {
        Self
    }

    /// 评估告警条件
    pub fn evaluate(
        &self,
        rule: &AlertRule,
        current_value: f64,
        previous_value: Option<f64>,
    ) -> bool {
        match rule.condition {
            AlertCondition::GreaterThan => current_value > rule.threshold,
            AlertCondition::GreaterThanOrEqual => current_value >= rule.threshold,
            AlertCondition::LessThan => current_value < rule.threshold,
            AlertCondition::LessThanOrEqual => current_value <= rule.threshold,
            AlertCondition::Equal => (current_value - rule.threshold).abs() < f64::EPSILON,
            AlertCondition::NotEqual => (current_value - rule.threshold).abs() >= f64::EPSILON,
            AlertCondition::PercentageIncrease => {
                if let Some(prev) = previous_value {
                    if prev > 0.0 {
                        let change = ((current_value - prev) / prev) * 100.0;
                        change > rule.threshold
                    } else {
                        false
                    }
                } else {
                    false
                }
            }
            AlertCondition::PercentageDecrease => {
                if let Some(prev) = previous_value {
                    if prev > 0.0 {
                        let change = ((prev - current_value) / prev) * 100.0;
                        change > rule.threshold
                    } else {
                        false
                    }
                } else {
                    false
                }
            }
        }
    }

    /// 评估数据点序列是否触发告警
    pub fn evaluate_series(
        &self,
        rule: &AlertRule,
        data_points: &[MetricDataPoint],
    ) -> Option<f64> {
        if data_points.is_empty() {
            return None;
        }

        // 计算持续时间内的平均值
        let values: Vec<f64> = data_points.iter().map(|p| p.value).collect();
        let avg = values.iter().sum::<f64>() / values.len() as f64;

        let previous = if values.len() > 1 {
            Some(values[values.len() - 2])
        } else {
            None
        };

        if self.evaluate(rule, avg, previous) {
            Some(avg)
        } else {
            None
        }
    }

    /// 生成告警消息
    pub fn generate_message(&self, rule: &AlertRule, value: f64) -> String {
        let condition_str = match rule.condition {
            AlertCondition::GreaterThan => ">",
            AlertCondition::GreaterThanOrEqual => ">=",
            AlertCondition::LessThan => "<",
            AlertCondition::LessThanOrEqual => "<=",
            AlertCondition::Equal => "==",
            AlertCondition::NotEqual => "!=",
            AlertCondition::PercentageIncrease => "increased by",
            AlertCondition::PercentageDecrease => "decreased by",
        };

        format!(
            "{}: Current value {:.2} {} threshold {:.2}",
            rule.name, value, condition_str, rule.threshold
        )
    }
}

impl Default for AlertEvaluator {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// Alert Manager
// ============================================================================

/// 告警管理器
pub struct AlertManager {
    rules: Arc<RwLock<HashMap<String, AlertRule>>>,
    instances: Arc<RwLock<HashMap<String, AlertInstance>>>,
    evaluator: AlertEvaluator,
    notifiers: Vec<Arc<dyn AlertNotifier>>,
}

impl AlertManager {
    pub fn new() -> Self {
        Self {
            rules: Arc::new(RwLock::new(HashMap::new())),
            instances: Arc::new(RwLock::new(HashMap::new())),
            evaluator: AlertEvaluator::new(),
            notifiers: Vec::new(),
        }
    }

    /// 添加通知器
    pub fn add_notifier(&mut self, notifier: Arc<dyn AlertNotifier>) {
        self.notifiers.push(notifier);
    }

    // ========================================================================
    // Rule Management
    // ========================================================================

    /// 创建告警规则
    pub async fn create_rule(&self, rule: AlertRule) -> Result<AlertRule, AlertError> {
        let mut rules = self.rules.write().await;
        if rules.contains_key(&rule.id) {
            return Err(AlertError::InvalidConfig(format!(
                "Rule already exists: {}",
                rule.id
            )));
        }
        rules.insert(rule.id.clone(), rule.clone());
        Ok(rule)
    }

    /// 获取告警规则
    pub async fn get_rule(&self, id: &str) -> Result<Option<AlertRule>, AlertError> {
        let rules = self.rules.read().await;
        Ok(rules.get(id).cloned())
    }

    /// 列出租户的告警规则
    pub async fn list_rules(&self, tenant_id: &str) -> Result<Vec<AlertRule>, AlertError> {
        let rules = self.rules.read().await;
        let result: Vec<_> = rules
            .values()
            .filter(|r| r.tenant_id == tenant_id)
            .cloned()
            .collect();
        Ok(result)
    }

    /// 更新告警规则
    pub async fn update_rule(&self, rule: AlertRule) -> Result<AlertRule, AlertError> {
        let mut rules = self.rules.write().await;
        if !rules.contains_key(&rule.id) {
            return Err(AlertError::RuleNotFound(rule.id));
        }
        rules.insert(rule.id.clone(), rule.clone());
        Ok(rule)
    }

    /// 删除告警规则
    pub async fn delete_rule(&self, id: &str) -> Result<bool, AlertError> {
        let mut rules = self.rules.write().await;
        Ok(rules.remove(id).is_some())
    }

    /// 启用告警规则
    pub async fn enable_rule(&self, id: &str) -> Result<AlertRule, AlertError> {
        let mut rules = self.rules.write().await;
        if let Some(rule) = rules.get_mut(id) {
            rule.enabled = true;
            rule.updated_at = Utc::now();
            Ok(rule.clone())
        } else {
            Err(AlertError::RuleNotFound(id.to_string()))
        }
    }

    /// 禁用告警规则
    pub async fn disable_rule(&self, id: &str) -> Result<AlertRule, AlertError> {
        let mut rules = self.rules.write().await;
        if let Some(rule) = rules.get_mut(id) {
            rule.enabled = false;
            rule.updated_at = Utc::now();
            Ok(rule.clone())
        } else {
            Err(AlertError::RuleNotFound(id.to_string()))
        }
    }

    // ========================================================================
    // Alert Instance Management
    // ========================================================================

    /// 触发告警
    pub async fn fire_alert(
        &self,
        rule: &AlertRule,
        metric_value: f64,
    ) -> Result<AlertInstance, AlertError> {
        let instance = AlertInstance {
            id: uuid::Uuid::new_v4().to_string(),
            rule_id: rule.id.clone(),
            rule_name: rule.name.clone(),
            tenant_id: rule.tenant_id.clone(),
            status: AlertStatus::Firing,
            severity: rule.severity,
            metric_value,
            threshold_value: rule.threshold,
            message: self.evaluator.generate_message(rule, metric_value),
            triggered_at: Utc::now(),
            acknowledged_at: None,
            resolved_at: None,
            acknowledged_by: None,
            resolved_by: None,
            notes: None,
        };

        let mut instances = self.instances.write().await;
        instances.insert(instance.id.clone(), instance.clone());

        // 发送通知
        for notifier in &self.notifiers {
            let _ = notifier.notify(&instance).await;
        }

        Ok(instance)
    }

    /// 获取告警实例
    pub async fn get_instance(&self, id: &str) -> Result<Option<AlertInstance>, AlertError> {
        let instances = self.instances.read().await;
        Ok(instances.get(id).cloned())
    }

    /// 列出告警实例
    pub async fn list_instances(&self, tenant_id: &str) -> Result<Vec<AlertInstance>, AlertError> {
        let instances = self.instances.read().await;
        let result: Vec<_> = instances
            .values()
            .filter(|i| i.tenant_id == tenant_id)
            .cloned()
            .collect();
        Ok(result)
    }

    /// 列出活动告警
    pub async fn list_active_alerts(&self, tenant_id: &str) -> Result<Vec<AlertInstance>, AlertError> {
        let instances = self.instances.read().await;
        let result: Vec<_> = instances
            .values()
            .filter(|i| i.tenant_id == tenant_id && i.status == AlertStatus::Firing)
            .cloned()
            .collect();
        Ok(result)
    }

    /// 确认告警
    pub async fn acknowledge_alert(
        &self,
        id: &str,
        acknowledged_by: &str,
    ) -> Result<AlertInstance, AlertError> {
        let mut instances = self.instances.write().await;
        if let Some(instance) = instances.get_mut(id) {
            instance.status = AlertStatus::Acknowledged;
            instance.acknowledged_at = Some(Utc::now());
            instance.acknowledged_by = Some(acknowledged_by.to_string());
            Ok(instance.clone())
        } else {
            Err(AlertError::InstanceNotFound(id.to_string()))
        }
    }

    /// 解决告警
    pub async fn resolve_alert(
        &self,
        id: &str,
        resolved_by: &str,
        notes: Option<String>,
    ) -> Result<AlertInstance, AlertError> {
        let mut instances = self.instances.write().await;
        if let Some(instance) = instances.get_mut(id) {
            instance.status = AlertStatus::Resolved;
            instance.resolved_at = Some(Utc::now());
            instance.resolved_by = Some(resolved_by.to_string());
            instance.notes = notes;
            Ok(instance.clone())
        } else {
            Err(AlertError::InstanceNotFound(id.to_string()))
        }
    }

    /// 静默告警
    pub async fn silence_alert(&self, id: &str) -> Result<AlertInstance, AlertError> {
        let mut instances = self.instances.write().await;
        if let Some(instance) = instances.get_mut(id) {
            instance.status = AlertStatus::Silenced;
            Ok(instance.clone())
        } else {
            Err(AlertError::InstanceNotFound(id.to_string()))
        }
    }

    // ========================================================================
    // Evaluation
    // ========================================================================

    /// 评估所有启用的规则
    pub async fn evaluate_rules(
        &self,
        tenant_id: &str,
        metrics: &HashMap<String, Vec<MetricDataPoint>>,
    ) -> Result<Vec<AlertInstance>, AlertError> {
        let rules = self.rules.read().await;
        let enabled_rules: Vec<_> = rules
            .values()
            .filter(|r| r.tenant_id == tenant_id && r.enabled)
            .cloned()
            .collect();
        drop(rules);

        let mut fired_alerts = Vec::new();

        for rule in enabled_rules {
            let metric_key = format!("{:?}", rule.metric_type).to_lowercase();
            if let Some(data_points) = metrics.get(&metric_key) {
                if let Some(value) = self.evaluator.evaluate_series(&rule, data_points) {
                    let instance = self.fire_alert(&rule, value).await?;
                    fired_alerts.push(instance);
                }
            }
        }

        Ok(fired_alerts)
    }
}

impl Default for AlertManager {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// Alert Notifier
// ============================================================================

/// 告警通知器 trait
#[async_trait]
pub trait AlertNotifier: Send + Sync {
    /// 发送告警通知
    async fn notify(&self, alert: &AlertInstance) -> Result<(), AlertError>;

    /// 通知器名称
    fn name(&self) -> &str;
}

/// 日志通知器（用于测试和调试）
pub struct LogNotifier;

impl LogNotifier {
    pub fn new() -> Self {
        Self
    }
}

impl Default for LogNotifier {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl AlertNotifier for LogNotifier {
    async fn notify(&self, alert: &AlertInstance) -> Result<(), AlertError> {
        tracing::warn!(
            alert_id = %alert.id,
            rule_id = %alert.rule_id,
            severity = ?alert.severity,
            message = %alert.message,
            "Alert triggered"
        );
        Ok(())
    }

    fn name(&self) -> &str {
        "log"
    }
}

/// Webhook 通知器
pub struct WebhookNotifier {
    url: String,
    headers: HashMap<String, String>,
}

impl WebhookNotifier {
    pub fn new(url: String) -> Self {
        Self {
            url,
            headers: HashMap::new(),
        }
    }

    pub fn with_header(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.insert(key.into(), value.into());
        self
    }
}

#[async_trait]
impl AlertNotifier for WebhookNotifier {
    async fn notify(&self, alert: &AlertInstance) -> Result<(), AlertError> {
        // 实际实现中会发送 HTTP 请求
        tracing::info!(
            url = %self.url,
            alert_id = %alert.id,
            "Sending webhook notification"
        );
        Ok(())
    }

    fn name(&self) -> &str {
        "webhook"
    }
}

/// Email 通知器
pub struct EmailNotifier {
    smtp_host: String,
    from_address: String,
    to_addresses: Vec<String>,
}

impl EmailNotifier {
    pub fn new(smtp_host: String, from_address: String, to_addresses: Vec<String>) -> Self {
        Self {
            smtp_host,
            from_address,
            to_addresses,
        }
    }
}

#[async_trait]
impl AlertNotifier for EmailNotifier {
    async fn notify(&self, alert: &AlertInstance) -> Result<(), AlertError> {
        // 实际实现中会发送邮件
        tracing::info!(
            smtp_host = %self.smtp_host,
            from = %self.from_address,
            to = ?self.to_addresses,
            alert_id = %alert.id,
            "Sending email notification"
        );
        Ok(())
    }

    fn name(&self) -> &str {
        "email"
    }
}

// ============================================================================
// Alert Summary
// ============================================================================

/// 告警摘要
#[derive(Debug, Clone)]
pub struct AlertSummary {
    pub total_rules: usize,
    pub enabled_rules: usize,
    pub active_alerts: usize,
    pub acknowledged_alerts: usize,
    pub resolved_alerts_today: usize,
    pub alerts_by_severity: HashMap<AlertSeverity, usize>,
}

impl AlertManager {
    /// 获取告警摘要
    pub async fn get_summary(&self, tenant_id: &str) -> AlertSummary {
        let rules = self.rules.read().await;
        let instances = self.instances.read().await;

        let tenant_rules: Vec<_> = rules.values().filter(|r| r.tenant_id == tenant_id).collect();
        let tenant_instances: Vec<_> = instances
            .values()
            .filter(|i| i.tenant_id == tenant_id)
            .collect();

        let today = Utc::now().date_naive();
        let resolved_today = tenant_instances
            .iter()
            .filter(|i| {
                i.status == AlertStatus::Resolved
                    && i.resolved_at.map(|t| t.date_naive()) == Some(today)
            })
            .count();

        let mut by_severity: HashMap<AlertSeverity, usize> = HashMap::new();
        for instance in tenant_instances.iter().filter(|i| i.status == AlertStatus::Firing) {
            *by_severity.entry(instance.severity).or_insert(0) += 1;
        }

        AlertSummary {
            total_rules: tenant_rules.len(),
            enabled_rules: tenant_rules.iter().filter(|r| r.enabled).count(),
            active_alerts: tenant_instances
                .iter()
                .filter(|i| i.status == AlertStatus::Firing)
                .count(),
            acknowledged_alerts: tenant_instances
                .iter()
                .filter(|i| i.status == AlertStatus::Acknowledged)
                .count(),
            resolved_alerts_today: resolved_today,
            alerts_by_severity: by_severity,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::MetricType;

    fn create_test_rule() -> AlertRule {
        AlertRule {
            id: "rule-1".to_string(),
            name: "High CPU Alert".to_string(),
            description: Some("Alert when CPU usage exceeds 80%".to_string()),
            tenant_id: "tenant-1".to_string(),
            metric_type: MetricType::CpuUsage,
            condition: AlertCondition::GreaterThan,
            threshold: 80.0,
            duration_seconds: 300,
            severity: AlertSeverity::Warning,
            notification_channels: vec!["email".to_string()],
            enabled: true,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    #[test]
    fn test_alert_evaluator_greater_than() {
        let evaluator = AlertEvaluator::new();
        let rule = create_test_rule();

        assert!(evaluator.evaluate(&rule, 85.0, None));
        assert!(!evaluator.evaluate(&rule, 75.0, None));
        assert!(!evaluator.evaluate(&rule, 80.0, None));
    }

    #[test]
    fn test_alert_evaluator_percentage_increase() {
        let evaluator = AlertEvaluator::new();
        let mut rule = create_test_rule();
        rule.condition = AlertCondition::PercentageIncrease;
        rule.threshold = 50.0; // 50% increase

        assert!(evaluator.evaluate(&rule, 200.0, Some(100.0))); // 100% increase
        assert!(!evaluator.evaluate(&rule, 140.0, Some(100.0))); // 40% increase
    }

    #[tokio::test]
    async fn test_alert_manager_create_rule() {
        let manager = AlertManager::new();
        let rule = create_test_rule();

        let created = manager.create_rule(rule.clone()).await.unwrap();
        assert_eq!(created.id, "rule-1");

        let fetched = manager.get_rule("rule-1").await.unwrap().unwrap();
        assert_eq!(fetched.name, "High CPU Alert");
    }

    #[tokio::test]
    async fn test_alert_manager_fire_alert() {
        let manager = AlertManager::new();
        let rule = create_test_rule();
        manager.create_rule(rule.clone()).await.unwrap();

        let alert = manager.fire_alert(&rule, 90.0).await.unwrap();
        assert_eq!(alert.status, AlertStatus::Firing);
        assert_eq!(alert.metric_value, 90.0);

        let active = manager.list_active_alerts("tenant-1").await.unwrap();
        assert_eq!(active.len(), 1);
    }

    #[tokio::test]
    async fn test_alert_lifecycle() {
        let manager = AlertManager::new();
        let rule = create_test_rule();
        manager.create_rule(rule.clone()).await.unwrap();

        // Fire alert
        let alert = manager.fire_alert(&rule, 90.0).await.unwrap();
        assert_eq!(alert.status, AlertStatus::Firing);

        // Acknowledge
        let acked = manager
            .acknowledge_alert(&alert.id, "admin")
            .await
            .unwrap();
        assert_eq!(acked.status, AlertStatus::Acknowledged);
        assert_eq!(acked.acknowledged_by, Some("admin".to_string()));

        // Resolve
        let resolved = manager
            .resolve_alert(&alert.id, "admin", Some("Fixed the issue".to_string()))
            .await
            .unwrap();
        assert_eq!(resolved.status, AlertStatus::Resolved);
        assert_eq!(resolved.notes, Some("Fixed the issue".to_string()));
    }
}
