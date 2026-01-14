//! # NLQ Service - 自然语言查询服务
//!
//! 提供自然语言到 SQL 的转换能力，支持智能查询理解和可视化建议。
//!
//! ## 功能特性
//!
//! - **自然语言理解**: 解析用户自然语言问题，提取意图和实体
//! - **SQL 生成**: 基于数据模型上下文生成准确的 SQL 查询
//! - **会话管理**: 支持多轮对话，保持上下文连续性
//! - **查询缓存**: 智能缓存常见查询，提高响应速度
//! - **可视化建议**: 根据查询结果推荐最佳图表类型
//! - **多 LLM 支持**: 支持 OpenAI、Anthropic 等多种 LLM 提供商
//!
//! ## API 端点
//!
//! ### 查询处理
//! - `POST /query` - 处理自然语言查询
//!
//! ### 会话管理
//! - `POST /sessions` - 创建新会话
//! - `GET /sessions/{id}` - 获取会话详情
//! - `POST /sessions/{id}/feedback` - 提交用户反馈
//!
//! ### 上下文管理
//! - `POST /contexts` - 注册数据模型上下文
//!
//! ### 健康检查
//! - `GET /health` - 服务健康检查
//!
//! ## 使用示例
//!
//! ```rust,ignore
//! use nlq_service::{NlqService, LlmConfig, NlqRequest, NlqOptions};
//!
//! // 创建服务
//! let config = LlmConfig {
//!     provider: LlmProvider::OpenAi,
//!     model: "gpt-4".to_string(),
//!     api_key: "your-api-key".to_string(),
//!     ..Default::default()
//! };
//! let service = NlqService::new(&config);
//!
//! // 处理查询
//! let request = NlqRequest {
//!     question: "Show me total sales by region last month".to_string(),
//!     tenant_id: "tenant-1".to_string(),
//!     user_id: "user-1".to_string(),
//!     dataset_id: Some("sales".to_string()),
//!     context: None,
//!     options: NlqOptions::default(),
//! };
//!
//! let response = service.process_query(request).await?;
//! println!("SQL: {}", response.sql);
//! println!("Confidence: {}", response.confidence);
//! ```
//!
//! ## 查询意图分类
//!
//! 服务能够识别以下查询意图：
//!
//! | 意图 | 描述 | 示例 |
//! |------|------|------|
//! | Retrieve | 简单数据检索 | "显示所有客户" |
//! | Aggregate | 聚合统计 | "总销售额是多少" |
//! | Trend | 趋势分析 | "销售趋势如何" |
//! | Compare | 比较分析 | "各地区销售对比" |
//! | Rank | 排名查询 | "销售前10的产品" |
//! | Distribution | 分布分析 | "客户年龄分布" |
//! | Correlation | 关联分析 | "价格与销量的关系" |
//! | Anomaly | 异常检测 | "哪些订单异常" |
//! | Forecast | 预测分析 | "下月销售预测" |
//!
//! ## 架构设计
//!
//! ```text
//! ┌─────────────────────────────────────────────────────────────┐
//! │                      NLQ Service                            │
//! ├─────────────────────────────────────────────────────────────┤
//! │  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌──────────┐   │
//! │  │ Handler  │→ │ Service  │→ │   LLM    │→ │ OpenAI   │   │
//! │  │  Layer   │  │  Layer   │  │  Client  │  │ Anthropic│   │
//! │  └──────────┘  └──────────┘  └──────────┘  └──────────┘   │
//! │       │              │                                      │
//! │       ▼              ▼                                      │
//! │  ┌──────────┐  ┌──────────┐  ┌──────────┐                 │
//! │  │  Router  │  │  Cache   │  │ Sessions │                 │
//! │  └──────────┘  └──────────┘  └──────────┘                 │
//! └─────────────────────────────────────────────────────────────┘
//! ```

pub mod generator;
pub mod glossary;
pub mod glossary_handlers;
pub mod handlers;
pub mod llm;
pub mod models;
pub mod parser;
pub mod repositories;
pub mod services;

pub use handlers::{create_router, AppState};
pub use glossary::*;
pub use llm::{
    create_llm_client, ChatMessage, ChatRequest, ChatResponse, FinishReason, LlmClient, LlmError,
    MessageRole, ModelInfo, PromptBuilder, ResponseFormat, TokenUsage,
};
pub use models::*;
pub use services::{create_nlq_service, NlqError, NlqService};
