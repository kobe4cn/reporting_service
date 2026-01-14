//! 业务术语库服务
//!
//! 提供业务指标、维度、同义词的管理功能
//! 支持术语的 CRUD 操作、批量导入导出、同义词管理

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;
use chrono::{DateTime, Utc};

use insightflow_common::error::AppError;

/// 业务术语
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessTerm {
    pub id: String,
    pub tenant_id: String,
    pub term_type: TermType,
    pub name: String,
    pub display_name: String,
    pub description: Option<String>,
    pub data_type: String,
    pub synonyms: Vec<String>,
    pub column_name: Option<String>,
    pub table_name: Option<String>,
    pub expression: Option<String>,
    pub format: Option<String>,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub is_active: bool,
    pub tags: Vec<String>,
}

/// 术语类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum TermType {
    /// 指标：可度量的数值
    Metric,
    /// 维度：用于分组和过滤的属性
    Dimension,
    /// 计算字段：基于表达式计算的字段
    CalculatedField,
}

impl std::fmt::Display for TermType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TermType::Metric => write!(f, "metric"),
            TermType::Dimension => write!(f, "dimension"),
            TermType::CalculatedField => write!(f, "calculated_field"),
        }
    }
}

/// 创建术语请求
#[derive(Debug, Deserialize)]
pub struct CreateTermRequest {
    pub term_type: TermType,
    pub name: String,
    pub display_name: String,
    pub description: Option<String>,
    pub data_type: String,
    pub synonyms: Option<Vec<String>>,
    pub column_name: Option<String>,
    pub table_name: Option<String>,
    pub expression: Option<String>,
    pub format: Option<String>,
    pub tags: Option<Vec<String>>,
}

/// 更新术语请求
#[derive(Debug, Deserialize)]
pub struct UpdateTermRequest {
    pub display_name: Option<String>,
    pub description: Option<String>,
    pub synonyms: Option<Vec<String>>,
    pub expression: Option<String>,
    pub format: Option<String>,
    pub tags: Option<Vec<String>>,
    pub is_active: Option<bool>,
}

/// 批量导入请求
#[derive(Debug, Deserialize)]
pub struct BulkImportRequest {
    pub terms: Vec<ImportTermRow>,
    pub overwrite: bool,
}

/// 导入术语行
#[derive(Debug, Deserialize)]
pub struct ImportTermRow {
    pub term_type: String,
    pub name: String,
    pub display_name: String,
    pub description: Option<String>,
    pub data_type: String,
    pub synonyms: Option<String>,
    pub column_name: Option<String>,
    pub table_name: Option<String>,
    pub expression: Option<String>,
    pub format: Option<String>,
    pub tags: Option<String>,
}

/// 术语搜索条件
#[derive(Debug, Deserialize)]
pub struct TermSearchRequest {
    pub keyword: Option<String>,
    pub term_type: Option<TermType>,
    pub tags: Option<Vec<String>>,
    pub is_active: Option<bool>,
    pub include_inactive: bool,
}

/// 术语响应
#[derive(Debug, Serialize)]
pub struct TermResponse {
    pub total: usize,
    pub page: usize,
    pub page_size: usize,
    pub data: Vec<BusinessTerm>,
}

/// 业务术语库服务
#[derive(Clone)]
pub struct GlossaryService {
    // TODO: 添加数据库仓库依赖
}

impl GlossaryService {
    pub fn new() -> Self {
        Self {}
    }

    /// 创建业务术语
    pub fn create_term(
        &self,
        tenant_id: &str,
        user_id: &str,
        request: CreateTermRequest,
    ) -> Result<BusinessTerm, AppError> {
        let now = Utc::now();

        Ok(BusinessTerm {
            id: Uuid::new_v4().to_string(),
            tenant_id: tenant_id.to_string(),
            term_type: request.term_type,
            name: request.name,
            display_name: request.display_name,
            description: request.description,
            data_type: request.data_type,
            synonyms: request.synonyms.unwrap_or_default(),
            column_name: request.column_name,
            table_name: request.table_name,
            expression: request.expression,
            format: request.format,
            created_by: user_id.to_string(),
            created_at: now,
            updated_at: now,
            is_active: true,
            tags: request.tags.unwrap_or_default(),
        })
    }

    /// 更新业务术语
    pub fn update_term(
        &self,
        tenant_id: &str,
        term_id: &str,
        request: UpdateTermRequest,
    ) -> Result<BusinessTerm, AppError> {
        // TODO: 从数据库获取现有术语
        let existing_term = Self::get_mock_term(term_id)?;

        Ok(BusinessTerm {
            display_name: request.display_name.unwrap_or(existing_term.display_name),
            description: request.description.or(existing_term.description),
            synonyms: request.synonyms.unwrap_or(existing_term.synonyms),
            expression: request.expression.or(existing_term.expression),
            format: request.format.or(existing_term.format),
            tags: request.tags.unwrap_or(existing_term.tags),
            is_active: request.is_active.unwrap_or(existing_term.is_active),
            ..existing_term
        })
    }

    /// 删除业务术语（软删除）
    pub fn delete_term(&self, tenant_id: &str, term_id: &str) -> Result<(), AppError> {
        // TODO: 更新数据库，设置 is_active = false
        Ok(())
    }

    /// 搜索业务术语
    pub fn search_terms(
        &self,
        tenant_id: &str,
        request: TermSearchRequest,
        page: usize,
        page_size: usize,
    ) -> Result<TermResponse, AppError> {
        // TODO: 从数据库搜索
        let mock_terms: Vec<BusinessTerm> = vec![
            BusinessTerm {
                id: "1".to_string(),
                tenant_id: tenant_id.to_string(),
                term_type: TermType::Metric,
                name: "total_sales".to_string(),
                display_name: "总销售额".to_string(),
                description: Some("所有销售订单的总金额".to_string()),
                data_type: "decimal".to_string(),
                synonyms: vec!["销售总额".to_string(), "营收".to_string()],
                column_name: Some("total_amount".to_string()),
                table_name: Some("orders".to_string()),
                expression: Some("SUM(amount)".to_string()),
                format: Some("¥#,##0.00".to_string()),
                created_by: "system".to_string(),
                created_at: Utc::now(),
                updated_at: Utc::now(),
                is_active: true,
                tags: vec!["销售".to_string(), "财务".to_string()],
            },
        ];

        let filtered_terms: Vec<BusinessTerm> = mock_terms
            .into_iter()
            .filter(|term| {
                if !request.is_active.unwrap_or(true) && !term.is_active {
                    return false;
                }

                if let Some(ref keyword) = request.keyword {
                    let search_text = format!(
                        "{} {} {} {}",
                        term.name,
                        term.display_name,
                        term.description.as_ref().unwrap_or(&String::new()),
                        term.synonyms.join(" ")
                    )
                    .to_lowercase();

                    if !search_text.contains(&keyword.to_lowercase()) {
                        return false;
                    }
                }

                if let Some(ref term_type) = request.term_type {
                    if term.term_type != *term_type {
                        return false;
                    }
                }

                if let Some(ref tags) = request.tags {
                    if !tags.iter().any(|tag| term.tags.contains(tag)) {
                        return false;
                    }
                }

                true
            })
            .collect();

        Ok(TermResponse {
            total: filtered_terms.len(),
            page,
            page_size,
            data: filtered_terms,
        })
    }

    /// 批量导入术语
    pub fn bulk_import(
        &self,
        tenant_id: &str,
        user_id: &str,
        request: BulkImportRequest,
    ) -> Result<BulkImportResult, AppError> {
        let mut created = 0;
        let mut updated = 0;
        let mut errors: Vec<String> = Vec::new();

        for (index, row) in request.terms.iter().enumerate() {
            match Self::parse_import_row(row) {
                Ok(term_type) => {
                    let create_request = CreateTermRequest {
                        term_type,
                        name: row.name.clone(),
                        display_name: row.display_name.clone(),
                        description: row.description.clone(),
                        data_type: row.data_type.clone(),
                        synonyms: row.synonyms.as_ref().map(|s| {
                            s.split(',')
                                .map(|s| s.trim().to_string())
                                .filter(|s| !s.is_empty())
                                .collect()
                        }),
                        column_name: row.column_name.clone(),
                        table_name: row.table_name.clone(),
                        expression: row.expression.clone(),
                        format: row.format.clone(),
                        tags: row.tags.as_ref().map(|t| {
                            t.split(',')
                                .map(|s| s.trim().to_string())
                                .filter(|s| !s.is_empty())
                                .collect()
                        }),
                    };

                    match self.create_term(tenant_id, user_id, create_request) {
                        Ok(_) => created += 1,
                        Err(e) => errors.push(format!("行 {}: {}", index + 1, e)),
                    }
                }
                Err(e) => errors.push(format!("行 {}: {}", index + 1, e)),
            }
        }

        Ok(BulkImportResult {
            total: request.terms.len(),
            created,
            updated,
            failed: errors.len(),
            errors,
        })
    }

    /// 导出术语为 CSV
    pub fn export_terms(
        &self,
        tenant_id: &str,
        term_type: Option<TermType>,
    ) -> Result<String, AppError> {
        let terms = self
            .search_terms(
                tenant_id,
                TermSearchRequest {
                    keyword: None,
                    term_type,
                    tags: None,
                    is_active: None,
                    include_inactive: false,
                },
                1,
                1000,
            )?
            .data;

        let mut csv_lines = vec![
            "术语类型,名称,显示名称,描述,数据类型,同义词,列名,表名,表达式,格式,标签".to_string()
        ];

        for term in &terms {
            let row = format!(
                "{},{},{},{},{},{},{},{},{},{},{}",
                self.csv_escape(&term.term_type.to_string()),
                self.csv_escape(&term.name),
                self.csv_escape(&term.display_name),
                self.csv_escape(&term.description.as_ref().unwrap_or(&String::new())),
                self.csv_escape(&term.data_type),
                self.csv_escape(&term.synonyms.join(";")),
                self.csv_escape(&term.column_name.as_ref().unwrap_or(&String::new())),
                self.csv_escape(&term.table_name.as_ref().unwrap_or(&String::new())),
                self.csv_escape(&term.expression.as_ref().unwrap_or(&String::new())),
                self.csv_escape(&term.format.as_ref().unwrap_or(&String::new())),
                self.csv_escape(&term.tags.join(";"))
            );
            csv_lines.push(row);
        }

        Ok(csv_lines.join("\n"))
    }

    /// 获取术语统计信息
    pub fn get_statistics(&self, tenant_id: &str) -> Result<GlossaryStatistics, AppError> {
        // TODO: 从数据库统计
        Ok(GlossaryStatistics {
            total_terms: 0,
            metrics_count: 0,
            dimensions_count: 0,
            calculated_fields_count: 0,
            active_terms: 0,
            inactive_terms: 0,
            last_updated: Utc::now(),
        })
    }

    /// 验证术语配置
    pub fn validate_term(&self, request: &CreateTermRequest) -> Result<(), AppError> {
        if request.name.is_empty() {
            return Err(AppError::ValidationError { message: "术语名称不能为空".to_string() });
        }

        if request.display_name.is_empty() {
            return Err(AppError::ValidationError { message: "显示名称不能为空".to_string() });
        }

        if request.data_type.is_empty() {
            return Err(AppError::ValidationError { message: "数据类型不能为空".to_string() });
        }

        if request.term_type == TermType::CalculatedField && request.expression.is_none() {
            return Err(AppError::ValidationError { message: "计算字段必须提供表达式".to_string() });
        }

        Ok(())
    }

    /// 解析导入行
    fn parse_import_row(row: &ImportTermRow) -> Result<TermType, AppError> {
        match row.term_type.to_lowercase().as_str() {
            "metric" | "指标" => Ok(TermType::Metric),
            "dimension" | "维度" => Ok(TermType::Dimension),
            "calculated_field" | "计算字段" => Ok(TermType::CalculatedField),
            _ => Err(AppError::ValidationError { message: format!("无效的术语类型: {}", row.term_type) }),
        }
    }

    /// CSV 转义
    fn csv_escape(&self, value: &str) -> String {
        if value.contains(',') || value.contains('"') || value.contains('\n') {
            format!("\"{}\"", value.replace("\"", "\"\""))
        } else {
            value.to_string()
        }
    }

    /// 获取模拟术语（用于演示）
    fn get_mock_term(term_id: &str) -> Result<BusinessTerm, AppError> {
        Ok(BusinessTerm {
            id: term_id.to_string(),
            tenant_id: "demo-tenant".to_string(),
            term_type: TermType::Metric,
            name: "total_sales".to_string(),
            display_name: "总销售额".to_string(),
            description: Some("所有销售订单的总金额".to_string()),
            data_type: "decimal".to_string(),
            synonyms: vec!["销售总额".to_string()],
            column_name: Some("total_amount".to_string()),
            table_name: Some("orders".to_string()),
            expression: Some("SUM(amount)".to_string()),
            format: Some("¥#,##0.00".to_string()),
            created_by: "system".to_string(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            is_active: true,
            tags: vec![],
        })
    }
}

/// 批量导入结果
#[derive(Debug, Serialize)]
pub struct BulkImportResult {
    pub total: usize,
    pub created: usize,
    pub updated: usize,
    pub failed: usize,
    pub errors: Vec<String>,
}

/// 术语库统计信息
#[derive(Debug, Serialize)]
pub struct GlossaryStatistics {
    pub total_terms: usize,
    pub metrics_count: usize,
    pub dimensions_count: usize,
    pub calculated_fields_count: usize,
    pub active_terms: usize,
    pub inactive_terms: usize,
    pub last_updated: DateTime<Utc>,
}
