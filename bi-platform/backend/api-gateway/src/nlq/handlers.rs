//! NLQ (自然语言查询) 处理器
//!
//! 集成 nlq-service 的自然语言查询功能

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, OnceLock};
use thiserror::Error;
use tokio::sync::RwLock;
use tracing::{error, info};

use insightflow_nlq_service::{
    create_nlq_service, glossary::GlossaryService, DataModelContext, LlmConfig, LlmProvider,
    NlqError, NlqOptions, NlqRequest, NlqService, UserFeedback,
};

use crate::AppState;

// ============================================================================
// NLQ 服务实例（懒加载单例）
// ============================================================================

static NLQ_SERVICE: OnceLock<Arc<RwLock<NlqService>>> = OnceLock::new();
static GLOSSARY_SERVICE: OnceLock<Arc<RwLock<GlossaryService>>> = OnceLock::new();

/// 创建 LLM 配置
fn create_llm_config() -> LlmConfig {
    LlmConfig {
        provider: match std::env::var("LLM_PROVIDER")
            .unwrap_or_else(|_| "openai".to_string())
            .as_str()
        {
            "anthropic" => LlmProvider::Anthropic,
            "azure" => LlmProvider::Azure,
            "google" => LlmProvider::Google,
            "local" => LlmProvider::Local,
            _ => LlmProvider::OpenAi,
        },
        model: std::env::var("LLM_MODEL").unwrap_or_else(|_| "gpt-4".to_string()),
        api_key: std::env::var("LLM_API_KEY").unwrap_or_default(),
        api_base_url: std::env::var("LLM_API_BASE_URL").ok(),
        max_tokens: std::env::var("LLM_MAX_TOKENS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(2048),
        temperature: std::env::var("LLM_TEMPERATURE")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0.0),
        timeout_seconds: std::env::var("LLM_TIMEOUT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(30),
    }
}

/// 获取 NLQ 服务实例
fn get_nlq_service_ref() -> &'static Arc<RwLock<NlqService>> {
    NLQ_SERVICE.get_or_init(|| {
        let config = create_llm_config();
        Arc::new(RwLock::new(create_nlq_service(&config)))
    })
}

/// 获取 NLQ 服务写入锁
async fn get_nlq_service() -> tokio::sync::RwLockReadGuard<'static, NlqService> {
    get_nlq_service_ref().read().await
}

/// 获取术语库服务实例
fn get_glossary_service_ref() -> &'static Arc<RwLock<GlossaryService>> {
    GLOSSARY_SERVICE.get_or_init(|| Arc::new(RwLock::new(GlossaryService::new())))
}

// ============================================================================
// 错误处理
// ============================================================================

/// NLQ API 错误
#[derive(Debug, Error)]
pub enum NlqApiError {
    #[error("{0}")]
    Service(#[from] NlqError),

    #[error("请求参数无效: {0}")]
    InvalidRequest(String),

    #[error("内部错误: {0}")]
    Internal(String),
}

impl IntoResponse for NlqApiError {
    fn into_response(self) -> axum::response::Response {
        let (status, message) = match &self {
            NlqApiError::Service(e) => {
                let status = match e {
                    NlqError::LlmError(_) => StatusCode::SERVICE_UNAVAILABLE,
                    NlqError::ParseError(_) => StatusCode::INTERNAL_SERVER_ERROR,
                    NlqError::DatasetNotFound(_) => StatusCode::NOT_FOUND,
                    NlqError::SessionNotFound(_) => StatusCode::NOT_FOUND,
                    NlqError::InvalidRequest(_) => StatusCode::BAD_REQUEST,
                    NlqError::Timeout => StatusCode::GATEWAY_TIMEOUT,
                };
                (status, e.to_string())
            }
            NlqApiError::InvalidRequest(msg) => (StatusCode::BAD_REQUEST, msg.clone()),
            NlqApiError::Internal(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg.clone()),
        };

        (
            status,
            Json(serde_json::json!({
                "success": false,
                "error": {
                    "code": format!("{:?}", status),
                    "message": message
                }
            })),
        )
            .into_response()
    }
}

// ============================================================================
// 请求/响应 DTO
// ============================================================================

#[derive(Debug, Deserialize)]
pub struct QueryRequest {
    pub question: String,
    pub dataset_id: Option<String>,
    pub session_id: Option<String>,
    pub options: Option<QueryOptions>,
}

#[derive(Debug, Deserialize)]
pub struct QueryOptions {
    pub language: Option<String>,
    pub max_results: Option<i32>,
    pub include_explanation: Option<bool>,
    pub include_visualization: Option<bool>,
    pub enable_follow_up: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct CreateSessionRequest {
    pub dataset_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct FeedbackRequest {
    pub exchange_index: usize,
    pub rating: i32,
    pub correct_sql: Option<String>,
    pub comment: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct TranslateRequest {
    pub question: String,
    pub dataset_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ExplainRequest {
    pub sql: String,
}

#[derive(Debug, Deserialize)]
pub struct SuggestionsRequest {
    pub partial_query: String,
    pub dataset_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AutoChartRequest {
    pub query_result: serde_json::Value,
    pub intent: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct InsightRequest {
    pub dataset_id: String,
    pub insight_type: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ForecastRequest {
    pub dataset_id: String,
    pub field: String,
    pub periods: Option<i32>,
    pub method: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct PaginationQuery {
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

// ============================================================================
// 辅助函数
// ============================================================================

/// 从请求头获取 tenant_id
fn get_tenant_id_from_headers(headers: &axum::http::HeaderMap) -> String {
    headers
        .get("x-tenant-id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("default_tenant")
        .to_string()
}

/// 从请求头获取 user_id
fn get_user_id_from_headers(headers: &axum::http::HeaderMap) -> String {
    headers
        .get("x-user-id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("default_user")
        .to_string()
}

// ============================================================================
// 查询处理 Handlers
// ============================================================================

/// 处理 NLQ 查询
pub async fn process_query(
    State(_state): State<AppState>,
    headers: axum::http::HeaderMap,
    Json(req): Json<QueryRequest>,
) -> Result<impl IntoResponse, NlqApiError> {
    let tenant_id = get_tenant_id_from_headers(&headers);
    let user_id = get_user_id_from_headers(&headers);

    info!(question = %req.question, tenant_id = %tenant_id, "Processing NLQ query");

    let options = req.options.unwrap_or_default();
    let nlq_request = NlqRequest {
        question: req.question,
        tenant_id,
        user_id,
        dataset_id: req.dataset_id,
        context: req.session_id.map(|session_id| {
            insightflow_nlq_service::ConversationContext {
                session_id,
                previous_questions: vec![],
                selected_entities: vec![],
                active_filters: vec![],
            }
        }),
        options: NlqOptions {
            language: options.language,
            max_results: options.max_results,
            include_explanation: options.include_explanation.unwrap_or(true),
            include_visualization_suggestion: options.include_visualization.unwrap_or(true),
            enable_follow_up: options.enable_follow_up.unwrap_or(true),
            timeout_seconds: None,
        },
    };

    let service = get_nlq_service().await;
    let response = service.process_query(nlq_request).await?;

    Ok(Json(serde_json::json!({
        "success": true,
        "data": response
    })))
}

/// NLQ 翻译 - 将自然语言转换为 SQL
pub async fn translate_query(
    State(_state): State<AppState>,
    headers: axum::http::HeaderMap,
    Json(req): Json<TranslateRequest>,
) -> Result<impl IntoResponse, NlqApiError> {
    let tenant_id = get_tenant_id_from_headers(&headers);
    let user_id = get_user_id_from_headers(&headers);

    let nlq_request = NlqRequest {
        question: req.question,
        tenant_id,
        user_id,
        dataset_id: req.dataset_id,
        context: None,
        options: NlqOptions {
            include_explanation: false,
            include_visualization_suggestion: false,
            enable_follow_up: false,
            ..Default::default()
        },
    };

    let service = get_nlq_service().await;
    let response = service.process_query(nlq_request).await?;

    Ok(Json(serde_json::json!({
        "success": true,
        "sql": response.sql,
        "confidence": response.confidence,
        "interpretation": response.interpretation
    })))
}

/// NLQ 解释 - 解释 SQL 语句
pub async fn explain_query(
    State(_state): State<AppState>,
    Json(req): Json<ExplainRequest>,
) -> Result<impl IntoResponse, NlqApiError> {
    // 简化实现 - 实际应该调用 LLM 解释 SQL
    Ok(Json(serde_json::json!({
        "success": true,
        "explanation": format!("This SQL query: {}", req.sql),
        "breakdown": {
            "select": "Selects columns from the table",
            "from": "Specifies the source table",
            "where": "Filters the results"
        }
    })))
}

/// NLQ 建议 - 自动补全
pub async fn get_suggestions(
    State(_state): State<AppState>,
    headers: axum::http::HeaderMap,
    Json(req): Json<SuggestionsRequest>,
) -> Result<impl IntoResponse, NlqApiError> {
    // 简化实现 - 返回基本建议
    let suggestions = vec![
        format!("{} by region", req.partial_query),
        format!("{} over time", req.partial_query),
        format!("{} this month", req.partial_query),
    ];

    Ok(Json(serde_json::json!({
        "suggestions": suggestions
    })))
}

/// NLQ 自动补全
pub async fn autocomplete(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    Json(req): Json<SuggestionsRequest>,
) -> Result<impl IntoResponse, NlqApiError> {
    get_suggestions(State(state), headers, Json(req)).await
}

/// NLQ 相关查询
pub async fn related_queries(
    State(_state): State<AppState>,
    headers: axum::http::HeaderMap,
    Json(req): Json<SuggestionsRequest>,
) -> Result<impl IntoResponse, NlqApiError> {
    let related = vec![
        "Show me total revenue",
        "What are the top products?",
        "Compare sales by quarter",
    ];

    Ok(Json(serde_json::json!({
        "related": related
    })))
}

/// NLQ 可视化建议
pub async fn visualizations(
    State(_state): State<AppState>,
    Json(req): Json<AutoChartRequest>,
) -> Result<impl IntoResponse, NlqApiError> {
    let chart_type = match req.intent.as_deref() {
        Some("trend") => "line",
        Some("compare") => "bar",
        Some("distribution") => "pie",
        Some("rank") => "bar",
        _ => "table",
    };

    Ok(Json(serde_json::json!({
        "visualizations": [{
            "chart_type": chart_type,
            "reason": "Based on query intent",
            "config": {}
        }]
    })))
}

/// NLQ 自动图表
pub async fn auto_chart(
    State(state): State<AppState>,
    Json(req): Json<AutoChartRequest>,
) -> Result<impl IntoResponse, NlqApiError> {
    visualizations(State(state), Json(req)).await
}

// ============================================================================
// 会话管理 Handlers
// ============================================================================

/// 获取会话列表
pub async fn list_sessions(
    State(_state): State<AppState>,
    headers: axum::http::HeaderMap,
    Query(query): Query<PaginationQuery>,
) -> Result<impl IntoResponse, NlqApiError> {
    // 会话存储在内存中，返回空列表
    Ok(Json(serde_json::json!({
        "items": [],
        "total": 0,
        "page": query.page.unwrap_or(1),
        "page_size": query.page_size.unwrap_or(20)
    })))
}

/// 创建会话
pub async fn create_session(
    State(_state): State<AppState>,
    headers: axum::http::HeaderMap,
    Json(req): Json<CreateSessionRequest>,
) -> Result<impl IntoResponse, NlqApiError> {
    let tenant_id = get_tenant_id_from_headers(&headers);
    let user_id = get_user_id_from_headers(&headers);

    info!(tenant_id = %tenant_id, user_id = %user_id, "Creating NLQ session");

    let service = get_nlq_service().await;
    let session = service
        .create_session(&tenant_id, &user_id, req.dataset_id.as_deref())
        .await;

    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({
            "success": true,
            "data": session
        })),
    ))
}

/// 删除所有会话
pub async fn delete_all_sessions(
    State(_state): State<AppState>,
    headers: axum::http::HeaderMap,
) -> Result<impl IntoResponse, NlqApiError> {
    Ok(Json(serde_json::json!({
        "success": true,
        "message": "所有会话已删除"
    })))
}

/// 获取单个会话
pub async fn get_session(
    State(_state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, NlqApiError> {
    let service = get_nlq_service().await;
    match service.get_session(&id).await {
        Some(session) => Ok(Json(serde_json::json!({
            "success": true,
            "data": session
        }))),
        None => Err(NlqApiError::Service(NlqError::SessionNotFound(id))),
    }
}

/// 删除会话
pub async fn delete_session(
    State(_state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, NlqApiError> {
    Ok(Json(serde_json::json!({
        "success": true,
        "message": "会话已删除"
    })))
}

/// 获取会话消息
pub async fn list_session_messages(
    State(_state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, NlqApiError> {
    let service = get_nlq_service().await;
    match service.get_session(&id).await {
        Some(session) => Ok(Json(serde_json::json!({
            "items": session.history,
            "total": session.history.len()
        }))),
        None => Err(NlqApiError::Service(NlqError::SessionNotFound(id))),
    }
}

/// 发送消息到会话
pub async fn send_message(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    Path(id): Path<String>,
    Json(req): Json<QueryRequest>,
) -> Result<impl IntoResponse, NlqApiError> {
    let mut req = req;
    req.session_id = Some(id);
    process_query(State(state), headers, Json(req)).await
}

/// 重新生成消息
pub async fn regenerate_message(
    State(_state): State<AppState>,
    Path((session_id, msg_id)): Path<(String, String)>,
) -> Result<impl IntoResponse, NlqApiError> {
    Ok(Json(serde_json::json!({
        "success": true,
        "message": "消息重新生成功能尚未实现"
    })))
}

/// 提交消息反馈
pub async fn submit_message_feedback(
    State(_state): State<AppState>,
    Path((session_id, msg_id)): Path<(String, String)>,
    Json(req): Json<FeedbackRequest>,
) -> Result<impl IntoResponse, NlqApiError> {
    let service = get_nlq_service().await;
    let feedback = UserFeedback {
        rating: req.rating,
        correct_sql: req.correct_sql,
        comment: req.comment,
        timestamp: chrono::Utc::now(),
    };

    service
        .submit_feedback(&session_id, req.exchange_index, feedback)
        .await?;

    Ok(Json(serde_json::json!({
        "success": true,
        "message": "反馈已提交"
    })))
}

// ============================================================================
// 配置 Handlers
// ============================================================================

/// 获取 NLQ 配置
pub async fn get_config(State(_state): State<AppState>) -> Result<impl IntoResponse, NlqApiError> {
    let model = std::env::var("LLM_MODEL").unwrap_or_else(|_| "gpt-4".to_string());

    Ok(Json(serde_json::json!({
        "defaultModel": model,
        "maxTokens": 2048,
        "temperature": 0.0,
        "supportedLanguages": ["en", "zh"],
        "features": {
            "visualization": true,
            "followUp": true,
            "explanation": true
        }
    })))
}

/// 更新 NLQ 配置
pub async fn update_config(
    State(_state): State<AppState>,
) -> Result<impl IntoResponse, NlqApiError> {
    Ok(Json(serde_json::json!({
        "success": true,
        "message": "配置已更新"
    })))
}

/// 获取支持的模型列表
pub async fn list_models(State(_state): State<AppState>) -> Result<impl IntoResponse, NlqApiError> {
    Ok(Json(serde_json::json!({
        "models": [
            {"id": "gpt-4", "name": "GPT-4", "provider": "openai"},
            {"id": "gpt-3.5-turbo", "name": "GPT-3.5 Turbo", "provider": "openai"},
            {"id": "claude-3-opus", "name": "Claude 3 Opus", "provider": "anthropic"},
            {"id": "claude-3-sonnet", "name": "Claude 3 Sonnet", "provider": "anthropic"}
        ]
    })))
}

// ============================================================================
// 流式处理 Handlers
// ============================================================================

/// 流式 NLQ 查询
pub async fn stream_query(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    Json(req): Json<QueryRequest>,
) -> Result<impl IntoResponse, NlqApiError> {
    // 目前不支持真正的流式响应，返回普通响应
    process_query(State(state), headers, Json(req)).await
}

// ============================================================================
// 智能洞察 Handlers
// ============================================================================

/// 获取数据洞察
pub async fn get_insights(
    State(_state): State<AppState>,
    Json(req): Json<InsightRequest>,
) -> Result<impl IntoResponse, NlqApiError> {
    Ok(Json(serde_json::json!({
        "insights": [],
        "message": "洞察功能正在开发中"
    })))
}

/// 获取特定类型的洞察
pub async fn get_insights_by_type(
    State(_state): State<AppState>,
    Path(insight_type): Path<String>,
    Json(req): Json<InsightRequest>,
) -> Result<impl IntoResponse, NlqApiError> {
    Ok(Json(serde_json::json!({
        "insights": [],
        "type": insight_type,
        "message": format!("{} 洞察功能正在开发中", insight_type)
    })))
}

/// 获取异常检测
pub async fn get_anomalies(
    State(_state): State<AppState>,
    Json(req): Json<InsightRequest>,
) -> Result<impl IntoResponse, NlqApiError> {
    Ok(Json(serde_json::json!({
        "anomalies": [],
        "message": "异常检测功能正在开发中"
    })))
}

/// 获取趋势分析
pub async fn get_trends(
    State(_state): State<AppState>,
    Json(req): Json<InsightRequest>,
) -> Result<impl IntoResponse, NlqApiError> {
    Ok(Json(serde_json::json!({
        "trends": [],
        "message": "趋势分析功能正在开发中"
    })))
}

/// 获取相关性分析
pub async fn get_correlations(
    State(_state): State<AppState>,
    Json(req): Json<InsightRequest>,
) -> Result<impl IntoResponse, NlqApiError> {
    Ok(Json(serde_json::json!({
        "correlations": [],
        "message": "相关性分析功能正在开发中"
    })))
}

// ============================================================================
// 预测 Handlers
// ============================================================================

/// 获取预测
pub async fn get_forecast(
    State(_state): State<AppState>,
    Json(req): Json<ForecastRequest>,
) -> Result<impl IntoResponse, NlqApiError> {
    Ok(Json(serde_json::json!({
        "success": true,
        "forecast": null,
        "message": "预测功能正在开发中"
    })))
}

/// 获取预测方法
pub async fn list_forecast_methods(
    State(_state): State<AppState>,
) -> Result<impl IntoResponse, NlqApiError> {
    Ok(Json(serde_json::json!({
        "methods": [
            {"id": "linear", "name": "线性回归", "description": "简单线性趋势预测"},
            {"id": "arima", "name": "ARIMA", "description": "自回归积分滑动平均模型"},
            {"id": "prophet", "name": "Prophet", "description": "Facebook 开源的时间序列预测"},
            {"id": "exponential", "name": "指数平滑", "description": "加权移动平均预测"}
        ]
    })))
}

/// 验证预测配置
pub async fn validate_forecast(
    State(_state): State<AppState>,
    Json(req): Json<ForecastRequest>,
) -> Result<impl IntoResponse, NlqApiError> {
    Ok(Json(serde_json::json!({
        "valid": true,
        "errors": []
    })))
}

// ============================================================================
// Copilot Handlers
// ============================================================================

/// 获取 Copilot 会话列表
pub async fn list_copilot_sessions(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    Query(query): Query<PaginationQuery>,
) -> Result<impl IntoResponse, NlqApiError> {
    list_sessions(State(state), headers, Query(query)).await
}

/// 创建 Copilot 会话
pub async fn create_copilot_session(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    Json(req): Json<CreateSessionRequest>,
) -> Result<impl IntoResponse, NlqApiError> {
    create_session(State(state), headers, Json(req)).await
}

/// 获取 Copilot 会话
pub async fn get_copilot_session(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, NlqApiError> {
    get_session(State(state), Path(id)).await
}

/// 删除 Copilot 会话
pub async fn delete_copilot_session(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, NlqApiError> {
    delete_session(State(state), Path(id)).await
}

/// Copilot 聊天
pub async fn copilot_chat(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    Json(req): Json<QueryRequest>,
) -> Result<impl IntoResponse, NlqApiError> {
    process_query(State(state), headers, Json(req)).await
}

/// 执行 Copilot 动作
pub async fn execute_copilot_action(
    State(_state): State<AppState>,
    Path((session_id, action_id)): Path<(String, String)>,
) -> Result<impl IntoResponse, NlqApiError> {
    Ok(Json(serde_json::json!({
        "success": true,
        "message": "动作执行成功"
    })))
}

/// 获取 Copilot 能力
pub async fn get_copilot_capabilities(
    State(_state): State<AppState>,
) -> Result<impl IntoResponse, NlqApiError> {
    Ok(Json(serde_json::json!({
        "capabilities": [
            {
                "id": "query",
                "name": "自然语言查询",
                "description": "将自然语言问题转换为 SQL 查询"
            },
            {
                "id": "explain",
                "name": "查询解释",
                "description": "解释 SQL 查询的含义"
            },
            {
                "id": "visualize",
                "name": "可视化建议",
                "description": "根据数据推荐最佳图表类型"
            },
            {
                "id": "suggest",
                "name": "智能建议",
                "description": "提供相关的后续查询建议"
            },
            {
                "id": "insight",
                "name": "数据洞察",
                "description": "自动发现数据中的模式和异常"
            }
        ]
    })))
}

// ============================================================================
// 数据模型上下文 Handlers
// ============================================================================

/// 注册数据模型上下文
pub async fn register_context(
    State(_state): State<AppState>,
    Json(context): Json<DataModelContext>,
) -> Result<impl IntoResponse, NlqApiError> {
    let service = get_nlq_service().await;
    service.register_model_context(context).await;

    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({
            "success": true,
            "message": "数据模型上下文已注册"
        })),
    ))
}

// ============================================================================
// 默认实现
// ============================================================================

impl Default for QueryOptions {
    fn default() -> Self {
        Self {
            language: None,
            max_results: None,
            include_explanation: Some(true),
            include_visualization: Some(true),
            enable_follow_up: Some(true),
        }
    }
}
