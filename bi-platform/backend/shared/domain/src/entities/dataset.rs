//! 数据集实体

use chrono::{DateTime, Utc};
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/// 数据集实体
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "datasets")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: String,
    pub tenant_id: String,
    pub workspace_id: String,
    pub name: String,
    #[sea_orm(nullable)]
    pub description: Option<String>,
    pub datasource_id: String,
    #[sea_orm(column_type = "JsonBinary")]
    pub schema_config: Json,
    pub status: DatasetStatus,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 数据集状态
#[derive(Clone, Debug, PartialEq, Eq, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "String(StringLen::N(20))")]
pub enum DatasetStatus {
    #[sea_orm(string_value = "draft")]
    Draft,
    #[sea_orm(string_value = "published")]
    Published,
    #[sea_orm(string_value = "archived")]
    Archived,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}

/// 数据集 Schema 配置
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DatasetSchemaConfig {
    pub tables: Vec<TableConfig>,
    pub relationships: Vec<RelationshipConfig>,
    pub calculated_fields: Vec<CalculatedField>,
}

/// 表配置
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TableConfig {
    pub id: String,
    pub name: String,
    pub source_table: String,
    pub alias: Option<String>,
    pub fields: Vec<FieldConfig>,
}

/// 字段配置
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FieldConfig {
    pub id: String,
    pub name: String,
    pub source_column: String,
    pub display_name: String,
    pub data_type: DataType,
    pub field_type: FieldType,
    #[serde(default)]
    pub aggregation: Option<AggregationType>,
    #[serde(default)]
    pub format: Option<FieldFormat>,
    #[serde(default)]
    pub hidden: bool,
}

/// 数据类型
#[derive(Clone, Debug, Serialize, Deserialize)]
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

/// 字段类型
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FieldType {
    Dimension,
    Measure,
    Attribute,
}

/// 聚合类型
#[derive(Clone, Debug, Serialize, Deserialize)]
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
}

/// 字段格式
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FieldFormat {
    #[serde(rename = "type")]
    pub format_type: FormatType,
    pub pattern: Option<String>,
    pub decimal_places: Option<u8>,
    pub use_grouping: Option<bool>,
    pub prefix: Option<String>,
    pub suffix: Option<String>,
}

/// 格式类型
#[derive(Clone, Debug, Serialize, Deserialize)]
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
    pub id: String,
    pub name: String,
    pub from_table: String,
    pub from_field: String,
    pub to_table: String,
    pub to_field: String,
    pub relationship_type: RelationshipType,
    #[serde(default = "default_true")]
    pub active: bool,
}

fn default_true() -> bool {
    true
}

/// 关系类型
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelationshipType {
    OneToOne,
    OneToMany,
    ManyToOne,
    ManyToMany,
}

/// 计算字段
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CalculatedField {
    pub id: String,
    pub name: String,
    pub display_name: String,
    pub expression: String,
    pub field_type: FieldType,
    pub data_type: DataType,
    #[serde(default)]
    pub format: Option<FieldFormat>,
    #[serde(default)]
    pub description: Option<String>,
}

/// 层次结构
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Hierarchy {
    pub id: String,
    pub name: String,
    pub levels: Vec<HierarchyLevel>,
}

/// 层次结构级别
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HierarchyLevel {
    pub field_id: String,
    pub name: String,
    pub order: u32,
}
