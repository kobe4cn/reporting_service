//! 报表实体

use chrono::{DateTime, Utc};
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/// 报表实体
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "reports")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: String,
    pub tenant_id: String,
    pub workspace_id: String,
    pub name: String,
    #[sea_orm(nullable)]
    pub description: Option<String>,
    pub report_type: ReportType,
    #[sea_orm(column_type = "JsonBinary")]
    pub config: Json,
    #[sea_orm(column_type = "JsonBinary", nullable)]
    pub parameters: Option<Json>,
    #[sea_orm(column_type = "JsonBinary", nullable)]
    pub schedule: Option<Json>,
    pub status: ReportStatus,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 报表类型
#[derive(Clone, Debug, PartialEq, Eq, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "String(StringLen::N(20))")]
pub enum ReportType {
    #[sea_orm(string_value = "paginated")]
    Paginated,
    #[sea_orm(string_value = "interactive")]
    Interactive,
    #[sea_orm(string_value = "embedded")]
    Embedded,
}

/// 报表状态
#[derive(Clone, Debug, PartialEq, Eq, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "String(StringLen::N(20))")]
pub enum ReportStatus {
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

/// 报表配置
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReportConfig {
    pub page_size: PageSize,
    pub orientation: Orientation,
    pub margins: Margins,
    pub header: Option<ReportSection>,
    pub footer: Option<ReportSection>,
    pub sections: Vec<ReportSection>,
}

/// 页面尺寸
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PageSize {
    A4,
    A3,
    Letter,
    Legal,
    Custom { width: f32, height: f32 },
}

/// 页面方向
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Orientation {
    Portrait,
    Landscape,
}

/// 页边距
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Margins {
    pub top: f32,
    pub bottom: f32,
    pub left: f32,
    pub right: f32,
}

/// 报表区域
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReportSection {
    pub id: String,
    pub section_type: SectionType,
    pub content: serde_json::Value,
}

/// 区域类型
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SectionType {
    Text,
    Chart,
    Table,
    Image,
    PageBreak,
}

/// 报表参数
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReportParameter {
    pub id: String,
    pub name: String,
    pub label: String,
    pub data_type: ParameterDataType,
    pub default_value: Option<serde_json::Value>,
    pub required: bool,
    pub options: Option<Vec<ParameterOption>>,
}

/// 参数数据类型
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ParameterDataType {
    String,
    Integer,
    Float,
    Boolean,
    Date,
    DateTime,
    List,
}

/// 参数选项
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ParameterOption {
    pub label: String,
    pub value: serde_json::Value,
}

/// 报表调度
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReportSchedule {
    pub enabled: bool,
    pub cron_expression: String,
    pub timezone: String,
    pub export_format: ExportFormat,
    pub recipients: Vec<Recipient>,
    pub last_run_at: Option<DateTime<Utc>>,
    pub next_run_at: Option<DateTime<Utc>>,
}

/// 导出格式
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExportFormat {
    Pdf,
    Excel,
    Csv,
    Pptx,
    Png,
}

/// 接收人
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Recipient {
    pub recipient_type: RecipientType,
    pub value: String,
}

/// 接收人类型
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RecipientType {
    Email,
    User,
    Group,
    Webhook,
}
