//! 仪表板布局与组件管理
//!
//! 支持拖拽式布局、全局筛选器、组件联动等功能

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

use crate::charts::{ChartConfig, ChartType};

/// 仪表板
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dashboard {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub tenant_id: String,
    pub folder_id: Option<String>,
    pub layout: DashboardLayout,
    pub widgets: Vec<Widget>,
    pub global_filters: Vec<GlobalFilter>,
    pub theme: DashboardTheme,
    pub settings: DashboardSettings,
    pub version: i32,
    pub is_published: bool,
    pub created_by: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

impl Dashboard {
    /// 创建新仪表板
    pub fn new(name: String, tenant_id: String, created_by: String) -> Self {
        let now = chrono::Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            name,
            description: None,
            tenant_id,
            folder_id: None,
            layout: DashboardLayout::default(),
            widgets: vec![],
            global_filters: vec![],
            theme: DashboardTheme::default(),
            settings: DashboardSettings::default(),
            version: 1,
            is_published: false,
            created_by,
            created_at: now,
            updated_at: now,
        }
    }

    /// 添加组件
    pub fn add_widget(&mut self, widget: Widget) {
        self.widgets.push(widget);
        self.updated_at = chrono::Utc::now();
    }

    /// 移除组件
    pub fn remove_widget(&mut self, widget_id: &str) -> Option<Widget> {
        if let Some(pos) = self.widgets.iter().position(|w| w.id == widget_id) {
            self.updated_at = chrono::Utc::now();
            Some(self.widgets.remove(pos))
        } else {
            None
        }
    }

    /// 更新组件位置
    pub fn update_widget_position(&mut self, widget_id: &str, position: WidgetPosition) -> bool {
        if let Some(widget) = self.widgets.iter_mut().find(|w| w.id == widget_id) {
            widget.position = position;
            self.updated_at = chrono::Utc::now();
            true
        } else {
            false
        }
    }

    /// 获取组件依赖图（用于联动）
    pub fn get_widget_dependencies(&self) -> HashMap<String, Vec<String>> {
        let mut deps: HashMap<String, Vec<String>> = HashMap::new();

        for widget in &self.widgets {
            if let Some(interactions) = &widget.interactions {
                for interaction in interactions {
                    if let InteractionType::CrossFilter { target_widgets, .. } = &interaction.interaction_type {
                        deps.entry(widget.id.clone())
                            .or_default()
                            .extend(target_widgets.clone());
                    }
                }
            }
        }

        deps
    }

    /// 验证仪表板配置
    pub fn validate(&self) -> Result<(), DashboardValidationError> {
        if self.name.trim().is_empty() {
            return Err(DashboardValidationError::EmptyName);
        }

        // 检查组件位置是否有重叠
        for (i, w1) in self.widgets.iter().enumerate() {
            for w2 in self.widgets.iter().skip(i + 1) {
                if Self::positions_overlap(&w1.position, &w2.position) {
                    return Err(DashboardValidationError::OverlappingWidgets {
                        widget1: w1.id.clone(),
                        widget2: w2.id.clone(),
                    });
                }
            }
        }

        // 检查交叉筛选目标是否存在
        let widget_ids: Vec<&str> = self.widgets.iter().map(|w| w.id.as_str()).collect();
        for widget in &self.widgets {
            if let Some(interactions) = &widget.interactions {
                for interaction in interactions {
                    if let InteractionType::CrossFilter { target_widgets, .. } = &interaction.interaction_type {
                        for target in target_widgets {
                            if !widget_ids.contains(&target.as_str()) {
                                return Err(DashboardValidationError::InvalidTargetWidget {
                                    from_widget: widget.id.clone(),
                                    to_widget: target.clone(),
                                });
                            }
                        }
                    }
                }
            }
        }

        Ok(())
    }

    fn positions_overlap(p1: &WidgetPosition, p2: &WidgetPosition) -> bool {
        let p1_right = p1.x + p1.width;
        let p1_bottom = p1.y + p1.height;
        let p2_right = p2.x + p2.width;
        let p2_bottom = p2.y + p2.height;

        p1.x < p2_right && p1_right > p2.x && p1.y < p2_bottom && p1_bottom > p2.y
    }
}

/// 仪表板布局配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardLayout {
    /// 布局类型
    pub layout_type: LayoutType,
    /// 列数
    pub columns: u32,
    /// 行高
    pub row_height: u32,
    /// 间距
    pub gap: u32,
    /// 内边距
    pub padding: Padding,
}

impl Default for DashboardLayout {
    fn default() -> Self {
        Self {
            layout_type: LayoutType::Grid,
            columns: 12,
            row_height: 80,
            gap: 16,
            padding: Padding::default(),
        }
    }
}

/// 布局类型
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum LayoutType {
    /// 网格布局 - 基于行列的固定网格
    #[default]
    Grid,
    /// 自由布局 - 像素级定位
    Free,
    /// 流式布局 - 自动流动排列
    Flow,
}

/// 内边距
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Padding {
    pub top: u32,
    pub right: u32,
    pub bottom: u32,
    pub left: u32,
}

impl Default for Padding {
    fn default() -> Self {
        Self {
            top: 16,
            right: 16,
            bottom: 16,
            left: 16,
        }
    }
}

/// 仪表板组件
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Widget {
    pub id: String,
    pub name: String,
    pub widget_type: WidgetType,
    pub position: WidgetPosition,
    pub data_config: Option<WidgetDataConfig>,
    pub chart_config: Option<ChartConfig>,
    pub style: WidgetStyle,
    pub interactions: Option<Vec<WidgetInteraction>>,
    pub refresh_interval: Option<u32>,
}

impl Widget {
    /// 创建新组件
    pub fn new(name: String, widget_type: WidgetType, position: WidgetPosition) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name,
            widget_type,
            position,
            data_config: None,
            chart_config: None,
            style: WidgetStyle::default(),
            interactions: None,
            refresh_interval: None,
        }
    }

    /// 创建图表组件
    pub fn chart(
        name: String,
        chart_type: ChartType,
        position: WidgetPosition,
        data_config: WidgetDataConfig,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name,
            widget_type: WidgetType::Chart,
            position,
            data_config: Some(data_config),
            chart_config: Some(chart_type.default_config()),
            style: WidgetStyle::default(),
            interactions: None,
            refresh_interval: None,
        }
    }

    /// 创建文本组件
    pub fn text(content: String, position: WidgetPosition) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name: "文本".to_string(),
            widget_type: WidgetType::Text { content, format: TextFormat::Markdown },
            position,
            data_config: None,
            chart_config: None,
            style: WidgetStyle::default(),
            interactions: None,
            refresh_interval: None,
        }
    }
}

/// 组件类型
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WidgetType {
    /// 图表组件
    Chart,
    /// 文本/富文本组件
    Text {
        content: String,
        format: TextFormat,
    },
    /// 筛选器组件
    Filter {
        filter_type: FilterWidgetType,
        field_id: String,
        default_value: Option<serde_json::Value>,
    },
    /// 图片组件
    Image {
        url: String,
        alt: Option<String>,
    },
    /// 嵌入组件（iframe）
    Embed {
        url: String,
        allow_scripts: bool,
    },
    /// 容器组件（分组）
    Container {
        children: Vec<String>,
        direction: ContainerDirection,
    },
    /// 标签页组件
    Tabs {
        tabs: Vec<TabConfig>,
        active_tab: usize,
    },
}

/// 文本格式
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum TextFormat {
    #[default]
    Plain,
    Markdown,
    Html,
}

/// 筛选器组件类型
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FilterWidgetType {
    Dropdown,
    MultiSelect,
    DateRange,
    DatePicker,
    Slider,
    Input,
    Checkbox,
    Radio,
}

/// 容器方向
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ContainerDirection {
    #[default]
    Horizontal,
    Vertical,
}

/// 标签页配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabConfig {
    pub id: String,
    pub label: String,
    pub widgets: Vec<String>,
}

/// 组件位置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WidgetPosition {
    /// X 坐标（网格模式下为列）
    pub x: u32,
    /// Y 坐标（网格模式下为行）
    pub y: u32,
    /// 宽度（网格模式下为占用列数）
    pub width: u32,
    /// 高度（网格模式下为占用行数）
    pub height: u32,
    /// Z 层级
    pub z_index: Option<i32>,
}

impl WidgetPosition {
    pub fn new(x: u32, y: u32, width: u32, height: u32) -> Self {
        Self {
            x,
            y,
            width,
            height,
            z_index: None,
        }
    }
}

/// 组件数据配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WidgetDataConfig {
    /// 数据集 ID
    pub dataset_id: String,
    /// 维度字段
    pub dimensions: Vec<FieldMapping>,
    /// 度量字段
    pub measures: Vec<FieldMapping>,
    /// 筛选条件
    pub filters: Vec<WidgetFilter>,
    /// 排序规则
    pub sort: Vec<SortConfig>,
    /// 限制条数
    pub limit: Option<u32>,
}

/// 字段映射
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldMapping {
    pub field_id: String,
    pub alias: Option<String>,
    pub aggregation: Option<String>,
    pub format: Option<String>,
}

/// 组件筛选
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WidgetFilter {
    pub field_id: String,
    pub operator: FilterOperator,
    pub value: serde_json::Value,
}

/// 筛选运算符
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FilterOperator {
    Equal,
    NotEqual,
    In,
    NotIn,
    GreaterThan,
    GreaterEqual,
    LessThan,
    LessEqual,
    Between,
    Like,
    IsNull,
    IsNotNull,
}

/// 排序配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SortConfig {
    pub field_id: String,
    pub direction: SortDirection,
}

/// 排序方向
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SortDirection {
    #[default]
    Asc,
    Desc,
}

/// 组件样式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WidgetStyle {
    /// 背景色
    pub background_color: Option<String>,
    /// 边框
    pub border: Option<BorderStyle>,
    /// 圆角
    pub border_radius: Option<u32>,
    /// 阴影
    pub box_shadow: Option<String>,
    /// 内边距
    pub padding: Option<Padding>,
    /// 透明度
    pub opacity: Option<f32>,
}

impl Default for WidgetStyle {
    fn default() -> Self {
        Self {
            background_color: Some("#ffffff".to_string()),
            border: Some(BorderStyle {
                width: 1,
                style: "solid".to_string(),
                color: "#e0e0e0".to_string(),
            }),
            border_radius: Some(8),
            box_shadow: Some("0 2px 4px rgba(0,0,0,0.1)".to_string()),
            padding: Some(Padding {
                top: 16,
                right: 16,
                bottom: 16,
                left: 16,
            }),
            opacity: None,
        }
    }
}

/// 边框样式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BorderStyle {
    pub width: u32,
    pub style: String,
    pub color: String,
}

/// 组件交互
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WidgetInteraction {
    pub trigger: InteractionTrigger,
    pub interaction_type: InteractionType,
}

/// 交互触发器
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InteractionTrigger {
    Click,
    DoubleClick,
    Hover,
    Select,
}

/// 交互类型
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum InteractionType {
    /// 交叉筛选
    CrossFilter {
        source_field: String,
        target_widgets: Vec<String>,
        target_field: Option<String>,
    },
    /// 下钻
    DrillDown {
        drill_fields: Vec<String>,
    },
    /// 跳转
    Navigate {
        url: String,
        open_in_new_tab: bool,
    },
    /// 显示详情
    ShowDetail {
        fields: Vec<String>,
    },
    /// 设置参数
    SetParameter {
        parameter_name: String,
        value_field: String,
    },
}

/// 全局筛选器
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalFilter {
    pub id: String,
    pub name: String,
    pub field_id: String,
    pub filter_type: GlobalFilterType,
    pub default_value: Option<serde_json::Value>,
    pub target_widgets: Vec<String>,
    pub target_field: Option<String>,
}

/// 全局筛选器类型
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GlobalFilterType {
    SingleSelect,
    MultiSelect,
    DateRange,
    NumberRange,
    Text,
}

/// 仪表板主题
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardTheme {
    /// 主题名称
    pub name: String,
    /// 背景色
    pub background_color: String,
    /// 文字颜色
    pub text_color: String,
    /// 主色调
    pub primary_color: String,
    /// 辅助色
    pub secondary_color: String,
    /// 图表颜色
    pub chart_colors: Vec<String>,
    /// 字体
    pub font_family: String,
}

impl Default for DashboardTheme {
    fn default() -> Self {
        Self {
            name: "default".to_string(),
            background_color: "#f5f5f5".to_string(),
            text_color: "#333333".to_string(),
            primary_color: "#0073bb".to_string(),
            secondary_color: "#6c757d".to_string(),
            chart_colors: vec![
                "#5470c6".to_string(),
                "#91cc75".to_string(),
                "#fac858".to_string(),
                "#ee6666".to_string(),
                "#73c0de".to_string(),
            ],
            font_family: "Inter, -apple-system, BlinkMacSystemFont, sans-serif".to_string(),
        }
    }
}

impl DashboardTheme {
    /// 深色主题
    pub fn dark() -> Self {
        Self {
            name: "dark".to_string(),
            background_color: "#1a1a2e".to_string(),
            text_color: "#e0e0e0".to_string(),
            primary_color: "#4fc3f7".to_string(),
            secondary_color: "#90a4ae".to_string(),
            chart_colors: vec![
                "#4fc3f7".to_string(),
                "#81c784".to_string(),
                "#fff176".to_string(),
                "#ef5350".to_string(),
                "#ba68c8".to_string(),
            ],
            font_family: "Inter, -apple-system, BlinkMacSystemFont, sans-serif".to_string(),
        }
    }
}

/// 仪表板设置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardSettings {
    /// 自动刷新间隔（秒）
    pub auto_refresh: Option<u32>,
    /// 允许下载
    pub allow_download: bool,
    /// 允许打印
    pub allow_print: bool,
    /// 允许全屏
    pub allow_fullscreen: bool,
    /// 显示水印
    pub show_watermark: bool,
    /// 水印文字
    pub watermark_text: Option<String>,
    /// 时区
    pub timezone: Option<String>,
}

impl Default for DashboardSettings {
    fn default() -> Self {
        Self {
            auto_refresh: None,
            allow_download: true,
            allow_print: true,
            allow_fullscreen: true,
            show_watermark: false,
            watermark_text: None,
            timezone: None,
        }
    }
}

/// 仪表板验证错误
#[derive(Debug, thiserror::Error)]
pub enum DashboardValidationError {
    #[error("仪表板名称不能为空")]
    EmptyName,
    #[error("组件位置重叠: {widget1} 和 {widget2}")]
    OverlappingWidgets { widget1: String, widget2: String },
    #[error("无效的目标组件: {from_widget} -> {to_widget}")]
    InvalidTargetWidget { from_widget: String, to_widget: String },
    #[error("无效的组件配置: {0}")]
    InvalidWidget(String),
}

/// 仪表板快照（用于版本控制）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardSnapshot {
    pub dashboard_id: String,
    pub version: i32,
    pub snapshot: serde_json::Value,
    pub created_by: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub comment: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dashboard_creation() {
        let dashboard = Dashboard::new(
            "Test Dashboard".to_string(),
            "tenant_1".to_string(),
            "user_1".to_string(),
        );

        assert!(!dashboard.id.is_empty());
        assert_eq!(dashboard.name, "Test Dashboard");
        assert_eq!(dashboard.version, 1);
        assert!(!dashboard.is_published);
    }

    #[test]
    fn test_widget_operations() {
        let mut dashboard = Dashboard::new(
            "Test".to_string(),
            "tenant_1".to_string(),
            "user_1".to_string(),
        );

        let widget = Widget::new(
            "Chart 1".to_string(),
            WidgetType::Chart,
            WidgetPosition::new(0, 0, 6, 4),
        );
        let widget_id = widget.id.clone();

        dashboard.add_widget(widget);
        assert_eq!(dashboard.widgets.len(), 1);

        let removed = dashboard.remove_widget(&widget_id);
        assert!(removed.is_some());
        assert_eq!(dashboard.widgets.len(), 0);
    }

    #[test]
    fn test_position_overlap() {
        let p1 = WidgetPosition::new(0, 0, 6, 4);
        let p2 = WidgetPosition::new(3, 2, 6, 4);
        let p3 = WidgetPosition::new(6, 0, 6, 4);

        assert!(Dashboard::positions_overlap(&p1, &p2));
        assert!(!Dashboard::positions_overlap(&p1, &p3));
    }

    #[test]
    fn test_dashboard_validation() {
        let mut dashboard = Dashboard::new(
            "".to_string(),
            "tenant_1".to_string(),
            "user_1".to_string(),
        );

        assert!(dashboard.validate().is_err());

        dashboard.name = "Valid Name".to_string();
        assert!(dashboard.validate().is_ok());
    }
}
