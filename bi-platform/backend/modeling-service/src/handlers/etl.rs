//! ETL API handlers
//!
//! 提供 ETL 流程的 RESTful API 端点

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, post, put},
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::services::etl::{ETLService, ETLServiceError};

/// 应用状态
pub struct AppState {
    pub etl_service: Arc<dyn ETLService>,
}

/// 创建 ETL 路由
pub fn create_router(state: AppState) -> axum::Router {
    axum::Router::new()
        .route("/pipelines", get(list_pipelines).post(create_pipeline))
        .route("/pipelines/:id", get(get_pipeline).put(update_pipeline).delete(delete_pipeline))
        .route("/pipelines/:id/execute", post(execute_pipeline))
        .route("/pipelines/:id/validate", post(validate_pipeline))
        .route("/pipelines/:id/nodes", post(add_node))
        .route("/pipelines/:id/edges", post(add_edge))
        .route("/nodes/:id", put(update_node).delete(delete_node))
        .route("/edges/:id", delete(delete_edge))
        .route("/pipelines/:id/executions", get(list_executions))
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

/// API 响应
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

    fn error(message: impl Into<String>) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(message.into()),
        }
    }
}

impl ETLServiceError {
    fn status_code(&self) -> StatusCode {
        match self {
            ETLServiceError::PipelineNotFound(_) => StatusCode::NOT_FOUND,
            ETLServiceError::NodeNotFound(_) => StatusCode::NOT_FOUND,
            ETLServiceError::EdgeNotFound(_) => StatusCode::NOT_FOUND,
            ETLServiceError::ExecutionError(_) => StatusCode::INTERNAL_SERVER_ERROR,
            ETLServiceError::ValidationError(_) => StatusCode::BAD_REQUEST,
            ETLServiceError::DatabaseError(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

/// 列出 ETL 流程
pub async fn list_pipelines(
    State(state): State<AppState>,
) -> impl IntoResponse {
    let tenant_id = "default_tenant"; // TODO: 从 JWT token 获取
    let workspace_id: Option<&str> = None;

    match state.etl_service.list_pipelines(tenant_id, workspace_id).await {
        Ok(pipelines) => Json(ApiResponse::success(pipelines)),
        Err(err) => Json(ApiResponse::<()>::error(err.to_string())),
    }
}

/// 创建 ETL 流程
pub async fn create_pipeline(
    State(state): State<AppState>,
    Json(req): Json<CreatePipelineRequest>,
) -> impl IntoResponse {
    let tenant_id = "default_tenant"; // TODO: 从 JWT token 获取
    let workspace_id: Option<&str> = None;

    match state
        .etl_service
        .create_pipeline(tenant_id, workspace_id, req)
        .await
    {
        Ok(pipeline) => Json(ApiResponse::success(pipeline)),
        Err(err) => Json(ApiResponse::<()>::error(err.to_string())),
    }
}

/// 获取 ETL 流程
pub async fn get_pipeline(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.etl_service.get_pipeline(&id).await {
        Ok(pipeline) => Json(ApiResponse::success(pipeline)),
        Err(err) => Json(ApiResponse::<()>::error(err.to_string())),
    }
}

/// 更新 ETL 流程
pub async fn update_pipeline(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdatePipelineRequest>,
) -> impl IntoResponse {
    match state.etl_service.update_pipeline(&id, req).await {
        Ok(pipeline) => Json(ApiResponse::success(pipeline)),
        Err(err) => Json(ApiResponse::<()>::error(err.to_string())),
    }
}

/// 删除 ETL 流程
pub async fn delete_pipeline(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.etl_service.delete_pipeline(&id).await {
        Ok(()) => Json(ApiResponse::success(())),
        Err(err) => Json(ApiResponse::<()>::error(err.to_string())),
    }
}

/// 执行 ETL 流程
pub async fn execute_pipeline(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<ExecutePipelineRequest>,
) -> impl IntoResponse {
    let trigger_type = match req.trigger_type.as_str() {
        "manual" => crate::models::ExecutionTriggerType::Manual,
        "scheduled" => crate::models::ExecutionTriggerType::Scheduled,
        "event_driven" => crate::models::ExecutionTriggerType::EventDriven,
        _ => return Json(ApiResponse::<()>::error("无效的触发类型".to_string())),
    };

    match state
        .etl_service
        .execute_pipeline(&id, trigger_type, req.triggered_by.as_deref())
        .await
    {
        Ok(execution) => Json(ApiResponse::success(execution)),
        Err(err) => Json(ApiResponse::<()>::error(err.to_string())),
    }
}

/// 验证 ETL 流程
pub async fn validate_pipeline(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.etl_service.validate_pipeline(&id).await {
        Ok(result) => Json(ApiResponse::success(result)),
        Err(err) => Json(ApiResponse::<()>::error(err.to_string())),
    }
}

/// 添加节点
pub async fn add_node(
    State(state): State<AppState>,
    Path(pipeline_id): Path<String>,
    Json(req): Json<CreateNodeRequest>,
) -> impl IntoResponse {
    match state.etl_service.add_node(&pipeline_id, req).await {
        Ok(node) => Json(ApiResponse::success(node)),
        Err(err) => Json(ApiResponse::<()>::error(err.to_string())),
    }
}

/// 更新节点
pub async fn update_node(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpdateNodeRequest>,
) -> impl IntoResponse {
    match state.etl_service.update_node(&id, req).await {
        Ok(node) => Json(ApiResponse::success(node)),
        Err(err) => Json(ApiResponse::<()>::error(err.to_string())),
    }
}

/// 删除节点
pub async fn delete_node(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.etl_service.delete_node(&id).await {
        Ok(()) => Json(ApiResponse::success(())),
        Err(err) => Json(ApiResponse::<()>::error(err.to_string())),
    }
}

/// 添加连线
pub async fn add_edge(
    State(state): State<AppState>,
    Path(pipeline_id): Path<String>,
    Json(req): Json<CreateEdgeRequest>,
) -> impl IntoResponse {
    match state.etl_service.add_edge(&pipeline_id, req).await {
        Ok(edge) => Json(ApiResponse::success(edge)),
        Err(err) => Json(ApiResponse::<()>::error(err.to_string())),
    }
}

/// 删除连线
pub async fn delete_edge(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.etl_service.delete_edge(&id).await {
        Ok(()) => Json(ApiResponse::success(())),
        Err(err) => Json(ApiResponse::<()>::error(err.to_string())),
    }
}

/// 获取执行历史
pub async fn list_executions(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match state.etl_service.get_executions(&id).await {
        Ok(executions) => Json(ApiResponse::success(executions)),
        Err(err) => Json(ApiResponse::<()>::error(err.to_string())),
    }
}

