//! ETL HTTP Handlers
//!
//! 提供 ETL 流程管理的 API 端点，调用 modeling-service 中的 ETL 服务

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use insightflow_modeling_service::services::etl::{
    ETLService, ETLServiceError, ETLServiceImpl,
    CreatePipelineRequest, UpdatePipelineRequest,
    CreateNodeRequest, UpdateNodeRequest,
    CreateEdgeRequest, ExecutionTriggerType,
};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::AppState;

/// 本地 ETL 错误包装类型
#[derive(Debug, Error)]
pub enum EtlError {
    #[error("{0}")]
    Service(#[from] ETLServiceError),
}

// ============================================================================
// 请求/响应 DTOs
// ============================================================================

#[derive(Debug, Deserialize)]
pub struct PaginationQuery {
    pub page: Option<u32>,
    #[serde(rename = "pageSize")]
    pub page_size: Option<u32>,
}

/// 创建 Pipeline 请求体
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatePipelineBody {
    pub name: String,
    pub description: Option<String>,
    pub config: Option<serde_json::Value>,
    pub target_dataset_id: Option<String>,
}

/// 更新 Pipeline 请求体
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePipelineBody {
    pub name: Option<String>,
    pub description: Option<String>,
    pub status: Option<String>,
    pub config: Option<serde_json::Value>,
    pub target_dataset_id: Option<String>,
    pub execution_strategy: Option<String>,
    pub schedule: Option<String>,
}

/// 创建节点请求体
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateNodeBody {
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

/// 更新节点请求体
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateNodeBody {
    pub name: Option<String>,
    pub description: Option<String>,
    pub position: Option<serde_json::Value>,
    pub config: Option<serde_json::Value>,
    pub sql_query: Option<String>,
    pub filter_condition: Option<String>,
    pub enabled: Option<bool>,
}

/// 创建连线请求体
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateEdgeBody {
    pub source_node_id: String,
    pub source_port: Option<String>,
    pub target_node_id: String,
    pub target_port: Option<String>,
    pub config: Option<serde_json::Value>,
}

/// 执行请求体
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExecuteBody {
    pub trigger_type: Option<String>,
}

/// Pipeline 响应
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PipelineResponse {
    pub id: String,
    pub tenant_id: String,
    pub workspace_id: Option<String>,
    pub name: String,
    pub description: Option<String>,
    pub status: String,
    pub config: Option<serde_json::Value>,
    pub target_dataset_id: Option<String>,
    pub execution_strategy: String,
    pub schedule: Option<String>,
    pub last_execution_at: Option<String>,
    pub last_execution_status: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl From<insightflow_modeling_service::entities::etl::Pipeline> for PipelineResponse {
    fn from(p: insightflow_modeling_service::entities::etl::Pipeline) -> Self {
        Self {
            id: p.id,
            tenant_id: p.tenant_id,
            workspace_id: p.workspace_id,
            name: p.name,
            description: p.description,
            status: p.status,
            config: p.config,
            target_dataset_id: p.target_dataset_id,
            execution_strategy: p.execution_strategy,
            schedule: p.schedule,
            last_execution_at: p.last_execution_at.map(|t| t.to_rfc3339()),
            last_execution_status: p.last_execution_status,
            created_at: p.created_at.to_rfc3339(),
            updated_at: p.updated_at.to_rfc3339(),
        }
    }
}

/// 分页响应
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageResponse<T> {
    pub items: Vec<T>,
    pub total: u64,
    pub page: u32,
    pub page_size: u32,
    pub total_pages: u32,
}

/// API 错误响应
#[derive(Debug, Serialize)]
pub struct ApiErrorResponse {
    pub success: bool,
    pub error: String,
}

impl IntoResponse for EtlError {
    fn into_response(self) -> axum::response::Response {
        let EtlError::Service(err) = &self;
        let (status, message) = match err {
            ETLServiceError::PipelineNotFound(_) => (StatusCode::NOT_FOUND, self.to_string()),
            ETLServiceError::NodeNotFound(_) => (StatusCode::NOT_FOUND, self.to_string()),
            ETLServiceError::EdgeNotFound(_) => (StatusCode::NOT_FOUND, self.to_string()),
            ETLServiceError::ValidationError(_) => (StatusCode::BAD_REQUEST, self.to_string()),
            ETLServiceError::ExecutionError(_) => (StatusCode::INTERNAL_SERVER_ERROR, self.to_string()),
            ETLServiceError::DatabaseError(_) => (StatusCode::INTERNAL_SERVER_ERROR, "数据库错误".to_string()),
        };

        (status, Json(ApiErrorResponse { success: false, error: message })).into_response()
    }
}

// 获取 ETL 服务实例
fn get_etl_service(state: &AppState) -> ETLServiceImpl {
    // 使用数据库连接创建 ETL 服务
    // 注意：这里每次请求都创建新实例，可以考虑缓存优化
    ETLServiceImpl::new((*state.db).clone())
}

// 默认租户 ID（TODO: 从 JWT token 获取）
fn get_default_tenant_id() -> String {
    "default_tenant".to_string()
}

// ============================================================================
// Pipeline Handlers
// ============================================================================

/// 列出 ETL 流程
pub async fn list_pipelines(
    State(state): State<AppState>,
    Query(query): Query<PaginationQuery>,
) -> Result<impl IntoResponse, EtlError> {
    let service = get_etl_service(&state);
    let tenant_id = get_default_tenant_id();

    let pipelines = service.list_pipelines(&tenant_id, None).await?;

    let page = query.page.unwrap_or(1);
    let page_size = query.page_size.unwrap_or(20);
    let total = pipelines.len() as u64;
    let total_pages = ((total as f64) / (page_size as f64)).ceil() as u32;

    // 分页
    let start = ((page - 1) * page_size) as usize;
    let items: Vec<PipelineResponse> = pipelines
        .into_iter()
        .skip(start)
        .take(page_size as usize)
        .map(PipelineResponse::from)
        .collect();

    Ok(Json(PageResponse {
        items,
        total,
        page,
        page_size,
        total_pages,
    }))
}

/// 创建 ETL 流程
pub async fn create_pipeline(
    State(state): State<AppState>,
    Json(body): Json<CreatePipelineBody>,
) -> Result<impl IntoResponse, EtlError> {
    let service = get_etl_service(&state);
    let tenant_id = get_default_tenant_id();

    let req = CreatePipelineRequest {
        name: body.name,
        description: body.description,
        config: body.config,
        target_dataset_id: body.target_dataset_id,
        created_by: "system".to_string(), // TODO: 从 JWT 获取
    };

    let pipeline = service.create_pipeline(&tenant_id, None, req).await?;
    Ok((StatusCode::CREATED, Json(PipelineResponse::from(pipeline))))
}

/// 获取单个 ETL 流程
pub async fn get_pipeline(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, EtlError> {
    let service = get_etl_service(&state);
    let pipeline = service.get_pipeline(&id).await?;
    Ok(Json(PipelineResponse::from(pipeline)))
}

/// 更新 ETL 流程
pub async fn update_pipeline(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<UpdatePipelineBody>,
) -> Result<impl IntoResponse, EtlError> {
    let service = get_etl_service(&state);

    let req = UpdatePipelineRequest {
        name: body.name,
        description: body.description,
        status: body.status,
        config: body.config,
        target_dataset_id: body.target_dataset_id,
        execution_strategy: body.execution_strategy,
        schedule: body.schedule,
        updated_by: Some("system".to_string()), // TODO: 从 JWT 获取
    };

    let pipeline = service.update_pipeline(&id, req).await?;
    Ok(Json(PipelineResponse::from(pipeline)))
}

/// 删除 ETL 流程
pub async fn delete_pipeline(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, EtlError> {
    let service = get_etl_service(&state);
    service.delete_pipeline(&id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// 复制 ETL 流程
pub async fn duplicate_pipeline(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, EtlError> {
    let service = get_etl_service(&state);
    let tenant_id = get_default_tenant_id();

    // 获取原始流程
    let original = service.get_pipeline(&id).await?;

    // 创建副本
    let req = CreatePipelineRequest {
        name: format!("{} (副本)", original.name),
        description: original.description,
        config: original.config,
        target_dataset_id: original.target_dataset_id,
        created_by: "system".to_string(),
    };

    let pipeline = service.create_pipeline(&tenant_id, None, req).await?;
    Ok((StatusCode::CREATED, Json(PipelineResponse::from(pipeline))))
}

/// 验证 ETL 流程
pub async fn validate_pipeline(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, EtlError> {
    let service = get_etl_service(&state);
    let result = service.validate_pipeline(&id).await?;
    Ok(Json(result))
}

/// 执行 ETL 流程
pub async fn execute_pipeline(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<ExecuteBody>,
) -> Result<impl IntoResponse, EtlError> {
    let service = get_etl_service(&state);

    let trigger_type = match body.trigger_type.as_deref() {
        Some("scheduled") => ExecutionTriggerType::Scheduled,
        Some("api") => ExecutionTriggerType::Api,
        _ => ExecutionTriggerType::Manual,
    };

    let execution = service.execute_pipeline(&id, trigger_type, Some("system")).await?;

    Ok(Json(serde_json::json!({
        "id": execution.id,
        "pipelineId": execution.pipeline_id,
        "status": execution.status,
        "triggerType": execution.trigger_type,
        "startedAt": execution.started_at.map(|t| t.to_rfc3339()),
        "completedAt": execution.completed_at.map(|t| t.to_rfc3339()),
        "recordsProcessed": execution.records_processed,
        "recordsSucceeded": execution.records_succeeded,
        "recordsFailed": execution.records_failed
    })))
}

/// 获取执行历史
pub async fn list_executions(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, EtlError> {
    let service = get_etl_service(&state);
    let executions = service.get_executions(&id).await?;

    let items: Vec<serde_json::Value> = executions.into_iter().map(|e| {
        serde_json::json!({
            "id": e.id,
            "pipelineId": e.pipeline_id,
            "status": e.status,
            "triggerType": e.trigger_type,
            "startedAt": e.started_at.map(|t| t.to_rfc3339()),
            "completedAt": e.completed_at.map(|t| t.to_rfc3339()),
            "durationMs": e.duration_ms,
            "recordsProcessed": e.records_processed,
            "recordsSucceeded": e.records_succeeded,
            "recordsFailed": e.records_failed,
            "errorMessage": e.error_message
        })
    }).collect();

    Ok(Json(serde_json::json!({
        "items": items,
        "total": items.len()
    })))
}

/// 获取单个执行详情
pub async fn get_execution(
    State(_state): State<AppState>,
    Path((_pipeline_id, exec_id)): Path<(String, String)>,
) -> impl IntoResponse {
    // TODO: 实现获取单个执行详情
    Json(serde_json::json!({
        "id": exec_id,
        "status": "completed"
    }))
}

/// 停止执行
pub async fn stop_execution(
    State(_state): State<AppState>,
    Path((_pipeline_id, _exec_id)): Path<(String, String)>,
) -> impl IntoResponse {
    // TODO: 实现停止执行
    Json(serde_json::json!({ "success": true }))
}

// ============================================================================
// Node Handlers
// ============================================================================

/// 添加节点
pub async fn add_node(
    State(state): State<AppState>,
    Path(pipeline_id): Path<String>,
    Json(body): Json<CreateNodeBody>,
) -> Result<impl IntoResponse, EtlError> {
    let service = get_etl_service(&state);

    let req = CreateNodeRequest {
        node_type: body.node_type,
        name: body.name,
        description: body.description,
        position: body.position,
        config: body.config,
        data_source_id: body.data_source_id,
        sql_query: body.sql_query,
        transform_type: body.transform_type,
        aggregation: body.aggregation,
        order_by: body.order_by,
        group_by: body.group_by,
        filter_condition: body.filter_condition,
        enabled: body.enabled,
    };

    let node = service.add_node(&pipeline_id, req).await?;

    Ok((StatusCode::CREATED, Json(serde_json::json!({
        "id": node.id,
        "pipelineId": node.pipeline_id,
        "nodeType": node.node_type,
        "name": node.name,
        "position": node.position,
        "config": node.config,
        "enabled": node.enabled
    }))))
}

/// 更新节点
pub async fn update_node(
    State(state): State<AppState>,
    Path((_pipeline_id, node_id)): Path<(String, String)>,
    Json(body): Json<UpdateNodeBody>,
) -> Result<impl IntoResponse, EtlError> {
    let service = get_etl_service(&state);

    let req = UpdateNodeRequest {
        name: body.name,
        description: body.description,
        position: body.position,
        config: body.config,
        sql_query: body.sql_query,
        filter_condition: body.filter_condition,
        enabled: body.enabled,
    };

    let node = service.update_node(&node_id, req).await?;

    Ok(Json(serde_json::json!({
        "id": node.id,
        "pipelineId": node.pipeline_id,
        "nodeType": node.node_type,
        "name": node.name,
        "position": node.position,
        "config": node.config,
        "enabled": node.enabled
    })))
}

/// 删除节点
pub async fn delete_node(
    State(state): State<AppState>,
    Path((_pipeline_id, node_id)): Path<(String, String)>,
) -> Result<impl IntoResponse, EtlError> {
    let service = get_etl_service(&state);
    service.delete_node(&node_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// 预览节点数据
pub async fn preview_node(
    State(_state): State<AppState>,
    Path((_pipeline_id, _node_id)): Path<(String, String)>,
) -> impl IntoResponse {
    // TODO: 实现节点数据预览
    Json(serde_json::json!({
        "columns": [],
        "rows": [],
        "total": 0
    }))
}

/// 推断节点 schema
pub async fn infer_node_schema(
    State(_state): State<AppState>,
    Path((_pipeline_id, _node_id)): Path<(String, String)>,
) -> impl IntoResponse {
    // TODO: 实现 schema 推断
    Json(serde_json::json!([]))
}

// ============================================================================
// Edge Handlers
// ============================================================================

/// 添加连线
pub async fn add_edge(
    State(state): State<AppState>,
    Path(pipeline_id): Path<String>,
    Json(body): Json<CreateEdgeBody>,
) -> Result<impl IntoResponse, EtlError> {
    let service = get_etl_service(&state);

    let req = CreateEdgeRequest {
        source_node_id: body.source_node_id,
        source_port: body.source_port,
        target_node_id: body.target_node_id,
        target_port: body.target_port,
        config: body.config,
    };

    let edge = service.add_edge(&pipeline_id, req).await?;

    Ok((StatusCode::CREATED, Json(serde_json::json!({
        "id": edge.id,
        "pipelineId": edge.pipeline_id,
        "sourceNodeId": edge.source_node_id,
        "targetNodeId": edge.target_node_id
    }))))
}

/// 删除连线
pub async fn delete_edge(
    State(state): State<AppState>,
    Path((_pipeline_id, edge_id)): Path<(String, String)>,
) -> Result<impl IntoResponse, EtlError> {
    let service = get_etl_service(&state);
    service.delete_edge(&edge_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

// ============================================================================
// Other Handlers
// ============================================================================

/// 发布流程
pub async fn publish_pipeline(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, EtlError> {
    let service = get_etl_service(&state);

    let req = UpdatePipelineRequest {
        name: None,
        description: None,
        status: Some("published".to_string()),
        config: None,
        target_dataset_id: None,
        execution_strategy: None,
        schedule: None,
        updated_by: Some("system".to_string()),
    };

    let pipeline = service.update_pipeline(&id, req).await?;
    Ok(Json(PipelineResponse::from(pipeline)))
}

/// 归档流程
pub async fn archive_pipeline(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, EtlError> {
    let service = get_etl_service(&state);

    let req = UpdatePipelineRequest {
        name: None,
        description: None,
        status: Some("archived".to_string()),
        config: None,
        target_dataset_id: None,
        execution_strategy: None,
        schedule: None,
        updated_by: Some("system".to_string()),
    };

    let pipeline = service.update_pipeline(&id, req).await?;
    Ok(Json(PipelineResponse::from(pipeline)))
}

/// 更新调度
pub async fn update_schedule(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<serde_json::Value>,
) -> Result<impl IntoResponse, EtlError> {
    let service = get_etl_service(&state);

    let schedule = body.get("schedule").and_then(|v| v.as_str()).map(String::from);
    let execution_strategy = body.get("executionStrategy").and_then(|v| v.as_str()).map(String::from);

    let req = UpdatePipelineRequest {
        name: None,
        description: None,
        status: None,
        config: None,
        target_dataset_id: None,
        execution_strategy,
        schedule,
        updated_by: Some("system".to_string()),
    };

    let pipeline = service.update_pipeline(&id, req).await?;
    Ok(Json(PipelineResponse::from(pipeline)))
}

/// 导出流程
pub async fn export_pipeline(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, EtlError> {
    let service = get_etl_service(&state);
    let pipeline = service.get_pipeline(&id).await?;

    // 返回完整的流程配置用于导出
    Ok(Json(serde_json::json!({
        "pipeline": PipelineResponse::from(pipeline),
        "exportedAt": chrono::Utc::now().to_rfc3339(),
        "version": "1.0"
    })))
}

/// 导入流程
pub async fn import_pipeline(
    State(state): State<AppState>,
    Json(body): Json<serde_json::Value>,
) -> Result<impl IntoResponse, EtlError> {
    let service = get_etl_service(&state);
    let tenant_id = get_default_tenant_id();

    let pipeline_data = body.get("pipeline").ok_or_else(|| {
        ETLServiceError::ValidationError("缺少 pipeline 数据".to_string())
    })?;

    let name = pipeline_data.get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("导入的流程")
        .to_string();

    let req = CreatePipelineRequest {
        name: format!("{} (导入)", name),
        description: pipeline_data.get("description").and_then(|v| v.as_str()).map(String::from),
        config: pipeline_data.get("config").cloned(),
        target_dataset_id: pipeline_data.get("targetDatasetId").and_then(|v| v.as_str()).map(String::from),
        created_by: "system".to_string(),
    };

    let pipeline = service.create_pipeline(&tenant_id, None, req).await?;
    Ok((StatusCode::CREATED, Json(PipelineResponse::from(pipeline))))
}
