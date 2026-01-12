/**
 * 图表相关类型定义
 * 对应后端: backend/shared/domain/src/enums/chart_type.rs
 */

// 图表类型 (扩展版)
export type ChartType =
  // 基础图表
  | 'bar'
  | 'bar_stacked'
  | 'bar_horizontal'
  | 'stacked_bar'
  | 'grouped_bar'
  | 'line'
  | 'line_smooth'
  | 'area'
  | 'area_stacked'
  | 'stacked_area'
  | 'pie'
  | 'donut'
  | 'scatter'
  // 高级图表
  | 'heatmap'
  | 'treemap'
  | 'sunburst'
  | 'sankey'
  | 'funnel'
  | 'radar'
  | 'waterfall'
  | 'boxplot'
  | 'histogram'
  | 'bubble'
  | 'parallel'
  | 'calendar'
  // 组合图表
  | 'combo'
  | 'dual_axis'
  // 地图
  | 'choropleth_map'
  | 'bubble_map'
  | 'heatmap_map'
  // 表格
  | 'table'
  | 'pivot_table'
  | 'matrix'
  // KPI
  | 'kpi'
  | 'gauge'
  | 'sparkline'
  // 特殊
  | 'word_cloud'
  | 'timeline'
  | 'network';

// 图表类别
export type ChartCategory =
  | 'basic'
  | 'advanced'
  | 'combo'
  | 'map'
  | 'table'
  | 'kpi'
  | 'special';

// 图表类型信息
export interface ChartTypeInfo {
  type: ChartType;
  category: ChartCategory;
  name: string;
  description: string;
  icon: string;
  supportsMultipleMeasures: boolean;
  requiresGeoData: boolean;
  supportsDrillDown: boolean;
  minDimensions: number;
  maxDimensions: number;
  minMeasures: number;
  maxMeasures: number;
}

// 图表配置
export interface ChartConfig {
  type: ChartType;
  title?: string;
  subtitle?: string;
  // 数据映射
  dimensions: DimensionMapping[];
  measures: MeasureMapping[];
  // 样式配置
  style?: ChartStyleConfig;
  // 交互配置
  interactions?: ChartInteractionConfig;
  // 图例配置
  legend?: LegendConfig;
  showLegend?: boolean;
  // 坐标轴配置
  xAxis?: AxisConfig;
  yAxis?: AxisConfig;
  // 工具提示配置
  tooltip?: TooltipConfig;
  // 特定图表配置
  specificConfig?: Record<string, unknown>;
  // 特定图表类型属性
  horizontal?: boolean;
  stacked?: boolean;
  smooth?: boolean;
  showArea?: boolean;
  donut?: boolean;
  roseType?: boolean;
  showLabel?: boolean;
  showRegression?: boolean;
  radarShape?: string;
  funnelSort?: string;
  funnelOrient?: string;
  gaugeMin?: number;
  gaugeMax?: number;
  unit?: string;
}

// 图表数据
export interface ChartData {
  // 维度数据（可选，用于语义层查询）
  dimensions?: unknown[];
  // 度量数据（可选，用于语义层查询）
  measures?: unknown[];
  // 分类数据（可选，用于柱状图等）
  categories?: string[];
  // 系列数据
  series?: ChartSeries[];
  // 原始数据行
  rows?: unknown[][];
  // 元数据
  metadata?: {
    totalCount?: number;
    truncated?: boolean;
  };
}

// 图表系列
export interface ChartSeries {
  name: string;
  data: number[];
  type?: string;
  color?: string;
}

// 维度映射
export interface DimensionMapping {
  fieldId: string;
  alias?: string;
  dateGranularity?: DateGranularity;
  format?: string;
}

// 度量映射
export interface MeasureMapping {
  fieldId: string;
  alias?: string;
  aggregation: AggregationType;
  format?: string;
  color?: string;
  showLabel?: boolean;
}

// 日期粒度
export type DateGranularity =
  | 'year'
  | 'quarter'
  | 'month'
  | 'week'
  | 'day'
  | 'hour'
  | 'minute';

// 聚合类型
export type AggregationType =
  | 'sum'
  | 'avg'
  | 'count'
  | 'count_distinct'
  | 'min'
  | 'max'
  | 'first'
  | 'last'
  | 'median'
  | 'stddev'
  | 'variance';

// 图表样式配置
export interface ChartStyleConfig {
  colorPalette?: string[];
  backgroundColor?: string;
  borderRadius?: number;
  padding?: number | number[];
  fontFamily?: string;
  fontSize?: number;
  animation?: boolean;
  animationDuration?: number;
}

// 图表交互配置
export interface ChartInteractionConfig {
  enableZoom?: boolean;
  enableBrush?: boolean;
  enableDrillDown?: boolean;
  enableCrossFilter?: boolean;
  clickAction?: ClickAction;
}

// 点击动作
export type ClickAction =
  | 'none'
  | 'drill_down'
  | 'filter'
  | 'navigate'
  | 'custom';

// 图例配置
export interface LegendConfig {
  show?: boolean;
  position?: 'top' | 'bottom' | 'left' | 'right';
  orient?: 'horizontal' | 'vertical';
  itemWidth?: number;
  itemHeight?: number;
  textStyle?: TextStyle;
}

// 坐标轴配置
export interface AxisConfig {
  show?: boolean;
  name?: string;
  nameLocation?: 'start' | 'middle' | 'end';
  type?: 'category' | 'value' | 'time' | 'log';
  min?: number | 'auto';
  max?: number | 'auto';
  inverse?: boolean;
  axisLabel?: AxisLabelConfig;
  axisLine?: LineStyle;
  splitLine?: LineStyle;
}

// 坐标轴标签配置
export interface AxisLabelConfig {
  show?: boolean;
  rotate?: number;
  formatter?: string;
  textStyle?: TextStyle;
}

// 工具提示配置
export interface TooltipConfig {
  show?: boolean;
  trigger?: 'item' | 'axis' | 'none';
  formatter?: string;
  backgroundColor?: string;
  borderColor?: string;
  textStyle?: TextStyle;
}

// 文本样式
export interface TextStyle {
  color?: string;
  fontSize?: number;
  fontWeight?: 'normal' | 'bold' | 'bolder' | 'lighter' | number;
  fontFamily?: string;
}

// 线条样式
export interface LineStyle {
  show?: boolean;
  color?: string;
  width?: number;
  type?: 'solid' | 'dashed' | 'dotted';
}

// 柱状图特定配置
export interface BarChartConfig {
  barWidth?: number | string;
  barGap?: string;
  barCategoryGap?: string;
  showBackground?: boolean;
  stack?: string;
}

// 折线图特定配置
export interface LineChartConfig {
  smooth?: boolean;
  showSymbol?: boolean;
  symbolSize?: number;
  areaStyle?: boolean;
  step?: 'start' | 'middle' | 'end' | false;
}

// 饼图特定配置
export interface PieChartConfig {
  radius?: string | string[];
  center?: string[];
  roseType?: 'radius' | 'area' | false;
  showLabel?: boolean;
  labelPosition?: 'outside' | 'inside' | 'center';
}

// KPI 配置
export interface KpiConfig {
  prefix?: string;
  suffix?: string;
  decimals?: number;
  comparison?: {
    show: boolean;
    fieldId?: string;
    type: 'previous' | 'target' | 'custom';
    format?: 'percentage' | 'absolute';
  };
  sparkline?: {
    show: boolean;
    fieldId?: string;
    type: 'line' | 'bar' | 'area';
  };
}

// 仪表盘配置
export interface GaugeConfig {
  min?: number;
  max?: number;
  splitNumber?: number;
  thresholds?: Array<{
    value: number;
    color: string;
  }>;
  pointer?: {
    show: boolean;
    width: number;
  };
}

// 表格配置
export interface TableConfig {
  showRowNumbers?: boolean;
  pageSize?: number;
  sortable?: boolean;
  filterable?: boolean;
  resizable?: boolean;
  columnWidths?: Record<string, number>;
  conditionalFormatting?: ConditionalFormat[];
}

// 条件格式
export interface ConditionalFormat {
  fieldId: string;
  rules: ConditionalFormatRule[];
}

// 条件格式规则
export interface ConditionalFormatRule {
  condition: 'gt' | 'gte' | 'lt' | 'lte' | 'eq' | 'between' | 'top' | 'bottom';
  value: number | [number, number];
  style: {
    backgroundColor?: string;
    color?: string;
    fontWeight?: string;
    icon?: string;
  };
}

// 图表类型信息映射
export const CHART_TYPE_INFO: Record<ChartType, ChartTypeInfo> = {
  bar: {
    type: 'bar',
    category: 'basic',
    name: '柱状图',
    description: '展示分类数据的对比',
    icon: 'bar-chart',
    supportsMultipleMeasures: true,
    requiresGeoData: false,
    supportsDrillDown: true,
    minDimensions: 1,
    maxDimensions: 2,
    minMeasures: 1,
    maxMeasures: 10,
  },
  bar_stacked: {
    type: 'bar_stacked',
    category: 'basic',
    name: '堆叠柱状图',
    description: '展示构成比例',
    icon: 'stacked-bar-chart',
    supportsMultipleMeasures: true,
    requiresGeoData: false,
    supportsDrillDown: true,
    minDimensions: 1,
    maxDimensions: 2,
    minMeasures: 2,
    maxMeasures: 10,
  },
  bar_horizontal: {
    type: 'bar_horizontal',
    category: 'basic',
    name: '条形图',
    description: '水平展示分类数据对比',
    icon: 'horizontal-bar-chart',
    supportsMultipleMeasures: true,
    requiresGeoData: false,
    supportsDrillDown: true,
    minDimensions: 1,
    maxDimensions: 2,
    minMeasures: 1,
    maxMeasures: 10,
  },
  stacked_bar: {
    type: 'stacked_bar',
    category: 'basic',
    name: '堆叠柱状图',
    description: '展示构成比例',
    icon: 'stacked-bar-chart',
    supportsMultipleMeasures: true,
    requiresGeoData: false,
    supportsDrillDown: true,
    minDimensions: 1,
    maxDimensions: 2,
    minMeasures: 2,
    maxMeasures: 10,
  },
  grouped_bar: {
    type: 'grouped_bar',
    category: 'basic',
    name: '分组柱状图',
    description: '展示分组对比',
    icon: 'grouped-bar-chart',
    supportsMultipleMeasures: true,
    requiresGeoData: false,
    supportsDrillDown: true,
    minDimensions: 2,
    maxDimensions: 2,
    minMeasures: 1,
    maxMeasures: 10,
  },
  line: {
    type: 'line',
    category: 'basic',
    name: '折线图',
    description: '展示趋势变化',
    icon: 'line-chart',
    supportsMultipleMeasures: true,
    requiresGeoData: false,
    supportsDrillDown: true,
    minDimensions: 1,
    maxDimensions: 2,
    minMeasures: 1,
    maxMeasures: 10,
  },
  line_smooth: {
    type: 'line_smooth',
    category: 'basic',
    name: '平滑折线图',
    description: '展示平滑趋势变化',
    icon: 'smooth-line-chart',
    supportsMultipleMeasures: true,
    requiresGeoData: false,
    supportsDrillDown: true,
    minDimensions: 1,
    maxDimensions: 2,
    minMeasures: 1,
    maxMeasures: 10,
  },
  area: {
    type: 'area',
    category: 'basic',
    name: '面积图',
    description: '展示数量随时间的变化',
    icon: 'area-chart',
    supportsMultipleMeasures: true,
    requiresGeoData: false,
    supportsDrillDown: true,
    minDimensions: 1,
    maxDimensions: 2,
    minMeasures: 1,
    maxMeasures: 10,
  },
  area_stacked: {
    type: 'area_stacked',
    category: 'basic',
    name: '堆叠面积图',
    description: '展示构成变化趋势',
    icon: 'stacked-area-chart',
    supportsMultipleMeasures: true,
    requiresGeoData: false,
    supportsDrillDown: true,
    minDimensions: 1,
    maxDimensions: 2,
    minMeasures: 2,
    maxMeasures: 10,
  },
  stacked_area: {
    type: 'stacked_area',
    category: 'basic',
    name: '堆叠面积图',
    description: '展示构成变化趋势',
    icon: 'stacked-area-chart',
    supportsMultipleMeasures: true,
    requiresGeoData: false,
    supportsDrillDown: true,
    minDimensions: 1,
    maxDimensions: 2,
    minMeasures: 2,
    maxMeasures: 10,
  },
  pie: {
    type: 'pie',
    category: 'basic',
    name: '饼图',
    description: '展示占比分布',
    icon: 'pie-chart',
    supportsMultipleMeasures: false,
    requiresGeoData: false,
    supportsDrillDown: true,
    minDimensions: 1,
    maxDimensions: 1,
    minMeasures: 1,
    maxMeasures: 1,
  },
  donut: {
    type: 'donut',
    category: 'basic',
    name: '环形图',
    description: '展示占比分布',
    icon: 'donut-chart',
    supportsMultipleMeasures: false,
    requiresGeoData: false,
    supportsDrillDown: true,
    minDimensions: 1,
    maxDimensions: 1,
    minMeasures: 1,
    maxMeasures: 1,
  },
  scatter: {
    type: 'scatter',
    category: 'basic',
    name: '散点图',
    description: '展示相关性',
    icon: 'scatter-chart',
    supportsMultipleMeasures: true,
    requiresGeoData: false,
    supportsDrillDown: false,
    minDimensions: 0,
    maxDimensions: 1,
    minMeasures: 2,
    maxMeasures: 4,
  },
  heatmap: {
    type: 'heatmap',
    category: 'advanced',
    name: '热力图',
    description: '展示数据密度分布',
    icon: 'heatmap',
    supportsMultipleMeasures: false,
    requiresGeoData: false,
    supportsDrillDown: true,
    minDimensions: 2,
    maxDimensions: 2,
    minMeasures: 1,
    maxMeasures: 1,
  },
  treemap: {
    type: 'treemap',
    category: 'advanced',
    name: '矩形树图',
    description: '展示层次结构',
    icon: 'treemap',
    supportsMultipleMeasures: false,
    requiresGeoData: false,
    supportsDrillDown: true,
    minDimensions: 1,
    maxDimensions: 3,
    minMeasures: 1,
    maxMeasures: 1,
  },
  sunburst: {
    type: 'sunburst',
    category: 'advanced',
    name: '旭日图',
    description: '展示多层级占比',
    icon: 'sunburst',
    supportsMultipleMeasures: false,
    requiresGeoData: false,
    supportsDrillDown: true,
    minDimensions: 2,
    maxDimensions: 5,
    minMeasures: 1,
    maxMeasures: 1,
  },
  sankey: {
    type: 'sankey',
    category: 'advanced',
    name: '桑基图',
    description: '展示流向关系',
    icon: 'sankey',
    supportsMultipleMeasures: false,
    requiresGeoData: false,
    supportsDrillDown: false,
    minDimensions: 2,
    maxDimensions: 2,
    minMeasures: 1,
    maxMeasures: 1,
  },
  funnel: {
    type: 'funnel',
    category: 'advanced',
    name: '漏斗图',
    description: '展示转化过程',
    icon: 'funnel',
    supportsMultipleMeasures: false,
    requiresGeoData: false,
    supportsDrillDown: true,
    minDimensions: 1,
    maxDimensions: 1,
    minMeasures: 1,
    maxMeasures: 1,
  },
  radar: {
    type: 'radar',
    category: 'advanced',
    name: '雷达图',
    description: '展示多维度对比',
    icon: 'radar',
    supportsMultipleMeasures: true,
    requiresGeoData: false,
    supportsDrillDown: false,
    minDimensions: 1,
    maxDimensions: 1,
    minMeasures: 3,
    maxMeasures: 10,
  },
  waterfall: {
    type: 'waterfall',
    category: 'advanced',
    name: '瀑布图',
    description: '展示增减变化',
    icon: 'waterfall',
    supportsMultipleMeasures: false,
    requiresGeoData: false,
    supportsDrillDown: false,
    minDimensions: 1,
    maxDimensions: 1,
    minMeasures: 1,
    maxMeasures: 1,
  },
  boxplot: {
    type: 'boxplot',
    category: 'advanced',
    name: '箱线图',
    description: '展示数据分布',
    icon: 'boxplot',
    supportsMultipleMeasures: true,
    requiresGeoData: false,
    supportsDrillDown: false,
    minDimensions: 1,
    maxDimensions: 1,
    minMeasures: 1,
    maxMeasures: 5,
  },
  histogram: {
    type: 'histogram',
    category: 'advanced',
    name: '直方图',
    description: '展示频率分布',
    icon: 'histogram',
    supportsMultipleMeasures: false,
    requiresGeoData: false,
    supportsDrillDown: false,
    minDimensions: 0,
    maxDimensions: 0,
    minMeasures: 1,
    maxMeasures: 1,
  },
  bubble: {
    type: 'bubble',
    category: 'advanced',
    name: '气泡图',
    description: '展示三维数据关系',
    icon: 'bubble',
    supportsMultipleMeasures: true,
    requiresGeoData: false,
    supportsDrillDown: false,
    minDimensions: 0,
    maxDimensions: 1,
    minMeasures: 3,
    maxMeasures: 4,
  },
  combo: {
    type: 'combo',
    category: 'combo',
    name: '组合图',
    description: '混合多种图表类型',
    icon: 'combo',
    supportsMultipleMeasures: true,
    requiresGeoData: false,
    supportsDrillDown: true,
    minDimensions: 1,
    maxDimensions: 2,
    minMeasures: 2,
    maxMeasures: 10,
  },
  dual_axis: {
    type: 'dual_axis',
    category: 'combo',
    name: '双轴图',
    description: '展示不同量级数据',
    icon: 'dual-axis',
    supportsMultipleMeasures: true,
    requiresGeoData: false,
    supportsDrillDown: true,
    minDimensions: 1,
    maxDimensions: 1,
    minMeasures: 2,
    maxMeasures: 4,
  },
  choropleth_map: {
    type: 'choropleth_map',
    category: 'map',
    name: '地图',
    description: '展示地理分布',
    icon: 'map',
    supportsMultipleMeasures: false,
    requiresGeoData: true,
    supportsDrillDown: true,
    minDimensions: 1,
    maxDimensions: 1,
    minMeasures: 1,
    maxMeasures: 1,
  },
  bubble_map: {
    type: 'bubble_map',
    category: 'map',
    name: '气泡地图',
    description: '展示地理分布和数量',
    icon: 'bubble-map',
    supportsMultipleMeasures: true,
    requiresGeoData: true,
    supportsDrillDown: true,
    minDimensions: 1,
    maxDimensions: 1,
    minMeasures: 1,
    maxMeasures: 2,
  },
  heatmap_map: {
    type: 'heatmap_map',
    category: 'map',
    name: '热力地图',
    description: '展示地理密度分布',
    icon: 'heatmap-map',
    supportsMultipleMeasures: false,
    requiresGeoData: true,
    supportsDrillDown: false,
    minDimensions: 1,
    maxDimensions: 1,
    minMeasures: 1,
    maxMeasures: 1,
  },
  table: {
    type: 'table',
    category: 'table',
    name: '表格',
    description: '展示明细数据',
    icon: 'table',
    supportsMultipleMeasures: true,
    requiresGeoData: false,
    supportsDrillDown: true,
    minDimensions: 0,
    maxDimensions: 10,
    minMeasures: 0,
    maxMeasures: 20,
  },
  pivot_table: {
    type: 'pivot_table',
    category: 'table',
    name: '透视表',
    description: '多维度交叉分析',
    icon: 'pivot-table',
    supportsMultipleMeasures: true,
    requiresGeoData: false,
    supportsDrillDown: true,
    minDimensions: 1,
    maxDimensions: 5,
    minMeasures: 1,
    maxMeasures: 10,
  },
  matrix: {
    type: 'matrix',
    category: 'table',
    name: '矩阵',
    description: '行列交叉展示',
    icon: 'matrix',
    supportsMultipleMeasures: true,
    requiresGeoData: false,
    supportsDrillDown: true,
    minDimensions: 2,
    maxDimensions: 4,
    minMeasures: 1,
    maxMeasures: 5,
  },
  kpi: {
    type: 'kpi',
    category: 'kpi',
    name: 'KPI 卡片',
    description: '展示关键指标',
    icon: 'kpi',
    supportsMultipleMeasures: false,
    requiresGeoData: false,
    supportsDrillDown: false,
    minDimensions: 0,
    maxDimensions: 0,
    minMeasures: 1,
    maxMeasures: 1,
  },
  gauge: {
    type: 'gauge',
    category: 'kpi',
    name: '仪表盘',
    description: '展示进度或状态',
    icon: 'gauge',
    supportsMultipleMeasures: false,
    requiresGeoData: false,
    supportsDrillDown: false,
    minDimensions: 0,
    maxDimensions: 0,
    minMeasures: 1,
    maxMeasures: 1,
  },
  sparkline: {
    type: 'sparkline',
    category: 'kpi',
    name: '迷你图',
    description: '紧凑的趋势展示',
    icon: 'sparkline',
    supportsMultipleMeasures: false,
    requiresGeoData: false,
    supportsDrillDown: false,
    minDimensions: 1,
    maxDimensions: 1,
    minMeasures: 1,
    maxMeasures: 1,
  },
  word_cloud: {
    type: 'word_cloud',
    category: 'special',
    name: '词云',
    description: '展示文本关键词',
    icon: 'word-cloud',
    supportsMultipleMeasures: false,
    requiresGeoData: false,
    supportsDrillDown: false,
    minDimensions: 1,
    maxDimensions: 1,
    minMeasures: 1,
    maxMeasures: 1,
  },
  timeline: {
    type: 'timeline',
    category: 'special',
    name: '时间线',
    description: '展示事件序列',
    icon: 'timeline',
    supportsMultipleMeasures: true,
    requiresGeoData: false,
    supportsDrillDown: false,
    minDimensions: 1,
    maxDimensions: 2,
    minMeasures: 0,
    maxMeasures: 5,
  },
  network: {
    type: 'network',
    category: 'special',
    name: '网络图',
    description: '展示关系网络',
    icon: 'network',
    supportsMultipleMeasures: true,
    requiresGeoData: false,
    supportsDrillDown: false,
    minDimensions: 2,
    maxDimensions: 2,
    minMeasures: 0,
    maxMeasures: 2,
  },
  parallel: {
    type: 'parallel',
    category: 'advanced',
    name: '平行坐标图',
    description: '展示多维数据对比',
    icon: 'parallel',
    supportsMultipleMeasures: true,
    requiresGeoData: false,
    supportsDrillDown: false,
    minDimensions: 0,
    maxDimensions: 1,
    minMeasures: 3,
    maxMeasures: 20,
  },
  calendar: {
    type: 'calendar',
    category: 'advanced',
    name: '日历热力图',
    description: '按日期展示数据热度',
    icon: 'calendar',
    supportsMultipleMeasures: false,
    requiresGeoData: false,
    supportsDrillDown: false,
    minDimensions: 1,
    maxDimensions: 1,
    minMeasures: 1,
    maxMeasures: 1,
  },
};

// 获取图表类型信息
export function getChartTypeInfo(type: ChartType): ChartTypeInfo {
  return CHART_TYPE_INFO[type];
}

// 按类别分组的图表类型
export function getChartTypesByCategory(): Record<ChartCategory, ChartTypeInfo[]> {
  const grouped: Record<ChartCategory, ChartTypeInfo[]> = {
    basic: [],
    advanced: [],
    combo: [],
    map: [],
    table: [],
    kpi: [],
    special: [],
  };

  Object.values(CHART_TYPE_INFO).forEach((info) => {
    grouped[info.category].push(info);
  });

  return grouped;
}
