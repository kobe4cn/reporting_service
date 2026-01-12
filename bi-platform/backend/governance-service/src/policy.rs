//! # Access Policy Management
//!
//! 访问策略管理模块，包括策略定义、评估和数据掩码。

use async_trait::async_trait;
use chrono::Utc;
use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::RwLock;

use crate::models::{
    AccessPolicy, ActionType, ConditionOperator, ConditionType, MaskType, MaskingRule,
    PolicyAction, PolicyCondition, PolicyType,
};

// ============================================================================
// Errors
// ============================================================================

/// 策略操作错误
#[derive(Debug, Error)]
pub enum PolicyError {
    #[error("Policy not found: {0}")]
    PolicyNotFound(String),

    #[error("Masking rule not found: {0}")]
    MaskingRuleNotFound(String),

    #[error("Invalid policy configuration: {0}")]
    InvalidConfig(String),

    #[error("Policy evaluation error: {0}")]
    EvaluationError(String),

    #[error("Access denied: {0}")]
    AccessDenied(String),
}

// ============================================================================
// Policy Context
// ============================================================================

/// 策略评估上下文
#[derive(Debug, Clone)]
pub struct PolicyContext {
    pub user_id: String,
    pub roles: Vec<String>,
    pub groups: Vec<String>,
    pub asset_id: String,
    pub asset_type: String,
    pub classifications: Vec<String>,
    pub tags: Vec<String>,
    pub action: String,
    pub ip_address: Option<String>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub custom_attributes: HashMap<String, String>,
}

impl PolicyContext {
    pub fn new(user_id: String, asset_id: String, action: String) -> Self {
        Self {
            user_id,
            roles: Vec::new(),
            groups: Vec::new(),
            asset_id,
            asset_type: String::new(),
            classifications: Vec::new(),
            tags: Vec::new(),
            action,
            ip_address: None,
            timestamp: Utc::now(),
            custom_attributes: HashMap::new(),
        }
    }

    pub fn with_roles(mut self, roles: Vec<String>) -> Self {
        self.roles = roles;
        self
    }

    pub fn with_groups(mut self, groups: Vec<String>) -> Self {
        self.groups = groups;
        self
    }

    pub fn with_classifications(mut self, classifications: Vec<String>) -> Self {
        self.classifications = classifications;
        self
    }

    pub fn with_tags(mut self, tags: Vec<String>) -> Self {
        self.tags = tags;
        self
    }
}

/// 策略评估结果
#[derive(Debug, Clone)]
pub struct PolicyDecision {
    pub allowed: bool,
    pub policy_id: Option<String>,
    pub policy_name: Option<String>,
    pub actions: Vec<PolicyAction>,
    pub reason: String,
}

impl PolicyDecision {
    pub fn allow() -> Self {
        Self {
            allowed: true,
            policy_id: None,
            policy_name: None,
            actions: Vec::new(),
            reason: "No policy matched, default allow".to_string(),
        }
    }

    pub fn deny(reason: String) -> Self {
        Self {
            allowed: false,
            policy_id: None,
            policy_name: None,
            actions: Vec::new(),
            reason,
        }
    }
}

// ============================================================================
// Policy Manager (具体实现)
// ============================================================================

/// 策略管理器（用于独立使用，不通过 handlers）
pub struct PolicyManager {
    policies: Arc<RwLock<HashMap<String, AccessPolicy>>>,
    masking_rules: Arc<RwLock<HashMap<String, MaskingRule>>>,
}

impl PolicyManager {
    pub fn new() -> Self {
        Self {
            policies: Arc::new(RwLock::new(HashMap::new())),
            masking_rules: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    // ========================================================================
    // Policy CRUD
    // ========================================================================

    /// 创建策略
    pub async fn create_policy(&self, policy: AccessPolicy) -> Result<AccessPolicy, PolicyError> {
        self.validate_policy(&policy)?;

        let mut policies = self.policies.write().await;
        policies.insert(policy.id.clone(), policy.clone());
        Ok(policy)
    }

    /// 获取策略
    pub async fn get_policy(&self, id: &str) -> Result<Option<AccessPolicy>, PolicyError> {
        let policies = self.policies.read().await;
        Ok(policies.get(id).cloned())
    }

    /// 列出租户策略
    pub async fn list_policies(&self, tenant_id: &str) -> Result<Vec<AccessPolicy>, PolicyError> {
        let policies = self.policies.read().await;
        let mut result: Vec<_> = policies
            .values()
            .filter(|p| p.tenant_id == tenant_id)
            .cloned()
            .collect();
        // 按优先级排序
        result.sort_by(|a, b| b.priority.cmp(&a.priority));
        Ok(result)
    }

    /// 更新策略
    pub async fn update_policy(&self, policy: AccessPolicy) -> Result<AccessPolicy, PolicyError> {
        self.validate_policy(&policy)?;

        let mut policies = self.policies.write().await;
        if !policies.contains_key(&policy.id) {
            return Err(PolicyError::PolicyNotFound(policy.id));
        }
        policies.insert(policy.id.clone(), policy.clone());
        Ok(policy)
    }

    /// 删除策略
    pub async fn delete_policy(&self, id: &str) -> Result<bool, PolicyError> {
        let mut policies = self.policies.write().await;
        Ok(policies.remove(id).is_some())
    }

    /// 启用策略
    pub async fn enable_policy(&self, id: &str) -> Result<AccessPolicy, PolicyError> {
        let mut policies = self.policies.write().await;
        if let Some(policy) = policies.get_mut(id) {
            policy.enabled = true;
            policy.updated_at = Utc::now();
            Ok(policy.clone())
        } else {
            Err(PolicyError::PolicyNotFound(id.to_string()))
        }
    }

    /// 禁用策略
    pub async fn disable_policy(&self, id: &str) -> Result<AccessPolicy, PolicyError> {
        let mut policies = self.policies.write().await;
        if let Some(policy) = policies.get_mut(id) {
            policy.enabled = false;
            policy.updated_at = Utc::now();
            Ok(policy.clone())
        } else {
            Err(PolicyError::PolicyNotFound(id.to_string()))
        }
    }

    // ========================================================================
    // Policy Evaluation
    // ========================================================================

    /// 评估策略
    pub async fn evaluate(&self, context: &PolicyContext) -> Result<PolicyDecision, PolicyError> {
        let policies = self.policies.read().await;

        // 获取适用的策略，按优先级排序
        let mut applicable: Vec<_> = policies
            .values()
            .filter(|p| p.enabled)
            .cloned()
            .collect();
        applicable.sort_by(|a, b| b.priority.cmp(&a.priority));

        // 评估每个策略
        for policy in applicable {
            if self.matches_conditions(&policy, context) {
                let decision = self.apply_policy(&policy, context);
                return Ok(decision);
            }
        }

        // 没有匹配的策略，默认允许
        Ok(PolicyDecision::allow())
    }

    /// 检查条件是否匹配
    fn matches_conditions(&self, policy: &AccessPolicy, context: &PolicyContext) -> bool {
        policy
            .conditions
            .iter()
            .all(|condition| self.evaluate_condition(condition, context))
    }

    /// 评估单个条件
    fn evaluate_condition(&self, condition: &PolicyCondition, context: &PolicyContext) -> bool {
        let attribute_values = match condition.condition_type {
            ConditionType::User => vec![context.user_id.clone()],
            ConditionType::Role => context.roles.clone(),
            ConditionType::Group => context.groups.clone(),
            ConditionType::Asset => vec![context.asset_id.clone()],
            ConditionType::Classification => context.classifications.clone(),
            ConditionType::Tag => context.tags.clone(),
            ConditionType::Custom => context
                .custom_attributes
                .get(&condition.attribute)
                .map(|v| vec![v.clone()])
                .unwrap_or_default(),
            _ => Vec::new(),
        };

        match condition.operator {
            ConditionOperator::Equals => {
                attribute_values
                    .iter()
                    .any(|v| condition.values.contains(v))
            }
            ConditionOperator::NotEquals => {
                attribute_values
                    .iter()
                    .all(|v| !condition.values.contains(v))
            }
            ConditionOperator::Contains => attribute_values.iter().any(|v| {
                condition
                    .values
                    .iter()
                    .any(|cv| v.to_lowercase().contains(&cv.to_lowercase()))
            }),
            ConditionOperator::NotContains => attribute_values.iter().all(|v| {
                condition
                    .values
                    .iter()
                    .all(|cv| !v.to_lowercase().contains(&cv.to_lowercase()))
            }),
            ConditionOperator::In => {
                attribute_values
                    .iter()
                    .all(|v| condition.values.contains(v))
            }
            ConditionOperator::NotIn => {
                attribute_values
                    .iter()
                    .all(|v| !condition.values.contains(v))
            }
            ConditionOperator::StartsWith => attribute_values.iter().any(|v| {
                condition
                    .values
                    .iter()
                    .any(|cv| v.to_lowercase().starts_with(&cv.to_lowercase()))
            }),
            ConditionOperator::EndsWith => attribute_values.iter().any(|v| {
                condition
                    .values
                    .iter()
                    .any(|cv| v.to_lowercase().ends_with(&cv.to_lowercase()))
            }),
            ConditionOperator::Regex => {
                let regex = regex::Regex::new(&condition.values.join("|")).ok();
                regex
                    .map(|r| attribute_values.iter().any(|v| r.is_match(v)))
                    .unwrap_or(false)
            }
            _ => false,
        }
    }

    /// 应用策略
    fn apply_policy(&self, policy: &AccessPolicy, _context: &PolicyContext) -> PolicyDecision {
        let allowed = match policy.policy_type {
            PolicyType::Allow => true,
            PolicyType::Deny => false,
            PolicyType::Mask | PolicyType::RowFilter | PolicyType::ColumnFilter | PolicyType::Audit => true,
        };

        PolicyDecision {
            allowed,
            policy_id: Some(policy.id.clone()),
            policy_name: Some(policy.name.clone()),
            actions: policy.actions.clone(),
            reason: format!("Policy '{}' matched", policy.name),
        }
    }

    /// 验证策略
    fn validate_policy(&self, policy: &AccessPolicy) -> Result<(), PolicyError> {
        if policy.name.is_empty() {
            return Err(PolicyError::InvalidConfig("Policy name is required".to_string()));
        }
        if policy.conditions.is_empty() {
            return Err(PolicyError::InvalidConfig(
                "Policy must have at least one condition".to_string(),
            ));
        }
        Ok(())
    }

    // ========================================================================
    // Masking Rules
    // ========================================================================

    /// 创建掩码规则
    pub async fn create_masking_rule(
        &self,
        rule: MaskingRule,
    ) -> Result<MaskingRule, PolicyError> {
        let mut rules = self.masking_rules.write().await;
        rules.insert(rule.id.clone(), rule.clone());
        Ok(rule)
    }

    /// 获取掩码规则
    pub async fn get_masking_rule(&self, id: &str) -> Result<Option<MaskingRule>, PolicyError> {
        let rules = self.masking_rules.read().await;
        Ok(rules.get(id).cloned())
    }

    /// 列出掩码规则
    pub async fn list_masking_rules(
        &self,
        tenant_id: &str,
    ) -> Result<Vec<MaskingRule>, PolicyError> {
        let rules = self.masking_rules.read().await;
        let result: Vec<_> = rules
            .values()
            .filter(|r| r.tenant_id == tenant_id)
            .cloned()
            .collect();
        Ok(result)
    }

    /// 应用掩码
    pub fn apply_mask(&self, rule: &MaskingRule, value: &str) -> String {
        match rule.mask_type {
            MaskType::Full => "*".repeat(value.len()),
            MaskType::Partial => {
                if value.len() <= 4 {
                    "*".repeat(value.len())
                } else {
                    let visible = 2;
                    let masked_len = value.len() - visible * 2;
                    format!(
                        "{}{}{}",
                        &value[..visible],
                        "*".repeat(masked_len),
                        &value[value.len() - visible..]
                    )
                }
            }
            MaskType::Hash => {
                format!("{:x}", md5_hash(value))
            }
            MaskType::Redact => "[REDACTED]".to_string(),
            MaskType::Nullify => "".to_string(),
            MaskType::Shuffle => {
                let mut chars: Vec<char> = value.chars().collect();
                // 简单的洗牌
                for i in (1..chars.len()).rev() {
                    let j = (md5_hash(&format!("{}{}", value, i)) as usize) % (i + 1);
                    chars.swap(i, j);
                }
                chars.into_iter().collect()
            }
            MaskType::Tokenize => {
                format!("TOKEN_{:x}", md5_hash(value))
            }
            MaskType::Custom => {
                if let (Some(pattern), Some(replacement)) = (&rule.pattern, &rule.replacement) {
                    let regex = regex::Regex::new(pattern).ok();
                    regex
                        .map(|r| r.replace_all(value, replacement.as_str()).to_string())
                        .unwrap_or_else(|| value.to_string())
                } else {
                    value.to_string()
                }
            }
        }
    }
}

impl Default for PolicyManager {
    fn default() -> Self {
        Self::new()
    }
}

// 简单的哈希函数
fn md5_hash(input: &str) -> u64 {
    let mut hash: u64 = 0;
    for byte in input.bytes() {
        hash = hash.wrapping_mul(31).wrapping_add(byte as u64);
    }
    hash
}

// ============================================================================
// Policy Templates
// ============================================================================

/// 策略模板
pub struct PolicyTemplates;

impl PolicyTemplates {
    /// 创建角色访问策略
    pub fn role_based_access(
        tenant_id: &str,
        name: &str,
        roles: Vec<String>,
        policy_type: PolicyType,
    ) -> AccessPolicy {
        AccessPolicy {
            id: uuid::Uuid::new_v4().to_string(),
            name: name.to_string(),
            description: Some(format!("Role-based access policy for {:?}", roles)),
            tenant_id: tenant_id.to_string(),
            policy_type,
            priority: 100,
            conditions: vec![PolicyCondition {
                condition_type: ConditionType::Role,
                attribute: "role".to_string(),
                operator: ConditionOperator::In,
                values: roles,
            }],
            actions: vec![PolicyAction {
                action_type: match policy_type {
                    PolicyType::Allow => ActionType::Allow,
                    PolicyType::Deny => ActionType::Deny,
                    _ => ActionType::Allow,
                },
                parameters: HashMap::new(),
            }],
            enabled: true,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            created_by: "system".to_string(),
        }
    }

    /// 创建分类保护策略
    pub fn classification_protection(
        tenant_id: &str,
        classification: &str,
        mask_type: MaskType,
    ) -> AccessPolicy {
        AccessPolicy {
            id: uuid::Uuid::new_v4().to_string(),
            name: format!("Protect {} data", classification),
            description: Some(format!("Mask {} classified data", classification)),
            tenant_id: tenant_id.to_string(),
            policy_type: PolicyType::Mask,
            priority: 200,
            conditions: vec![PolicyCondition {
                condition_type: ConditionType::Classification,
                attribute: "classification".to_string(),
                operator: ConditionOperator::Equals,
                values: vec![classification.to_string()],
            }],
            actions: vec![PolicyAction {
                action_type: match mask_type {
                    MaskType::Full => ActionType::MaskFull,
                    MaskType::Partial => ActionType::MaskPartial,
                    MaskType::Hash => ActionType::MaskHash,
                    _ => ActionType::MaskFull,
                },
                parameters: HashMap::new(),
            }],
            enabled: true,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            created_by: "system".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_policy() -> AccessPolicy {
        AccessPolicy {
            id: "policy-1".to_string(),
            name: "Admin Access".to_string(),
            description: Some("Allow admin access".to_string()),
            tenant_id: "tenant-1".to_string(),
            policy_type: PolicyType::Allow,
            priority: 100,
            conditions: vec![PolicyCondition {
                condition_type: ConditionType::Role,
                attribute: "role".to_string(),
                operator: ConditionOperator::Equals,
                values: vec!["admin".to_string()],
            }],
            actions: vec![PolicyAction {
                action_type: ActionType::Allow,
                parameters: HashMap::new(),
            }],
            enabled: true,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            created_by: "system".to_string(),
        }
    }

    #[tokio::test]
    async fn test_policy_crud() {
        let service = PolicyManager::new();
        let policy = create_test_policy();

        // Create
        let created = service.create_policy(policy.clone()).await.unwrap();
        assert_eq!(created.id, "policy-1");

        // Get
        let fetched = service.get_policy("policy-1").await.unwrap().unwrap();
        assert_eq!(fetched.name, "Admin Access");

        // List
        let list = service.list_policies("tenant-1").await.unwrap();
        assert_eq!(list.len(), 1);

        // Delete
        let deleted = service.delete_policy("policy-1").await.unwrap();
        assert!(deleted);
    }

    #[tokio::test]
    async fn test_policy_evaluation() {
        let service = PolicyManager::new();
        let policy = create_test_policy();
        service.create_policy(policy).await.unwrap();

        // 管理员上下文
        let admin_context = PolicyContext::new("user-1".to_string(), "asset-1".to_string(), "read".to_string())
            .with_roles(vec!["admin".to_string()]);

        let decision = service.evaluate(&admin_context).await.unwrap();
        assert!(decision.allowed);

        // 普通用户上下文
        let user_context = PolicyContext::new("user-2".to_string(), "asset-1".to_string(), "read".to_string())
            .with_roles(vec!["user".to_string()]);

        let decision = service.evaluate(&user_context).await.unwrap();
        assert!(decision.allowed); // 默认允许
    }

    #[tokio::test]
    async fn test_masking() {
        let service = PolicyManager::new();

        let rule = MaskingRule {
            id: "mask-1".to_string(),
            name: "Full Mask".to_string(),
            description: None,
            tenant_id: "tenant-1".to_string(),
            mask_type: MaskType::Full,
            pattern: None,
            replacement: None,
            preserve_length: true,
            preserve_format: false,
            created_at: Utc::now(),
        };

        let masked = service.apply_mask(&rule, "secret123");
        assert_eq!(masked, "*********");

        let partial_rule = MaskingRule {
            mask_type: MaskType::Partial,
            ..rule.clone()
        };
        let masked = service.apply_mask(&partial_rule, "1234567890");
        assert!(masked.starts_with("12"));
        assert!(masked.ends_with("90"));
        assert!(masked.contains("*"));
    }

    #[test]
    fn test_policy_templates() {
        let policy = PolicyTemplates::role_based_access(
            "tenant-1",
            "Admin Policy",
            vec!["admin".to_string()],
            PolicyType::Allow,
        );

        assert_eq!(policy.conditions.len(), 1);
        assert_eq!(policy.policy_type, PolicyType::Allow);
    }
}

// ============================================================================
// Policy Service Trait (for handlers integration)
// ============================================================================

use serde::{Deserialize, Serialize};
use crate::config::PolicyConfig;
use crate::error::GovernanceError;

/// 策略评估上下文（用于 handlers，实现 Serialize/Deserialize）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyEvalContext {
    pub user_id: String,
    pub roles: Vec<String>,
    pub groups: Vec<String>,
    pub asset_id: String,
    pub classifications: Vec<String>,
    pub tags: Vec<String>,
    pub action: String,
    pub attributes: HashMap<String, String>,
}

/// 策略评估结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyEvaluationResult {
    pub allowed: bool,
    pub policy_id: Option<String>,
    pub policy_name: Option<String>,
    pub actions: Vec<PolicyAction>,
    pub reason: String,
}

impl PolicyEvaluationResult {
    pub fn allow() -> Self {
        Self {
            allowed: true,
            policy_id: None,
            policy_name: None,
            actions: vec![],
            reason: "No matching policy, default allow".to_string(),
        }
    }

    pub fn deny(reason: &str) -> Self {
        Self {
            allowed: false,
            policy_id: None,
            policy_name: None,
            actions: vec![],
            reason: reason.to_string(),
        }
    }
}

/// 统一的 Policy 服务 trait
#[async_trait]
pub trait PolicyService: Send + Sync {
    async fn create_policy(&self, policy: AccessPolicy) -> crate::error::Result<String>;
    async fn get_policy(&self, tenant_id: &str, policy_id: &str) -> crate::error::Result<AccessPolicy>;
    async fn list_policies(&self, tenant_id: &str) -> crate::error::Result<Vec<AccessPolicy>>;
    async fn update_policy(&self, policy: AccessPolicy) -> crate::error::Result<()>;
    async fn delete_policy(&self, tenant_id: &str, policy_id: &str) -> crate::error::Result<()>;

    async fn create_masking_rule(&self, rule: MaskingRule) -> crate::error::Result<String>;
    async fn list_masking_rules(&self, tenant_id: &str) -> crate::error::Result<Vec<MaskingRule>>;

    async fn evaluate(&self, tenant_id: &str, context: &PolicyEvalContext) -> crate::error::Result<PolicyEvaluationResult>;
}

/// Policy 服务实现
pub struct PolicyServiceImpl {
    #[allow(dead_code)]
    config: PolicyConfig,
    policies: Arc<RwLock<HashMap<String, AccessPolicy>>>,
    masking_rules: Arc<RwLock<HashMap<String, MaskingRule>>>,
}

impl PolicyServiceImpl {
    pub fn new(config: PolicyConfig) -> Self {
        Self {
            config,
            policies: Arc::new(RwLock::new(HashMap::new())),
            masking_rules: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    fn evaluate_condition_internal(&self, condition: &PolicyCondition, context: &PolicyEvalContext) -> bool {
        let values = match condition.condition_type {
            ConditionType::User => vec![context.user_id.clone()],
            ConditionType::Role => context.roles.clone(),
            ConditionType::Group => context.groups.clone(),
            ConditionType::Asset => vec![context.asset_id.clone()],
            ConditionType::Classification => context.classifications.clone(),
            ConditionType::Tag => context.tags.clone(),
            ConditionType::Custom => context
                .attributes
                .get(&condition.attribute)
                .map(|v| vec![v.clone()])
                .unwrap_or_default(),
            _ => vec![],
        };

        match condition.operator {
            ConditionOperator::Equals => values.iter().any(|v| condition.values.contains(v)),
            ConditionOperator::NotEquals => values.iter().all(|v| !condition.values.contains(v)),
            ConditionOperator::In => values.iter().all(|v| condition.values.contains(v)),
            ConditionOperator::NotIn => values.iter().all(|v| !condition.values.contains(v)),
            ConditionOperator::Contains => values.iter().any(|v| {
                condition.values.iter().any(|cv| v.to_lowercase().contains(&cv.to_lowercase()))
            }),
            _ => false,
        }
    }
}

#[async_trait]
impl PolicyService for PolicyServiceImpl {
    async fn create_policy(&self, policy: AccessPolicy) -> crate::error::Result<String> {
        let policy_id = policy.id.clone();
        let mut policies = self.policies.write().await;
        policies.insert(policy_id.clone(), policy);
        Ok(policy_id)
    }

    async fn get_policy(&self, tenant_id: &str, policy_id: &str) -> crate::error::Result<AccessPolicy> {
        let policies = self.policies.read().await;
        policies
            .get(policy_id)
            .filter(|p| p.tenant_id == tenant_id)
            .cloned()
            .ok_or_else(|| GovernanceError::PolicyNotFound(policy_id.to_string()))
    }

    async fn list_policies(&self, tenant_id: &str) -> crate::error::Result<Vec<AccessPolicy>> {
        let policies = self.policies.read().await;
        Ok(policies
            .values()
            .filter(|p| p.tenant_id == tenant_id)
            .cloned()
            .collect())
    }

    async fn update_policy(&self, policy: AccessPolicy) -> crate::error::Result<()> {
        let mut policies = self.policies.write().await;
        if !policies.contains_key(&policy.id) {
            return Err(GovernanceError::PolicyNotFound(policy.id.clone()));
        }
        policies.insert(policy.id.clone(), policy);
        Ok(())
    }

    async fn delete_policy(&self, tenant_id: &str, policy_id: &str) -> crate::error::Result<()> {
        let mut policies = self.policies.write().await;
        if let Some(policy) = policies.get(policy_id) {
            if policy.tenant_id != tenant_id {
                return Err(GovernanceError::PolicyNotFound(policy_id.to_string()));
            }
        } else {
            return Err(GovernanceError::PolicyNotFound(policy_id.to_string()));
        }
        policies.remove(policy_id);
        Ok(())
    }

    async fn create_masking_rule(&self, rule: MaskingRule) -> crate::error::Result<String> {
        let rule_id = rule.id.clone();
        let mut rules = self.masking_rules.write().await;
        rules.insert(rule_id.clone(), rule);
        Ok(rule_id)
    }

    async fn list_masking_rules(&self, tenant_id: &str) -> crate::error::Result<Vec<MaskingRule>> {
        let rules = self.masking_rules.read().await;
        Ok(rules
            .values()
            .filter(|r| r.tenant_id == tenant_id)
            .cloned()
            .collect())
    }

    async fn evaluate(&self, tenant_id: &str, context: &PolicyEvalContext) -> crate::error::Result<PolicyEvaluationResult> {
        let policies = self.policies.read().await;

        let mut applicable: Vec<_> = policies
            .values()
            .filter(|p| p.tenant_id == tenant_id && p.enabled)
            .cloned()
            .collect();

        applicable.sort_by(|a, b| b.priority.cmp(&a.priority));

        for policy in applicable {
            let all_match = policy.conditions.iter().all(|c| self.evaluate_condition_internal(c, context));
            if all_match {
                let allowed = match policy.policy_type {
                    PolicyType::Allow => true,
                    PolicyType::Deny => false,
                    _ => true,
                };
                return Ok(PolicyEvaluationResult {
                    allowed,
                    policy_id: Some(policy.id),
                    policy_name: Some(policy.name),
                    actions: policy.actions,
                    reason: "Policy matched".to_string(),
                });
            }
        }

        Ok(PolicyEvaluationResult::allow())
    }
}
