//! # Data Retention Service
//!
//! 数据保留策略管理服务，支持自动归档、删除和合规性数据处置。

use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::info;

use crate::error::{GovernanceError, Result};
use crate::models::{
    AssetType, DisposalRecord, DisposalStatus, DisposalType, RetentionPolicy,
};

/// 数据保留服务 trait
#[async_trait]
pub trait RetentionService: Send + Sync {
    // 保留策略管理
    async fn create_policy(&self, policy: RetentionPolicy) -> Result<String>;
    async fn get_policy(&self, tenant_id: &str, policy_id: &str) -> Result<RetentionPolicy>;
    async fn list_policies(&self, tenant_id: &str) -> Result<Vec<RetentionPolicy>>;
    async fn update_policy(&self, policy: RetentionPolicy) -> Result<()>;
    async fn delete_policy(&self, tenant_id: &str, policy_id: &str) -> Result<()>;

    // 处置记录管理
    async fn schedule_disposal(&self, request: DisposalRequest) -> Result<String>;
    async fn get_disposal(&self, tenant_id: &str, disposal_id: &str) -> Result<DisposalRecord>;
    async fn list_disposals(&self, query: DisposalQuery) -> Result<Vec<DisposalRecord>>;
    async fn execute_disposal(&self, tenant_id: &str, disposal_id: &str) -> Result<()>;
    async fn cancel_disposal(&self, tenant_id: &str, disposal_id: &str) -> Result<()>;

    // 策略评估
    async fn evaluate_asset(&self, tenant_id: &str, asset_id: &str) -> Result<RetentionEvaluation>;
    async fn get_expiring_assets(
        &self,
        tenant_id: &str,
        days_ahead: i32,
    ) -> Result<Vec<ExpiringAsset>>;

    // 统计和报告
    async fn get_retention_stats(&self, tenant_id: &str) -> Result<RetentionStats>;
}

/// 处置请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisposalRequest {
    pub tenant_id: String,
    pub policy_id: String,
    pub asset_id: String,
    pub asset_name: String,
    pub disposal_type: DisposalType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduled_date: Option<DateTime<Utc>>,
}

/// 处置查询
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisposalQuery {
    pub tenant_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<DisposalStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disposal_type: Option<DisposalType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<DateTime<Utc>>,
}

/// 保留评估结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetentionEvaluation {
    pub asset_id: String,
    pub applicable_policies: Vec<ApplicablePolicy>,
    pub recommended_action: RecommendedAction,
    pub retention_end_date: Option<DateTime<Utc>>,
    pub days_until_expiry: Option<i32>,
    pub evaluated_at: DateTime<Utc>,
}

/// 适用的策略
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplicablePolicy {
    pub policy_id: String,
    pub policy_name: String,
    pub retention_period_days: i32,
    pub action: DisposalType,
    pub priority: i32,
}

/// 推荐操作
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecommendedAction {
    Retain,
    Archive,
    Delete,
    Review,
    NoActionRequired,
}

/// 即将过期的资产
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExpiringAsset {
    pub asset_id: String,
    pub asset_name: String,
    pub asset_type: AssetType,
    pub expiry_date: DateTime<Utc>,
    pub days_remaining: i32,
    pub applicable_policy: String,
    pub recommended_action: DisposalType,
}

/// 保留统计
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetentionStats {
    pub tenant_id: String,
    pub total_policies: i32,
    pub active_policies: i32,
    pub pending_disposals: i32,
    pub completed_disposals: i32,
    pub failed_disposals: i32,
    pub expiring_soon: i32,
    pub by_disposal_type: HashMap<DisposalType, i32>,
    pub by_status: HashMap<DisposalStatus, i32>,
    pub generated_at: DateTime<Utc>,
}

/// 数据保留服务实现
pub struct RetentionServiceImpl {
    policies: Arc<RwLock<HashMap<String, Vec<RetentionPolicy>>>>,
    disposals: Arc<RwLock<HashMap<String, Vec<DisposalRecord>>>>,
}

impl RetentionServiceImpl {
    pub fn new() -> Self {
        Self {
            policies: Arc::new(RwLock::new(HashMap::new())),
            disposals: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// 创建默认保留策略集合
    pub fn create_default_policies(tenant_id: &str) -> Vec<RetentionPolicy> {
        vec![
            RetentionPolicy {
                id: uuid::Uuid::new_v4().to_string(),
                name: "PII Data Retention".to_string(),
                description: Some(
                    "Retention policy for personally identifiable information".to_string(),
                ),
                tenant_id: tenant_id.to_string(),
                retention_period_days: 365 * 3, // 3 years
                archive_after_days: Some(365 * 2),
                delete_after_days: Some(365 * 7),
                applicable_classifications: vec!["pii".to_string(), "personal".to_string()],
                applicable_asset_types: vec![AssetType::Table, AssetType::Column],
                enabled: true,
                created_at: Utc::now(),
                updated_at: Utc::now(),
            },
            RetentionPolicy {
                id: uuid::Uuid::new_v4().to_string(),
                name: "Financial Data Retention".to_string(),
                description: Some("Retention policy for financial records".to_string()),
                tenant_id: tenant_id.to_string(),
                retention_period_days: 365 * 7, // 7 years
                archive_after_days: Some(365 * 3),
                delete_after_days: None, // Keep indefinitely after archive
                applicable_classifications: vec!["financial".to_string(), "accounting".to_string()],
                applicable_asset_types: vec![AssetType::Table, AssetType::Report],
                enabled: true,
                created_at: Utc::now(),
                updated_at: Utc::now(),
            },
            RetentionPolicy {
                id: uuid::Uuid::new_v4().to_string(),
                name: "Operational Data Retention".to_string(),
                description: Some("Retention policy for operational and log data".to_string()),
                tenant_id: tenant_id.to_string(),
                retention_period_days: 90,
                archive_after_days: Some(30),
                delete_after_days: Some(180),
                applicable_classifications: vec!["operational".to_string(), "logs".to_string()],
                applicable_asset_types: vec![AssetType::Table],
                enabled: true,
                created_at: Utc::now(),
                updated_at: Utc::now(),
            },
        ]
    }

    /// 查找资产适用的策略
    fn find_applicable_policies(
        &self,
        policies: &[RetentionPolicy],
        classifications: &[String],
        asset_type: AssetType,
    ) -> Vec<ApplicablePolicy> {
        let mut applicable = Vec::new();

        for policy in policies {
            if !policy.enabled {
                continue;
            }

            let type_matches = policy.applicable_asset_types.contains(&asset_type);
            let classification_matches = classifications
                .iter()
                .any(|c| policy.applicable_classifications.contains(c));

            if type_matches || classification_matches {
                let action = if policy.delete_after_days.is_some() {
                    DisposalType::Delete
                } else if policy.archive_after_days.is_some() {
                    DisposalType::Archive
                } else {
                    DisposalType::Archive
                };

                applicable.push(ApplicablePolicy {
                    policy_id: policy.id.clone(),
                    policy_name: policy.name.clone(),
                    retention_period_days: policy.retention_period_days,
                    action,
                    priority: 0,
                });
            }
        }

        // 按保留期排序，最短的优先
        applicable.sort_by(|a, b| a.retention_period_days.cmp(&b.retention_period_days));
        applicable
    }
}

impl Default for RetentionServiceImpl {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl RetentionService for RetentionServiceImpl {
    async fn create_policy(&self, policy: RetentionPolicy) -> Result<String> {
        let mut storage = self.policies.write().await;
        let policy_id = policy.id.clone();

        storage
            .entry(policy.tenant_id.clone())
            .or_default()
            .push(policy);

        info!("Created retention policy: {}", policy_id);
        Ok(policy_id)
    }

    async fn get_policy(&self, tenant_id: &str, policy_id: &str) -> Result<RetentionPolicy> {
        let storage = self.policies.read().await;

        storage
            .get(tenant_id)
            .and_then(|policies| policies.iter().find(|p| p.id == policy_id))
            .cloned()
            .ok_or_else(|| GovernanceError::RetentionPolicyNotFound(policy_id.to_string()))
    }

    async fn list_policies(&self, tenant_id: &str) -> Result<Vec<RetentionPolicy>> {
        let storage = self.policies.read().await;
        Ok(storage.get(tenant_id).cloned().unwrap_or_default())
    }

    async fn update_policy(&self, policy: RetentionPolicy) -> Result<()> {
        let mut storage = self.policies.write().await;

        if let Some(policies) = storage.get_mut(&policy.tenant_id) {
            if let Some(existing) = policies.iter_mut().find(|p| p.id == policy.id) {
                *existing = policy;
                return Ok(());
            }
        }

        Err(GovernanceError::RetentionPolicyNotFound(policy.id))
    }

    async fn delete_policy(&self, tenant_id: &str, policy_id: &str) -> Result<()> {
        let mut storage = self.policies.write().await;

        if let Some(policies) = storage.get_mut(tenant_id) {
            let original_len = policies.len();
            policies.retain(|p| p.id != policy_id);

            if policies.len() < original_len {
                return Ok(());
            }
        }

        Err(GovernanceError::RetentionPolicyNotFound(policy_id.to_string()))
    }

    async fn schedule_disposal(&self, request: DisposalRequest) -> Result<String> {
        let disposal_id = uuid::Uuid::new_v4().to_string();
        let scheduled_date = request.scheduled_date.unwrap_or_else(Utc::now);

        let record = DisposalRecord {
            id: disposal_id.clone(),
            tenant_id: request.tenant_id.clone(),
            policy_id: request.policy_id,
            asset_id: request.asset_id,
            asset_name: request.asset_name,
            disposal_type: request.disposal_type,
            scheduled_date,
            executed_date: None,
            status: DisposalStatus::Scheduled,
            executor: None,
            verification: None,
        };

        let mut storage = self.disposals.write().await;
        storage.entry(request.tenant_id).or_default().push(record);

        info!("Scheduled disposal: {}", disposal_id);
        Ok(disposal_id)
    }

    async fn get_disposal(&self, tenant_id: &str, disposal_id: &str) -> Result<DisposalRecord> {
        let storage = self.disposals.read().await;

        storage
            .get(tenant_id)
            .and_then(|disposals| disposals.iter().find(|d| d.id == disposal_id))
            .cloned()
            .ok_or_else(|| GovernanceError::DisposalRecordNotFound(disposal_id.to_string()))
    }

    async fn list_disposals(&self, query: DisposalQuery) -> Result<Vec<DisposalRecord>> {
        let storage = self.disposals.read().await;
        let mut disposals = storage.get(&query.tenant_id).cloned().unwrap_or_default();

        if let Some(ref policy_id) = query.policy_id {
            disposals.retain(|d| &d.policy_id == policy_id);
        }

        if let Some(ref status) = query.status {
            disposals.retain(|d| &d.status == status);
        }

        if let Some(ref disposal_type) = query.disposal_type {
            disposals.retain(|d| &d.disposal_type == disposal_type);
        }

        if let Some(start) = query.start_date {
            disposals.retain(|d| d.scheduled_date >= start);
        }

        if let Some(end) = query.end_date {
            disposals.retain(|d| d.scheduled_date <= end);
        }

        disposals.sort_by(|a, b| a.scheduled_date.cmp(&b.scheduled_date));
        Ok(disposals)
    }

    async fn execute_disposal(&self, tenant_id: &str, disposal_id: &str) -> Result<()> {
        let mut storage = self.disposals.write().await;

        if let Some(disposals) = storage.get_mut(tenant_id) {
            if let Some(disposal) = disposals.iter_mut().find(|d| d.id == disposal_id) {
                if disposal.status != DisposalStatus::Scheduled {
                    return Err(GovernanceError::ValidationError(format!(
                        "Disposal {} is not in scheduled status",
                        disposal_id
                    )));
                }

                disposal.status = DisposalStatus::InProgress;

                // 模拟执行处置操作
                // 在实际实现中，这里会调用相应的数据删除/归档服务
                tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

                disposal.status = DisposalStatus::Completed;
                disposal.executed_date = Some(Utc::now());
                disposal.executor = Some("system".to_string());
                disposal.verification = Some(uuid::Uuid::new_v4().to_string());

                info!("Executed disposal: {}", disposal_id);
                return Ok(());
            }
        }

        Err(GovernanceError::DisposalRecordNotFound(disposal_id.to_string()))
    }

    async fn cancel_disposal(&self, tenant_id: &str, disposal_id: &str) -> Result<()> {
        let mut storage = self.disposals.write().await;

        if let Some(disposals) = storage.get_mut(tenant_id) {
            if let Some(disposal) = disposals.iter_mut().find(|d| d.id == disposal_id) {
                if disposal.status != DisposalStatus::Scheduled {
                    return Err(GovernanceError::ValidationError(format!(
                        "Only scheduled disposals can be cancelled, current status: {:?}",
                        disposal.status
                    )));
                }

                disposal.status = DisposalStatus::Cancelled;
                info!("Cancelled disposal: {}", disposal_id);
                return Ok(());
            }
        }

        Err(GovernanceError::DisposalRecordNotFound(disposal_id.to_string()))
    }

    async fn evaluate_asset(&self, tenant_id: &str, asset_id: &str) -> Result<RetentionEvaluation> {
        let policies = self.list_policies(tenant_id).await?;

        // 在实际实现中，这里会从数据目录获取资产的分类和类型
        let classifications = vec!["pii".to_string()];
        let asset_type = AssetType::Table;

        let applicable_policies =
            self.find_applicable_policies(&policies, &classifications, asset_type);

        let (recommended_action, retention_end_date, days_until_expiry) =
            if applicable_policies.is_empty() {
                (RecommendedAction::NoActionRequired, None, None)
            } else {
                let shortest = &applicable_policies[0];
                let end_date =
                    Utc::now() + Duration::days(shortest.retention_period_days as i64);
                let days = shortest.retention_period_days;

                let action = match shortest.action {
                    DisposalType::Delete => RecommendedAction::Delete,
                    DisposalType::Archive => RecommendedAction::Archive,
                    _ => RecommendedAction::Review,
                };

                (action, Some(end_date), Some(days))
            };

        Ok(RetentionEvaluation {
            asset_id: asset_id.to_string(),
            applicable_policies,
            recommended_action,
            retention_end_date,
            days_until_expiry,
            evaluated_at: Utc::now(),
        })
    }

    async fn get_expiring_assets(
        &self,
        tenant_id: &str,
        days_ahead: i32,
    ) -> Result<Vec<ExpiringAsset>> {
        let disposals = self
            .list_disposals(DisposalQuery {
                tenant_id: tenant_id.to_string(),
                status: Some(DisposalStatus::Scheduled),
                policy_id: None,
                disposal_type: None,
                start_date: None,
                end_date: Some(Utc::now() + Duration::days(days_ahead as i64)),
            })
            .await?;

        let expiring: Vec<ExpiringAsset> = disposals
            .into_iter()
            .map(|d| {
                let days_remaining = (d.scheduled_date - Utc::now()).num_days() as i32;
                ExpiringAsset {
                    asset_id: d.asset_id,
                    asset_name: d.asset_name,
                    asset_type: AssetType::Table, // 应从目录获取
                    expiry_date: d.scheduled_date,
                    days_remaining,
                    applicable_policy: d.policy_id,
                    recommended_action: d.disposal_type,
                }
            })
            .collect();

        Ok(expiring)
    }

    async fn get_retention_stats(&self, tenant_id: &str) -> Result<RetentionStats> {
        let policies = self.list_policies(tenant_id).await?;
        let all_disposals = self
            .list_disposals(DisposalQuery {
                tenant_id: tenant_id.to_string(),
                policy_id: None,
                status: None,
                disposal_type: None,
                start_date: None,
                end_date: None,
            })
            .await?;

        let active_policies = policies.iter().filter(|p| p.enabled).count() as i32;

        let mut by_status: HashMap<DisposalStatus, i32> = HashMap::new();
        let mut by_type: HashMap<DisposalType, i32> = HashMap::new();

        for disposal in &all_disposals {
            *by_status.entry(disposal.status).or_default() += 1;
            *by_type.entry(disposal.disposal_type).or_default() += 1;
        }

        let pending = *by_status.get(&DisposalStatus::Scheduled).unwrap_or(&0);
        let completed = *by_status.get(&DisposalStatus::Completed).unwrap_or(&0);
        let failed = *by_status.get(&DisposalStatus::Failed).unwrap_or(&0);

        let expiring_soon = self.get_expiring_assets(tenant_id, 30).await?.len() as i32;

        Ok(RetentionStats {
            tenant_id: tenant_id.to_string(),
            total_policies: policies.len() as i32,
            active_policies,
            pending_disposals: pending,
            completed_disposals: completed,
            failed_disposals: failed,
            expiring_soon,
            by_disposal_type: by_type,
            by_status,
            generated_at: Utc::now(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_create_and_get_policy() {
        let service = RetentionServiceImpl::new();

        let policies = RetentionServiceImpl::create_default_policies("tenant_1");
        for policy in policies {
            service.create_policy(policy).await.unwrap();
        }

        let result = service.list_policies("tenant_1").await.unwrap();
        assert_eq!(result.len(), 3);
    }

    #[tokio::test]
    async fn test_schedule_and_execute_disposal() {
        let service = RetentionServiceImpl::new();

        let policy = RetentionPolicy {
            id: "policy_1".to_string(),
            name: "Test Policy".to_string(),
            description: None,
            tenant_id: "tenant_1".to_string(),
            retention_period_days: 30,
            archive_after_days: None,
            delete_after_days: Some(30),
            applicable_classifications: vec![],
            applicable_asset_types: vec![],
            enabled: true,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        service.create_policy(policy).await.unwrap();

        let request = DisposalRequest {
            tenant_id: "tenant_1".to_string(),
            policy_id: "policy_1".to_string(),
            asset_id: "asset_1".to_string(),
            asset_name: "test_table".to_string(),
            disposal_type: DisposalType::Delete,
            scheduled_date: None,
        };

        let disposal_id = service.schedule_disposal(request).await.unwrap();
        service
            .execute_disposal("tenant_1", &disposal_id)
            .await
            .unwrap();

        let disposal = service.get_disposal("tenant_1", &disposal_id).await.unwrap();
        assert_eq!(disposal.status, DisposalStatus::Completed);
    }

    #[tokio::test]
    async fn test_retention_stats() {
        let service = RetentionServiceImpl::new();

        let policies = RetentionServiceImpl::create_default_policies("tenant_1");
        for policy in policies {
            service.create_policy(policy).await.unwrap();
        }

        let stats = service.get_retention_stats("tenant_1").await.unwrap();
        assert_eq!(stats.total_policies, 3);
        assert_eq!(stats.active_policies, 3);
    }
}
