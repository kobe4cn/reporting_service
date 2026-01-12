//! 仪表板实体

use chrono::{DateTime, Utc};
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/// 仪表板实体
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "dashboards")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: String,
    pub tenant_id: String,
    pub workspace_id: String,
    pub name: String,
    #[sea_orm(nullable)]
    pub description: Option<String>,
    #[sea_orm(column_type = "JsonBinary")]
    pub layout: Json,
    #[sea_orm(column_type = "JsonBinary", nullable)]
    pub filters: Option<Json>,
    #[sea_orm(column_type = "JsonBinary", nullable)]
    pub theme: Option<Json>,
    pub status: DashboardStatus,
    #[sea_orm(nullable)]
    pub thumbnail_url: Option<String>,
    pub version: i32,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[sea_orm(nullable)]
    pub published_at: Option<DateTime<Utc>>,
}

/// 仪表板状态
#[derive(Clone, Debug, PartialEq, Eq, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "String(StringLen::N(20))")]
pub enum DashboardStatus {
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

/// 仪表板布局配置
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DashboardLayout {
    pub layout_type: LayoutType,
    pub columns: u32,
    pub row_height: u32,
    pub widgets: Vec<WidgetLayout>,
}

/// 布局类型
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LayoutType {
    Grid,
    Free,
    Responsive,
}

/// Widget 布局
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WidgetLayout {
    pub id: String,
    pub widget_type: WidgetType,
    pub position: Position,
    pub size: Size,
    pub config: serde_json::Value,
}

/// Widget 类型
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WidgetType {
    Chart,
    Table,
    Kpi,
    Filter,
    Text,
    Image,
    Container,
}

/// 位置
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

/// 尺寸
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}

/// 仪表板过滤器配置
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DashboardFilters {
    pub filters: Vec<FilterConfig>,
    pub cross_filter_enabled: bool,
}

/// 过滤器配置
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FilterConfig {
    pub id: String,
    pub name: String,
    pub filter_type: FilterType,
    pub field_id: String,
    pub dataset_id: String,
    #[serde(default)]
    pub default_value: Option<serde_json::Value>,
    #[serde(default)]
    pub allow_multiple: bool,
    #[serde(default)]
    pub required: bool,
    pub target_widgets: Vec<String>,
}

/// 过滤器类型
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FilterType {
    Dropdown,
    MultiSelect,
    DateRange,
    DatePicker,
    Slider,
    RangeSlider,
    Search,
    Tree,
}

/// 仪表板主题
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DashboardTheme {
    pub name: String,
    pub colors: ThemeColors,
    pub typography: Typography,
    #[serde(default)]
    pub custom_css: Option<String>,
}

/// 主题颜色
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ThemeColors {
    pub primary: String,
    pub secondary: String,
    pub background: String,
    pub surface: String,
    pub text: String,
    pub chart_palette: Vec<String>,
}

/// 排版
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Typography {
    pub font_family: String,
    pub title_size: u32,
    pub body_size: u32,
}
