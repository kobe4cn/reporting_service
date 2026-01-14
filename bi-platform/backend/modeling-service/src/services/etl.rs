//! ETL (Extract, Transform, Load) 服务
//!
//! 提供数据转换流程的管理和执行功能

use crate::entities::etl::{
    pipeline, node, edge, execution,
    Pipeline, PipelineActiveModel,
    Node, NodeActiveModel,
    Edge, EdgeActiveModel,
    Execution, ExecutionActiveModel,
};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sea_orm::{entity::*, query::*, ActiveModelTrait, DatabaseConnection, DbErr, EntityTrait, Set};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use thiserror::Error;
use uuid::Uuid;

// Entity 类型别名
type PipelineEntity = pipeline::Entity;
type NodeEntity = node::Entity;
type EdgeEntity = edge::Entity;
type ExecutionEntity = execution::Entity;

// ============================================================================
// 请求/响应类型
// ============================================================================

/// 创建流程请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePipelineRequest {
    pub name: String,
    pub description: Option<String>,
    pub config: Option<serde_json::Value>,
    pub target_dataset_id: Option<String>,
    pub created_by: String,
}

/// 更新流程请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdatePipelineRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub status: Option<String>,
    pub config: Option<serde_json::Value>,
    pub target_dataset_id: Option<String>,
    pub execution_strategy: Option<String>,
    pub schedule: Option<String>,
    pub updated_by: Option<String>,
}

/// 创建节点请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateNodeRequest {
    pub node_type: String,
    pub name: String,
    pub description: Option<String>,
    pub position: serde_json::Value,
    pub config: serde_json::Value,
    pub data_source_id: Option<String>,
    pub sql_query: Option<String>,
    pub transform_type: Option<String>,
    pub aggregation: Option<String>,
    pub order_by: Option<serde_json::Value>,
    pub group_by: Option<serde_json::Value>,
    pub filter_condition: Option<String>,
    pub enabled: Option<bool>,
}

/// 更新节点请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateNodeRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub position: Option<serde_json::Value>,
    pub config: Option<serde_json::Value>,
    pub sql_query: Option<String>,
    pub filter_condition: Option<String>,
    pub enabled: Option<bool>,
}

/// 创建连线请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateEdgeRequest {
    pub source_node_id: String,
    pub source_port: Option<String>,
    pub target_node_id: String,
    pub target_port: Option<String>,
    pub config: Option<serde_json::Value>,
}

/// 执行触发类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum ExecutionTriggerType {
    Manual,
    Scheduled,
    Api,
}

impl std::fmt::Display for ExecutionTriggerType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ExecutionTriggerType::Manual => write!(f, "manual"),
            ExecutionTriggerType::Scheduled => write!(f, "scheduled"),
            ExecutionTriggerType::Api => write!(f, "api"),
        }
    }
}

/// 验证结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResult {
    pub is_valid: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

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
            created_at: Set(now),
            updated_at: Set(now),
        }
        .insert(&self.db)
        .await?;

        Ok(Pipeline {
            id: pipeline.id,
            tenant_id: pipeline.tenant_id,
            workspace_id: pipeline.workspace_id,
            name: pipeline.name,
            description: pipeline.description,
            status: pipeline.status,
            config: pipeline.config,
            target_dataset_id: pipeline.target_dataset_id,
            execution_strategy: pipeline.execution_strategy,
            schedule: pipeline.schedule,
            last_execution_at: pipeline.last_execution_at,
            last_execution_status: pipeline.last_execution_status,
            last_execution_error: pipeline.last_execution_error,
            created_by: pipeline.created_by,
            updated_by: pipeline.updated_by,
            created_at: pipeline.created_at,
            updated_at: pipeline.updated_at,
        })
    }

    async fn get_pipeline(&self, id: &str) -> Result<Pipeline, ETLServiceError> {
        let pipeline = PipelineEntity::find_by_id(id)
            .one(&self.db)
            .await?
            .ok_or(ETLServiceError::PipelineNotFound(id.to_string()))?;

        Ok(Pipeline {
            id: pipeline.id,
            tenant_id: pipeline.tenant_id,
            workspace_id: pipeline.workspace_id,
            name: pipeline.name,
            description: pipeline.description,
            status: pipeline.status,
            config: pipeline.config,
            target_dataset_id: pipeline.target_dataset_id,
            execution_strategy: pipeline.execution_strategy,
            schedule: pipeline.schedule,
            last_execution_at: pipeline.last_execution_at,
            last_execution_status: pipeline.last_execution_status,
            last_execution_error: pipeline.last_execution_error,
            created_by: pipeline.created_by,
            updated_by: pipeline.updated_by,
            created_at: pipeline.created_at,
            updated_at: pipeline.updated_at,
        })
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
        active.updated_at = Set(now);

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

        Ok(Pipeline {
            id: pipeline.id,
            tenant_id: pipeline.tenant_id,
            workspace_id: pipeline.workspace_id,
            name: pipeline.name,
            description: pipeline.description,
            status: pipeline.status,
            config: pipeline.config,
            target_dataset_id: pipeline.target_dataset_id,
            execution_strategy: pipeline.execution_strategy,
            schedule: pipeline.schedule,
            last_execution_at: pipeline.last_execution_at,
            last_execution_status: pipeline.last_execution_status,
            last_execution_error: pipeline.last_execution_error,
            created_by: pipeline.created_by,
            updated_by: pipeline.updated_by,
            created_at: pipeline.created_at,
            updated_at: pipeline.updated_at,
        })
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

        Ok(pipelines)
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
            created_at: Set(now),
            updated_at: Set(now),
        }
        .insert(&self.db)
        .await?;

        Ok(Node {
            id: node.id,
            pipeline_id: node.pipeline_id,
            node_type: node.node_type,
            name: node.name,
            description: node.description,
            position: node.position,
            config: node.config,
            data_source_id: node.data_source_id,
            sql_query: node.sql_query,
            transform_type: node.transform_type,
            aggregation: node.aggregation,
            order_by: node.order_by,
            group_by: node.group_by,
            filter_condition: node.filter_condition,
            enabled: node.enabled,
            created_at: node.created_at,
            updated_at: node.updated_at,
        })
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
        active.updated_at = Set(now);

        if let Some(name) = req.name {
            active.name = Set(name);
        }
        if let Some(description) = req.description {
            active.description = Set(Some(description));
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

        Ok(Node {
            id: node.id,
            pipeline_id: node.pipeline_id,
            node_type: node.node_type,
            name: node.name,
            description: node.description,
            position: node.position,
            config: node.config,
            data_source_id: node.data_source_id,
            sql_query: node.sql_query,
            transform_type: node.transform_type,
            aggregation: node.aggregation,
            order_by: node.order_by,
            group_by: node.group_by,
            filter_condition: node.filter_condition,
            enabled: node.enabled,
            created_at: node.created_at,
            updated_at: node.updated_at,
        })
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
            created_at: Set(now),
            updated_at: Set(now),
        }
        .insert(&self.db)
        .await?;

        Ok(Edge {
            id: edge.id,
            pipeline_id: edge.pipeline_id,
            source_node_id: edge.source_node_id,
            source_port: edge.source_port,
            target_node_id: edge.target_node_id,
            target_port: edge.target_port,
            config: edge.config,
            created_at: edge.created_at,
            updated_at: edge.updated_at,
        })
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
            created_at: Set(now),
        }
        .insert(&self.db)
        .await?;

        // TODO: 实现 ETL 执行引擎逻辑
        // 1. 加载流程配置
        // 2. 按拓扑排序执行节点
        // 3. 处理数据转换
        // 4. 写入目标数据集
        // 5. 更新执行状态

        Ok(Execution {
            id: execution.id,
            pipeline_id: execution.pipeline_id,
            status: execution.status,
            trigger_type: execution.trigger_type,
            triggered_by: execution.triggered_by,
            started_at: execution.started_at,
            completed_at: execution.completed_at,
            duration_ms: execution.duration_ms,
            records_processed: execution.records_processed,
            records_succeeded: execution.records_succeeded,
            records_failed: execution.records_failed,
            error_message: execution.error_message,
            error_stack: execution.error_stack,
            execution_log: execution.execution_log,
            created_at: execution.created_at,
        })
    }

    async fn get_executions(&self, pipeline_id: &str) -> Result<Vec<Execution>, ETLServiceError> {
        let executions = ExecutionEntity::find()
            .filter(execution::Column::PipelineId.eq(pipeline_id))
            .order_by_desc(execution::Column::CreatedAt)
            .all(&self.db)
            .await?;

        Ok(executions)
    }

    async fn validate_pipeline(&self, pipeline_id: &str) -> Result<ValidationResult, ETLServiceError> {
        let pipeline = PipelineEntity::find_by_id(pipeline_id)
            .one(&self.db)
            .await?
            .ok_or(ETLServiceError::PipelineNotFound(pipeline_id.to_string()))?;

        let nodes: Vec<Node> = NodeEntity::find()
            .filter(node::Column::PipelineId.eq(pipeline_id))
            .all(&self.db)
            .await?;

        let edges: Vec<Edge> = EdgeEntity::find()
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
    fn has_cycle(nodes: &[Node], edges: &[Edge]) -> bool {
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
}
