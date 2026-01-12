//! NLQ 服务业务逻辑层
//!
//! 提供自然语言查询处理的核心业务逻辑

use crate::llm::*;
use crate::models::*;
use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::RwLock;

/// NLQ 服务错误
#[derive(Debug, Error)]
pub enum NlqError {
    #[error("LLM 错误: {0}")]
    LlmError(String),

    #[error("解析错误: {0}")]
    ParseError(String),

    #[error("数据集未找到: {0}")]
    DatasetNotFound(String),

    #[error("会话未找到: {0}")]
    SessionNotFound(String),

    #[error("无效请求: {0}")]
    InvalidRequest(String),

    #[error("超时")]
    Timeout,
}

impl From<LlmError> for NlqError {
    fn from(e: LlmError) -> Self {
        NlqError::LlmError(e.to_string())
    }
}

/// NLQ 服务
pub struct NlqService {
    llm_client: Arc<dyn LlmClient>,
    prompt_builder: PromptBuilder,
    sessions: Arc<RwLock<HashMap<String, NlqSession>>>,
    cache: Arc<RwLock<HashMap<QueryCacheKey, QueryCacheEntry>>>,
    model_contexts: Arc<RwLock<HashMap<String, DataModelContext>>>,
}

impl NlqService {
    pub fn new(llm_config: &LlmConfig) -> Self {
        Self {
            llm_client: create_llm_client_or_default(llm_config),
            prompt_builder: PromptBuilder::new(),
            sessions: Arc::new(RwLock::new(HashMap::new())),
            cache: Arc::new(RwLock::new(HashMap::new())),
            model_contexts: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// 处理 NLQ 请求
    pub async fn process_query(&self, request: NlqRequest) -> Result<NlqResponse, NlqError> {
        let start_time = std::time::Instant::now();

        // 规范化问题用于缓存
        let normalized_question = normalize_question(&request.question);
        let cache_key = QueryCacheKey {
            question_normalized: normalized_question.clone(),
            dataset_id: request.dataset_id.clone().unwrap_or_default(),
            tenant_id: request.tenant_id.clone(),
        };

        // 检查缓存
        if let Some(cached) = self.get_from_cache(&cache_key).await {
            return Ok(NlqResponse {
                metadata: NlqMetadata {
                    cache_hit: true,
                    ..cached.response.metadata
                },
                ..cached.response
            });
        }

        // 获取数据模型上下文
        let model_context = self.get_model_context(&request).await?;

        // 构建消息
        let system_prompt = self.prompt_builder.build_nlq_system_prompt(&model_context);
        let user_prompt = self
            .prompt_builder
            .build_user_prompt(&request.question, request.context.as_ref());

        // 调用 LLM
        let chat_request = ChatRequest {
            messages: vec![
                ChatMessage {
                    role: MessageRole::System,
                    content: system_prompt,
                },
                ChatMessage {
                    role: MessageRole::User,
                    content: user_prompt,
                },
            ],
            max_tokens: Some(2048),
            temperature: Some(0.0),
            stop_sequences: None,
            response_format: Some(ResponseFormat::Json),
        };

        let llm_response = self.llm_client.chat(chat_request).await?;

        // 解析 LLM 响应
        let parsed = self.parse_llm_response(&llm_response.content)?;

        // 提前计算需要借用 parsed 字段的值
        let visualization_suggestion = if request.options.include_visualization_suggestion {
            self.suggest_visualization(&parsed.interpretation).await
        } else {
            None
        };
        let follow_up_questions = if request.options.enable_follow_up {
            self.generate_follow_up_questions(&request.question, &parsed.sql)
                .await
        } else {
            vec![]
        };

        // 构建响应
        let response = NlqResponse {
            request_id: uuid::Uuid::new_v4().to_string(),
            sql: parsed.sql,
            confidence: parsed.confidence,
            interpretation: parsed.interpretation,
            explanation: if request.options.include_explanation {
                parsed.explanation
            } else {
                None
            },
            visualization_suggestion,
            follow_up_questions,
            metadata: NlqMetadata {
                processing_time_ms: start_time.elapsed().as_millis() as i64,
                llm_model: self.llm_client.model_info().model.clone(),
                tokens_used: llm_response.usage.total_tokens,
                cache_hit: false,
            },
        };

        // 缓存响应
        self.add_to_cache(cache_key, response.clone()).await;

        // 更新会话
        if let Some(ctx) = &request.context {
            self.update_session(&ctx.session_id, &request.question, &response)
                .await;
        }

        Ok(response)
    }

    /// 解析 LLM 响应
    fn parse_llm_response(&self, content: &str) -> Result<ParsedLlmResponse, NlqError> {
        let json: serde_json::Value =
            serde_json::from_str(content).map_err(|e| NlqError::ParseError(e.to_string()))?;

        let sql = json["sql"]
            .as_str()
            .ok_or_else(|| NlqError::ParseError("Missing SQL".to_string()))?
            .to_string();

        let confidence = json["confidence"].as_f64().unwrap_or(0.8);

        let intent = match json["intent"].as_str() {
            Some("retrieve") => QueryIntent::Retrieve,
            Some("aggregate") => QueryIntent::Aggregate,
            Some("trend") => QueryIntent::Trend,
            Some("compare") => QueryIntent::Compare,
            Some("rank") => QueryIntent::Rank,
            Some("distribution") => QueryIntent::Distribution,
            Some("correlation") => QueryIntent::Correlation,
            Some("anomaly") => QueryIntent::Anomaly,
            Some("forecast") => QueryIntent::Forecast,
            _ => QueryIntent::Retrieve,
        };

        let entities = json["entities"]
            .as_array()
            .map(|arr| {
                arr.iter()
                    .filter_map(|e| {
                        Some(ExtractedEntity {
                            entity_type: match e["type"].as_str()? {
                                "metric" => EntityType::Metric,
                                "dimension" => EntityType::Dimension,
                                "filter" => EntityType::Filter,
                                "time" => EntityType::TimeExpression,
                                "aggregation" => EntityType::Aggregation,
                                _ => EntityType::Metric,
                            },
                            value: e["value"].as_str()?.to_string(),
                            original_text: e["original_text"].as_str().unwrap_or("").to_string(),
                            start_position: 0,
                            end_position: 0,
                            confidence: e["confidence"].as_f64().unwrap_or(0.8),
                            mapped_column: e["mapped_column"].as_str().map(String::from),
                            mapped_table: e["mapped_table"].as_str().map(String::from),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();

        let explanation = json["explanation"].as_str().map(String::from);

        Ok(ParsedLlmResponse {
            sql,
            confidence,
            interpretation: QueryInterpretation {
                intent,
                entities,
                time_range: None,
                aggregations: vec![],
                filters: vec![],
                sort: None,
                limit: None,
            },
            explanation,
        })
    }

    /// 获取数据模型上下文
    async fn get_model_context(&self, request: &NlqRequest) -> Result<DataModelContext, NlqError> {
        let contexts = self.model_contexts.read().await;

        if let Some(dataset_id) = &request.dataset_id {
            if let Some(ctx) = contexts.get(dataset_id) {
                return Ok(ctx.clone());
            }
        }

        // 返回默认上下文
        Ok(DataModelContext {
            dataset_id: request.dataset_id.clone().unwrap_or_default(),
            tables: vec![],
            relationships: vec![],
            semantic_layer: SemanticLayer {
                metrics: vec![],
                dimensions: vec![],
                calculated_fields: vec![],
            },
        })
    }

    /// 注册数据模型上下文
    pub async fn register_model_context(&self, context: DataModelContext) {
        let mut contexts = self.model_contexts.write().await;
        contexts.insert(context.dataset_id.clone(), context);
    }

    /// 建议可视化
    async fn suggest_visualization(
        &self,
        interpretation: &QueryInterpretation,
    ) -> Option<VisualizationSuggestion> {
        let chart_type = match interpretation.intent {
            QueryIntent::Trend => ChartType::Line,
            QueryIntent::Compare => ChartType::Bar,
            QueryIntent::Distribution => ChartType::Pie,
            QueryIntent::Rank => ChartType::Bar,
            QueryIntent::Aggregate => {
                if interpretation.entities.len() == 1 {
                    ChartType::Number
                } else {
                    ChartType::Bar
                }
            }
            _ => ChartType::Table,
        };

        Some(VisualizationSuggestion {
            chart_type,
            reason: format!("Based on {} intent", format!("{:?}", interpretation.intent)),
            config: ChartConfig {
                x_axis: None,
                y_axis: None,
                series: vec![],
                color_by: None,
                size_by: None,
            },
            alternatives: vec![ChartType::Table],
        })
    }

    /// 生成后续问题
    async fn generate_follow_up_questions(&self, question: &str, _sql: &str) -> Vec<String> {
        // 简化实现，实际应该调用 LLM
        vec![
            format!("How does this compare to last period?"),
            format!("What are the top 5 items?"),
            format!("Show me the trend over time"),
        ]
    }

    /// 从缓存获取
    async fn get_from_cache(&self, key: &QueryCacheKey) -> Option<QueryCacheEntry> {
        let mut cache = self.cache.write().await;
        if let Some(entry) = cache.get_mut(key) {
            entry.hit_count += 1;
            entry.last_accessed_at = chrono::Utc::now();
            return Some(entry.clone());
        }
        None
    }

    /// 添加到缓存
    async fn add_to_cache(&self, key: QueryCacheKey, response: NlqResponse) {
        let mut cache = self.cache.write().await;
        let now = chrono::Utc::now();
        cache.insert(
            key.clone(),
            QueryCacheEntry {
                key,
                response,
                hit_count: 0,
                created_at: now,
                last_accessed_at: now,
            },
        );
    }

    /// 创建会话
    pub async fn create_session(
        &self,
        tenant_id: &str,
        user_id: &str,
        dataset_id: Option<&str>,
    ) -> NlqSession {
        let now = chrono::Utc::now();
        let session = NlqSession {
            id: uuid::Uuid::new_v4().to_string(),
            tenant_id: tenant_id.to_string(),
            user_id: user_id.to_string(),
            dataset_id: dataset_id.map(String::from),
            history: vec![],
            created_at: now,
            updated_at: now,
            expires_at: now + chrono::Duration::hours(24),
        };

        let mut sessions = self.sessions.write().await;
        sessions.insert(session.id.clone(), session.clone());
        session
    }

    /// 获取会话
    pub async fn get_session(&self, session_id: &str) -> Option<NlqSession> {
        let sessions = self.sessions.read().await;
        sessions.get(session_id).cloned()
    }

    /// 更新会话
    async fn update_session(&self, session_id: &str, question: &str, response: &NlqResponse) {
        let mut sessions = self.sessions.write().await;
        if let Some(session) = sessions.get_mut(session_id) {
            session.history.push(NlqExchange {
                question: question.to_string(),
                response: response.clone(),
                feedback: None,
                timestamp: chrono::Utc::now(),
            });
            session.updated_at = chrono::Utc::now();
        }
    }

    /// 提交反馈
    pub async fn submit_feedback(
        &self,
        session_id: &str,
        exchange_index: usize,
        feedback: UserFeedback,
    ) -> Result<(), NlqError> {
        let mut sessions = self.sessions.write().await;
        let session = sessions
            .get_mut(session_id)
            .ok_or_else(|| NlqError::SessionNotFound(session_id.to_string()))?;

        if exchange_index >= session.history.len() {
            return Err(NlqError::InvalidRequest("Invalid exchange index".to_string()));
        }

        session.history[exchange_index].feedback = Some(feedback);
        Ok(())
    }
}

/// 解析的 LLM 响应
struct ParsedLlmResponse {
    sql: String,
    confidence: f64,
    interpretation: QueryInterpretation,
    explanation: Option<String>,
}

/// 规范化问题
fn normalize_question(question: &str) -> String {
    question
        .to_lowercase()
        .trim()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// 创建 NLQ 服务
pub fn create_nlq_service(llm_config: &LlmConfig) -> NlqService {
    NlqService::new(llm_config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_question() {
        assert_eq!(
            normalize_question("  Show me   total sales  "),
            "show me total sales"
        );
    }

    #[tokio::test]
    async fn test_create_session() {
        let config = LlmConfig::default();
        let service = NlqService::new(&config);

        let session = service.create_session("tenant-1", "user-1", Some("sales")).await;
        assert!(!session.id.is_empty());
        assert_eq!(session.tenant_id, "tenant-1");

        let fetched = service.get_session(&session.id).await;
        assert!(fetched.is_some());
    }
}
