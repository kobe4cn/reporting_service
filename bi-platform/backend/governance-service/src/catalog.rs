//! # Data Catalog Management
//!
//! 数据目录管理模块，包括资产注册、分类和术语表管理。

use async_trait::async_trait;
use chrono::Utc;
use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::RwLock;

use crate::models::{
    AssetTag, AssetType, ClassificationCategory, ClassificationRule, ClassificationRuleType,
    DataAsset, DataClassification, GlossaryTerm, SensitivityLevel, TermStatus,
};

// ============================================================================
// Errors
// ============================================================================

/// 数据目录错误
#[derive(Debug, Error)]
pub enum CatalogError {
    #[error("Asset not found: {0}")]
    AssetNotFound(String),

    #[error("Classification not found: {0}")]
    ClassificationNotFound(String),

    #[error("Term not found: {0}")]
    TermNotFound(String),

    #[error("Tag not found: {0}")]
    TagNotFound(String),

    #[error("Duplicate asset: {0}")]
    DuplicateAsset(String),

    #[error("Invalid operation: {0}")]
    InvalidOperation(String),
}

// ============================================================================
// Asset Repository
// ============================================================================

/// 数据资产仓库 trait
#[async_trait]
pub trait AssetRepository: Send + Sync {
    async fn create(&self, asset: DataAsset) -> Result<DataAsset, CatalogError>;
    async fn get(&self, id: &str) -> Result<Option<DataAsset>, CatalogError>;
    async fn list_by_tenant(&self, tenant_id: &str) -> Result<Vec<DataAsset>, CatalogError>;
    async fn list_by_type(
        &self,
        tenant_id: &str,
        asset_type: AssetType,
    ) -> Result<Vec<DataAsset>, CatalogError>;
    async fn list_children(&self, parent_id: &str) -> Result<Vec<DataAsset>, CatalogError>;
    async fn search(
        &self,
        tenant_id: &str,
        query: &str,
    ) -> Result<Vec<DataAsset>, CatalogError>;
    async fn update(&self, asset: DataAsset) -> Result<DataAsset, CatalogError>;
    async fn delete(&self, id: &str) -> Result<bool, CatalogError>;
}

/// 内存资产仓库
pub struct InMemoryAssetRepository {
    assets: Arc<RwLock<HashMap<String, DataAsset>>>,
}

impl InMemoryAssetRepository {
    pub fn new() -> Self {
        Self {
            assets: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

impl Default for InMemoryAssetRepository {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl AssetRepository for InMemoryAssetRepository {
    async fn create(&self, asset: DataAsset) -> Result<DataAsset, CatalogError> {
        let mut assets = self.assets.write().await;
        if assets.contains_key(&asset.id) {
            return Err(CatalogError::DuplicateAsset(asset.id));
        }
        assets.insert(asset.id.clone(), asset.clone());
        Ok(asset)
    }

    async fn get(&self, id: &str) -> Result<Option<DataAsset>, CatalogError> {
        let assets = self.assets.read().await;
        Ok(assets.get(id).cloned())
    }

    async fn list_by_tenant(&self, tenant_id: &str) -> Result<Vec<DataAsset>, CatalogError> {
        let assets = self.assets.read().await;
        let result: Vec<_> = assets
            .values()
            .filter(|a| a.tenant_id == tenant_id)
            .cloned()
            .collect();
        Ok(result)
    }

    async fn list_by_type(
        &self,
        tenant_id: &str,
        asset_type: AssetType,
    ) -> Result<Vec<DataAsset>, CatalogError> {
        let assets = self.assets.read().await;
        let result: Vec<_> = assets
            .values()
            .filter(|a| a.tenant_id == tenant_id && a.asset_type == asset_type)
            .cloned()
            .collect();
        Ok(result)
    }

    async fn list_children(&self, parent_id: &str) -> Result<Vec<DataAsset>, CatalogError> {
        let assets = self.assets.read().await;
        let result: Vec<_> = assets
            .values()
            .filter(|a| a.parent_id.as_ref() == Some(&parent_id.to_string()))
            .cloned()
            .collect();
        Ok(result)
    }

    async fn search(
        &self,
        tenant_id: &str,
        query: &str,
    ) -> Result<Vec<DataAsset>, CatalogError> {
        let assets = self.assets.read().await;
        let query_lower = query.to_lowercase();
        let result: Vec<_> = assets
            .values()
            .filter(|a| {
                a.tenant_id == tenant_id
                    && (a.name.to_lowercase().contains(&query_lower)
                        || a.display_name.to_lowercase().contains(&query_lower)
                        || a.description
                            .as_ref()
                            .map(|d| d.to_lowercase().contains(&query_lower))
                            .unwrap_or(false)
                        || a.tags.iter().any(|t| t.to_lowercase().contains(&query_lower)))
            })
            .cloned()
            .collect();
        Ok(result)
    }

    async fn update(&self, asset: DataAsset) -> Result<DataAsset, CatalogError> {
        let mut assets = self.assets.write().await;
        if !assets.contains_key(&asset.id) {
            return Err(CatalogError::AssetNotFound(asset.id));
        }
        assets.insert(asset.id.clone(), asset.clone());
        Ok(asset)
    }

    async fn delete(&self, id: &str) -> Result<bool, CatalogError> {
        let mut assets = self.assets.write().await;
        Ok(assets.remove(id).is_some())
    }
}

// ============================================================================
// Classification Service
// ============================================================================

/// 数据分类服务
pub struct ClassificationService {
    classifications: Arc<RwLock<HashMap<String, DataClassification>>>,
}

impl ClassificationService {
    pub fn new() -> Self {
        Self {
            classifications: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// 创建分类
    pub async fn create_classification(
        &self,
        classification: DataClassification,
    ) -> Result<DataClassification, CatalogError> {
        let mut classifications = self.classifications.write().await;
        classifications.insert(classification.id.clone(), classification.clone());
        Ok(classification)
    }

    /// 获取分类
    pub async fn get_classification(
        &self,
        id: &str,
    ) -> Result<Option<DataClassification>, CatalogError> {
        let classifications = self.classifications.read().await;
        Ok(classifications.get(id).cloned())
    }

    /// 列出所有分类
    pub async fn list_classifications(&self) -> Result<Vec<DataClassification>, CatalogError> {
        let classifications = self.classifications.read().await;
        Ok(classifications.values().cloned().collect())
    }

    /// 按类别列出分类
    pub async fn list_by_category(
        &self,
        category: ClassificationCategory,
    ) -> Result<Vec<DataClassification>, CatalogError> {
        let classifications = self.classifications.read().await;
        let result: Vec<_> = classifications
            .values()
            .filter(|c| c.category == category)
            .cloned()
            .collect();
        Ok(result)
    }

    /// 自动分类资产
    pub async fn classify_asset(
        &self,
        asset: &DataAsset,
        data_sample: Option<&[String]>,
    ) -> Result<Vec<DataClassification>, CatalogError> {
        let classifications = self.classifications.read().await;
        let mut matches = Vec::new();

        for classification in classifications.values() {
            for rule in &classification.rules {
                let matched = match rule.rule_type {
                    ClassificationRuleType::NamePattern => {
                        let regex = regex::Regex::new(&rule.pattern).ok();
                        regex.as_ref().map(|r| r.is_match(&asset.name)).unwrap_or(false)
                            || regex
                                .as_ref()
                                .map(|r| {
                                    asset
                                        .column_name
                                        .as_ref()
                                        .map(|c| r.is_match(c))
                                        .unwrap_or(false)
                                })
                                .unwrap_or(false)
                    }
                    ClassificationRuleType::DataPattern => {
                        if let Some(samples) = data_sample {
                            let regex = regex::Regex::new(&rule.pattern).ok();
                            regex
                                .map(|r| {
                                    let match_count = samples.iter().filter(|s| r.is_match(s)).count();
                                    (match_count as f64 / samples.len() as f64)
                                        >= rule.confidence_threshold
                                })
                                .unwrap_or(false)
                        } else {
                            false
                        }
                    }
                    ClassificationRuleType::ColumnType => {
                        asset
                            .data_type
                            .as_ref()
                            .map(|t| t.to_lowercase().contains(&rule.pattern.to_lowercase()))
                            .unwrap_or(false)
                    }
                    _ => false,
                };

                if matched {
                    matches.push(classification.clone());
                    break;
                }
            }
        }

        Ok(matches)
    }

    /// 初始化预定义分类
    pub async fn initialize_default_classifications(&self) -> Result<(), CatalogError> {
        let defaults = vec![
            DataClassification {
                id: "pii-email".to_string(),
                name: "Email Address".to_string(),
                category: ClassificationCategory::Personal,
                sensitivity_level: SensitivityLevel::Confidential,
                description: Some("Personal email addresses".to_string()),
                rules: vec![
                    ClassificationRule {
                        rule_type: ClassificationRuleType::NamePattern,
                        pattern: r"(?i)(email|e_mail|mail)".to_string(),
                        confidence_threshold: 0.8,
                    },
                    ClassificationRule {
                        rule_type: ClassificationRuleType::DataPattern,
                        pattern: r"[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}".to_string(),
                        confidence_threshold: 0.9,
                    },
                ],
                created_at: Utc::now(),
            },
            DataClassification {
                id: "pii-phone".to_string(),
                name: "Phone Number".to_string(),
                category: ClassificationCategory::Personal,
                sensitivity_level: SensitivityLevel::Confidential,
                description: Some("Personal phone numbers".to_string()),
                rules: vec![
                    ClassificationRule {
                        rule_type: ClassificationRuleType::NamePattern,
                        pattern: r"(?i)(phone|tel|mobile|cell)".to_string(),
                        confidence_threshold: 0.8,
                    },
                    ClassificationRule {
                        rule_type: ClassificationRuleType::DataPattern,
                        pattern: r"[\+]?[(]?[0-9]{1,3}[)]?[-\s\.]?[0-9]{1,4}[-\s\.]?[0-9]{1,9}"
                            .to_string(),
                        confidence_threshold: 0.9,
                    },
                ],
                created_at: Utc::now(),
            },
            DataClassification {
                id: "pii-ssn".to_string(),
                name: "Social Security Number".to_string(),
                category: ClassificationCategory::Personal,
                sensitivity_level: SensitivityLevel::Restricted,
                description: Some("US Social Security Numbers".to_string()),
                rules: vec![
                    ClassificationRule {
                        rule_type: ClassificationRuleType::NamePattern,
                        pattern: r"(?i)(ssn|social_security|ss_number)".to_string(),
                        confidence_threshold: 0.9,
                    },
                    ClassificationRule {
                        rule_type: ClassificationRuleType::DataPattern,
                        pattern: r"\d{3}-\d{2}-\d{4}".to_string(),
                        confidence_threshold: 0.95,
                    },
                ],
                created_at: Utc::now(),
            },
            DataClassification {
                id: "financial-cc".to_string(),
                name: "Credit Card Number".to_string(),
                category: ClassificationCategory::Financial,
                sensitivity_level: SensitivityLevel::Restricted,
                description: Some("Credit card numbers".to_string()),
                rules: vec![
                    ClassificationRule {
                        rule_type: ClassificationRuleType::NamePattern,
                        pattern: r"(?i)(credit_card|cc_number|card_number)".to_string(),
                        confidence_threshold: 0.9,
                    },
                    ClassificationRule {
                        rule_type: ClassificationRuleType::DataPattern,
                        pattern: r"\d{4}[\s-]?\d{4}[\s-]?\d{4}[\s-]?\d{4}".to_string(),
                        confidence_threshold: 0.95,
                    },
                ],
                created_at: Utc::now(),
            },
        ];

        for classification in defaults {
            self.create_classification(classification).await?;
        }

        Ok(())
    }
}

impl Default for ClassificationService {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// Glossary Service
// ============================================================================

/// 术语表服务
pub struct GlossaryService {
    terms: Arc<RwLock<HashMap<String, GlossaryTerm>>>,
}

impl GlossaryService {
    pub fn new() -> Self {
        Self {
            terms: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// 创建术语
    pub async fn create_term(&self, term: GlossaryTerm) -> Result<GlossaryTerm, CatalogError> {
        let mut terms = self.terms.write().await;
        terms.insert(term.id.clone(), term.clone());
        Ok(term)
    }

    /// 获取术语
    pub async fn get_term(&self, id: &str) -> Result<Option<GlossaryTerm>, CatalogError> {
        let terms = self.terms.read().await;
        Ok(terms.get(id).cloned())
    }

    /// 按租户列出术语
    pub async fn list_terms(&self, tenant_id: &str) -> Result<Vec<GlossaryTerm>, CatalogError> {
        let terms = self.terms.read().await;
        let result: Vec<_> = terms
            .values()
            .filter(|t| t.tenant_id == tenant_id)
            .cloned()
            .collect();
        Ok(result)
    }

    /// 搜索术语
    pub async fn search_terms(
        &self,
        tenant_id: &str,
        query: &str,
    ) -> Result<Vec<GlossaryTerm>, CatalogError> {
        let terms = self.terms.read().await;
        let query_lower = query.to_lowercase();
        let result: Vec<_> = terms
            .values()
            .filter(|t| {
                t.tenant_id == tenant_id
                    && (t.name.to_lowercase().contains(&query_lower)
                        || t.definition.to_lowercase().contains(&query_lower)
                        || t.synonyms
                            .iter()
                            .any(|s| s.to_lowercase().contains(&query_lower)))
            })
            .cloned()
            .collect();
        Ok(result)
    }

    /// 更新术语
    pub async fn update_term(&self, term: GlossaryTerm) -> Result<GlossaryTerm, CatalogError> {
        let mut terms = self.terms.write().await;
        if !terms.contains_key(&term.id) {
            return Err(CatalogError::TermNotFound(term.id));
        }
        terms.insert(term.id.clone(), term.clone());
        Ok(term)
    }

    /// 删除术语
    pub async fn delete_term(&self, id: &str) -> Result<bool, CatalogError> {
        let mut terms = self.terms.write().await;
        Ok(terms.remove(id).is_some())
    }

    /// 审批术语
    pub async fn approve_term(&self, id: &str) -> Result<GlossaryTerm, CatalogError> {
        let mut terms = self.terms.write().await;
        if let Some(term) = terms.get_mut(id) {
            term.status = TermStatus::Approved;
            term.updated_at = Utc::now();
            Ok(term.clone())
        } else {
            Err(CatalogError::TermNotFound(id.to_string()))
        }
    }

    /// 弃用术语
    pub async fn deprecate_term(&self, id: &str) -> Result<GlossaryTerm, CatalogError> {
        let mut terms = self.terms.write().await;
        if let Some(term) = terms.get_mut(id) {
            term.status = TermStatus::Deprecated;
            term.updated_at = Utc::now();
            Ok(term.clone())
        } else {
            Err(CatalogError::TermNotFound(id.to_string()))
        }
    }
}

impl Default for GlossaryService {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// Tag Service
// ============================================================================

/// 标签服务
pub struct TagService {
    tags: Arc<RwLock<HashMap<String, AssetTag>>>,
}

impl TagService {
    pub fn new() -> Self {
        Self {
            tags: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn create_tag(&self, tag: AssetTag) -> Result<AssetTag, CatalogError> {
        let mut tags = self.tags.write().await;
        tags.insert(tag.id.clone(), tag.clone());
        Ok(tag)
    }

    pub async fn get_tag(&self, id: &str) -> Result<Option<AssetTag>, CatalogError> {
        let tags = self.tags.read().await;
        Ok(tags.get(id).cloned())
    }

    pub async fn list_tags(&self, tenant_id: &str) -> Result<Vec<AssetTag>, CatalogError> {
        let tags = self.tags.read().await;
        let result: Vec<_> = tags
            .values()
            .filter(|t| t.tenant_id == tenant_id)
            .cloned()
            .collect();
        Ok(result)
    }

    pub async fn delete_tag(&self, id: &str) -> Result<bool, CatalogError> {
        let mut tags = self.tags.write().await;
        Ok(tags.remove(id).is_some())
    }
}

impl Default for TagService {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_asset() -> DataAsset {
        DataAsset {
            id: "asset-1".to_string(),
            name: "users".to_string(),
            display_name: "Users Table".to_string(),
            description: Some("User information table".to_string()),
            tenant_id: "tenant-1".to_string(),
            asset_type: AssetType::Table,
            parent_id: None,
            datasource_id: Some("ds-1".to_string()),
            schema_name: Some("public".to_string()),
            table_name: Some("users".to_string()),
            column_name: None,
            data_type: None,
            tags: vec!["user-data".to_string()],
            classifications: vec![],
            owner: Some("admin".to_string()),
            steward: None,
            metadata: HashMap::new(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            created_by: "system".to_string(),
        }
    }

    #[tokio::test]
    async fn test_asset_repository_crud() {
        let repo = InMemoryAssetRepository::new();
        let asset = create_test_asset();

        // Create
        let created = repo.create(asset.clone()).await.unwrap();
        assert_eq!(created.id, "asset-1");

        // Get
        let fetched = repo.get("asset-1").await.unwrap().unwrap();
        assert_eq!(fetched.name, "users");

        // List
        let list = repo.list_by_tenant("tenant-1").await.unwrap();
        assert_eq!(list.len(), 1);

        // Search
        let search_results = repo.search("tenant-1", "user").await.unwrap();
        assert_eq!(search_results.len(), 1);

        // Delete
        let deleted = repo.delete("asset-1").await.unwrap();
        assert!(deleted);
    }

    #[tokio::test]
    async fn test_classification_service() {
        let service = ClassificationService::new();
        service.initialize_default_classifications().await.unwrap();

        let classifications = service.list_classifications().await.unwrap();
        assert!(!classifications.is_empty());

        let personal = service
            .list_by_category(ClassificationCategory::Personal)
            .await
            .unwrap();
        assert!(!personal.is_empty());
    }

    #[tokio::test]
    async fn test_glossary_service() {
        let service = GlossaryService::new();

        let term = GlossaryTerm {
            id: "term-1".to_string(),
            name: "Customer".to_string(),
            definition: "An individual or organization that purchases products".to_string(),
            tenant_id: "tenant-1".to_string(),
            category: Some("Business".to_string()),
            synonyms: vec!["Client".to_string(), "Buyer".to_string()],
            related_terms: vec![],
            related_assets: vec![],
            owner: Some("admin".to_string()),
            status: TermStatus::Draft,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };

        let created = service.create_term(term).await.unwrap();
        assert_eq!(created.status, TermStatus::Draft);

        let approved = service.approve_term("term-1").await.unwrap();
        assert_eq!(approved.status, TermStatus::Approved);
    }
}

// ============================================================================
// Catalog Service Trait (for handlers integration)
// ============================================================================

use serde::{Deserialize, Serialize};
use crate::config::CatalogConfig;
use crate::error::GovernanceError;

/// 创建资产请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateAssetRequest {
    pub name: String,
    pub display_name: String,
    pub description: Option<String>,
    pub tenant_id: String,
    pub asset_type: AssetType,
    pub parent_id: Option<String>,
    pub datasource_id: Option<String>,
    pub schema_name: Option<String>,
    pub table_name: Option<String>,
    pub column_name: Option<String>,
    pub data_type: Option<String>,
    pub tags: Vec<String>,
    pub owner: Option<String>,
    pub created_by: String,
}

/// 更新资产请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateAssetRequest {
    pub display_name: Option<String>,
    pub description: Option<String>,
    pub tags: Option<Vec<String>>,
    pub owner: Option<String>,
    pub steward: Option<String>,
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

/// 目录查询参数
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CatalogQuery {
    pub tenant_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset_type: Option<AssetType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub classifications: Option<Vec<String>>,
    #[serde(default = "default_page")]
    pub page: i32,
    #[serde(default = "default_page_size")]
    pub page_size: i32,
}

fn default_page() -> i32 { 1 }
fn default_page_size() -> i32 { 50 }

/// 统一的 Catalog 服务 trait
#[async_trait]
pub trait CatalogService: Send + Sync {
    async fn create_asset(&self, request: CreateAssetRequest) -> crate::error::Result<String>;
    async fn get_asset(&self, tenant_id: &str, asset_id: &str) -> crate::error::Result<DataAsset>;
    async fn search_assets(&self, query: CatalogQuery) -> crate::error::Result<Vec<DataAsset>>;
    async fn update_asset(&self, tenant_id: &str, asset_id: &str, request: UpdateAssetRequest) -> crate::error::Result<()>;
    async fn delete_asset(&self, tenant_id: &str, asset_id: &str) -> crate::error::Result<()>;

    async fn create_classification(&self, classification: DataClassification) -> crate::error::Result<String>;
    async fn list_classifications(&self, tenant_id: &str) -> crate::error::Result<Vec<DataClassification>>;

    async fn create_glossary_term(&self, term: GlossaryTerm) -> crate::error::Result<String>;
    async fn get_glossary_term(&self, tenant_id: &str, term_id: &str) -> crate::error::Result<GlossaryTerm>;
    async fn list_glossary_terms(&self, tenant_id: &str) -> crate::error::Result<Vec<GlossaryTerm>>;
}

/// Catalog 服务实现
pub struct CatalogServiceImpl {
    config: CatalogConfig,
    assets: Arc<RwLock<HashMap<String, DataAsset>>>,
    classifications: Arc<RwLock<HashMap<String, DataClassification>>>,
    glossary: Arc<RwLock<HashMap<String, GlossaryTerm>>>,
}

impl CatalogServiceImpl {
    pub fn new(config: CatalogConfig) -> Self {
        Self {
            config,
            assets: Arc::new(RwLock::new(HashMap::new())),
            classifications: Arc::new(RwLock::new(HashMap::new())),
            glossary: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}

#[async_trait]
impl CatalogService for CatalogServiceImpl {
    async fn create_asset(&self, request: CreateAssetRequest) -> crate::error::Result<String> {
        let asset_id = uuid::Uuid::new_v4().to_string();
        let now = Utc::now();

        let asset = DataAsset {
            id: asset_id.clone(),
            name: request.name,
            display_name: request.display_name,
            description: request.description,
            tenant_id: request.tenant_id,
            asset_type: request.asset_type,
            parent_id: request.parent_id,
            datasource_id: request.datasource_id,
            schema_name: request.schema_name,
            table_name: request.table_name,
            column_name: request.column_name,
            data_type: request.data_type,
            tags: request.tags,
            classifications: vec![],
            owner: request.owner,
            steward: None,
            metadata: HashMap::new(),
            created_at: now,
            updated_at: now,
            created_by: request.created_by,
        };

        let mut assets = self.assets.write().await;
        assets.insert(asset_id.clone(), asset);
        Ok(asset_id)
    }

    async fn get_asset(&self, tenant_id: &str, asset_id: &str) -> crate::error::Result<DataAsset> {
        let assets = self.assets.read().await;
        assets
            .get(asset_id)
            .filter(|a| a.tenant_id == tenant_id)
            .cloned()
            .ok_or_else(|| GovernanceError::AssetNotFound(asset_id.to_string()))
    }

    async fn search_assets(&self, query: CatalogQuery) -> crate::error::Result<Vec<DataAsset>> {
        let assets = self.assets.read().await;
        let mut results: Vec<DataAsset> = assets
            .values()
            .filter(|a| a.tenant_id == query.tenant_id)
            .filter(|a| query.asset_type.map(|t| a.asset_type == t).unwrap_or(true))
            .filter(|a| {
                query.search.as_ref().map(|s| {
                    let s_lower = s.to_lowercase();
                    a.name.to_lowercase().contains(&s_lower)
                        || a.display_name.to_lowercase().contains(&s_lower)
                }).unwrap_or(true)
            })
            .cloned()
            .collect();

        results.truncate(self.config.max_search_results);
        Ok(results)
    }

    async fn update_asset(&self, tenant_id: &str, asset_id: &str, request: UpdateAssetRequest) -> crate::error::Result<()> {
        let mut assets = self.assets.write().await;

        if let Some(asset) = assets.get_mut(asset_id) {
            if asset.tenant_id != tenant_id {
                return Err(GovernanceError::AssetNotFound(asset_id.to_string()));
            }

            if let Some(display_name) = request.display_name {
                asset.display_name = display_name;
            }
            if let Some(description) = request.description {
                asset.description = Some(description);
            }
            if let Some(tags) = request.tags {
                asset.tags = tags;
            }
            if let Some(owner) = request.owner {
                asset.owner = Some(owner);
            }
            if let Some(steward) = request.steward {
                asset.steward = Some(steward);
            }
            asset.updated_at = Utc::now();

            Ok(())
        } else {
            Err(GovernanceError::AssetNotFound(asset_id.to_string()))
        }
    }

    async fn delete_asset(&self, tenant_id: &str, asset_id: &str) -> crate::error::Result<()> {
        let mut assets = self.assets.write().await;

        if let Some(asset) = assets.get(asset_id) {
            if asset.tenant_id != tenant_id {
                return Err(GovernanceError::AssetNotFound(asset_id.to_string()));
            }
        } else {
            return Err(GovernanceError::AssetNotFound(asset_id.to_string()));
        }

        assets.remove(asset_id);
        Ok(())
    }

    async fn create_classification(&self, classification: DataClassification) -> crate::error::Result<String> {
        let mut classifications = self.classifications.write().await;
        let id = classification.id.clone();
        classifications.insert(id.clone(), classification);
        Ok(id)
    }

    async fn list_classifications(&self, _tenant_id: &str) -> crate::error::Result<Vec<DataClassification>> {
        let classifications = self.classifications.read().await;
        Ok(classifications.values().cloned().collect())
    }

    async fn create_glossary_term(&self, term: GlossaryTerm) -> crate::error::Result<String> {
        let mut glossary = self.glossary.write().await;
        let id = term.id.clone();
        glossary.insert(id.clone(), term);
        Ok(id)
    }

    async fn get_glossary_term(&self, tenant_id: &str, term_id: &str) -> crate::error::Result<GlossaryTerm> {
        let glossary = self.glossary.read().await;
        glossary
            .get(term_id)
            .filter(|t| t.tenant_id == tenant_id)
            .cloned()
            .ok_or_else(|| GovernanceError::GlossaryTermNotFound(term_id.to_string()))
    }

    async fn list_glossary_terms(&self, tenant_id: &str) -> crate::error::Result<Vec<GlossaryTerm>> {
        let glossary = self.glossary.read().await;
        Ok(glossary
            .values()
            .filter(|t| t.tenant_id == tenant_id)
            .cloned()
            .collect())
    }
}
