//! ETL API handlers
//!
//! 提供 ETL 流程的 RESTful API 端点

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, post, put},
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::services::etl::{
    CreateEdgeRequest as ServiceCreateEdgeRequest, CreateNodeRequest as ServiceCreateNodeRequest,
    CreatePipelineRequest as ServiceCreatePipelineRequest, ETLService, ETLServiceError,
    ExecutionTriggerType, UpdateNodeRequest as ServiceUpdateNodeRequest,
    UpdatePipelineRequest as ServiceUpdatePipelineRequest,
};

/// 应用状态
#[derive(Clone)]
pub struct AppState {
    pub etl_service: Arc<dyn ETLService>,
}

/// 创建 ETL 路由
pub fn create_router(state: AppState) -> axum::Router {
    axum::Router::new()
        .route("/pipelines", get(list_pipelines).post(create_pipeline))
        .route(
            "/pipelines/{id}",
            get(get_pipeline)
                .put(update_pipeline)
                .delete(delete_pipeline),
        )
        .route("/pipelines/{id}/execute", post(execute_pipeline))
        .route("/pipelines/{id}/validate", post(validate_pipeline))
        .route("/pipelines/{id}/nodes", post(add_node))
        .route("/pipelines/{id}/edges", post(add_edge))
        .route("/nodes/{id}", put(update_node).delete(delete_node))
        .route("/edges/{id}", delete(delete_edge))
        .route("/pipelines/{id}/executions", get(list_executions))
        .with_state(state)
}

/// 创建流程请求
#[derive(Debug, Deserialize, Serialize)]
pub struct CreatePipelineRequest {
    pub name: String,
    pub description: Option<String>,
    pub config: Option<serde_json::Value>,
    pub target_dataset_id: Option<String>,
    pub created_by: String,
}

/// 更新流程请求
#[derive(Debug, Deserialize, Serialize)]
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
#[derive(Debug, Deserialize, Serialize)]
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
#[derive(Debug, Deserialize, Serialize)]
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
#[derive(Debug, Deserialize, Serialize)]
pub struct CreateEdgeRequest {
    pub source_node_id: String,
    pub source_port: Option<String>,
    pub target_node_id: String,
    pub target_port: Option<String>,
    pub config: Option<serde_json::Value>,
}

/// 执行流程请求
#[derive(Debug, Deserialize, Serialize)]
pub struct ExecutePipelineRequest {
    pub trigger_type: String,
    pub triggered_by: Option<String>,
}

/// API 成功响应
#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

impl<T: Serialize> ApiResponse<T> {
    fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }
}

/// API 错误响应
#[derive(Debug, Serialize)]
pub struct ApiErrorResponse {
    pub success: bool,
    pub data: Option<()>,
    pub error: Option<String>,
}

impl ApiErrorResponse {
    fn new(message: impl Into<String>) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(message.into()),
        }
    }
}

impl IntoResponse for ApiErrorResponse {
    fn into_response(self) -> axum::response::Response {
        (StatusCode::INTERNAL_SERVER_ERROR, Json(self)).into_response()
    }
}

impl IntoResponse for ETLServiceError {
    fn into_response(self) -> axum::response::Response {
        let status = match &self {
            ETLServiceError::PipelineNotFound(_) => StatusCode::NOT_FOUND,
            ETLServiceError::NodeNotFound(_) => StatusCode::NOT_FOUND,
            ETLServiceError::EdgeNotFound(_) => StatusCode::NOT_FOUND,
            ETLServiceError::ExecutionError(_) => StatusCode::INTERNAL_SERVER_ERROR,
            ETLServiceError::ValidationError(_) => StatusCode::BAD_REQUEST,
            ETLServiceError::DatabaseError(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };

        let body = ApiErrorResponse::new(self.to_string());
        (status, Json(body)).into_response()
    }
}

/// 列出 ETL 流程
pub async fn list_pipelines(
    State(state): State<AppState>,
) -> Result<impl IntoResponse, ETLServiceError> {
    let tenant_id = "default_tenant"; // TODO: 从 JWT token 获取
    let workspace_id: Option<&str> = None;

    let pipelines = state
        .etl_service
        .list_pipelines(tenant_id, workspace_id)
        .await?;
    Ok(Json(ApiResponse::success(pipelines)))
}

/// 创建 ETL 流程
pub async fn create_pipeline(
    State(state): State<AppState>,
    Json(req): Json<CreatePipelineRequest>,
) -> Result<impl IntoResponse, ETLServiceError> {
    let tenant_id = "default_tenant"; // TODO: 从 JWT token 获取
    let workspace_id: Option<&str> = None;

    let service_req = ServiceCreatePipelineRequest {
        name: req.name,
        description: req.description,
        config: req.config,
        target_dataset_id: req.target_dataset_id,
        created_by: req.created_by,
    };

    let pipeline = state
        .etl_service
        .create_pipeline(tenant_id, workspace_id, service_req)
        .await?;

    Ok(Json(ApiResponse::success(pipeline)))
}

/// 获取 ETL 流程
pub async fn get_pipeline(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ETLServiceError> {
    let pipeline = state.etl_service.get_pipeline(&id).await?;
    Ok(Json(ApiResponse::success(pipeline)))
}

/// 更新 ETL 流程
pub async fn update_pipeline(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdatePipelineRequest>,
) -> Result<impl IntoResponse, ETLServiceError> {
    let service_req = ServiceUpdatePipelineRequest {
        name: req.name,
        description: req.description,
        status: req.status,
        config: req.config,
        target_dataset_id: req.target_dataset_id,
        execution_strategy: req.execution_strategy,
        schedule: req.schedule,
        updated_by: req.updated_by,
    };

    let pipeline = state.etl_service.update_pipeline(&id, service_req).await?;
    Ok(Json(ApiResponse::success(pipeline)))
}

/// 删除 ETL 流程
pub async fn delete_pipeline(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ETLServiceError> {
    state.etl_service.delete_pipeline(&id).await?;
    Ok(Json(ApiResponse::success(())))
}

/// 执行 ETL 流程
pub async fn execute_pipeline(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<ExecutePipelineRequest>,
) -> Result<impl IntoResponse, ETLServiceError> {
    let trigger_type = match req.trigger_type.as_str() {
        "manual" => ExecutionTriggerType::Manual,
        "scheduled" => ExecutionTriggerType::Scheduled,
        "api" => ExecutionTriggerType::Api,
        _ => {
            return Err(ETLServiceError::ValidationError(
                "无效的触发类型".to_string(),
            ));
        }
    };

    let execution = state
        .etl_service
        .execute_pipeline(&id, trigger_type, req.triggered_by.as_deref())
        .await?;

    Ok(Json(ApiResponse::success(execution)))
}

/// 验证 ETL 流程
pub async fn validate_pipeline(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ETLServiceError> {
    let result = state.etl_service.validate_pipeline(&id).await?;
    Ok(Json(ApiResponse::success(result)))
}

/// 添加节点
pub async fn add_node(
    State(state): State<AppState>,
    Path(pipeline_id): Path<String>,
    Json(req): Json<CreateNodeRequest>,
) -> Result<impl IntoResponse, ETLServiceError> {
    let service_req = ServiceCreateNodeRequest {
        node_type: req.node_type,
        name: req.name,
        description: req.description,
        position: req.position,
        config: req.config,
        data_source_id: req.data_source_id,
        sql_query: req.sql_query,
        transform_type: req.transform_type,
        aggregation: req.aggregation,
        order_by: req.order_by,
        group_by: req.group_by,
        filter_condition: req.filter_condition,
        enabled: req.enabled,
    };

    let node = state
        .etl_service
        .add_node(&pipeline_id, service_req)
        .await?;
    Ok(Json(ApiResponse::success(node)))
}

/// 更新节点
pub async fn update_node(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateNodeRequest>,
) -> Result<impl IntoResponse, ETLServiceError> {
    let service_req = ServiceUpdateNodeRequest {
        name: req.name,
        description: req.description,
        position: req.position,
        config: req.config,
        sql_query: req.sql_query,
        filter_condition: req.filter_condition,
        enabled: req.enabled,
    };

    let node = state.etl_service.update_node(&id, service_req).await?;
    Ok(Json(ApiResponse::success(node)))
}

/// 删除节点
pub async fn delete_node(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ETLServiceError> {
    state.etl_service.delete_node(&id).await?;
    Ok(Json(ApiResponse::success(())))
}

/// 添加连线
pub async fn add_edge(
    State(state): State<AppState>,
    Path(pipeline_id): Path<String>,
    Json(req): Json<CreateEdgeRequest>,
) -> Result<impl IntoResponse, ETLServiceError> {
    let service_req = ServiceCreateEdgeRequest {
        source_node_id: req.source_node_id,
        source_port: req.source_port,
        target_node_id: req.target_node_id,
        target_port: req.target_port,
        config: req.config,
    };

    let edge = state
        .etl_service
        .add_edge(&pipeline_id, service_req)
        .await?;
    Ok(Json(ApiResponse::success(edge)))
}

/// 删除连线
pub async fn delete_edge(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ETLServiceError> {
    state.etl_service.delete_edge(&id).await?;
    Ok(Json(ApiResponse::success(())))
}

/// 获取执行历史
pub async fn list_executions(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ETLServiceError> {
    let executions = state.etl_service.get_executions(&id).await?;
    Ok(Json(ApiResponse::success(executions)))
}
