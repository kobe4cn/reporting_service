//! ETL (Extract, Transform, Load) 服务
//!
//! 提供数据转换流程的管理和执行功能

use crate::entities::etl::{Model, NodeModel, EdgeModel, ExecutionModel};
use crate::models::*;
use async_trait::async_trait;
use chrono::Utc;
use sea_orm::{entity::*, query::*, ActiveModelTrait, DatabaseConnection, DbErr, Set};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

/// ETL 服务错误
#[derive(Debug, Error)]
pub enum ETLServiceError {
    #[error("流程未找到: {0}")]
    PipelineNotFound(String),

    #[error("节点未找到: {0}")]
    NodeNotFound(String),

    #[error("连线未找到: {0}")]
    EdgeNotFound(String),

    #[error("数据库错误: {0}")]
    DatabaseError(#[from] DbErr),

    #[error("执行错误: {0}")]
    ExecutionError(String),

    #[error("验证错误: {0}")]
    ValidationError(String),
}

/// ETL 服务 trait
#[async_trait]
pub trait ETLService: Send + Sync {
    /// 创建 ETL 流程
    async fn create_pipeline(
        &self,
        tenant_id: &str,
        workspace_id: Option<&str>,
        req: CreatePipelineRequest,
    ) -> Result<Pipeline, ETLServiceError>;

    /// 获取 ETL 流程
    async fn get_pipeline(&self, id: &str) -> Result<Pipeline, ETLServiceError>;

    /// 更新 ETL 流程
    async fn update_pipeline(
        &self,
        id: &str,
        req: UpdatePipelineRequest,
    ) -> Result<Pipeline, ETLServiceError>;

    /// 删除 ETL 流程
    async fn delete_pipeline(&self, id: &str) -> Result<(), ETLServiceError>;

    /// 列出租户的 ETL 流程
    async fn list_pipelines(
        &self,
        tenant_id: &str,
        workspace_id: Option<&str>,
    ) -> Result<Vec<Pipeline>, ETLServiceError>;

    /// 添加节点
    async fn add_node(&self, pipeline_id: &str, req: CreateNodeRequest) -> Result<Node, ETLServiceError>;

    /// 更新节点
    async fn update_node(&self, id: &str, req: UpdateNodeRequest) -> Result<Node, ETLServiceError>;

    /// 删除节点
    async fn delete_node(&self, id: &str) -> Result<(), ETLServiceError>;

    /// 添加连线
    async fn add_edge(&self, pipeline_id: &str, req: CreateEdgeRequest) -> Result<Edge, ETLServiceError>;

    /// 删除连线
    async fn delete_edge(&self, id: &str) -> Result<(), ETLServiceError>;

    /// 执行流程
    async fn execute_pipeline(
        &self,
        pipeline_id: &str,
        trigger_type: ExecutionTriggerType,
        triggered_by: Option<&str>,
    ) -> Result<Execution, ETLServiceError>;

    /// 获取执行历史
    async fn get_executions(&self, pipeline_id: &str) -> Result<Vec<Execution>, ETLServiceError>;

    /// 验证流程
    async fn validate_pipeline(&self, pipeline_id: &str) -> Result<ValidationResult, ETLServiceError>;
}

/// ETL 服务实现
pub struct ETLServiceImpl {
    db: DatabaseConnection,
}

impl ETLServiceImpl {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    /// 生成 UUID
    fn generate_id() -> String {
        Uuid::new_v4().to_string()
    }
}

#[async_trait]
impl ETLService for ETLServiceImpl {
    async fn create_pipeline(
        &self,
        tenant_id: &str,
        workspace_id: Option<&str>,
        req: CreatePipelineRequest,
    ) -> Result<Pipeline, ETLServiceError> {
        let id = Self::generate_id();
        let now = Utc::now();

        let pipeline = PipelineActiveModel {
            id: Set(id.clone()),
            tenant_id: Set(tenant_id.to_string()),
            workspace_id: Set(workspace_id.map(|s| s.to_string())),
            name: Set(req.name.clone()),
            description: Set(req.description),
            status: Set("draft".to_string()),
            config: Set(req.config),
            target_dataset_id: Set(req.target_dataset_id),
            execution_strategy: Set("manual".to_string()),
            schedule: Set(None),
            last_execution_at: Set(None),
            last_execution_status: Set(None),
            last_execution_error: Set(None),
            created_by: Set(req.created_by.to_string()),
            updated_by: Set(None),
            created_at: Set(now.into()),
            updated_at: Set(now.into()),
        }
        .insert(&self.db)
        .await?;

        Ok(Pipeline {
            id: pipeline.id.clone(),
            tenant_id: pipeline.tenant_id.clone(),
            workspace_id: pipeline.workspace_id.clone(),
            name: pipeline.name.clone(),
            description: pipeline.description.clone(),
            status: pipeline.status.clone(),
            config: pipeline.config.clone(),
            target_dataset_id: pipeline.target_dataset_id.clone(),
            execution_strategy: pipeline.execution_strategy.clone(),
            schedule: pipeline.schedule.clone(),
            last_execution_at: pipeline.last_execution_at.map(|dt| dt.into()),
            last_execution_status: pipeline.last_execution_status.clone(),
            last_execution_error: pipeline.last_execution_error.clone(),
            created_by: pipeline.created_by.clone(),
            updated_by: pipeline.updated_by.clone(),
            created_at: pipeline.created_at.into(),
            updated_at: pipeline.updated_at.into(),
        })
    }

    async fn get_pipeline(&self, id: &str) -> Result<Pipeline, ETLServiceError> {
        let pipeline = PipelineEntity::find_by_id(id)
            .one(&self.db)
            .await?
            .ok_or(ETLServiceError::PipelineNotFound(id.to_string()))?;

        Ok(Self::pipeline_model_to_domain(pipeline))
    }

    async fn update_pipeline(
        &self,
        id: &str,
        req: UpdatePipelineRequest,
    ) -> Result<Pipeline, ETLServiceError> {
        let now = Utc::now();

        let pipeline = PipelineEntity::find_by_id(id)
            .one(&self.db)
            .await?
            .ok_or(ETLServiceError::PipelineNotFound(id.to_string()))?;

        let mut active: PipelineActiveModel = pipeline.into();
        active.updated_by = Set(req.updated_by.map(|s| s.to_string()));
        active.updated_at = Set(now.into());

        if let Some(name) = req.name {
            active.name = Set(name);
        }
        if let Some(description) = req.description {
            active.description = Set(Some(description));
        }
        if let Some(status) = req.status {
            active.status = Set(status);
        }
        if let Some(config) = req.config {
            active.config = Set(Some(config));
        }
        if let Some(target_dataset_id) = req.target_dataset_id {
            active.target_dataset_id = Set(Some(target_dataset_id));
        }
        if let Some(execution_strategy) = req.execution_strategy {
            active.execution_strategy = Set(execution_strategy);
        }
        if let Some(schedule) = req.schedule {
            active.schedule = Set(Some(schedule));
        }

        let pipeline = active.update(&self.db).await?;

        Ok(Self::pipeline_model_to_domain(pipeline))
    }

    async fn delete_pipeline(&self, id: &str) -> Result<(), ETLServiceError> {
        let result = PipelineEntity::delete_by_id(id).exec(&self.db).await?;

        if result.rows_affected == 0 {
            return Err(ETLServiceError::PipelineNotFound(id.to_string()));
        }

        Ok(())
    }

    async fn list_pipelines(
        &self,
        tenant_id: &str,
        workspace_id: Option<&str>,
    ) -> Result<Vec<Pipeline>, ETLServiceError> {
        let mut query = PipelineEntity::find().filter(pipeline::Column::TenantId.eq(tenant_id));

        if let Some(ws_id) = workspace_id {
            query = query.filter(pipeline::Column::WorkspaceId.eq(ws_id));
        }

        let pipelines = query.all(&self.db).await?;

        Ok(pipelines
            .into_iter()
            .map(Self::pipeline_model_to_domain)
            .collect())
    }

    async fn add_node(
        &self,
        pipeline_id: &str,
        req: CreateNodeRequest,
    ) -> Result<Node, ETLServiceError> {
        let id = Self::generate_id();
        let now = Utc::now();

        let node = NodeActiveModel {
            id: Set(id.clone()),
            pipeline_id: Set(pipeline_id.to_string()),
            node_type: Set(req.node_type.clone()),
            name: Set(req.name.clone()),
            description: Set(req.description),
            position: Set(req.position),
            config: Set(req.config),
            data_source_id: Set(req.data_source_id),
            sql_query: Set(req.sql_query),
            transform_type: Set(req.transform_type),
            aggregation: Set(req.aggregation),
            order_by: Set(req.order_by),
            group_by: Set(req.group_by),
            filter_condition: Set(req.filter_condition),
            enabled: Set(req.enabled.unwrap_or(true)),
            created_at: Set(now.into()),
            updated_at: Set(now.into()),
        }
        .insert(&self.db)
        .await?;

        Ok(Self::node_model_to_domain(node))
    }

    async fn update_node(
        &self,
        id: &str,
        req: UpdateNodeRequest,
    ) -> Result<Node, ETLServiceError> {
        let now = Utc::now();

        let node = NodeEntity::find_by_id(id)
            .one(&self.db)
            .await?
            .ok_or(ETLServiceError::NodeNotFound(id.to_string()))?;

        let mut active: NodeActiveModel = node.into();
        active.updated_at = Set(now.into());

        if let Some(name) = req.name {
            active.name = Set(name);
        }
        if let Some(description) = req.description {
            active.description = Set(description);
        }
        if let Some(position) = req.position {
            active.position = Set(position);
        }
        if let Some(config) = req.config {
            active.config = Set(config);
        }
        if let Some(sql_query) = req.sql_query {
            active.sql_query = Set(Some(sql_query));
        }
        if let Some(filter_condition) = req.filter_condition {
            active.filter_condition = Set(Some(filter_condition));
        }
        if let Some(enabled) = req.enabled {
            active.enabled = Set(enabled);
        }

        let node = active.update(&self.db).await?;

        Ok(Self::node_model_to_domain(node))
    }

    async fn delete_node(&self, id: &str) -> Result<(), ETLServiceError> {
        let result = NodeEntity::delete_by_id(id).exec(&self.db).await?;

        if result.rows_affected == 0 {
            return Err(ETLServiceError::NodeNotFound(id.to_string()));
        }

        Ok(())
    }

    async fn add_edge(
        &self,
        pipeline_id: &str,
        req: CreateEdgeRequest,
    ) -> Result<Edge, ETLServiceError> {
        let id = Self::generate_id();
        let now = Utc::now();

        let edge = EdgeActiveModel {
            id: Set(id.clone()),
            pipeline_id: Set(pipeline_id.to_string()),
            source_node_id: Set(req.source_node_id.clone()),
            source_port: Set(req.source_port),
            target_node_id: Set(req.target_node_id.clone()),
            target_port: Set(req.target_port),
            config: Set(req.config),
            created_at: Set(now.into()),
            updated_at: Set(now.into()),
        }
        .insert(&self.db)
        .await?;

        Ok(Self::edge_model_to_domain(edge))
    }

    async fn delete_edge(&self, id: &str) -> Result<(), ETLServiceError> {
        let result = EdgeEntity::delete_by_id(id).exec(&self.db).await?;

        if result.rows_affected == 0 {
            return Err(ETLServiceError::EdgeNotFound(id.to_string()));
        }

        Ok(())
    }

    async fn execute_pipeline(
        &self,
        pipeline_id: &str,
        trigger_type: ExecutionTriggerType,
        triggered_by: Option<&str>,
    ) -> Result<Execution, ETLServiceError> {
        let execution_id = Self::generate_id();
        let now = Utc::now();

        // 创建执行记录
        let execution = ExecutionActiveModel {
            id: Set(execution_id.clone()),
            pipeline_id: Set(pipeline_id.to_string()),
            status: Set("pending".to_string()),
            trigger_type: Set(trigger_type.to_string()),
            triggered_by: Set(triggered_by.map(|s| s.to_string())),
            started_at: Set(None),
            completed_at: Set(None),
            duration_ms: Set(None),
            records_processed: Set(None),
            records_succeeded: Set(None),
            records_failed: Set(None),
            error_message: Set(None),
            error_stack: Set(None),
            execution_log: Set(None),
            created_at: Set(now.into()),
        }
        .insert(&self.db)
        .await?;

        // TODO: 实现 ETL 执行引擎逻辑
        // 1. 加载流程配置
        // 2. 按拓扑排序执行节点
        // 3. 处理数据转换
        // 4. 写入目标数据集
        // 5. 更新执行状态

        Ok(Self::execution_model_to_domain(execution))
    }

    async fn get_executions(&self, pipeline_id: &str) -> Result<Vec<Execution>, ETLServiceError> {
        let executions = ExecutionEntity::find()
            .filter(execution::Column::PipelineId.eq(pipeline_id))
            .order_by_desc(execution::Column::CreatedAt)
            .all(&self.db)
            .await?;

        Ok(executions
            .into_iter()
            .map(Self::execution_model_to_domain)
            .collect())
    }

    async fn validate_pipeline(&self, pipeline_id: &str) -> Result<ValidationResult, ETLServiceError> {
        let pipeline = PipelineEntity::find_by_id(pipeline_id)
            .one(&self.db)
            .await?
            .ok_or(ETLServiceError::PipelineNotFound(pipeline_id.to_string()))?;

        let nodes = NodeEntity::find()
            .filter(node::Column::PipelineId.eq(pipeline_id))
            .all(&self.db)
            .await?;

        let edges = EdgeEntity::find()
            .filter(edge::Column::PipelineId.eq(pipeline_id))
            .all(&self.db)
            .await?;

        let mut errors = Vec::new();
        let mut warnings = Vec::new();

        // 检查节点数量
        if nodes.is_empty() {
            errors.push("流程必须包含至少一个节点".to_string());
        }

        // 检查是否存在输出节点
        let has_output = nodes.iter().any(|n| n.node_type == "output");
        if !has_output {
            errors.push("流程必须包含至少一个输出节点".to_string());
        }

        // 检查是否有孤立节点
        let node_ids: Vec<String> = nodes.iter().map(|n| n.id.clone()).collect();
        let connected_nodes: Vec<String> = edges
            .iter()
            .flat_map(|e| vec![e.source_node_id.clone(), e.target_node_id.clone()])
            .collect();

        for node in &nodes {
            if !connected_nodes.contains(&node.id) && node.node_type != "source" {
                warnings.push(format!("节点 '{}' 可能是孤立的", node.name));
            }
        }

        // 检查循环依赖
        if Self::has_cycle(&nodes, &edges) {
            errors.push("流程中存在循环依赖".to_string());
        }

        Ok(ValidationResult {
            is_valid: errors.is_empty(),
            errors,
            warnings,
        })
    }
}

impl ETLServiceImpl {
    /// 检查图中是否存在环
    fn has_cycle(nodes: &[NodeModel], edges: &[EdgeModel]) -> bool {
        use std::collections::{HashMap, HashSet};

        let mut graph: HashMap<String, Vec<String>> = HashMap::new();
        for edge in edges {
            graph
                .entry(edge.source_node_id.clone())
                .or_insert_with(Vec::new)
                .push(edge.target_node_id.clone());
        }

        let mut visited = HashSet::new();
        let mut recursion_stack = HashSet::new();

        for node in nodes {
            if !visited.contains(&node.id) {
                if Self::dfs_cycle(&node.id, &graph, &mut visited, &mut recursion_stack) {
                    return true;
                }
            }
        }

        false
    }

    /// DFS 检测环
    fn dfs_cycle(
        node_id: &str,
        graph: &HashMap<String, Vec<String>>,
        visited: &mut HashSet<String>,
        recursion_stack: &mut HashSet<String>,
    ) -> bool {
        visited.insert(node_id.to_string());
        recursion_stack.insert(node_id.to_string());

        if let Some(neighbors) = graph.get(node_id) {
            for neighbor in neighbors {
                if !visited.contains(neighbor) {
                    if Self::dfs_cycle(neighbor, graph, visited, recursion_stack) {
                        return true;
                    }
                } else if recursion_stack.contains(neighbor) {
                    return true;
                }
            }
        }

        recursion_stack.remove(node_id);
        false
    }

    fn pipeline_model_to_domain(model: Model) -> Pipeline {
        Pipeline {
            id: model.id,
            tenant_id: model.tenant_id,
            workspace_id: model.workspace_id,
            name: model.name,
            description: model.description,
            status: model.status,
            config: model.config,
            target_dataset_id: model.target_dataset_id,
            execution_strategy: model.execution_strategy,
            schedule: model.schedule,
            last_execution_at: model.last_execution_at.map(|dt| dt.into()),
            last_execution_status: model.last_execution_status,
            last_execution_error: model.last_execution_error,
            created_by: model.created_by,
            updated_by: model.updated_by,
            created_at: model.created_at.into(),
            updated_at: model.updated_at.into(),
        }
    }

    fn node_model_to_domain(model: NodeModel) -> Node {
        Node {
            id: model.id,
            pipeline_id: model.pipeline_id,
            node_type: model.node_type,
            name: model.name,
            description: model.description,
            position: model.position,
            config: model.config,
            data_source_id: model.data_source_id,
            sql_query: model.sql_query,
            transform_type: model.transform_type,
            aggregation: model.aggregation,
            order_by: model.order_by,
            group_by: model.group_by,
            filter_condition: model.filter_condition,
            enabled: model.enabled,
            created_at: model.created_at.into(),
            updated_at: model.updated_at.into(),
        }
    }

    fn edge_model_to_domain(model: EdgeModel) -> Edge {
        Edge {
            id: model.id,
            pipeline_id: model.pipeline_id,
            source_node_id: model.source_node_id,
            source_port: model.source_port,
            target_node_id: model.target_node_id,
            target_port: model.target_port,
            config: model.config,
            created_at: model.created_at.into(),
            updated_at: model.updated_at.into(),
        }
    }

    fn execution_model_to_domain(model: ExecutionModel) -> Execution {
        Execution {
            id: model.id,
            pipeline_id: model.pipeline_id,
            status: model.status,
            trigger_type: model.trigger_type,
            triggered_by: model.triggered_by,
            started_at: model.started_at.map(|dt| dt.into()),
            completed_at: model.completed_at.map(|dt| dt.into()),
            duration_ms: model.duration_ms,
            records_processed: model.records_processed,
            records_succeeded: model.records_succeeded,
            records_failed: model.records_failed,
            error_message: model.error_message,
            error_stack: model.error_stack,
            execution_log: model.execution_log,
            created_at: model.created_at.into(),
        }
    }
}
