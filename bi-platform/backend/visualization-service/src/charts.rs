//! 图表类型定义与渲染配置
//!
//! 支持多种图表类型，每种类型有其特定的配置选项和数据格式要求

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 图表类型枚举
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ChartType {
    /// 折线图 - 适合展示时间序列趋势
    Line,
    /// 柱状图 - 适合比较不同类别的数值
    Bar,
    /// 饼图 - 适合展示占比分布
    Pie,
    /// 环形图 - 饼图的变体，中心可显示汇总数据
    Donut,
    /// 面积图 - 折线图的填充变体
    Area,
    /// 散点图 - 适合展示两个变量之间的关系
    Scatter,
    /// 热力图 - 适合展示矩阵数据的密度分布
    Heatmap,
    /// 地图 - 地理数据可视化
    Map,
    /// 表格 - 数据表格展示
    Table,
    /// 指标卡 - 单一数值展示
    Metric,
    /// 仪表盘 - 进度或目标完成度
    Gauge,
    /// 漏斗图 - 转化流程展示
    Funnel,
    /// 雷达图 - 多维度对比
    Radar,
    /// 树图 - 层级数据展示
    Treemap,
    /// 桑基图 - 流量流向展示
    Sankey,
    /// 组合图 - 多种图表类型组合
    Combo,
}

impl ChartType {
    /// 获取图表类型的默认配置
    pub fn default_config(&self) -> ChartConfig {
        match self {
            ChartType::Line => ChartConfig {
                chart_type: self.clone(),
                title: None,
                subtitle: None,
                legend: Some(LegendConfig::default()),
                tooltip: Some(TooltipConfig::default()),
                axis: Some(AxisConfig::default()),
                series: vec![],
                colors: None,
                animation: Some(AnimationConfig::default()),
                interaction: Some(InteractionConfig::default()),
                responsive: true,
                custom_options: HashMap::new(),
            },
            ChartType::Bar => ChartConfig {
                chart_type: self.clone(),
                title: None,
                subtitle: None,
                legend: Some(LegendConfig::default()),
                tooltip: Some(TooltipConfig::default()),
                axis: Some(AxisConfig::default()),
                series: vec![],
                colors: None,
                animation: Some(AnimationConfig::default()),
                interaction: Some(InteractionConfig::default()),
                responsive: true,
                custom_options: HashMap::new(),
            },
            ChartType::Pie | ChartType::Donut => ChartConfig {
                chart_type: self.clone(),
                title: None,
                subtitle: None,
                legend: Some(LegendConfig {
                    show: true,
                    position: LegendPosition::Right,
                    ..Default::default()
                }),
                tooltip: Some(TooltipConfig::default()),
                axis: None,
                series: vec![],
                colors: None,
                animation: Some(AnimationConfig::default()),
                interaction: Some(InteractionConfig::default()),
                responsive: true,
                custom_options: HashMap::new(),
            },
            ChartType::Metric => ChartConfig {
                chart_type: self.clone(),
                title: None,
                subtitle: None,
                legend: None,
                tooltip: None,
                axis: None,
                series: vec![],
                colors: None,
                animation: None,
                interaction: None,
                responsive: true,
                custom_options: HashMap::new(),
            },
            ChartType::Table => ChartConfig {
                chart_type: self.clone(),
                title: None,
                subtitle: None,
                legend: None,
                tooltip: None,
                axis: None,
                series: vec![],
                colors: None,
                animation: None,
                interaction: Some(InteractionConfig {
                    drill_down: false,
                    cross_filter: false,
                    click_action: None,
                    hover_highlight: false,
                    selection_mode: Some(SelectionMode::Row),
                }),
                responsive: true,
                custom_options: HashMap::new(),
            },
            _ => ChartConfig {
                chart_type: self.clone(),
                title: None,
                subtitle: None,
                legend: Some(LegendConfig::default()),
                tooltip: Some(TooltipConfig::default()),
                axis: Some(AxisConfig::default()),
                series: vec![],
                colors: None,
                animation: Some(AnimationConfig::default()),
                interaction: Some(InteractionConfig::default()),
                responsive: true,
                custom_options: HashMap::new(),
            },
        }
    }

    /// 验证数据是否符合图表类型要求
    pub fn validate_data(&self, data: &ChartData) -> Result<(), ChartValidationError> {
        match self {
            ChartType::Pie | ChartType::Donut | ChartType::Funnel => {
                // 需要至少一个维度和一个度量
                if data.dimensions.is_empty() {
                    return Err(ChartValidationError::MissingDimension);
                }
                if data.measures.is_empty() {
                    return Err(ChartValidationError::MissingMeasure);
                }
            }
            ChartType::Scatter => {
                // 需要至少两个度量作为 X 和 Y 轴
                if data.measures.len() < 2 {
                    return Err(ChartValidationError::InsufficientMeasures {
                        required: 2,
                        actual: data.measures.len(),
                    });
                }
            }
            ChartType::Map => {
                // 需要地理位置字段
                if data.geo_field.is_none() {
                    return Err(ChartValidationError::MissingGeoField);
                }
            }
            ChartType::Metric | ChartType::Gauge => {
                // 需要至少一个度量
                if data.measures.is_empty() {
                    return Err(ChartValidationError::MissingMeasure);
                }
            }
            _ => {
                // 通用验证：至少需要一些数据
                if data.dimensions.is_empty() && data.measures.is_empty() {
                    return Err(ChartValidationError::EmptyData);
                }
            }
        }
        Ok(())
    }
}

/// 图表配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChartConfig {
    /// 图表类型
    pub chart_type: ChartType,
    /// 标题
    pub title: Option<TitleConfig>,
    /// 副标题
    pub subtitle: Option<String>,
    /// 图例配置
    pub legend: Option<LegendConfig>,
    /// 提示框配置
    pub tooltip: Option<TooltipConfig>,
    /// 坐标轴配置
    pub axis: Option<AxisConfig>,
    /// 系列配置
    pub series: Vec<SeriesConfig>,
    /// 颜色主题
    pub colors: Option<Vec<String>>,
    /// 动画配置
    pub animation: Option<AnimationConfig>,
    /// 交互配置
    pub interaction: Option<InteractionConfig>,
    /// 是否响应式
    pub responsive: bool,
    /// 自定义选项
    #[serde(flatten)]
    pub custom_options: HashMap<String, serde_json::Value>,
}

/// 标题配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TitleConfig {
    pub text: String,
    pub align: TextAlign,
    pub style: Option<TextStyle>,
}

/// 文本对齐
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum TextAlign {
    Left,
    #[default]
    Center,
    Right,
}

/// 文本样式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextStyle {
    pub font_size: Option<u32>,
    pub font_weight: Option<String>,
    pub color: Option<String>,
}

/// 图例配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LegendConfig {
    pub show: bool,
    pub position: LegendPosition,
    pub orientation: Orientation,
    pub item_gap: Option<u32>,
}

impl Default for LegendConfig {
    fn default() -> Self {
        Self {
            show: true,
            position: LegendPosition::Bottom,
            orientation: Orientation::Horizontal,
            item_gap: Some(10),
        }
    }
}

/// 图例位置
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum LegendPosition {
    Top,
    #[default]
    Bottom,
    Left,
    Right,
}

/// 方向
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Orientation {
    #[default]
    Horizontal,
    Vertical,
}

/// 提示框配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TooltipConfig {
    pub show: bool,
    pub trigger: TooltipTrigger,
    pub formatter: Option<String>,
}

impl Default for TooltipConfig {
    fn default() -> Self {
        Self {
            show: true,
            trigger: TooltipTrigger::Item,
            formatter: None,
        }
    }
}

/// 提示框触发方式
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum TooltipTrigger {
    #[default]
    Item,
    Axis,
    None,
}

/// 坐标轴配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AxisConfig {
    pub x_axis: Option<SingleAxisConfig>,
    pub y_axis: Option<SingleAxisConfig>,
}

impl Default for AxisConfig {
    fn default() -> Self {
        Self {
            x_axis: Some(SingleAxisConfig::default()),
            y_axis: Some(SingleAxisConfig::default()),
        }
    }
}

/// 单轴配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SingleAxisConfig {
    pub show: bool,
    pub label: Option<String>,
    pub axis_type: AxisType,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub grid_lines: bool,
}

impl Default for SingleAxisConfig {
    fn default() -> Self {
        Self {
            show: true,
            label: None,
            axis_type: AxisType::Category,
            min: None,
            max: None,
            grid_lines: true,
        }
    }
}

/// 坐标轴类型
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum AxisType {
    #[default]
    Category,
    Value,
    Time,
    Log,
}

/// 系列配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeriesConfig {
    pub name: String,
    pub field: String,
    pub series_type: Option<ChartType>,
    pub color: Option<String>,
    pub stack: Option<String>,
    pub area_style: Option<AreaStyle>,
    pub line_style: Option<LineStyle>,
    pub label: Option<LabelConfig>,
}

/// 面积样式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AreaStyle {
    pub opacity: f32,
    pub color: Option<String>,
}

/// 线条样式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LineStyle {
    pub width: u32,
    pub line_type: LineType,
    pub color: Option<String>,
}

/// 线条类型
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum LineType {
    #[default]
    Solid,
    Dashed,
    Dotted,
}

/// 标签配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LabelConfig {
    pub show: bool,
    pub position: LabelPosition,
    pub formatter: Option<String>,
}

/// 标签位置
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum LabelPosition {
    #[default]
    Top,
    Bottom,
    Left,
    Right,
    Inside,
    Outside,
}

/// 动画配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnimationConfig {
    pub enabled: bool,
    pub duration: u32,
    pub easing: EasingType,
}

impl Default for AnimationConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            duration: 500,
            easing: EasingType::EaseOut,
        }
    }
}

/// 缓动类型
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum EasingType {
    Linear,
    EaseIn,
    #[default]
    EaseOut,
    EaseInOut,
    Bounce,
}

/// 交互配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InteractionConfig {
    /// 下钻功能
    pub drill_down: bool,
    /// 交叉筛选
    pub cross_filter: bool,
    /// 点击动作
    pub click_action: Option<ClickAction>,
    /// 悬停高亮
    pub hover_highlight: bool,
    /// 选择模式
    pub selection_mode: Option<SelectionMode>,
}

impl Default for InteractionConfig {
    fn default() -> Self {
        Self {
            drill_down: false,
            cross_filter: false,
            click_action: None,
            hover_highlight: true,
            selection_mode: None,
        }
    }
}

/// 点击动作
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClickAction {
    /// 跳转 URL
    Navigate { url: String },
    /// 筛选其他组件
    Filter { target_widgets: Vec<String> },
    /// 显示详情
    ShowDetail,
    /// 自定义事件
    CustomEvent { event_name: String },
}

/// 选择模式
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SelectionMode {
    Single,
    Multiple,
    Row,
    Cell,
}

/// 图表数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChartData {
    /// 维度字段
    pub dimensions: Vec<DataField>,
    /// 度量字段
    pub measures: Vec<DataField>,
    /// 地理字段
    pub geo_field: Option<GeoField>,
    /// 数据行
    pub rows: Vec<Vec<serde_json::Value>>,
}

/// 数据字段
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataField {
    pub field_id: String,
    pub name: String,
    pub data_type: DataType,
    pub aggregation: Option<Aggregation>,
    pub format: Option<FormatConfig>,
}

/// 数据类型
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DataType {
    String,
    Number,
    Date,
    Boolean,
}

/// 聚合函数
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Aggregation {
    Sum,
    Avg,
    Count,
    Min,
    Max,
    CountDistinct,
}

/// 格式配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FormatConfig {
    /// 数字格式
    pub number_format: Option<NumberFormat>,
    /// 日期格式
    pub date_format: Option<String>,
    /// 前缀
    pub prefix: Option<String>,
    /// 后缀
    pub suffix: Option<String>,
}

/// 数字格式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NumberFormat {
    pub decimal_places: u8,
    pub use_thousand_separator: bool,
    pub percentage: bool,
}

/// 地理字段
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeoField {
    pub field_id: String,
    pub geo_type: GeoType,
    pub latitude_field: Option<String>,
    pub longitude_field: Option<String>,
}

/// 地理类型
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GeoType {
    Country,
    Province,
    City,
    Coordinates,
}

/// 图表验证错误
#[derive(Debug, thiserror::Error)]
pub enum ChartValidationError {
    #[error("缺少维度字段")]
    MissingDimension,
    #[error("缺少度量字段")]
    MissingMeasure,
    #[error("度量字段不足: 需要 {required} 个，实际 {actual} 个")]
    InsufficientMeasures { required: usize, actual: usize },
    #[error("缺少地理字段")]
    MissingGeoField,
    #[error("数据为空")]
    EmptyData,
    #[error("无效的配置: {0}")]
    InvalidConfig(String),
}

/// 预定义颜色主题
pub struct ColorThemes;

impl ColorThemes {
    /// 默认主题
    pub fn default() -> Vec<String> {
        vec![
            "#5470c6".to_string(),
            "#91cc75".to_string(),
            "#fac858".to_string(),
            "#ee6666".to_string(),
            "#73c0de".to_string(),
            "#3ba272".to_string(),
            "#fc8452".to_string(),
            "#9a60b4".to_string(),
        ]
    }

    /// 企业蓝主题
    pub fn corporate_blue() -> Vec<String> {
        vec![
            "#0073bb".to_string(),
            "#2ea3f2".to_string(),
            "#5fc3e4".to_string(),
            "#8dd3c7".to_string(),
            "#ffffb3".to_string(),
            "#bebada".to_string(),
        ]
    }

    /// 暖色主题
    pub fn warm() -> Vec<String> {
        vec![
            "#ff7f50".to_string(),
            "#ff6347".to_string(),
            "#ffa500".to_string(),
            "#ffb347".to_string(),
            "#ffd700".to_string(),
            "#f4a460".to_string(),
        ]
    }

    /// 冷色主题
    pub fn cool() -> Vec<String> {
        vec![
            "#4682b4".to_string(),
            "#5f9ea0".to_string(),
            "#6495ed".to_string(),
            "#00ced1".to_string(),
            "#48d1cc".to_string(),
            "#87ceeb".to_string(),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chart_type_default_config() {
        let line_config = ChartType::Line.default_config();
        assert!(line_config.legend.is_some());
        assert!(line_config.tooltip.is_some());
        assert!(line_config.axis.is_some());

        let metric_config = ChartType::Metric.default_config();
        assert!(metric_config.legend.is_none());
        assert!(metric_config.axis.is_none());
    }

    #[test]
    fn test_chart_data_validation() {
        let pie_chart = ChartType::Pie;

        // 空数据应该失败
        let empty_data = ChartData {
            dimensions: vec![],
            measures: vec![],
            geo_field: None,
            rows: vec![],
        };
        assert!(pie_chart.validate_data(&empty_data).is_err());

        // 有维度和度量应该成功
        let valid_data = ChartData {
            dimensions: vec![DataField {
                field_id: "category".to_string(),
                name: "Category".to_string(),
                data_type: DataType::String,
                aggregation: None,
                format: None,
            }],
            measures: vec![DataField {
                field_id: "value".to_string(),
                name: "Value".to_string(),
                data_type: DataType::Number,
                aggregation: Some(Aggregation::Sum),
                format: None,
            }],
            geo_field: None,
            rows: vec![],
        };
        assert!(pie_chart.validate_data(&valid_data).is_ok());
    }
}
