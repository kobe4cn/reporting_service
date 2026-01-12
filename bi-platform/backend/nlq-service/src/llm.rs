//! LLM 客户端与 Prompt 工程
//!
//! 提供与大语言模型的交互接口和 Prompt 模板管理

use crate::models::*;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;

/// LLM 错误
#[derive(Debug, Error)]
pub enum LlmError {
    #[error("API 请求失败: {0}")]
    ApiError(String),

    #[error("超时: {0}")]
    Timeout(String),

    #[error("无效响应: {0}")]
    InvalidResponse(String),

    #[error("配额耗尽")]
    QuotaExceeded,

    #[error("模型不可用: {0}")]
    ModelUnavailable(String),

    #[error("Prompt 过长: {actual} > {max}")]
    PromptTooLong { actual: usize, max: usize },
}

/// LLM 客户端 trait
#[async_trait]
pub trait LlmClient: Send + Sync {
    /// 发送聊天请求
    async fn chat(&self, request: ChatRequest) -> Result<ChatResponse, LlmError>;

    /// 获取模型信息
    fn model_info(&self) -> &ModelInfo;

    /// 检查健康状态
    async fn health_check(&self) -> bool;
}

/// 聊天请求
#[derive(Debug, Clone, Serialize)]
pub struct ChatRequest {
    pub messages: Vec<ChatMessage>,
    pub max_tokens: Option<i32>,
    pub temperature: Option<f32>,
    pub stop_sequences: Option<Vec<String>>,
    pub response_format: Option<ResponseFormat>,
}

/// 聊天消息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: MessageRole,
    pub content: String,
}

/// 消息角色
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum MessageRole {
    System,
    User,
    Assistant,
}

/// 响应格式
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ResponseFormat {
    Text,
    Json,
}

/// 聊天响应
#[derive(Debug, Clone, Deserialize)]
pub struct ChatResponse {
    pub content: String,
    pub finish_reason: FinishReason,
    pub usage: TokenUsage,
}

/// 完成原因
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FinishReason {
    Stop,
    Length,
    ContentFilter,
}

/// Token 使用量
#[derive(Debug, Clone, Deserialize)]
pub struct TokenUsage {
    pub prompt_tokens: i32,
    pub completion_tokens: i32,
    pub total_tokens: i32,
}

/// 模型信息
#[derive(Debug, Clone)]
pub struct ModelInfo {
    pub provider: LlmProvider,
    pub model: String,
    pub max_context_length: usize,
    pub supports_json_mode: bool,
}

// ==================== OpenAI 客户端 ====================

/// OpenAI 客户端
pub struct OpenAiClient {
    api_key: String,
    base_url: String,
    model: String,
    http_client: reqwest::Client,
    model_info: ModelInfo,
}

impl OpenAiClient {
    pub fn new(config: &LlmConfig) -> Self {
        let base_url = config
            .api_base_url
            .clone()
            .unwrap_or_else(|| "https://api.openai.com/v1".to_string());

        let max_context = match config.model.as_str() {
            "gpt-4-turbo" | "gpt-4-turbo-preview" => 128000,
            "gpt-4" | "gpt-4-0613" => 8192,
            "gpt-4-32k" => 32768,
            "gpt-3.5-turbo" => 16385,
            _ => 8192,
        };

        Self {
            api_key: config.api_key.clone(),
            base_url,
            model: config.model.clone(),
            http_client: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(config.timeout_seconds as u64))
                .build()
                .unwrap(),
            model_info: ModelInfo {
                provider: LlmProvider::OpenAi,
                model: config.model.clone(),
                max_context_length: max_context,
                supports_json_mode: true,
            },
        }
    }
}

#[async_trait]
impl LlmClient for OpenAiClient {
    async fn chat(&self, request: ChatRequest) -> Result<ChatResponse, LlmError> {
        let messages: Vec<serde_json::Value> = request
            .messages
            .iter()
            .map(|m| {
                serde_json::json!({
                    "role": m.role,
                    "content": m.content
                })
            })
            .collect();

        let mut body = serde_json::json!({
            "model": self.model,
            "messages": messages,
        });

        if let Some(max_tokens) = request.max_tokens {
            body["max_tokens"] = serde_json::json!(max_tokens);
        }
        if let Some(temp) = request.temperature {
            body["temperature"] = serde_json::json!(temp);
        }
        if let Some(ref stops) = request.stop_sequences {
            body["stop"] = serde_json::json!(stops);
        }
        if let Some(ResponseFormat::Json) = request.response_format {
            body["response_format"] = serde_json::json!({"type": "json_object"});
        }

        let response = self
            .http_client
            .post(format!("{}/chat/completions", self.base_url))
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await
            .map_err(|e| LlmError::ApiError(e.to_string()))?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            if status.as_u16() == 429 {
                return Err(LlmError::QuotaExceeded);
            }
            return Err(LlmError::ApiError(format!("Status {}: {}", status, text)));
        }

        let result: serde_json::Value = response
            .json()
            .await
            .map_err(|e| LlmError::InvalidResponse(e.to_string()))?;

        let content = result["choices"][0]["message"]["content"]
            .as_str()
            .ok_or_else(|| LlmError::InvalidResponse("Missing content".to_string()))?
            .to_string();

        let finish_reason = match result["choices"][0]["finish_reason"].as_str() {
            Some("stop") => FinishReason::Stop,
            Some("length") => FinishReason::Length,
            _ => FinishReason::Stop,
        };

        let usage = TokenUsage {
            prompt_tokens: result["usage"]["prompt_tokens"].as_i64().unwrap_or(0) as i32,
            completion_tokens: result["usage"]["completion_tokens"].as_i64().unwrap_or(0) as i32,
            total_tokens: result["usage"]["total_tokens"].as_i64().unwrap_or(0) as i32,
        };

        Ok(ChatResponse {
            content,
            finish_reason,
            usage,
        })
    }

    fn model_info(&self) -> &ModelInfo {
        &self.model_info
    }

    async fn health_check(&self) -> bool {
        self.http_client
            .get(format!("{}/models", self.base_url))
            .header("Authorization", format!("Bearer {}", self.api_key))
            .send()
            .await
            .map(|r| r.status().is_success())
            .unwrap_or(false)
    }
}

// ==================== Anthropic 客户端 ====================

/// Anthropic Claude 客户端
pub struct AnthropicClient {
    api_key: String,
    base_url: String,
    model: String,
    http_client: reqwest::Client,
    model_info: ModelInfo,
}

impl AnthropicClient {
    pub fn new(config: &LlmConfig) -> Self {
        let base_url = config
            .api_base_url
            .clone()
            .unwrap_or_else(|| "https://api.anthropic.com/v1".to_string());

        // Claude 模型上下文长度
        let max_context = match config.model.as_str() {
            "claude-3-opus-20240229" | "claude-3-opus-latest" => 200000,
            "claude-3-5-sonnet-20241022" | "claude-3-5-sonnet-latest" => 200000,
            "claude-3-sonnet-20240229" | "claude-3-sonnet-latest" => 200000,
            "claude-3-haiku-20240307" | "claude-3-haiku-latest" => 200000,
            "claude-2.1" => 200000,
            "claude-2.0" => 100000,
            "claude-instant-1.2" => 100000,
            _ => 200000,
        };

        Self {
            api_key: config.api_key.clone(),
            base_url,
            model: config.model.clone(),
            http_client: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(config.timeout_seconds as u64))
                .build()
                .unwrap(),
            model_info: ModelInfo {
                provider: LlmProvider::Anthropic,
                model: config.model.clone(),
                max_context_length: max_context,
                supports_json_mode: false, // Anthropic 使用 tool_use 而不是 response_format
            },
        }
    }
}

#[async_trait]
impl LlmClient for AnthropicClient {
    async fn chat(&self, request: ChatRequest) -> Result<ChatResponse, LlmError> {
        // Anthropic API 使用不同的消息格式
        // system 消息需要作为单独的参数传递
        let mut system_prompt = String::new();
        let mut messages: Vec<serde_json::Value> = Vec::new();

        for msg in &request.messages {
            match msg.role {
                MessageRole::System => {
                    system_prompt = msg.content.clone();
                }
                MessageRole::User => {
                    messages.push(serde_json::json!({
                        "role": "user",
                        "content": msg.content
                    }));
                }
                MessageRole::Assistant => {
                    messages.push(serde_json::json!({
                        "role": "assistant",
                        "content": msg.content
                    }));
                }
            }
        }

        let mut body = serde_json::json!({
            "model": self.model,
            "messages": messages,
            "max_tokens": request.max_tokens.unwrap_or(4096),
        });

        if !system_prompt.is_empty() {
            body["system"] = serde_json::json!(system_prompt);
        }

        if let Some(temp) = request.temperature {
            body["temperature"] = serde_json::json!(temp);
        }

        if let Some(ref stops) = request.stop_sequences {
            body["stop_sequences"] = serde_json::json!(stops);
        }

        let response = self
            .http_client
            .post(format!("{}/messages", self.base_url))
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", "2023-06-01")
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await
            .map_err(|e| {
                if e.is_timeout() {
                    LlmError::Timeout(e.to_string())
                } else {
                    LlmError::ApiError(e.to_string())
                }
            })?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();

            if status.as_u16() == 429 {
                return Err(LlmError::QuotaExceeded);
            }
            if status.as_u16() == 529 {
                return Err(LlmError::ModelUnavailable("API overloaded".to_string()));
            }

            return Err(LlmError::ApiError(format!("Status {}: {}", status, text)));
        }

        let result: serde_json::Value = response
            .json()
            .await
            .map_err(|e| LlmError::InvalidResponse(e.to_string()))?;

        // Anthropic 返回格式: { "content": [{"type": "text", "text": "..."}], "usage": {...} }
        let content = result["content"]
            .as_array()
            .and_then(|arr| arr.first())
            .and_then(|block| block["text"].as_str())
            .ok_or_else(|| LlmError::InvalidResponse("Missing content".to_string()))?
            .to_string();

        let finish_reason = match result["stop_reason"].as_str() {
            Some("end_turn") | Some("stop_sequence") => FinishReason::Stop,
            Some("max_tokens") => FinishReason::Length,
            _ => FinishReason::Stop,
        };

        let usage = TokenUsage {
            prompt_tokens: result["usage"]["input_tokens"].as_i64().unwrap_or(0) as i32,
            completion_tokens: result["usage"]["output_tokens"].as_i64().unwrap_or(0) as i32,
            total_tokens: (result["usage"]["input_tokens"].as_i64().unwrap_or(0)
                + result["usage"]["output_tokens"].as_i64().unwrap_or(0)) as i32,
        };

        Ok(ChatResponse {
            content,
            finish_reason,
            usage,
        })
    }

    fn model_info(&self) -> &ModelInfo {
        &self.model_info
    }

    async fn health_check(&self) -> bool {
        // Anthropic 没有专门的健康检查端点，发送一个简单请求测试
        let test_request = ChatRequest {
            messages: vec![ChatMessage {
                role: MessageRole::User,
                content: "Hi".to_string(),
            }],
            max_tokens: Some(10),
            temperature: Some(0.0),
            stop_sequences: None,
            response_format: None,
        };

        self.chat(test_request).await.is_ok()
    }
}

// ==================== Azure OpenAI 客户端 ====================

/// Azure OpenAI 客户端
pub struct AzureOpenAiClient {
    api_key: String,
    endpoint: String,
    deployment_name: String,
    api_version: String,
    http_client: reqwest::Client,
    model_info: ModelInfo,
}

impl AzureOpenAiClient {
    pub fn new(config: &LlmConfig) -> Result<Self, LlmError> {
        let endpoint = config
            .api_base_url
            .clone()
            .ok_or_else(|| LlmError::ApiError("Azure endpoint required".to_string()))?;

        // Azure 配置通过 model 字段传递 deployment name
        let deployment_name = config.model.clone();

        Ok(Self {
            api_key: config.api_key.clone(),
            endpoint,
            deployment_name,
            api_version: "2024-02-15-preview".to_string(),
            http_client: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(config.timeout_seconds as u64))
                .build()
                .unwrap(),
            model_info: ModelInfo {
                provider: LlmProvider::Azure,
                model: config.model.clone(),
                max_context_length: 128000, // GPT-4 Turbo on Azure
                supports_json_mode: true,
            },
        })
    }
}

#[async_trait]
impl LlmClient for AzureOpenAiClient {
    async fn chat(&self, request: ChatRequest) -> Result<ChatResponse, LlmError> {
        let messages: Vec<serde_json::Value> = request
            .messages
            .iter()
            .map(|m| {
                serde_json::json!({
                    "role": m.role,
                    "content": m.content
                })
            })
            .collect();

        let mut body = serde_json::json!({
            "messages": messages,
        });

        if let Some(max_tokens) = request.max_tokens {
            body["max_tokens"] = serde_json::json!(max_tokens);
        }
        if let Some(temp) = request.temperature {
            body["temperature"] = serde_json::json!(temp);
        }
        if let Some(ref stops) = request.stop_sequences {
            body["stop"] = serde_json::json!(stops);
        }
        if let Some(ResponseFormat::Json) = request.response_format {
            body["response_format"] = serde_json::json!({"type": "json_object"});
        }

        let url = format!(
            "{}/openai/deployments/{}/chat/completions?api-version={}",
            self.endpoint, self.deployment_name, self.api_version
        );

        let response = self
            .http_client
            .post(&url)
            .header("api-key", &self.api_key)
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await
            .map_err(|e| LlmError::ApiError(e.to_string()))?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            if status.as_u16() == 429 {
                return Err(LlmError::QuotaExceeded);
            }
            return Err(LlmError::ApiError(format!("Status {}: {}", status, text)));
        }

        let result: serde_json::Value = response
            .json()
            .await
            .map_err(|e| LlmError::InvalidResponse(e.to_string()))?;

        let content = result["choices"][0]["message"]["content"]
            .as_str()
            .ok_or_else(|| LlmError::InvalidResponse("Missing content".to_string()))?
            .to_string();

        let finish_reason = match result["choices"][0]["finish_reason"].as_str() {
            Some("stop") => FinishReason::Stop,
            Some("length") => FinishReason::Length,
            Some("content_filter") => FinishReason::ContentFilter,
            _ => FinishReason::Stop,
        };

        let usage = TokenUsage {
            prompt_tokens: result["usage"]["prompt_tokens"].as_i64().unwrap_or(0) as i32,
            completion_tokens: result["usage"]["completion_tokens"].as_i64().unwrap_or(0) as i32,
            total_tokens: result["usage"]["total_tokens"].as_i64().unwrap_or(0) as i32,
        };

        Ok(ChatResponse {
            content,
            finish_reason,
            usage,
        })
    }

    fn model_info(&self) -> &ModelInfo {
        &self.model_info
    }

    async fn health_check(&self) -> bool {
        // 检查 Azure 端点是否可访问
        self.http_client
            .get(&self.endpoint)
            .send()
            .await
            .map(|_| true)
            .unwrap_or(false)
    }
}

// ==================== Prompt 模板 ====================

/// Prompt 构建器
pub struct PromptBuilder {
    templates: HashMap<String, String>,
}

impl PromptBuilder {
    pub fn new() -> Self {
        let mut templates = HashMap::new();

        templates.insert(
            "nlq_system".to_string(),
            r#"You are an expert data analyst and SQL developer. Your task is to convert natural language questions into SQL queries.

## Guidelines:
1. Generate valid, optimized SQL based on the provided schema
2. Use proper JOINs when multiple tables are needed
3. Apply appropriate aggregations (SUM, AVG, COUNT, etc.) based on the question
4. Include proper GROUP BY clauses for aggregations
5. Add ORDER BY for ranking questions
6. Use date functions for time-based questions
7. Always return a valid JSON response

## Response Format:
{
  "sql": "SELECT ...",
  "confidence": 0.0-1.0,
  "intent": "retrieve|aggregate|trend|compare|rank|distribution",
  "entities": [...],
  "explanation": "..."
}

## Schema:
{{schema}}

## Important:
- Only use tables and columns that exist in the schema
- Handle NULL values appropriately
- Use aliases for clarity
- Limit results to 1000 rows unless specified"#.to_string(),
        );

        templates.insert(
            "intent_classification".to_string(),
            r#"Classify the following question into one of these intents:
- retrieve: Simple data retrieval
- aggregate: Aggregation with SUM, AVG, COUNT, etc.
- trend: Time-series analysis
- compare: Comparison between groups
- rank: Top N / Bottom N
- distribution: Statistical distribution

Question: {{question}}

Respond with only the intent name."#.to_string(),
        );

        templates.insert(
            "entity_extraction".to_string(),
            r#"Extract entities from the following question. Identify:
- Metrics (numerical measures to calculate)
- Dimensions (categories to group by)
- Filters (conditions to apply)
- Time expressions (date ranges, periods)
- Aggregations (sum, average, count, etc.)

Question: {{question}}

Schema context:
{{schema}}

Respond in JSON format:
{
  "entities": [
    {"type": "metric|dimension|filter|time|aggregation", "value": "...", "mapped_column": "...", "confidence": 0.0-1.0}
  ]
}"#.to_string(),
        );

        templates.insert(
            "visualization_suggestion".to_string(),
            r#"Based on the query and results, suggest the best visualization:

Query Intent: {{intent}}
Columns: {{columns}}
Row Count: {{row_count}}
Has Time Dimension: {{has_time}}
Has Numeric Columns: {{has_numeric}}
Group Count: {{group_count}}

Available chart types: line, bar, pie, area, scatter, table, number, gauge, map, funnel, heatmap, treemap

Respond in JSON:
{
  "chart_type": "...",
  "reason": "...",
  "config": {"x_axis": "...", "y_axis": "...", "series": [...]},
  "alternatives": ["..."]
}"#.to_string(),
        );

        Self { templates }
    }

    pub fn get_template(&self, name: &str) -> Option<&str> {
        self.templates.get(name).map(|s| s.as_str())
    }

    pub fn render(&self, name: &str, vars: &HashMap<String, String>) -> Option<String> {
        let template = self.templates.get(name)?;
        let mut result = template.clone();

        for (key, value) in vars {
            result = result.replace(&format!("{{{{{}}}}}", key), value);
        }

        Some(result)
    }

    pub fn build_nlq_system_prompt(&self, schema: &DataModelContext) -> String {
        let schema_json = serde_json::to_string_pretty(schema).unwrap_or_default();
        let mut vars = HashMap::new();
        vars.insert("schema".to_string(), schema_json);
        self.render("nlq_system", &vars).unwrap_or_default()
    }

    pub fn build_user_prompt(
        &self,
        question: &str,
        context: Option<&ConversationContext>,
    ) -> String {
        let mut prompt = question.to_string();

        if let Some(ctx) = context {
            if !ctx.previous_questions.is_empty() {
                prompt.push_str("\n\nPrevious questions in this conversation:\n");
                for pq in ctx.previous_questions.iter().take(3) {
                    prompt.push_str(&format!("- {}\n", pq.question));
                }
            }

            if !ctx.active_filters.is_empty() {
                prompt.push_str("\n\nActive filters:\n");
                for filter in &ctx.active_filters {
                    prompt.push_str(&format!(
                        "- {} {} {}\n",
                        filter.field, filter.operator, filter.value
                    ));
                }
            }
        }

        prompt
    }
}

impl Default for PromptBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// 创建 LLM 客户端
///
/// 根据配置中指定的提供商创建相应的 LLM 客户端实例。
pub fn create_llm_client(config: &LlmConfig) -> Result<Arc<dyn LlmClient>, LlmError> {
    match config.provider {
        LlmProvider::OpenAi => Ok(Arc::new(OpenAiClient::new(config))),
        LlmProvider::Anthropic => Ok(Arc::new(AnthropicClient::new(config))),
        LlmProvider::Azure => {
            let client = AzureOpenAiClient::new(config)?;
            Ok(Arc::new(client))
        }
        LlmProvider::Google => {
            // TODO: 实现 Google Gemini 客户端
            Err(LlmError::ModelUnavailable("Google provider not yet implemented".to_string()))
        }
        LlmProvider::Local => {
            // 本地模型通常使用 OpenAI 兼容接口
            Ok(Arc::new(OpenAiClient::new(config)))
        }
        LlmProvider::Custom => {
            // 自定义提供商假设使用 OpenAI 兼容接口
            Ok(Arc::new(OpenAiClient::new(config)))
        }
    }
}

/// 创建 LLM 客户端（便捷方法，失败时返回默认 OpenAI 客户端）
pub fn create_llm_client_or_default(config: &LlmConfig) -> Arc<dyn LlmClient> {
    create_llm_client(config).unwrap_or_else(|_| Arc::new(OpenAiClient::new(config)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_prompt_builder() {
        let builder = PromptBuilder::new();

        let mut vars = HashMap::new();
        vars.insert("question".to_string(), "Show me total sales".to_string());

        let prompt = builder.render("intent_classification", &vars);
        assert!(prompt.is_some());
        assert!(prompt.unwrap().contains("Show me total sales"));
    }

    #[test]
    fn test_user_prompt_with_context() {
        let builder = PromptBuilder::new();

        let context = ConversationContext {
            session_id: "session-1".to_string(),
            previous_questions: vec![PreviousQuestion {
                question: "What were sales last month?".to_string(),
                sql: "SELECT SUM(amount) FROM sales WHERE date >= '2024-01-01'".to_string(),
                timestamp: chrono::Utc::now(),
            }],
            selected_entities: vec![],
            active_filters: vec![ActiveFilter {
                field: "region".to_string(),
                operator: "=".to_string(),
                value: serde_json::json!("North"),
            }],
        };

        let prompt = builder.build_user_prompt("Show sales by product", Some(&context));
        assert!(prompt.contains("Show sales by product"));
        assert!(prompt.contains("Previous questions"));
        assert!(prompt.contains("Active filters"));
    }
}
