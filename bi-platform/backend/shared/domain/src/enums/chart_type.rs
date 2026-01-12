//! 图表类型枚举

use serde::{Deserialize, Serialize};

/// 图表类型
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChartType {
    // 基础图表
    Bar,
    StackedBar,
    GroupedBar,
    Line,
    Area,
    StackedArea,
    Pie,
    Donut,
    Scatter,

    // 高级图表
    Heatmap,
    Treemap,
    Sunburst,
    Sankey,
    Funnel,
    Radar,
    Waterfall,
    Boxplot,
    Histogram,
    Bubble,

    // 组合图表
    Combo,
    DualAxis,

    // 地图
    ChoroplethMap,
    BubbleMap,
    HeatmapMap,

    // 表格
    Table,
    PivotTable,
    Matrix,

    // KPI
    Kpi,
    Gauge,
    Sparkline,

    // 特殊
    WordCloud,
    Timeline,
    Network,
}

impl ChartType {
    /// 获取图表类别
    pub fn category(&self) -> ChartCategory {
        match self {
            Self::Bar | Self::StackedBar | Self::GroupedBar | Self::Line | Self::Area
            | Self::StackedArea | Self::Pie | Self::Donut | Self::Scatter => ChartCategory::Basic,

            Self::Heatmap | Self::Treemap | Self::Sunburst | Self::Sankey | Self::Funnel
            | Self::Radar | Self::Waterfall | Self::Boxplot | Self::Histogram | Self::Bubble => {
                ChartCategory::Advanced
            }

            Self::Combo | Self::DualAxis => ChartCategory::Combo,

            Self::ChoroplethMap | Self::BubbleMap | Self::HeatmapMap => ChartCategory::Map,

            Self::Table | Self::PivotTable | Self::Matrix => ChartCategory::Table,

            Self::Kpi | Self::Gauge | Self::Sparkline => ChartCategory::Kpi,

            Self::WordCloud | Self::Timeline | Self::Network => ChartCategory::Special,
        }
    }

    /// 是否支持多个度量
    pub fn supports_multiple_measures(&self) -> bool {
        matches!(
            self,
            Self::Bar
                | Self::GroupedBar
                | Self::Line
                | Self::Area
                | Self::Combo
                | Self::DualAxis
                | Self::Radar
                | Self::Table
                | Self::PivotTable
        )
    }

    /// 是否需要地理数据
    pub fn requires_geo_data(&self) -> bool {
        matches!(
            self,
            Self::ChoroplethMap | Self::BubbleMap | Self::HeatmapMap
        )
    }

    /// 是否支持钻取
    pub fn supports_drill_down(&self) -> bool {
        matches!(
            self,
            Self::Bar
                | Self::StackedBar
                | Self::GroupedBar
                | Self::Line
                | Self::Area
                | Self::Pie
                | Self::Donut
                | Self::Treemap
                | Self::Sunburst
                | Self::Table
                | Self::PivotTable
                | Self::ChoroplethMap
        )
    }
}

/// 图表类别
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChartCategory {
    Basic,
    Advanced,
    Combo,
    Map,
    Table,
    Kpi,
    Special,
}
