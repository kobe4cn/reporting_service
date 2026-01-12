//! 数据集服务
//!
//! 处理数据集的创建、管理、发布等业务逻辑。
//! 协调仓储层和表达式解析器，提供完整的数据建模能力。

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use chrono::Utc;
use tracing::{debug, info, instrument, warn};

use crate::models::*;
use crate::repositories::{
    canvas_state, dataset, dataset_version, CanvasStateRepository, CanvasStateRepositoryImpl,
    DatasetRepository, DatasetRepositoryImpl, RepositoryError, VersionRepository,
    VersionRepositoryImpl,
};
use crate::services::expression_parser::ExpressionParser;

// ============================================================================
// 错误定义
// ============================================================================

/// 数据集服务错误
#[derive(Debug, thiserror::Error)]
pub enum DatasetServiceError {
    #[error("数据集不存在: {0}")]
    NotFound(String),

    #[error("数据集名称已存在: {0}")]
    NameAlreadyExists(String),

    #[error("数据源不存在: {0}")]
    DataSourceNotFound(String),

    #[error("无效的配置: {0}")]
    InvalidConfig(String),

    #[error("表达式错误: {0}")]
    ExpressionError(String),

    #[error("存在循环依赖")]
    CircularDependency,

    #[error("表不存在: {0}")]
    TableNotFound(String),

    #[error("字段不存在: {0}")]
    FieldNotFound(String),

    #[error("关系不存在: {0}")]
    RelationshipNotFound(String),

    #[error("计算字段不存在: {0}")]
    CalculatedFieldNotFound(String),

    #[error("版本不存在: {0}")]
    VersionNotFound(i32),

    #[error("无法删除: {0}")]
    CannotDelete(String),

    #[error("验证失败: {0}")]
    ValidationFailed(String),

    #[error("仓储错误: {0}")]
    Repository(#[from] RepositoryError),

    #[error("序列化错误: {0}")]
    Serialization(#[from] serde_json::Error),
}

pub type ServiceResult<T> = Result<T, DatasetServiceError>;

// ============================================================================
// 服务上下文（用于传递租户和用户信息）
// ============================================================================

/// 服务调用上下文
#[derive(Clone, Debug)]
pub struct ServiceContext {
    pub tenant_id: String,
    pub user_id: String,
    pub workspace_id: Option<String>,
}

impl ServiceContext {
    pub fn new(tenant_id: &str, user_id: &str) -> Self {
        Self {
            tenant_id: tenant_id.to_string(),
            user_id: user_id.to_string(),
            workspace_id: None,
        }
    }

    pub fn with_workspace(mut self, workspace_id: &str) -> Self {
        self.workspace_id = Some(workspace_id.to_string());
        self
    }
}

// ============================================================================
// 数据集服务
// ============================================================================

/// 数据集服务
pub struct DatasetService {
    dataset_repo: Arc<dyn DatasetRepository>,
    version_repo: Arc<dyn VersionRepository>,
    canvas_repo: Arc<dyn CanvasStateRepository>,
}

impl DatasetService {
    /// 创建数据集服务实例
    pub fn new(
        dataset_repo: Arc<dyn DatasetRepository>,
        version_repo: Arc<dyn VersionRepository>,
        canvas_repo: Arc<dyn CanvasStateRepository>,
    ) -> Self {
        Self {
            dataset_repo,
            version_repo,
            canvas_repo,
        }
    }

    // ========================================================================
    // 数据集 CRUD
    // ========================================================================

    /// 创建数据集
    #[instrument(skip(self, ctx, req))]
    pub async fn create_dataset(
        &self,
        ctx: &ServiceContext,
        req: CreateDatasetRequest,
    ) -> ServiceResult<DatasetDetailResponse> {
        // 构建初始 Schema 配置
        let mut schema_config = DatasetSchemaConfig::new();

        // 处理初始表配置
        for table_req in req.tables {
            let table_id = generate_id("tbl");
            let mut fields = Vec::new();

            for field_req in table_req.fields {
                let field_id = generate_id("fld");
                fields.push(FieldConfig {
                    id: field_id,
                    name: field_req.source_column.clone(),
                    source_column: field_req.source_column,
                    display_name: field_req.display_name,
                    data_type: DataType::String, // 默认类型，后续可以通过元数据获取
                    field_type: field_req.field_type,
                    aggregation: field_req.aggregation,
                    format: None,
                    hidden: false,
                    description: None,
                    default_sort: None,
                });
            }

            schema_config.tables.push(TableConfig {
                id: table_id,
                name: table_req.alias.clone().unwrap_or_else(|| {
                    // 从 source_table 提取表名
                    table_req
                        .source_table
                        .split('.')
                        .last()
                        .unwrap_or(&table_req.source_table)
                        .to_string()
                }),
                source_table: table_req.source_table,
                alias: table_req.alias,
                fields,
                canvas_position: None,
            });
        }

        // 创建数据集
        let model = self
            .dataset_repo
            .create(
                &ctx.tenant_id,
                &req.workspace_id,
                &req.name,
                req.description.as_deref(),
                &req.datasource_id,
                &schema_config,
                &ctx.user_id,
            )
            .await?;

        info!(dataset_id = %model.id, name = %req.name, "Dataset created");

        // 转换为响应
        self.build_detail_response(&model).await
    }

    /// 获取数据集详情
    #[instrument(skip(self, ctx))]
    pub async fn get_dataset(
        &self,
        ctx: &ServiceContext,
        dataset_id: &str,
    ) -> ServiceResult<DatasetDetailResponse> {
        let model = self
            .dataset_repo
            .get_by_id(&ctx.tenant_id, dataset_id)
            .await?;

        self.build_detail_response(&model).await
    }

    /// 获取数据集列表
    #[instrument(skip(self, ctx))]
    pub async fn list_datasets(
        &self,
        ctx: &ServiceContext,
        workspace_id: Option<&str>,
        datasource_id: Option<&str>,
        status: Option<&str>,
        search: Option<&str>,
        page: u32,
        page_size: u32,
    ) -> ServiceResult<PaginatedResponse<DatasetListItem>> {
        let (models, total) = self
            .dataset_repo
            .list(
                &ctx.tenant_id,
                workspace_id,
                datasource_id,
                status,
                search,
                page,
                page_size,
            )
            .await?;

        // 转换为列表项（这里简化处理，实际应该批量查询数据源名称）
        let items: Vec<DatasetListItem> = models
            .iter()
            .filter_map(|m| {
                let schema: DatasetSchemaConfig =
                    serde_json::from_value(m.schema_config.clone()).ok()?;
                Some(DatasetListItem {
                    id: m.id.clone(),
                    name: m.name.clone(),
                    description: m.description.clone(),
                    datasource_id: m.datasource_id.clone(),
                    datasource_name: "Unknown".to_string(), // 需要关联查询
                    status: m.status.clone(),
                    version: m.current_version,
                    dimension_count: schema.dimension_count(),
                    measure_count: schema.measure_count(),
                    relationship_count: schema.relationships.len(),
                    created_at: m.created_at,
                    updated_at: m.updated_at,
                    created_by: m.created_by.clone(),
                })
            })
            .collect();

        Ok(PaginatedResponse::new(items, total, page, page_size))
    }

    /// 更新数据集基本信息
    #[instrument(skip(self, ctx, req))]
    pub async fn update_dataset(
        &self,
        ctx: &ServiceContext,
        dataset_id: &str,
        req: UpdateDatasetRequest,
    ) -> ServiceResult<DatasetDetailResponse> {
        let model = self
            .dataset_repo
            .update(
                &ctx.tenant_id,
                dataset_id,
                req.name.as_deref(),
                req.description.as_deref(),
            )
            .await?;

        debug!(dataset_id = %dataset_id, "Dataset updated");
        self.build_detail_response(&model).await
    }

    /// 删除数据集
    #[instrument(skip(self, ctx))]
    pub async fn delete_dataset(
        &self,
        ctx: &ServiceContext,
        dataset_id: &str,
    ) -> ServiceResult<()> {
        // TODO: 检查是否有依赖的仪表板或报表

        self.dataset_repo
            .soft_delete(&ctx.tenant_id, dataset_id)
            .await?;

        info!(dataset_id = %dataset_id, "Dataset deleted");
        Ok(())
    }

    // ========================================================================
    // 字段管理
    // ========================================================================

    /// 获取字段列表
    #[instrument(skip(self, ctx))]
    pub async fn list_fields(
        &self,
        ctx: &ServiceContext,
        dataset_id: &str,
    ) -> ServiceResult<Vec<FieldResponse>> {
        let model = self
            .dataset_repo
            .get_by_id(&ctx.tenant_id, dataset_id)
            .await?;
        let schema: DatasetSchemaConfig = serde_json::from_value(model.schema_config)?;

        let mut fields = Vec::new();
        for table in &schema.tables {
            for field in &table.fields {
                fields.push(FieldResponse {
                    id: field.id.clone(),
                    table_id: table.id.clone(),
                    name: field.name.clone(),
                    display_name: field.display_name.clone(),
                    source_column: field.source_column.clone(),
                    data_type: field.data_type.clone(),
                    field_type: field.field_type.clone(),
                    aggregation: field.aggregation.clone(),
                    format: field.format.clone(),
                    hidden: field.hidden,
                    description: field.description.clone(),
                });
            }
        }

        Ok(fields)
    }

    /// 添加字段
    #[instrument(skip(self, ctx, req))]
    pub async fn add_field(
        &self,
        ctx: &ServiceContext,
        dataset_id: &str,
        req: AddFieldRequest,
    ) -> ServiceResult<FieldResponse> {
        let model = self
            .dataset_repo
            .get_by_id(&ctx.tenant_id, dataset_id)
            .await?;
        let mut schema: DatasetSchemaConfig = serde_json::from_value(model.schema_config)?;

        // 查找目标表
        let table = schema
            .find_table_mut(&req.table_id)
            .ok_or_else(|| DatasetServiceError::TableNotFound(req.table_id.clone()))?;

        // 创建新字段
        let field_id = generate_id("fld");
        let new_field = FieldConfig {
            id: field_id.clone(),
            name: req.source_column.clone(),
            source_column: req.source_column.clone(),
            display_name: req.display_name.clone(),
            data_type: DataType::String, // 默认类型
            field_type: req.field_type.clone(),
            aggregation: req.aggregation.clone(),
            format: req.format.clone(),
            hidden: false,
            description: None,
            default_sort: None,
        };

        table.fields.push(new_field.clone());

        // 保存更新后的 schema
        self.dataset_repo
            .update_schema(&ctx.tenant_id, dataset_id, &schema)
            .await?;

        debug!(dataset_id = %dataset_id, field_id = %field_id, "Field added");

        Ok(FieldResponse {
            id: field_id,
            table_id: req.table_id,
            name: req.source_column.clone(),
            display_name: req.display_name,
            source_column: req.source_column,
            data_type: DataType::String,
            field_type: req.field_type,
            aggregation: req.aggregation,
            format: req.format,
            hidden: false,
            description: None,
        })
    }

    /// 更新字段
    #[instrument(skip(self, ctx, req))]
    pub async fn update_field(
        &self,
        ctx: &ServiceContext,
        dataset_id: &str,
        field_id: &str,
        req: UpdateFieldRequest,
    ) -> ServiceResult<FieldResponse> {
        let model = self
            .dataset_repo
            .get_by_id(&ctx.tenant_id, dataset_id)
            .await?;
        let mut schema: DatasetSchemaConfig = serde_json::from_value(model.schema_config)?;

        // 查找并更新字段
        let mut found = false;
        let mut updated_field = None;
        let mut table_id = String::new();

        for table in &mut schema.tables {
            for field in &mut table.fields {
                if field.id == field_id {
                    if let Some(ref display_name) = req.display_name {
                        field.display_name = display_name.clone();
                    }
                    if let Some(ref field_type) = req.field_type {
                        field.field_type = field_type.clone();
                    }
                    if req.aggregation.is_some() {
                        field.aggregation = req.aggregation.clone();
                    }
                    if req.format.is_some() {
                        field.format = req.format.clone();
                    }
                    if let Some(hidden) = req.hidden {
                        field.hidden = hidden;
                    }
                    if req.description.is_some() {
                        field.description = req.description.clone();
                    }

                    table_id = table.id.clone();
                    updated_field = Some(field.clone());
                    found = true;
                    break;
                }
            }
            if found {
                break;
            }
        }

        let field = updated_field
            .ok_or_else(|| DatasetServiceError::FieldNotFound(field_id.to_string()))?;

        // 保存更新
        self.dataset_repo
            .update_schema(&ctx.tenant_id, dataset_id, &schema)
            .await?;

        debug!(dataset_id = %dataset_id, field_id = %field_id, "Field updated");

        Ok(FieldResponse {
            id: field.id,
            table_id,
            name: field.name,
            display_name: field.display_name,
            source_column: field.source_column,
            data_type: field.data_type,
            field_type: field.field_type,
            aggregation: field.aggregation,
            format: field.format,
            hidden: field.hidden,
            description: field.description,
        })
    }

    /// 删除字段
    #[instrument(skip(self, ctx))]
    pub async fn remove_field(
        &self,
        ctx: &ServiceContext,
        dataset_id: &str,
        field_id: &str,
    ) -> ServiceResult<()> {
        let model = self
            .dataset_repo
            .get_by_id(&ctx.tenant_id, dataset_id)
            .await?;
        let mut schema: DatasetSchemaConfig = serde_json::from_value(model.schema_config)?;

        // 检查是否有其他字段或计算字段依赖此字段
        self.check_field_dependencies(&schema, field_id)?;

        // 从表中移除字段
        let mut found = false;
        for table in &mut schema.tables {
            if let Some(pos) = table.fields.iter().position(|f| f.id == field_id) {
                table.fields.remove(pos);
                found = true;
                break;
            }
        }

        if !found {
            return Err(DatasetServiceError::FieldNotFound(field_id.to_string()));
        }

        // 保存更新
        self.dataset_repo
            .update_schema(&ctx.tenant_id, dataset_id, &schema)
            .await?;

        debug!(dataset_id = %dataset_id, field_id = %field_id, "Field removed");
        Ok(())
    }

    // ========================================================================
    // 关系管理
    // ========================================================================

    /// 获取关系列表
    #[instrument(skip(self, ctx))]
    pub async fn list_relationships(
        &self,
        ctx: &ServiceContext,
        dataset_id: &str,
    ) -> ServiceResult<Vec<RelationshipResponse>> {
        let model = self
            .dataset_repo
            .get_by_id(&ctx.tenant_id, dataset_id)
            .await?;
        let schema: DatasetSchemaConfig = serde_json::from_value(model.schema_config)?;

        let relationships = schema
            .relationships
            .iter()
            .map(|r| RelationshipResponse {
                id: r.id.clone(),
                name: r.name.clone(),
                from_table: r.from_table.clone(),
                from_field: r.from_field.clone(),
                to_table: r.to_table.clone(),
                to_field: r.to_field.clone(),
                relationship_type: r.relationship_type.clone(),
                join_type: r.join_type.clone(),
                active: r.active,
            })
            .collect();

        Ok(relationships)
    }

    /// 添加关系
    #[instrument(skip(self, ctx, req))]
    pub async fn add_relationship(
        &self,
        ctx: &ServiceContext,
        dataset_id: &str,
        req: AddRelationshipRequest,
    ) -> ServiceResult<RelationshipResponse> {
        let model = self
            .dataset_repo
            .get_by_id(&ctx.tenant_id, dataset_id)
            .await?;
        let mut schema: DatasetSchemaConfig = serde_json::from_value(model.schema_config)?;

        // 验证表和字段存在
        if schema.find_table(&req.from_table).is_none() {
            return Err(DatasetServiceError::TableNotFound(req.from_table.clone()));
        }
        if schema.find_table(&req.to_table).is_none() {
            return Err(DatasetServiceError::TableNotFound(req.to_table.clone()));
        }

        // 创建新关系
        let rel_id = generate_id("rel");
        let new_relationship = RelationshipConfig {
            id: rel_id.clone(),
            name: req.name.clone(),
            from_table: req.from_table.clone(),
            from_field: req.from_field.clone(),
            to_table: req.to_table.clone(),
            to_field: req.to_field.clone(),
            relationship_type: req.relationship_type.clone(),
            active: true,
            join_type: req.join_type.clone(),
        };

        schema.relationships.push(new_relationship.clone());

        // 检查是否产生循环依赖
        if self.detect_circular_dependency(&schema.relationships) {
            return Err(DatasetServiceError::CircularDependency);
        }

        // 保存更新
        self.dataset_repo
            .update_schema(&ctx.tenant_id, dataset_id, &schema)
            .await?;

        debug!(dataset_id = %dataset_id, relationship_id = %rel_id, "Relationship added");

        Ok(RelationshipResponse {
            id: rel_id,
            name: req.name,
            from_table: req.from_table,
            from_field: req.from_field,
            to_table: req.to_table,
            to_field: req.to_field,
            relationship_type: req.relationship_type,
            join_type: req.join_type,
            active: true,
        })
    }

    /// 更新关系
    #[instrument(skip(self, ctx, req))]
    pub async fn update_relationship(
        &self,
        ctx: &ServiceContext,
        dataset_id: &str,
        relationship_id: &str,
        req: UpdateRelationshipRequest,
    ) -> ServiceResult<RelationshipResponse> {
        let model = self
            .dataset_repo
            .get_by_id(&ctx.tenant_id, dataset_id)
            .await?;
        let mut schema: DatasetSchemaConfig = serde_json::from_value(model.schema_config)?;

        // 查找并更新关系
        let rel = schema
            .relationships
            .iter_mut()
            .find(|r| r.id == relationship_id)
            .ok_or_else(|| DatasetServiceError::RelationshipNotFound(relationship_id.to_string()))?;

        if let Some(ref name) = req.name {
            rel.name = name.clone();
        }
        if let Some(ref rel_type) = req.relationship_type {
            rel.relationship_type = rel_type.clone();
        }
        if let Some(ref join_type) = req.join_type {
            rel.join_type = join_type.clone();
        }
        if let Some(active) = req.active {
            rel.active = active;
        }

        let updated_rel = rel.clone();

        // 保存更新
        self.dataset_repo
            .update_schema(&ctx.tenant_id, dataset_id, &schema)
            .await?;

        debug!(dataset_id = %dataset_id, relationship_id = %relationship_id, "Relationship updated");

        Ok(RelationshipResponse {
            id: updated_rel.id,
            name: updated_rel.name,
            from_table: updated_rel.from_table,
            from_field: updated_rel.from_field,
            to_table: updated_rel.to_table,
            to_field: updated_rel.to_field,
            relationship_type: updated_rel.relationship_type,
            join_type: updated_rel.join_type,
            active: updated_rel.active,
        })
    }

    /// 删除关系
    #[instrument(skip(self, ctx))]
    pub async fn remove_relationship(
        &self,
        ctx: &ServiceContext,
        dataset_id: &str,
        relationship_id: &str,
    ) -> ServiceResult<()> {
        let model = self
            .dataset_repo
            .get_by_id(&ctx.tenant_id, dataset_id)
            .await?;
        let mut schema: DatasetSchemaConfig = serde_json::from_value(model.schema_config)?;

        let pos = schema
            .relationships
            .iter()
            .position(|r| r.id == relationship_id)
            .ok_or_else(|| DatasetServiceError::RelationshipNotFound(relationship_id.to_string()))?;

        schema.relationships.remove(pos);

        // 保存更新
        self.dataset_repo
            .update_schema(&ctx.tenant_id, dataset_id, &schema)
            .await?;

        debug!(dataset_id = %dataset_id, relationship_id = %relationship_id, "Relationship removed");
        Ok(())
    }

    // ========================================================================
    // 计算字段管理
    // ========================================================================

    /// 获取计算字段列表
    #[instrument(skip(self, ctx))]
    pub async fn list_calculated_fields(
        &self,
        ctx: &ServiceContext,
        dataset_id: &str,
    ) -> ServiceResult<Vec<CalculatedFieldResponse>> {
        let model = self
            .dataset_repo
            .get_by_id(&ctx.tenant_id, dataset_id)
            .await?;
        let schema: DatasetSchemaConfig = serde_json::from_value(model.schema_config)?;

        let fields = schema
            .calculated_fields
            .iter()
            .map(|f| CalculatedFieldResponse {
                id: f.id.clone(),
                name: f.name.clone(),
                display_name: f.display_name.clone(),
                expression: f.expression.clone(),
                field_type: f.field_type.clone(),
                data_type: f.data_type.clone(),
                description: f.description.clone(),
                referenced_fields: f.referenced_fields.clone(),
            })
            .collect();

        Ok(fields)
    }

    /// 添加计算字段
    #[instrument(skip(self, ctx, req))]
    pub async fn add_calculated_field(
        &self,
        ctx: &ServiceContext,
        dataset_id: &str,
        req: AddCalculatedFieldRequest,
    ) -> ServiceResult<CalculatedFieldResponse> {
        let model = self
            .dataset_repo
            .get_by_id(&ctx.tenant_id, dataset_id)
            .await?;
        let mut schema: DatasetSchemaConfig = serde_json::from_value(model.schema_config)?;

        // 验证表达式
        let available_fields = self.get_available_field_names(&schema);
        let parser = ExpressionParser::new(available_fields);
        let parse_result = parser.parse(&req.expression);

        if !parse_result.valid {
            let error_msg = parse_result
                .error
                .map(|e| e.to_string())
                .unwrap_or_else(|| "未知表达式错误".to_string());
            return Err(DatasetServiceError::ExpressionError(error_msg));
        }

        // 创建计算字段
        let field_id = generate_id("cf");
        let new_field = CalculatedFieldConfig {
            id: field_id.clone(),
            name: req.name.clone(),
            display_name: req.display_name.clone(),
            expression: req.expression.clone(),
            field_type: req.field_type.clone(),
            data_type: req.data_type.clone(),
            format: None,
            description: req.description.clone(),
            referenced_fields: parse_result
                .referenced_fields
                .into_iter()
                .collect(),
        };

        schema.calculated_fields.push(new_field.clone());

        // 检查计算字段之间的循环依赖
        if self.detect_calculated_field_cycle(&schema.calculated_fields) {
            return Err(DatasetServiceError::CircularDependency);
        }

        // 保存更新
        self.dataset_repo
            .update_schema(&ctx.tenant_id, dataset_id, &schema)
            .await?;

        debug!(dataset_id = %dataset_id, field_id = %field_id, "Calculated field added");

        Ok(CalculatedFieldResponse {
            id: field_id,
            name: req.name,
            display_name: req.display_name,
            expression: req.expression,
            field_type: req.field_type,
            data_type: req.data_type,
            description: req.description,
            referenced_fields: new_field.referenced_fields,
        })
    }

    /// 更新计算字段
    #[instrument(skip(self, ctx, req))]
    pub async fn update_calculated_field(
        &self,
        ctx: &ServiceContext,
        dataset_id: &str,
        field_id: &str,
        req: UpdateCalculatedFieldRequest,
    ) -> ServiceResult<CalculatedFieldResponse> {
        let model = self
            .dataset_repo
            .get_by_id(&ctx.tenant_id, dataset_id)
            .await?;
        let mut schema: DatasetSchemaConfig = serde_json::from_value(model.schema_config)?;

        // 先检查计算字段是否存在
        let field_idx = schema
            .calculated_fields
            .iter()
            .position(|f| f.id == field_id)
            .ok_or_else(|| DatasetServiceError::CalculatedFieldNotFound(field_id.to_string()))?;

        // 如果更新表达式，需要重新验证（在可变借用之前完成）
        let (new_expression, new_referenced_fields) = if let Some(ref expression) = req.expression {
            let available_fields = self.get_available_field_names(&schema);
            let parser = ExpressionParser::new(available_fields);
            let parse_result = parser.parse(expression);

            if !parse_result.valid {
                let error_msg = parse_result
                    .error
                    .map(|e| e.to_string())
                    .unwrap_or_else(|| "未知表达式错误".to_string());
                return Err(DatasetServiceError::ExpressionError(error_msg));
            }

            (Some(expression.clone()), Some(parse_result.referenced_fields.into_iter().collect::<Vec<_>>()))
        } else {
            (None, None)
        };

        // 现在进行可变借用并更新
        let cf = &mut schema.calculated_fields[field_idx];

        if let Some(expression) = new_expression {
            cf.expression = expression;
        }
        if let Some(referenced_fields) = new_referenced_fields {
            cf.referenced_fields = referenced_fields;
        }
        if let Some(ref display_name) = req.display_name {
            cf.display_name = display_name.clone();
        }
        if let Some(ref field_type) = req.field_type {
            cf.field_type = field_type.clone();
        }
        if let Some(ref data_type) = req.data_type {
            cf.data_type = data_type.clone();
        }
        if req.description.is_some() {
            cf.description = req.description.clone();
        }

        let updated_cf = cf.clone();

        // 检查循环依赖
        if self.detect_calculated_field_cycle(&schema.calculated_fields) {
            return Err(DatasetServiceError::CircularDependency);
        }

        // 保存更新
        self.dataset_repo
            .update_schema(&ctx.tenant_id, dataset_id, &schema)
            .await?;

        debug!(dataset_id = %dataset_id, field_id = %field_id, "Calculated field updated");

        Ok(CalculatedFieldResponse {
            id: updated_cf.id,
            name: updated_cf.name,
            display_name: updated_cf.display_name,
            expression: updated_cf.expression,
            field_type: updated_cf.field_type,
            data_type: updated_cf.data_type,
            description: updated_cf.description,
            referenced_fields: updated_cf.referenced_fields,
        })
    }

    /// 删除计算字段
    #[instrument(skip(self, ctx))]
    pub async fn remove_calculated_field(
        &self,
        ctx: &ServiceContext,
        dataset_id: &str,
        field_id: &str,
    ) -> ServiceResult<()> {
        let model = self
            .dataset_repo
            .get_by_id(&ctx.tenant_id, dataset_id)
            .await?;
        let mut schema: DatasetSchemaConfig = serde_json::from_value(model.schema_config)?;

        // 检查是否有其他计算字段依赖此字段
        for cf in &schema.calculated_fields {
            if cf.id != field_id && cf.referenced_fields.contains(&field_id.to_string()) {
                return Err(DatasetServiceError::CannotDelete(format!(
                    "计算字段 {} 被 {} 引用",
                    field_id, cf.name
                )));
            }
        }

        let pos = schema
            .calculated_fields
            .iter()
            .position(|f| f.id == field_id)
            .ok_or_else(|| DatasetServiceError::CalculatedFieldNotFound(field_id.to_string()))?;

        schema.calculated_fields.remove(pos);

        // 保存更新
        self.dataset_repo
            .update_schema(&ctx.tenant_id, dataset_id, &schema)
            .await?;

        debug!(dataset_id = %dataset_id, field_id = %field_id, "Calculated field removed");
        Ok(())
    }

    /// 验证表达式
    #[instrument(skip(self, ctx))]
    pub async fn validate_expression(
        &self,
        ctx: &ServiceContext,
        dataset_id: &str,
        expression: &str,
    ) -> ServiceResult<ValidateExpressionResponse> {
        let model = self
            .dataset_repo
            .get_by_id(&ctx.tenant_id, dataset_id)
            .await?;
        let schema: DatasetSchemaConfig = serde_json::from_value(model.schema_config)?;

        let available_fields = self.get_available_field_names(&schema);
        let parser = ExpressionParser::new(available_fields);
        let result = parser.parse(expression);

        let error_message = result.error.as_ref().map(|e| e.to_string());
        let error_position = result.error.as_ref().and_then(|e| match e {
            crate::services::expression_parser::ExpressionError::SyntaxError {
                position,
                ..
            } => Some(*position),
            _ => None,
        });

        Ok(ValidateExpressionResponse {
            valid: result.valid,
            error_message,
            error_position,
            inferred_type: result.inferred_type.map(|t| match t {
                crate::services::expression_parser::DataType::String => DataType::String,
                crate::services::expression_parser::DataType::Number => DataType::Decimal,
                crate::services::expression_parser::DataType::Boolean => DataType::Boolean,
                crate::services::expression_parser::DataType::Date => DataType::Date,
                crate::services::expression_parser::DataType::DateTime => DataType::DateTime,
                crate::services::expression_parser::DataType::Unknown => DataType::String,
            }),
            referenced_fields: result.referenced_fields.into_iter().collect(),
        })
    }

    // ========================================================================
    // 版本管理
    // ========================================================================

    /// 发布数据集
    #[instrument(skip(self, ctx))]
    pub async fn publish_dataset(
        &self,
        ctx: &ServiceContext,
        dataset_id: &str,
        change_summary: Option<&str>,
    ) -> ServiceResult<DatasetDetailResponse> {
        // 先验证数据集
        let validation = self.validate_model(ctx, dataset_id).await?;
        if !validation.valid {
            return Err(DatasetServiceError::ValidationFailed(
                validation
                    .errors
                    .first()
                    .map(|e| e.message.clone())
                    .unwrap_or_else(|| "验证失败".to_string()),
            ));
        }

        // 发布新版本
        let summary = change_summary.unwrap_or("发布新版本");
        let new_version = self
            .dataset_repo
            .publish(&ctx.tenant_id, dataset_id, summary, &ctx.user_id)
            .await?;

        info!(dataset_id = %dataset_id, version = %new_version, "Dataset published");

        // 返回更新后的数据集
        self.get_dataset(ctx, dataset_id).await
    }

    /// 获取版本列表
    #[instrument(skip(self, ctx))]
    pub async fn list_versions(
        &self,
        ctx: &ServiceContext,
        dataset_id: &str,
    ) -> ServiceResult<Vec<VersionResponse>> {
        // 验证数据集存在
        self.dataset_repo
            .get_by_id(&ctx.tenant_id, dataset_id)
            .await?;

        let versions = self.version_repo.list_versions(dataset_id).await?;

        Ok(versions
            .iter()
            .map(|v| VersionResponse {
                version: v.version,
                created_at: v.created_at,
                created_by: v.created_by.clone(),
                change_summary: v.change_summary.clone(),
            })
            .collect())
    }

    /// 获取特定版本
    #[instrument(skip(self, ctx))]
    pub async fn get_version(
        &self,
        ctx: &ServiceContext,
        dataset_id: &str,
        version: i32,
    ) -> ServiceResult<DatasetDetailResponse> {
        let model = self
            .dataset_repo
            .get_by_id(&ctx.tenant_id, dataset_id)
            .await?;

        let version_model = self
            .version_repo
            .get_version(dataset_id, version)
            .await
            .map_err(|_| DatasetServiceError::VersionNotFound(version))?;

        // 使用版本快照构建响应
        let schema: DatasetSchemaConfig =
            serde_json::from_value(version_model.schema_snapshot)?;

        self.build_detail_response_with_schema(&model, schema).await
    }

    // ========================================================================
    // 画布状态管理
    // ========================================================================

    /// 获取画布状态
    #[instrument(skip(self, ctx))]
    pub async fn get_canvas_state(
        &self,
        ctx: &ServiceContext,
        dataset_id: &str,
    ) -> ServiceResult<Option<CanvasState>> {
        // 验证数据集存在
        self.dataset_repo
            .get_by_id(&ctx.tenant_id, dataset_id)
            .await?;

        let state = self
            .canvas_repo
            .get_canvas_state(dataset_id, &ctx.user_id)
            .await?;

        if let Some(state) = state {
            let canvas: CanvasState = serde_json::from_value(state.canvas_data)?;
            Ok(Some(canvas))
        } else {
            Ok(None)
        }
    }

    /// 保存画布状态
    #[instrument(skip(self, ctx, canvas_state))]
    pub async fn save_canvas_state(
        &self,
        ctx: &ServiceContext,
        dataset_id: &str,
        canvas_state: &CanvasState,
    ) -> ServiceResult<()> {
        // 验证数据集存在
        self.dataset_repo
            .get_by_id(&ctx.tenant_id, dataset_id)
            .await?;

        self.canvas_repo
            .save_canvas_state(dataset_id, &ctx.user_id, canvas_state)
            .await?;

        debug!(dataset_id = %dataset_id, user_id = %ctx.user_id, "Canvas state saved");
        Ok(())
    }

    // ========================================================================
    // 验证
    // ========================================================================

    /// 验证数据模型
    #[instrument(skip(self, ctx))]
    pub async fn validate_model(
        &self,
        ctx: &ServiceContext,
        dataset_id: &str,
    ) -> ServiceResult<ModelValidationResult> {
        let model = self
            .dataset_repo
            .get_by_id(&ctx.tenant_id, dataset_id)
            .await?;
        let schema: DatasetSchemaConfig = serde_json::from_value(model.schema_config)?;

        let mut errors = Vec::new();
        let mut warnings = Vec::new();

        // 检查是否有表
        if schema.tables.is_empty() {
            errors.push(ValidationError {
                code: "NO_TABLES".to_string(),
                field: "tables".to_string(),
                message: "数据集必须包含至少一个表".to_string(),
            });
        }

        // 检查每个表是否有字段
        for table in &schema.tables {
            if table.fields.is_empty() {
                warnings.push(ValidationWarning {
                    code: "NO_FIELDS".to_string(),
                    field: format!("tables.{}", table.name),
                    message: format!("表 {} 没有任何字段", table.name),
                });
            }
        }

        // 检查关系引用的表是否存在
        for rel in &schema.relationships {
            if schema.find_table(&rel.from_table).is_none() {
                errors.push(ValidationError {
                    code: "INVALID_RELATIONSHIP".to_string(),
                    field: format!("relationships.{}", rel.name),
                    message: format!("关系 {} 引用的表 {} 不存在", rel.name, rel.from_table),
                });
            }
            if schema.find_table(&rel.to_table).is_none() {
                errors.push(ValidationError {
                    code: "INVALID_RELATIONSHIP".to_string(),
                    field: format!("relationships.{}", rel.name),
                    message: format!("关系 {} 引用的表 {} 不存在", rel.name, rel.to_table),
                });
            }
        }

        // 检查计算字段表达式
        let available_fields = self.get_available_field_names(&schema);
        let parser = ExpressionParser::new(available_fields);

        for cf in &schema.calculated_fields {
            let result = parser.parse(&cf.expression);
            if !result.valid {
                errors.push(ValidationError {
                    code: "INVALID_EXPRESSION".to_string(),
                    field: format!("calculated_fields.{}", cf.name),
                    message: format!(
                        "计算字段 {} 的表达式无效: {}",
                        cf.name,
                        result
                            .error
                            .map(|e| e.to_string())
                            .unwrap_or_else(|| "未知错误".to_string())
                    ),
                });
            }
        }

        // 检查循环依赖
        if self.detect_circular_dependency(&schema.relationships) {
            errors.push(ValidationError {
                code: "CIRCULAR_DEPENDENCY".to_string(),
                field: "relationships".to_string(),
                message: "表关系中存在循环依赖".to_string(),
            });
        }

        Ok(ModelValidationResult {
            valid: errors.is_empty(),
            errors,
            warnings,
        })
    }

    // ========================================================================
    // 辅助方法
    // ========================================================================

    /// 构建详情响应
    async fn build_detail_response(
        &self,
        model: &dataset::Model,
    ) -> ServiceResult<DatasetDetailResponse> {
        let schema: DatasetSchemaConfig = serde_json::from_value(model.schema_config.clone())?;
        self.build_detail_response_with_schema(model, schema).await
    }

    /// 使用指定 schema 构建详情响应
    async fn build_detail_response_with_schema(
        &self,
        model: &dataset::Model,
        schema: DatasetSchemaConfig,
    ) -> ServiceResult<DatasetDetailResponse> {
        Ok(DatasetDetailResponse {
            id: model.id.clone(),
            name: model.name.clone(),
            description: model.description.clone(),
            datasource_id: model.datasource_id.clone(),
            datasource_name: "Unknown".to_string(), // 需要关联查询
            workspace_id: model.workspace_id.clone(),
            status: model.status.clone(),
            version: model.current_version,
            tables: schema
                .tables
                .iter()
                .map(|t| TableResponse {
                    id: t.id.clone(),
                    name: t.name.clone(),
                    source_table: t.source_table.clone(),
                    alias: t.alias.clone(),
                    fields: t
                        .fields
                        .iter()
                        .map(|f| FieldResponse {
                            id: f.id.clone(),
                            table_id: t.id.clone(),
                            name: f.name.clone(),
                            display_name: f.display_name.clone(),
                            source_column: f.source_column.clone(),
                            data_type: f.data_type.clone(),
                            field_type: f.field_type.clone(),
                            aggregation: f.aggregation.clone(),
                            format: f.format.clone(),
                            hidden: f.hidden,
                            description: f.description.clone(),
                        })
                        .collect(),
                })
                .collect(),
            relationships: schema
                .relationships
                .iter()
                .map(|r| RelationshipResponse {
                    id: r.id.clone(),
                    name: r.name.clone(),
                    from_table: r.from_table.clone(),
                    from_field: r.from_field.clone(),
                    to_table: r.to_table.clone(),
                    to_field: r.to_field.clone(),
                    relationship_type: r.relationship_type.clone(),
                    join_type: r.join_type.clone(),
                    active: r.active,
                })
                .collect(),
            calculated_fields: schema
                .calculated_fields
                .iter()
                .map(|f| CalculatedFieldResponse {
                    id: f.id.clone(),
                    name: f.name.clone(),
                    display_name: f.display_name.clone(),
                    expression: f.expression.clone(),
                    field_type: f.field_type.clone(),
                    data_type: f.data_type.clone(),
                    description: f.description.clone(),
                    referenced_fields: f.referenced_fields.clone(),
                })
                .collect(),
            hierarchies: schema
                .hierarchies
                .iter()
                .map(|h| HierarchyResponse {
                    id: h.id.clone(),
                    name: h.name.clone(),
                    levels: h
                        .levels
                        .iter()
                        .map(|l| HierarchyLevelResponse {
                            field_id: l.field_id.clone(),
                            name: l.name.clone(),
                            order: l.order,
                        })
                        .collect(),
                })
                .collect(),
            created_at: model.created_at,
            updated_at: model.updated_at,
            created_by: model.created_by.clone(),
        })
    }

    /// 获取所有可用字段名称
    fn get_available_field_names(&self, schema: &DatasetSchemaConfig) -> HashSet<String> {
        let mut fields = HashSet::new();

        for table in &schema.tables {
            for field in &table.fields {
                fields.insert(field.name.clone());
            }
        }

        for cf in &schema.calculated_fields {
            fields.insert(cf.name.clone());
        }

        fields
    }

    /// 检查字段依赖
    fn check_field_dependencies(
        &self,
        schema: &DatasetSchemaConfig,
        field_id: &str,
    ) -> ServiceResult<()> {
        // 检查关系是否引用此字段
        for rel in &schema.relationships {
            if rel.from_field == field_id || rel.to_field == field_id {
                return Err(DatasetServiceError::CannotDelete(format!(
                    "字段被关系 {} 引用",
                    rel.name
                )));
            }
        }

        // 查找字段名称
        let mut field_name = None;
        for table in &schema.tables {
            for field in &table.fields {
                if field.id == field_id {
                    field_name = Some(field.name.clone());
                    break;
                }
            }
        }

        // 检查计算字段是否引用此字段
        if let Some(name) = field_name {
            for cf in &schema.calculated_fields {
                if cf.referenced_fields.contains(&name) {
                    return Err(DatasetServiceError::CannotDelete(format!(
                        "字段被计算字段 {} 引用",
                        cf.name
                    )));
                }
            }
        }

        Ok(())
    }

    /// 检测关系循环依赖
    fn detect_circular_dependency(&self, relationships: &[RelationshipConfig]) -> bool {
        use std::collections::{HashMap, HashSet};

        let mut graph: HashMap<&str, Vec<&str>> = HashMap::new();

        for rel in relationships {
            graph
                .entry(&rel.from_table)
                .or_default()
                .push(&rel.to_table);
        }

        fn has_cycle<'a>(
            node: &'a str,
            graph: &HashMap<&'a str, Vec<&'a str>>,
            visited: &mut HashSet<&'a str>,
            rec_stack: &mut HashSet<&'a str>,
        ) -> bool {
            visited.insert(node);
            rec_stack.insert(node);

            if let Some(neighbors) = graph.get(node) {
                for &neighbor in neighbors {
                    if !visited.contains(neighbor) {
                        if has_cycle(neighbor, graph, visited, rec_stack) {
                            return true;
                        }
                    } else if rec_stack.contains(neighbor) {
                        return true;
                    }
                }
            }

            rec_stack.remove(node);
            false
        }

        let mut visited = HashSet::new();
        let mut rec_stack = HashSet::new();

        for node in graph.keys() {
            if !visited.contains(*node) {
                if has_cycle(node, &graph, &mut visited, &mut rec_stack) {
                    return true;
                }
            }
        }

        false
    }

    /// 检测计算字段之间的循环依赖
    fn detect_calculated_field_cycle(&self, calculated_fields: &[CalculatedFieldConfig]) -> bool {
        use std::collections::{HashMap, HashSet};

        // 构建依赖图
        let mut graph: HashMap<&str, Vec<&str>> = HashMap::new();
        let cf_names: HashSet<_> = calculated_fields.iter().map(|f| f.name.as_str()).collect();

        for cf in calculated_fields {
            let deps: Vec<&str> = cf
                .referenced_fields
                .iter()
                .filter(|f| cf_names.contains(f.as_str()))
                .map(|f| f.as_str())
                .collect();

            graph.insert(&cf.name, deps);
        }

        fn has_cycle<'a>(
            node: &'a str,
            graph: &HashMap<&'a str, Vec<&'a str>>,
            visited: &mut HashSet<&'a str>,
            rec_stack: &mut HashSet<&'a str>,
        ) -> bool {
            visited.insert(node);
            rec_stack.insert(node);

            if let Some(neighbors) = graph.get(node) {
                for &neighbor in neighbors {
                    if !visited.contains(neighbor) {
                        if has_cycle(neighbor, graph, visited, rec_stack) {
                            return true;
                        }
                    } else if rec_stack.contains(neighbor) {
                        return true;
                    }
                }
            }

            rec_stack.remove(node);
            false
        }

        let mut visited = HashSet::new();
        let mut rec_stack = HashSet::new();

        for node in graph.keys() {
            if !visited.contains(*node) {
                if has_cycle(node, &graph, &mut visited, &mut rec_stack) {
                    return true;
                }
            }
        }

        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_circular_dependency() {
        let service = DatasetService {
            dataset_repo: Arc::new(MockDatasetRepo),
            version_repo: Arc::new(MockVersionRepo),
            canvas_repo: Arc::new(MockCanvasRepo),
        };

        // 无循环
        let relationships = vec![
            RelationshipConfig {
                id: "r1".to_string(),
                name: "r1".to_string(),
                from_table: "orders".to_string(),
                from_field: "customer_id".to_string(),
                to_table: "customers".to_string(),
                to_field: "id".to_string(),
                relationship_type: RelationshipType::ManyToOne,
                active: true,
                join_type: JoinType::Inner,
            },
            RelationshipConfig {
                id: "r2".to_string(),
                name: "r2".to_string(),
                from_table: "order_items".to_string(),
                from_field: "order_id".to_string(),
                to_table: "orders".to_string(),
                to_field: "id".to_string(),
                relationship_type: RelationshipType::ManyToOne,
                active: true,
                join_type: JoinType::Inner,
            },
        ];
        assert!(!service.detect_circular_dependency(&relationships));

        // 有循环
        let relationships_with_cycle = vec![
            RelationshipConfig {
                id: "r1".to_string(),
                name: "r1".to_string(),
                from_table: "a".to_string(),
                from_field: "id".to_string(),
                to_table: "b".to_string(),
                to_field: "id".to_string(),
                relationship_type: RelationshipType::OneToOne,
                active: true,
                join_type: JoinType::Inner,
            },
            RelationshipConfig {
                id: "r2".to_string(),
                name: "r2".to_string(),
                from_table: "b".to_string(),
                from_field: "id".to_string(),
                to_table: "c".to_string(),
                to_field: "id".to_string(),
                relationship_type: RelationshipType::OneToOne,
                active: true,
                join_type: JoinType::Inner,
            },
            RelationshipConfig {
                id: "r3".to_string(),
                name: "r3".to_string(),
                from_table: "c".to_string(),
                from_field: "id".to_string(),
                to_table: "a".to_string(),
                to_field: "id".to_string(),
                relationship_type: RelationshipType::OneToOne,
                active: true,
                join_type: JoinType::Inner,
            },
        ];
        assert!(service.detect_circular_dependency(&relationships_with_cycle));
    }

    // Mock 实现（仅用于测试）
    struct MockDatasetRepo;
    struct MockVersionRepo;
    struct MockCanvasRepo;

    #[async_trait::async_trait]
    impl DatasetRepository for MockDatasetRepo {
        async fn create(
            &self,
            _: &str,
            _: &str,
            _: &str,
            _: Option<&str>,
            _: &str,
            _: &DatasetSchemaConfig,
            _: &str,
        ) -> crate::repositories::RepositoryResult<dataset::Model> {
            unimplemented!()
        }

        async fn find_by_id(
            &self,
            _: &str,
            _: &str,
        ) -> crate::repositories::RepositoryResult<Option<dataset::Model>> {
            unimplemented!()
        }

        async fn get_by_id(
            &self,
            _: &str,
            _: &str,
        ) -> crate::repositories::RepositoryResult<dataset::Model> {
            unimplemented!()
        }

        async fn list(
            &self,
            _: &str,
            _: Option<&str>,
            _: Option<&str>,
            _: Option<&str>,
            _: Option<&str>,
            _: u32,
            _: u32,
        ) -> crate::repositories::RepositoryResult<(Vec<dataset::Model>, u64)> {
            unimplemented!()
        }

        async fn update(
            &self,
            _: &str,
            _: &str,
            _: Option<&str>,
            _: Option<&str>,
        ) -> crate::repositories::RepositoryResult<dataset::Model> {
            unimplemented!()
        }

        async fn update_schema(
            &self,
            _: &str,
            _: &str,
            _: &DatasetSchemaConfig,
        ) -> crate::repositories::RepositoryResult<dataset::Model> {
            unimplemented!()
        }

        async fn update_status(
            &self,
            _: &str,
            _: &str,
            _: &str,
        ) -> crate::repositories::RepositoryResult<dataset::Model> {
            unimplemented!()
        }

        async fn soft_delete(&self, _: &str, _: &str) -> crate::repositories::RepositoryResult<()> {
            unimplemented!()
        }

        async fn name_exists(
            &self,
            _: &str,
            _: &str,
            _: &str,
            _: Option<&str>,
        ) -> crate::repositories::RepositoryResult<bool> {
            unimplemented!()
        }

        async fn publish(
            &self,
            _: &str,
            _: &str,
            _: &str,
            _: &str,
        ) -> crate::repositories::RepositoryResult<i32> {
            unimplemented!()
        }
    }

    #[async_trait::async_trait]
    impl VersionRepository for MockVersionRepo {
        async fn list_versions(
            &self,
            _: &str,
        ) -> crate::repositories::RepositoryResult<Vec<dataset_version::Model>> {
            unimplemented!()
        }

        async fn get_version(
            &self,
            _: &str,
            _: i32,
        ) -> crate::repositories::RepositoryResult<dataset_version::Model> {
            unimplemented!()
        }

        async fn create_version(
            &self,
            _: &str,
            _: i32,
            _: &DatasetSchemaConfig,
            _: &str,
            _: &str,
        ) -> crate::repositories::RepositoryResult<dataset_version::Model> {
            unimplemented!()
        }
    }

    #[async_trait::async_trait]
    impl CanvasStateRepository for MockCanvasRepo {
        async fn get_canvas_state(
            &self,
            _: &str,
            _: &str,
        ) -> crate::repositories::RepositoryResult<Option<canvas_state::Model>> {
            unimplemented!()
        }

        async fn save_canvas_state(
            &self,
            _: &str,
            _: &str,
            _: &CanvasState,
        ) -> crate::repositories::RepositoryResult<canvas_state::Model> {
            unimplemented!()
        }

        async fn delete_canvas_state(
            &self,
            _: &str,
            _: &str,
        ) -> crate::repositories::RepositoryResult<()> {
            unimplemented!()
        }
    }
}
