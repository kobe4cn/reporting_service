//! 数据模型定义
//!
//! 定义数据建模服务使用的所有数据结构，包括 DTO、请求和响应类型。
//! 数据库实体定义在 entities 模块中。

use chrono::{DateTime, Utc};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::LazyLock;
use uuid::Uuid;
use validator::Validate;

// 导出实体类型
pub use crate::entities::*;

/// 标识符正则表达式
pub static IDENTIFIER_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[a-zA-Z_][a-zA-Z0-9_]*$").unwrap()
});

// ============================================================================
// Schema 配置模型（JSON 结构）
// ============================================================================

/// 数据集 Schema 配置 - 存储在数据库的 JSON 字段中
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct DatasetSchemaConfig {
    /// 包含的表列表
    pub tables: Vec<TableConfig>,
    /// 表间关系列表
    pub relationships: Vec<RelationshipConfig>,
    /// 计算字段列表
    pub calculated_fields: Vec<CalculatedFieldConfig>,
    /// 层次结构定义
    #[serde(default)]
    pub hierarchies: Vec<HierarchyConfig>,
}

/// 表配置
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TableConfig {
    /// 表唯一标识
    pub id: String,
    /// 表显示名称
    pub name: String,
    /// 源表名（schema.table 格式）
    pub source_table: String,
    /// 表别名
    #[serde(default)]
    pub alias: Option<String>,
    /// 字段列表
    pub fields: Vec<FieldConfig>,
    /// 表在画布中的位置（用于 ER 图）
    #[serde(default)]
    pub canvas_position: Option<CanvasPosition>,
}

/// 画布位置
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct CanvasPosition {
    pub x: f64,
    pub y: f64,
    #[serde(default)]
    pub width: Option<f64>,
    #[serde(default)]
    pub height: Option<f64>,
}

/// 字段配置
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FieldConfig {
    /// 字段唯一标识
    pub id: String,
    /// 字段技术名称
    pub name: String,
    /// 源列名
    pub source_column: String,
    /// 字段显示名称
    pub display_name: String,
    /// 数据类型
    pub data_type: DataType,
    /// 字段类型（维度/度量）
    pub field_type: FieldType,
    /// 聚合方式
    #[serde(default)]
    pub aggregation: Option<AggregationType>,
    /// 格式配置
    #[serde(default)]
    pub format: Option<FieldFormat>,
    /// 是否隐藏
    #[serde(default)]
    pub hidden: bool,
    /// 字段描述
    #[serde(default)]
    pub description: Option<String>,
    /// 默认排序方向
    #[serde(default)]
    pub default_sort: Option<SortDirection>,
}

/// 数据类型
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum DataType {
    String,
    Integer,
    Float,
    Decimal,
    Boolean,
    Date,
    DateTime,
    Time,
    Json,
    Array,
}

impl DataType {
    /// 判断是否为数值类型
    pub fn is_numeric(&self) -> bool {
        matches!(
            self,
            DataType::Integer | DataType::Float | DataType::Decimal
        )
    }

    /// 判断是否为时间类型
    pub fn is_temporal(&self) -> bool {
        matches!(self, DataType::Date | DataType::DateTime | DataType::Time)
    }
}

/// 字段类型
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum FieldType {
    /// 维度 - 用于分组和筛选
    Dimension,
    /// 度量 - 用于聚合计算
    Measure,
    /// 属性 - 维度的附加属性
    Attribute,
}

/// 聚合类型
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "UPPERCASE")]
pub enum AggregationType {
    Sum,
    Avg,
    Count,
    CountDistinct,
    Min,
    Max,
    First,
    Last,
    Median,
    Stddev,
    Variance,
}

impl AggregationType {
    /// 转换为 SQL 函数名
    pub fn to_sql_function(&self) -> &'static str {
        match self {
            Self::Sum => "SUM",
            Self::Avg => "AVG",
            Self::Count => "COUNT",
            Self::CountDistinct => "COUNT(DISTINCT",
            Self::Min => "MIN",
            Self::Max => "MAX",
            Self::First => "FIRST_VALUE",
            Self::Last => "LAST_VALUE",
            Self::Median => "PERCENTILE_CONT(0.5) WITHIN GROUP (ORDER BY",
            Self::Stddev => "STDDEV",
            Self::Variance => "VARIANCE",
        }
    }
}

/// 排序方向
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SortDirection {
    Asc,
    Desc,
}

/// 字段格式配置
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FieldFormat {
    /// 格式类型
    #[serde(rename = "type")]
    pub format_type: FormatType,
    /// 格式模式（如日期格式 "YYYY-MM-DD"）
    #[serde(default)]
    pub pattern: Option<String>,
    /// 小数位数
    #[serde(default)]
    pub decimal_places: Option<u8>,
    /// 是否使用千分位分隔符
    #[serde(default)]
    pub use_grouping: Option<bool>,
    /// 前缀（如货币符号）
    #[serde(default)]
    pub prefix: Option<String>,
    /// 后缀（如百分号）
    #[serde(default)]
    pub suffix: Option<String>,
    /// 空值显示文本
    #[serde(default)]
    pub null_value_text: Option<String>,
}

/// 格式类型
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum FormatType {
    Number,
    Currency,
    Percentage,
    Date,
    DateTime,
    Duration,
    Custom,
}

/// 关系配置
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RelationshipConfig {
    /// 关系唯一标识
    pub id: String,
    /// 关系名称
    pub name: String,
    /// 源表 ID
    pub from_table: String,
    /// 源表字段
    pub from_field: String,
    /// 目标表 ID
    pub to_table: String,
    /// 目标表字段
    pub to_field: String,
    /// 关系类型
    pub relationship_type: RelationshipType,
    /// 是否激活（用于处理多条可选路径时选择哪条关系）
    #[serde(default = "default_true")]
    pub active: bool,
    /// Join 类型
    #[serde(default)]
    pub join_type: JoinType,
}

fn default_true() -> bool {
    true
}

/// 关系类型
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RelationshipType {
    OneToOne,
    OneToMany,
    ManyToOne,
    ManyToMany,
}

/// Join 类型
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "UPPERCASE")]
pub enum JoinType {
    #[default]
    Inner,
    Left,
    Right,
    Full,
}

impl JoinType {
    pub fn to_sql(&self) -> &'static str {
        match self {
            Self::Inner => "INNER JOIN",
            Self::Left => "LEFT JOIN",
            Self::Right => "RIGHT JOIN",
            Self::Full => "FULL OUTER JOIN",
        }
    }
}

/// 计算字段配置
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CalculatedFieldConfig {
    /// 计算字段唯一标识
    pub id: String,
    /// 字段技术名称
    pub name: String,
    /// 显示名称
    pub display_name: String,
    /// 表达式
    pub expression: String,
    /// 字段类型
    pub field_type: FieldType,
    /// 推断的数据类型
    pub data_type: DataType,
    /// 格式配置
    #[serde(default)]
    pub format: Option<FieldFormat>,
    /// 描述
    #[serde(default)]
    pub description: Option<String>,
    /// 引用的字段列表（解析后填充）
    #[serde(default)]
    pub referenced_fields: Vec<String>,
}

/// 层次结构配置
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HierarchyConfig {
    /// 层次结构唯一标识
    pub id: String,
    /// 层次结构名称
    pub name: String,
    /// 层级列表（按顺序）
    pub levels: Vec<HierarchyLevel>,
}

/// 层次结构级别
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HierarchyLevel {
    /// 关联的字段 ID
    pub field_id: String,
    /// 级别显示名称
    pub name: String,
    /// 排序顺序
    pub order: u32,
}

// ============================================================================
// 画布状态模型（ER 图相关）
// ============================================================================

/// ER 图画布完整状态
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CanvasState {
    /// 视图变换（缩放和平移）
    pub viewport: ViewportState,
    /// 表节点位置和尺寸
    pub nodes: HashMap<String, NodeState>,
    /// 关系连线状态
    pub edges: HashMap<String, EdgeState>,
    /// 选中的元素
    #[serde(default)]
    pub selected_elements: Vec<String>,
    /// 画布设置
    #[serde(default)]
    pub settings: CanvasSettings,
}

impl Default for CanvasState {
    fn default() -> Self {
        Self {
            viewport: ViewportState::default(),
            nodes: HashMap::new(),
            edges: HashMap::new(),
            selected_elements: Vec::new(),
            settings: CanvasSettings::default(),
        }
    }
}

/// 视口状态
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ViewportState {
    /// X 轴偏移
    pub x: f64,
    /// Y 轴偏移
    pub y: f64,
    /// 缩放比例
    pub zoom: f64,
}

impl Default for ViewportState {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            zoom: 1.0,
        }
    }
}

/// 节点状态（表在画布中的表示）
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NodeState {
    /// 节点 ID（对应表 ID）
    pub id: String,
    /// X 坐标
    pub x: f64,
    /// Y 坐标
    pub y: f64,
    /// 宽度
    pub width: f64,
    /// 高度
    pub height: f64,
    /// 是否折叠字段列表
    #[serde(default)]
    pub collapsed: bool,
    /// 是否锁定位置
    #[serde(default)]
    pub locked: bool,
}

/// 边状态（关系连线在画布中的表示）
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EdgeState {
    /// 边 ID（对应关系 ID）
    pub id: String,
    /// 连线控制点
    #[serde(default)]
    pub control_points: Vec<ControlPoint>,
    /// 线条样式
    #[serde(default)]
    pub style: EdgeStyle,
}

/// 控制点
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ControlPoint {
    pub x: f64,
    pub y: f64,
}

/// 边样式
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct EdgeStyle {
    /// 线条颜色
    #[serde(default)]
    pub color: Option<String>,
    /// 线条宽度
    #[serde(default)]
    pub stroke_width: Option<f64>,
    /// 是否虚线
    #[serde(default)]
    pub dashed: bool,
}

/// 画布设置
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CanvasSettings {
    /// 是否显示网格
    pub show_grid: bool,
    /// 网格大小
    pub grid_size: f64,
    /// 是否对齐网格
    pub snap_to_grid: bool,
    /// 是否显示关系标签
    pub show_relationship_labels: bool,
    /// 主题
    pub theme: CanvasTheme,
}

impl Default for CanvasSettings {
    fn default() -> Self {
        Self {
            show_grid: true,
            grid_size: 20.0,
            snap_to_grid: true,
            show_relationship_labels: true,
            theme: CanvasTheme::Light,
        }
    }
}

/// 画布主题
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum CanvasTheme {
    #[default]
    Light,
    Dark,
    System,
}

// ============================================================================
// API 请求/响应模型
// ============================================================================

/// 创建数据集请求
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct CreateDatasetRequest {
    /// 数据集名称
    #[validate(length(min = 1, max = 255, message = "名称长度应在1-255之间"))]
    pub name: String,
    /// 描述
    #[validate(length(max = 2000, message = "描述不能超过2000字符"))]
    pub description: Option<String>,
    /// 数据源 ID
    pub datasource_id: String,
    /// 工作空间 ID
    pub workspace_id: String,
    /// 初始表配置
    #[serde(default)]
    pub tables: Vec<CreateTableRequest>,
}

/// 创建表请求
#[derive(Debug, Clone, Deserialize)]
pub struct CreateTableRequest {
    /// 源表名（schema.table 格式）
    pub source_table: String,
    /// 表别名
    pub alias: Option<String>,
    /// 要包含的字段
    pub fields: Vec<CreateFieldRequest>,
}

/// 创建字段请求
#[derive(Debug, Clone, Deserialize)]
pub struct CreateFieldRequest {
    /// 源列名
    pub source_column: String,
    /// 显示名称
    pub display_name: String,
    /// 字段类型
    pub field_type: FieldType,
    /// 聚合方式
    pub aggregation: Option<AggregationType>,
}

/// 更新数据集请求
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct UpdateDatasetRequest {
    /// 新名称
    #[validate(length(min = 1, max = 255, message = "名称长度应在1-255之间"))]
    pub name: Option<String>,
    /// 新描述
    #[validate(length(max = 2000, message = "描述不能超过2000字符"))]
    pub description: Option<String>,
}

/// 添加字段请求
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct AddFieldRequest {
    /// 表 ID
    pub table_id: String,
    /// 源列名
    pub source_column: String,
    /// 显示名称
    #[validate(length(min = 1, max = 100, message = "显示名称长度应在1-100之间"))]
    pub display_name: String,
    /// 字段类型
    pub field_type: FieldType,
    /// 聚合方式
    pub aggregation: Option<AggregationType>,
    /// 格式配置
    pub format: Option<FieldFormat>,
}

/// 更新字段请求
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct UpdateFieldRequest {
    /// 新显示名称
    #[validate(length(min = 1, max = 100, message = "显示名称长度应在1-100之间"))]
    pub display_name: Option<String>,
    /// 新字段类型
    pub field_type: Option<FieldType>,
    /// 新聚合方式
    pub aggregation: Option<AggregationType>,
    /// 新格式配置
    pub format: Option<FieldFormat>,
    /// 是否隐藏
    pub hidden: Option<bool>,
    /// 描述
    pub description: Option<String>,
}

/// 添加关系请求
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct AddRelationshipRequest {
    /// 关系名称
    #[validate(length(min = 1, max = 100, message = "名称长度应在1-100之间"))]
    pub name: String,
    /// 源表 ID
    pub from_table: String,
    /// 源表字段 ID
    pub from_field: String,
    /// 目标表 ID
    pub to_table: String,
    /// 目标表字段 ID
    pub to_field: String,
    /// 关系类型
    pub relationship_type: RelationshipType,
    /// Join 类型
    #[serde(default)]
    pub join_type: JoinType,
}

/// 更新关系请求
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct UpdateRelationshipRequest {
    /// 新名称
    #[validate(length(min = 1, max = 100, message = "名称长度应在1-100之间"))]
    pub name: Option<String>,
    /// 新关系类型
    pub relationship_type: Option<RelationshipType>,
    /// 新 Join 类型
    pub join_type: Option<JoinType>,
    /// 是否激活
    pub active: Option<bool>,
}

/// 添加计算字段请求
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct AddCalculatedFieldRequest {
    /// 字段技术名称
    #[validate(length(min = 1, max = 100, message = "名称长度应在1-100之间"))]
    #[validate(regex(path = "crate::models::IDENTIFIER_REGEX", message = "名称只能包含字母、数字和下划线，且以字母开头"))]
    pub name: String,
    /// 显示名称
    #[validate(length(min = 1, max = 100, message = "显示名称长度应在1-100之间"))]
    pub display_name: String,
    /// 表达式
    #[validate(length(min = 1, max = 10000, message = "表达式长度应在1-10000之间"))]
    pub expression: String,
    /// 字段类型
    pub field_type: FieldType,
    /// 数据类型
    pub data_type: DataType,
    /// 描述
    pub description: Option<String>,
}

/// 更新计算字段请求
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct UpdateCalculatedFieldRequest {
    /// 新显示名称
    #[validate(length(min = 1, max = 100, message = "显示名称长度应在1-100之间"))]
    pub display_name: Option<String>,
    /// 新表达式
    #[validate(length(min = 1, max = 10000, message = "表达式长度应在1-10000之间"))]
    pub expression: Option<String>,
    /// 新字段类型
    pub field_type: Option<FieldType>,
    /// 新数据类型
    pub data_type: Option<DataType>,
    /// 新描述
    pub description: Option<String>,
}

/// 验证表达式请求
#[derive(Debug, Clone, Deserialize, Validate)]
pub struct ValidateExpressionRequest {
    /// 要验证的表达式
    #[validate(length(min = 1, max = 10000, message = "表达式长度应在1-10000之间"))]
    pub expression: String,
}

/// 保存画布状态请求
#[derive(Debug, Clone, Deserialize)]
pub struct SaveCanvasStateRequest {
    /// 画布状态数据
    pub canvas_state: CanvasState,
}

/// 发布数据集请求
#[derive(Debug, Clone, Deserialize)]
pub struct PublishDatasetRequest {
    /// 变更摘要
    pub change_summary: Option<String>,
}

// ============================================================================
// API 响应模型
// ============================================================================

/// 数据集列表响应项
#[derive(Debug, Clone, Serialize)]
pub struct DatasetListItem {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub datasource_id: String,
    pub datasource_name: String,
    pub status: String,
    pub version: i32,
    pub dimension_count: usize,
    pub measure_count: usize,
    pub relationship_count: usize,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub created_by: String,
}

/// 数据集详情响应
#[derive(Debug, Clone, Serialize)]
pub struct DatasetDetailResponse {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub datasource_id: String,
    pub datasource_name: String,
    pub workspace_id: String,
    pub status: String,
    pub version: i32,
    pub tables: Vec<TableResponse>,
    pub relationships: Vec<RelationshipResponse>,
    pub calculated_fields: Vec<CalculatedFieldResponse>,
    pub hierarchies: Vec<HierarchyResponse>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub created_by: String,
}

/// 表响应
#[derive(Debug, Clone, Serialize)]
pub struct TableResponse {
    pub id: String,
    pub name: String,
    pub source_table: String,
    pub alias: Option<String>,
    pub fields: Vec<FieldResponse>,
}

/// 字段响应
#[derive(Debug, Clone, Serialize)]
pub struct FieldResponse {
    pub id: String,
    pub table_id: String,
    pub name: String,
    pub display_name: String,
    pub source_column: String,
    pub data_type: DataType,
    pub field_type: FieldType,
    pub aggregation: Option<AggregationType>,
    pub format: Option<FieldFormat>,
    pub hidden: bool,
    pub description: Option<String>,
}

/// 关系响应
#[derive(Debug, Clone, Serialize)]
pub struct RelationshipResponse {
    pub id: String,
    pub name: String,
    pub from_table: String,
    pub from_field: String,
    pub to_table: String,
    pub to_field: String,
    pub relationship_type: RelationshipType,
    pub join_type: JoinType,
    pub active: bool,
}

/// 计算字段响应
#[derive(Debug, Clone, Serialize)]
pub struct CalculatedFieldResponse {
    pub id: String,
    pub name: String,
    pub display_name: String,
    pub expression: String,
    pub field_type: FieldType,
    pub data_type: DataType,
    pub description: Option<String>,
    pub referenced_fields: Vec<String>,
}

/// 层次结构响应
#[derive(Debug, Clone, Serialize)]
pub struct HierarchyResponse {
    pub id: String,
    pub name: String,
    pub levels: Vec<HierarchyLevelResponse>,
}

/// 层次结构级别响应
#[derive(Debug, Clone, Serialize)]
pub struct HierarchyLevelResponse {
    pub field_id: String,
    pub name: String,
    pub order: u32,
}

/// 版本信息响应
#[derive(Debug, Clone, Serialize)]
pub struct VersionResponse {
    pub version: i32,
    pub created_at: DateTime<Utc>,
    pub created_by: String,
    pub change_summary: String,
}

/// 表达式验证响应
#[derive(Debug, Clone, Serialize)]
pub struct ValidateExpressionResponse {
    pub valid: bool,
    pub error_message: Option<String>,
    pub error_position: Option<usize>,
    pub inferred_type: Option<DataType>,
    pub referenced_fields: Vec<String>,
}

/// 预览数据响应
#[derive(Debug, Clone, Serialize)]
pub struct PreviewDataResponse {
    pub columns: Vec<ColumnInfo>,
    pub rows: Vec<Vec<serde_json::Value>>,
    pub total_rows: u64,
    pub truncated: bool,
}

/// 列信息
#[derive(Debug, Clone, Serialize)]
pub struct ColumnInfo {
    pub name: String,
    pub display_name: String,
    pub data_type: DataType,
}

/// 模型验证结果
#[derive(Debug, Clone, Serialize)]
pub struct ModelValidationResult {
    pub valid: bool,
    pub errors: Vec<ValidationError>,
    pub warnings: Vec<ValidationWarning>,
}

/// 验证错误
#[derive(Debug, Clone, Serialize)]
pub struct ValidationError {
    pub code: String,
    pub field: String,
    pub message: String,
}

/// 验证警告
#[derive(Debug, Clone, Serialize)]
pub struct ValidationWarning {
    pub code: String,
    pub field: String,
    pub message: String,
}

/// 分页响应包装
#[derive(Debug, Clone, Serialize)]
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,
    pub total: u64,
    pub page: u32,
    pub page_size: u32,
    pub total_pages: u32,
}

impl<T> PaginatedResponse<T> {
    pub fn new(data: Vec<T>, total: u64, page: u32, page_size: u32) -> Self {
        let total_pages = ((total as f64) / (page_size as f64)).ceil() as u32;
        Self {
            data,
            total,
            page,
            page_size,
            total_pages,
        }
    }
}

// ============================================================================
// 工具函数和常量
// ============================================================================

/// 生成唯一 ID
pub fn generate_id(prefix: &str) -> String {
    format!("{}_{}", prefix, Uuid::new_v4().to_string().replace("-", ""))
}

impl DatasetSchemaConfig {
    /// 创建空的 Schema 配置
    pub fn new() -> Self {
        Self::default()
    }

    /// 获取所有可用字段（包括计算字段）
    pub fn get_all_fields(&self) -> Vec<(&str, &DataType, &FieldType)> {
        let mut fields = Vec::new();

        // 添加表字段
        for table in &self.tables {
            for field in &table.fields {
                fields.push((field.name.as_str(), &field.data_type, &field.field_type));
            }
        }

        // 添加计算字段
        for cf in &self.calculated_fields {
            fields.push((cf.name.as_str(), &cf.data_type, &cf.field_type));
        }

        fields
    }

    /// 查找表
    pub fn find_table(&self, table_id: &str) -> Option<&TableConfig> {
        self.tables.iter().find(|t| t.id == table_id)
    }

    /// 查找表（可变引用）
    pub fn find_table_mut(&mut self, table_id: &str) -> Option<&mut TableConfig> {
        self.tables.iter_mut().find(|t| t.id == table_id)
    }

    /// 查找字段
    pub fn find_field(&self, table_id: &str, field_id: &str) -> Option<&FieldConfig> {
        self.find_table(table_id)
            .and_then(|t| t.fields.iter().find(|f| f.id == field_id))
    }

    /// 查找关系
    pub fn find_relationship(&self, rel_id: &str) -> Option<&RelationshipConfig> {
        self.relationships.iter().find(|r| r.id == rel_id)
    }

    /// 查找计算字段
    pub fn find_calculated_field(&self, field_id: &str) -> Option<&CalculatedFieldConfig> {
        self.calculated_fields.iter().find(|f| f.id == field_id)
    }

    /// 统计维度数量
    pub fn dimension_count(&self) -> usize {
        self.tables
            .iter()
            .flat_map(|t| &t.fields)
            .filter(|f| f.field_type == FieldType::Dimension && !f.hidden)
            .count()
            + self
                .calculated_fields
                .iter()
                .filter(|f| f.field_type == FieldType::Dimension)
                .count()
    }

    /// 统计度量数量
    pub fn measure_count(&self) -> usize {
        self.tables
            .iter()
            .flat_map(|t| &t.fields)
            .filter(|f| f.field_type == FieldType::Measure && !f.hidden)
            .count()
            + self
                .calculated_fields
                .iter()
                .filter(|f| f.field_type == FieldType::Measure)
                .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_id() {
        let id = generate_id("ds");
        assert!(id.starts_with("ds_"));
        assert!(id.len() > 3);
    }

    #[test]
    fn test_data_type_is_numeric() {
        assert!(DataType::Integer.is_numeric());
        assert!(DataType::Float.is_numeric());
        assert!(DataType::Decimal.is_numeric());
        assert!(!DataType::String.is_numeric());
        assert!(!DataType::Boolean.is_numeric());
    }

    #[test]
    fn test_aggregation_to_sql() {
        assert_eq!(AggregationType::Sum.to_sql_function(), "SUM");
        assert_eq!(AggregationType::Avg.to_sql_function(), "AVG");
        assert_eq!(AggregationType::Count.to_sql_function(), "COUNT");
    }

    #[test]
    fn test_identifier_regex() {
        assert!(IDENTIFIER_REGEX.is_match("valid_name"));
        assert!(IDENTIFIER_REGEX.is_match("validName123"));
        assert!(!IDENTIFIER_REGEX.is_match("123invalid"));
        assert!(!IDENTIFIER_REGEX.is_match("invalid-name"));
    }

    #[test]
    fn test_paginated_response() {
        let response: PaginatedResponse<i32> = PaginatedResponse::new(vec![1, 2, 3], 100, 1, 10);
        assert_eq!(response.total_pages, 10);
        assert_eq!(response.page, 1);
    }
}

// ============================================================================
// ETL 数据模型
// ============================================================================

/// 执行触发类型
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionTriggerType {
    Manual,
    Scheduled,
    EventDriven,
}

/// ETL 流程
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Pipeline {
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
    pub last_execution_at: Option<DateTime<Utc>>,
    pub last_execution_status: Option<String>,
    pub last_execution_error: Option<String>,
    pub created_by: String,
    pub updated_by: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// ETL 节点
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Node {
    pub id: String,
    pub pipeline_id: String,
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
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// ETL 连线
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Edge {
    pub id: String,
    pub pipeline_id: String,
    pub source_node_id: String,
    pub source_port: Option<String>,
    pub target_node_id: String,
    pub target_port: Option<String>,
    pub config: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// ETL 执行记录
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Execution {
    pub id: String,
    pub pipeline_id: String,
    pub status: String,
    pub trigger_type: String,
    pub triggered_by: Option<String>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub duration_ms: Option<i64>,
    pub records_processed: Option<i64>,
    pub records_succeeded: Option<i64>,
    pub records_failed: Option<i64>,
    pub error_message: Option<String>,
    pub error_stack: Option<String>,
    pub execution_log: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
}

/// 验证结果
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ValidationResult {
    pub is_valid: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}
