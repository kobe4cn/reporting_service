//! NLQ 服务数据模型
//!
//! 定义自然语言查询相关的数据结构

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ==================== 查询请求模型 ====================

/// NLQ 查询请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NlqRequest {
    pub question: String,
    pub tenant_id: String,
    pub user_id: String,
    pub dataset_id: Option<String>,
    pub context: Option<ConversationContext>,
    pub options: NlqOptions,
}

/// NLQ 选项
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NlqOptions {
    pub language: Option<String>,
    pub max_results: Option<i32>,
    pub include_explanation: bool,
    pub include_visualization_suggestion: bool,
    pub enable_follow_up: bool,
    pub timeout_seconds: Option<i32>,
}

/// 对话上下文
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversationContext {
    pub session_id: String,
    pub previous_questions: Vec<PreviousQuestion>,
    pub selected_entities: Vec<String>,
    pub active_filters: Vec<ActiveFilter>,
}

/// 历史问题
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreviousQuestion {
    pub question: String,
    pub sql: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

/// 活跃过滤器
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActiveFilter {
    pub field: String,
    pub operator: String,
    pub value: serde_json::Value,
}

// ==================== 查询响应模型 ====================

/// NLQ 查询响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NlqResponse {
    pub request_id: String,
    pub sql: String,
    pub confidence: f64,
    pub interpretation: QueryInterpretation,
    pub explanation: Option<String>,
    pub visualization_suggestion: Option<VisualizationSuggestion>,
    pub follow_up_questions: Vec<String>,
    pub metadata: NlqMetadata,
}

/// 查询解释
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryInterpretation {
    pub intent: QueryIntent,
    pub entities: Vec<ExtractedEntity>,
    pub time_range: Option<TimeRange>,
    pub aggregations: Vec<Aggregation>,
    pub filters: Vec<ParsedFilter>,
    pub sort: Option<SortSpec>,
    pub limit: Option<i32>,
}

/// 查询意图
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum QueryIntent {
    /// 数据检索
    Retrieve,
    /// 聚合统计
    Aggregate,
    /// 趋势分析
    Trend,
    /// 比较分析
    Compare,
    /// 排名
    Rank,
    /// 分布分析
    Distribution,
    /// 关联分析
    Correlation,
    /// 异常检测
    Anomaly,
    /// 预测
    Forecast,
}

/// 提取的实体
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedEntity {
    pub entity_type: EntityType,
    pub value: String,
    pub original_text: String,
    pub start_position: usize,
    pub end_position: usize,
    pub confidence: f64,
    pub mapped_column: Option<String>,
    pub mapped_table: Option<String>,
}

/// 实体类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EntityType {
    Metric,
    Dimension,
    Filter,
    TimeExpression,
    Aggregation,
    Comparison,
    Number,
    Percentage,
    Currency,
    Date,
    DateRange,
    Location,
    Product,
    Customer,
    Category,
}

/// 时间范围
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeRange {
    pub start: Option<chrono::DateTime<chrono::Utc>>,
    pub end: Option<chrono::DateTime<chrono::Utc>>,
    pub granularity: TimeGranularity,
    pub relative_expression: Option<String>,
}

/// 时间粒度
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TimeGranularity {
    Minute,
    Hour,
    Day,
    Week,
    Month,
    Quarter,
    Year,
}

/// 聚合
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Aggregation {
    pub function: AggregationFunction,
    pub field: String,
    pub alias: Option<String>,
}

/// 聚合函数
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AggregationFunction {
    Sum,
    Avg,
    Min,
    Max,
    Count,
    CountDistinct,
    Median,
    Percentile,
    StdDev,
    Variance,
}

/// 解析的过滤器
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedFilter {
    pub field: String,
    pub operator: FilterOperator,
    pub value: serde_json::Value,
    pub original_text: String,
}

/// 过滤器操作符
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FilterOperator {
    Equals,
    NotEquals,
    GreaterThan,
    GreaterThanOrEquals,
    LessThan,
    LessThanOrEquals,
    Contains,
    NotContains,
    StartsWith,
    EndsWith,
    In,
    NotIn,
    Between,
    IsNull,
    IsNotNull,
}

/// 排序规格
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SortSpec {
    pub field: String,
    pub direction: SortDirection,
}

/// 排序方向
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SortDirection {
    Asc,
    Desc,
}

/// 可视化建议
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VisualizationSuggestion {
    pub chart_type: ChartType,
    pub reason: String,
    pub config: ChartConfig,
    pub alternatives: Vec<ChartType>,
}

/// 图表类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ChartType {
    Line,
    Bar,
    Pie,
    Area,
    Scatter,
    Table,
    Number,
    Gauge,
    Map,
    Funnel,
    Heatmap,
    Treemap,
    Sankey,
}

/// 图表配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChartConfig {
    pub x_axis: Option<String>,
    pub y_axis: Option<String>,
    pub series: Vec<String>,
    pub color_by: Option<String>,
    pub size_by: Option<String>,
}

/// NLQ 元数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NlqMetadata {
    pub processing_time_ms: i64,
    pub llm_model: String,
    pub tokens_used: i32,
    pub cache_hit: bool,
}

// ==================== 数据模型上下文 ====================

/// 数据模型上下文
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataModelContext {
    pub dataset_id: String,
    pub tables: Vec<TableSchema>,
    pub relationships: Vec<TableRelationship>,
    pub semantic_layer: SemanticLayer,
}

/// 表结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableSchema {
    pub name: String,
    pub alias: Option<String>,
    pub description: Option<String>,
    pub columns: Vec<ColumnSchema>,
    pub primary_key: Option<String>,
}

/// 列结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColumnSchema {
    pub name: String,
    pub data_type: String,
    pub description: Option<String>,
    pub is_nullable: bool,
    pub is_metric: bool,
    pub is_dimension: bool,
    pub synonyms: Vec<String>,
    pub format: Option<String>,
}

/// 表关系
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableRelationship {
    pub from_table: String,
    pub from_column: String,
    pub to_table: String,
    pub to_column: String,
    pub relationship_type: RelationshipType,
}

/// 关系类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RelationshipType {
    OneToOne,
    OneToMany,
    ManyToOne,
    ManyToMany,
}

/// 语义层
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SemanticLayer {
    pub metrics: Vec<MetricDefinition>,
    pub dimensions: Vec<DimensionDefinition>,
    pub calculated_fields: Vec<CalculatedField>,
}

/// 指标定义
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricDefinition {
    pub name: String,
    pub description: Option<String>,
    pub expression: String,
    pub format: Option<String>,
    pub synonyms: Vec<String>,
}

/// 维度定义
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DimensionDefinition {
    pub name: String,
    pub description: Option<String>,
    pub column: String,
    pub hierarchy: Option<Vec<String>>,
    pub synonyms: Vec<String>,
}

/// 计算字段
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalculatedField {
    pub name: String,
    pub expression: String,
    pub data_type: String,
}

// ==================== LLM 配置 ====================

/// LLM 配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmConfig {
    pub provider: LlmProvider,
    pub model: String,
    pub api_key: String,
    pub api_base_url: Option<String>,
    pub max_tokens: i32,
    pub temperature: f32,
    pub timeout_seconds: i32,
}

/// LLM 提供商
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LlmProvider {
    OpenAi,
    Anthropic,
    Azure,
    Google,
    Local,
    Custom,
}

impl Default for LlmConfig {
    fn default() -> Self {
        Self {
            provider: LlmProvider::OpenAi,
            model: "gpt-4".to_string(),
            api_key: String::new(),
            api_base_url: None,
            max_tokens: 2048,
            temperature: 0.0,
            timeout_seconds: 30,
        }
    }
}

// ==================== 会话模型 ====================

/// NLQ 会话
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NlqSession {
    pub id: String,
    pub tenant_id: String,
    pub user_id: String,
    pub dataset_id: Option<String>,
    pub history: Vec<NlqExchange>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub expires_at: chrono::DateTime<chrono::Utc>,
}

/// NLQ 交互记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NlqExchange {
    pub question: String,
    pub response: NlqResponse,
    pub feedback: Option<UserFeedback>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

/// 用户反馈
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserFeedback {
    pub rating: i32,
    pub correct_sql: Option<String>,
    pub comment: Option<String>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

// ==================== 缓存模型 ====================

/// 查询缓存键
#[derive(Debug, Clone, Serialize, Deserialize, Hash, PartialEq, Eq)]
pub struct QueryCacheKey {
    pub question_normalized: String,
    pub dataset_id: String,
    pub tenant_id: String,
}

/// 查询缓存条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryCacheEntry {
    pub key: QueryCacheKey,
    pub response: NlqResponse,
    pub hit_count: i64,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub last_accessed_at: chrono::DateTime<chrono::Utc>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_nlq_request_serialization() {
        let request = NlqRequest {
            question: "Show me total sales by region".to_string(),
            tenant_id: "tenant-1".to_string(),
            user_id: "user-1".to_string(),
            dataset_id: Some("sales".to_string()),
            context: None,
            options: NlqOptions::default(),
        };

        let json = serde_json::to_string(&request).unwrap();
        assert!(json.contains("total sales"));
    }

    #[test]
    fn test_query_intent() {
        let intent = QueryIntent::Aggregate;
        let json = serde_json::to_string(&intent).unwrap();
        assert_eq!(json, "\"aggregate\"");
    }

    #[test]
    fn test_chart_type() {
        let chart = ChartType::Bar;
        let json = serde_json::to_string(&chart).unwrap();
        assert_eq!(json, "\"bar\"");
    }
}
