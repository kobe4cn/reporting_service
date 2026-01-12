//! 查询值对象

use serde::{Deserialize, Serialize};

/// 查询请求
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct QueryRequest {
    pub dataset_id: String,
    pub dimensions: Vec<DimensionQuery>,
    pub measures: Vec<MeasureQuery>,
    #[serde(default)]
    pub filters: Vec<FilterQuery>,
    #[serde(default)]
    pub sorts: Vec<SortQuery>,
    #[serde(default)]
    pub limit: Option<u64>,
    #[serde(default)]
    pub offset: Option<u64>,
}

/// 维度查询
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DimensionQuery {
    pub field_id: String,
    #[serde(default)]
    pub alias: Option<String>,
    #[serde(default)]
    pub date_granularity: Option<DateGranularity>,
}

/// 日期粒度
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DateGranularity {
    Year,
    Quarter,
    Month,
    Week,
    Day,
    Hour,
    Minute,
}

/// 度量查询
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MeasureQuery {
    pub field_id: String,
    #[serde(default)]
    pub alias: Option<String>,
    #[serde(default)]
    pub aggregation: Option<String>,
}

/// 过滤查询
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FilterQuery {
    pub field_id: String,
    pub operator: FilterOperator,
    pub value: serde_json::Value,
}

/// 过滤操作符
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FilterOperator {
    // 比较
    Eq,
    Ne,
    Gt,
    Gte,
    Lt,
    Lte,
    // 范围
    Between,
    NotBetween,
    // 列表
    In,
    NotIn,
    // 字符串
    Contains,
    NotContains,
    StartsWith,
    EndsWith,
    // 空值
    IsNull,
    IsNotNull,
    // 日期
    Today,
    Yesterday,
    ThisWeek,
    ThisMonth,
    ThisYear,
    LastNDays,
}

/// 排序查询
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SortQuery {
    pub field_id: String,
    #[serde(default)]
    pub direction: SortDirection,
}

/// 排序方向
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SortDirection {
    #[default]
    Asc,
    Desc,
}

/// 查询结果
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct QueryResult {
    pub columns: Vec<ColumnMeta>,
    pub rows: Vec<Vec<serde_json::Value>>,
    pub row_count: u64,
    pub execution_time_ms: u64,
    #[serde(default)]
    pub truncated: bool,
    #[serde(default)]
    pub cached: bool,
}

/// 列元数据
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ColumnMeta {
    pub name: String,
    pub display_name: String,
    pub data_type: String,
    #[serde(default)]
    pub is_dimension: bool,
    #[serde(default)]
    pub is_measure: bool,
}

impl QueryResult {
    pub fn empty() -> Self {
        Self {
            columns: vec![],
            rows: vec![],
            row_count: 0,
            execution_time_ms: 0,
            truncated: false,
            cached: false,
        }
    }
}
