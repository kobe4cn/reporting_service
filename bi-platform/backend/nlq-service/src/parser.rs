//! 自然语言解析器
//!
//! 提供自然语言问题的预处理、实体提取和意图识别功能

use crate::models::*;
use regex::Regex;
use std::collections::HashMap;

/// 自然语言解析器
pub struct NlParser {
    /// 时间表达式正则模式
    time_patterns: Vec<TimePattern>,
    /// 聚合函数关键词映射
    aggregation_keywords: HashMap<String, AggregationFunction>,
    /// 比较运算符映射
    comparison_keywords: HashMap<String, FilterOperator>,
    /// 排序关键词
    sort_keywords: HashMap<String, SortDirection>,
    /// 停用词
    stop_words: Vec<String>,
}

/// 时间模式
struct TimePattern {
    pattern: Regex,
    granularity: TimeGranularity,
    relative: bool,
}

impl NlParser {
    pub fn new() -> Self {
        Self {
            time_patterns: Self::init_time_patterns(),
            aggregation_keywords: Self::init_aggregation_keywords(),
            comparison_keywords: Self::init_comparison_keywords(),
            sort_keywords: Self::init_sort_keywords(),
            stop_words: Self::init_stop_words(),
        }
    }

    fn init_time_patterns() -> Vec<TimePattern> {
        vec![
            TimePattern {
                pattern: Regex::new(r"(?i)last\s+(month|week|year|quarter|day)").unwrap(),
                granularity: TimeGranularity::Day,
                relative: true,
            },
            TimePattern {
                pattern: Regex::new(r"(?i)this\s+(month|week|year|quarter|day)").unwrap(),
                granularity: TimeGranularity::Day,
                relative: true,
            },
            TimePattern {
                pattern: Regex::new(r"(?i)past\s+(\d+)\s+(days?|weeks?|months?|years?)").unwrap(),
                granularity: TimeGranularity::Day,
                relative: true,
            },
            TimePattern {
                pattern: Regex::new(r"(?i)(\d{4})-(\d{2})-(\d{2})").unwrap(),
                granularity: TimeGranularity::Day,
                relative: false,
            },
            TimePattern {
                pattern: Regex::new(r"(?i)(january|february|march|april|may|june|july|august|september|october|november|december)\s+\d{4}")
                    .unwrap(),
                granularity: TimeGranularity::Month,
                relative: false,
            },
            TimePattern {
                pattern: Regex::new(r"(?i)Q[1-4]\s+\d{4}").unwrap(),
                granularity: TimeGranularity::Quarter,
                relative: false,
            },
            TimePattern {
                pattern: Regex::new(r"(?i)yesterday|today|tomorrow").unwrap(),
                granularity: TimeGranularity::Day,
                relative: true,
            },
        ]
    }

    fn init_aggregation_keywords() -> HashMap<String, AggregationFunction> {
        let mut map = HashMap::new();
        map.insert("total".to_string(), AggregationFunction::Sum);
        map.insert("sum".to_string(), AggregationFunction::Sum);
        map.insert("average".to_string(), AggregationFunction::Avg);
        map.insert("avg".to_string(), AggregationFunction::Avg);
        map.insert("mean".to_string(), AggregationFunction::Avg);
        map.insert("count".to_string(), AggregationFunction::Count);
        map.insert("number of".to_string(), AggregationFunction::Count);
        map.insert("how many".to_string(), AggregationFunction::Count);
        map.insert("minimum".to_string(), AggregationFunction::Min);
        map.insert("min".to_string(), AggregationFunction::Min);
        map.insert("lowest".to_string(), AggregationFunction::Min);
        map.insert("maximum".to_string(), AggregationFunction::Max);
        map.insert("max".to_string(), AggregationFunction::Max);
        map.insert("highest".to_string(), AggregationFunction::Max);
        map.insert("distinct".to_string(), AggregationFunction::CountDistinct);
        map.insert("unique".to_string(), AggregationFunction::CountDistinct);
        map.insert("median".to_string(), AggregationFunction::Median);
        map
    }

    fn init_comparison_keywords() -> HashMap<String, FilterOperator> {
        let mut map = HashMap::new();
        map.insert("equals".to_string(), FilterOperator::Equals);
        map.insert("is".to_string(), FilterOperator::Equals);
        map.insert("=".to_string(), FilterOperator::Equals);
        map.insert("greater than".to_string(), FilterOperator::GreaterThan);
        map.insert("more than".to_string(), FilterOperator::GreaterThan);
        map.insert(">".to_string(), FilterOperator::GreaterThan);
        map.insert("less than".to_string(), FilterOperator::LessThan);
        map.insert("fewer than".to_string(), FilterOperator::LessThan);
        map.insert("<".to_string(), FilterOperator::LessThan);
        map.insert("contains".to_string(), FilterOperator::Contains);
        map.insert("includes".to_string(), FilterOperator::Contains);
        map.insert("like".to_string(), FilterOperator::Contains);
        map.insert("starts with".to_string(), FilterOperator::StartsWith);
        map.insert("ends with".to_string(), FilterOperator::EndsWith);
        map.insert("between".to_string(), FilterOperator::Between);
        map.insert("in".to_string(), FilterOperator::In);
        map.insert("not".to_string(), FilterOperator::NotEquals);
        map
    }

    fn init_sort_keywords() -> HashMap<String, SortDirection> {
        let mut map = HashMap::new();
        map.insert("top".to_string(), SortDirection::Desc);
        map.insert("highest".to_string(), SortDirection::Desc);
        map.insert("most".to_string(), SortDirection::Desc);
        map.insert("best".to_string(), SortDirection::Desc);
        map.insert("largest".to_string(), SortDirection::Desc);
        map.insert("bottom".to_string(), SortDirection::Asc);
        map.insert("lowest".to_string(), SortDirection::Asc);
        map.insert("least".to_string(), SortDirection::Asc);
        map.insert("worst".to_string(), SortDirection::Asc);
        map.insert("smallest".to_string(), SortDirection::Asc);
        map.insert("ascending".to_string(), SortDirection::Asc);
        map.insert("descending".to_string(), SortDirection::Desc);
        map
    }

    fn init_stop_words() -> Vec<String> {
        vec![
            "show", "me", "the", "a", "an", "of", "for", "to", "and", "or", "with", "by", "from",
            "in", "on", "at", "please", "can", "you", "i", "want", "need", "would", "like", "give",
            "display", "list", "get", "find", "what", "which", "where", "when", "how",
        ]
        .into_iter()
        .map(String::from)
        .collect()
    }

    /// 预处理问题文本
    pub fn preprocess(&self, question: &str) -> String {
        let mut text = question.to_lowercase();

        // 规范化空白
        text = text.split_whitespace().collect::<Vec<_>>().join(" ");

        // 移除标点（保留有意义的符号）
        text = text
            .chars()
            .filter(|c| c.is_alphanumeric() || c.is_whitespace() || *c == '-' || *c == '_')
            .collect();

        text.trim().to_string()
    }

    /// 提取时间表达式
    pub fn extract_time_expressions(&self, question: &str) -> Vec<ExtractedEntity> {
        let mut entities = Vec::new();
        let lower_question = question.to_lowercase();

        for pattern in &self.time_patterns {
            if let Some(m) = pattern.pattern.find(&lower_question) {
                entities.push(ExtractedEntity {
                    entity_type: EntityType::TimeExpression,
                    value: m.as_str().to_string(),
                    original_text: m.as_str().to_string(),
                    start_position: m.start(),
                    end_position: m.end(),
                    confidence: 0.9,
                    mapped_column: None,
                    mapped_table: None,
                });
            }
        }

        entities
    }

    /// 提取聚合意图
    pub fn extract_aggregations(&self, question: &str) -> Vec<Aggregation> {
        let mut aggregations = Vec::new();
        let lower_question = question.to_lowercase();

        for (keyword, func) in &self.aggregation_keywords {
            if lower_question.contains(keyword) {
                aggregations.push(Aggregation {
                    function: *func,
                    field: String::new(), // 需要后续通过上下文确定
                    alias: None,
                });
            }
        }

        aggregations
    }

    /// 提取排序意图
    pub fn extract_sort(&self, question: &str) -> Option<(SortDirection, Option<i32>)> {
        let lower_question = question.to_lowercase();

        for (keyword, direction) in &self.sort_keywords {
            if lower_question.contains(keyword) {
                // 尝试提取数字（如 "top 10"）
                let limit_pattern = Regex::new(r"(?i)(top|bottom)\s+(\d+)").unwrap();
                let limit = limit_pattern
                    .captures(&lower_question)
                    .and_then(|c| c.get(2))
                    .and_then(|m| m.as_str().parse().ok());

                return Some((*direction, limit));
            }
        }

        None
    }

    /// 识别查询意图
    pub fn classify_intent(&self, question: &str) -> QueryIntent {
        let lower = question.to_lowercase();

        // 趋势分析
        if lower.contains("trend")
            || lower.contains("over time")
            || lower.contains("growth")
            || lower.contains("change")
            || lower.contains("evolution")
        {
            return QueryIntent::Trend;
        }

        // 比较分析
        if lower.contains("compare")
            || lower.contains("versus")
            || lower.contains(" vs ")
            || lower.contains("difference between")
        {
            return QueryIntent::Compare;
        }

        // 排名
        if lower.contains("top")
            || lower.contains("bottom")
            || lower.contains("best")
            || lower.contains("worst")
            || lower.contains("rank")
        {
            return QueryIntent::Rank;
        }

        // 分布
        if lower.contains("distribution")
            || lower.contains("breakdown")
            || lower.contains("by category")
            || lower.contains("percentage")
        {
            return QueryIntent::Distribution;
        }

        // 异常检测
        if lower.contains("anomal")
            || lower.contains("unusual")
            || lower.contains("outlier")
            || lower.contains("abnormal")
        {
            return QueryIntent::Anomaly;
        }

        // 预测
        if lower.contains("forecast")
            || lower.contains("predict")
            || lower.contains("projection")
            || lower.contains("estimate")
        {
            return QueryIntent::Forecast;
        }

        // 关联分析
        if lower.contains("correlation")
            || lower.contains("relationship")
            || lower.contains("related to")
        {
            return QueryIntent::Correlation;
        }

        // 聚合
        for keyword in self.aggregation_keywords.keys() {
            if lower.contains(keyword) {
                return QueryIntent::Aggregate;
            }
        }

        // 默认：数据检索
        QueryIntent::Retrieve
    }

    /// 移除停用词
    pub fn remove_stop_words(&self, text: &str) -> String {
        text.split_whitespace()
            .filter(|word| !self.stop_words.contains(&word.to_lowercase()))
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// 提取数字
    pub fn extract_numbers(&self, question: &str) -> Vec<ExtractedEntity> {
        let number_pattern = Regex::new(r"\b\d+(?:\.\d+)?\b").unwrap();
        let mut entities = Vec::new();

        for m in number_pattern.find_iter(question) {
            entities.push(ExtractedEntity {
                entity_type: EntityType::Number,
                value: m.as_str().to_string(),
                original_text: m.as_str().to_string(),
                start_position: m.start(),
                end_position: m.end(),
                confidence: 0.95,
                mapped_column: None,
                mapped_table: None,
            });
        }

        entities
    }

    /// 从问题中提取所有实体
    pub fn extract_entities(&self, question: &str) -> Vec<ExtractedEntity> {
        let mut entities = Vec::new();

        // 时间实体
        entities.extend(self.extract_time_expressions(question));

        // 数字实体
        entities.extend(self.extract_numbers(question));

        entities
    }
}

impl Default for NlParser {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_preprocess() {
        let parser = NlParser::new();
        assert_eq!(
            parser.preprocess("  Show me   total sales!  "),
            "show me total sales"
        );
    }

    #[test]
    fn test_classify_intent() {
        let parser = NlParser::new();

        assert_eq!(
            parser.classify_intent("Show me sales trend over time"),
            QueryIntent::Trend
        );
        assert_eq!(
            parser.classify_intent("Compare sales between regions"),
            QueryIntent::Compare
        );
        assert_eq!(
            parser.classify_intent("Top 10 products by revenue"),
            QueryIntent::Rank
        );
        assert_eq!(
            parser.classify_intent("What is the total revenue"),
            QueryIntent::Aggregate
        );
    }

    #[test]
    fn test_extract_time() {
        let parser = NlParser::new();
        let entities = parser.extract_time_expressions("Sales last month");

        assert!(!entities.is_empty());
        assert_eq!(entities[0].entity_type, EntityType::TimeExpression);
    }

    #[test]
    fn test_extract_sort() {
        let parser = NlParser::new();

        let (direction, limit) = parser.extract_sort("Show top 10 customers").unwrap();
        assert_eq!(direction, SortDirection::Desc);
        assert_eq!(limit, Some(10));
    }
}
