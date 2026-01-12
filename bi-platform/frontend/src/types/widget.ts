/**
 * Widget 相关类型定义
 */

import type { Position, Size } from './common';
import type { ChartConfig as ChartConfigBase } from './chart';

// Widget 类型
export type WidgetType =
  | 'chart'
  | 'table'
  | 'kpi'
  | 'filter'
  | 'text'
  | 'image'
  | 'container';

// Widget 布局
export interface WidgetLayout {
  id: string;
  type: WidgetType;  // 简化为 type
  widgetType?: WidgetType; // 兼容旧属性
  position: Position;
  size: Size;
  config?: WidgetConfig | Record<string, unknown>;
  datasetId?: string;  // 数据集 ID
  title?: string;      // Widget 标题
  subtitle?: string;   // Widget 副标题
  zIndex?: number;
  locked?: boolean;
}

// Widget 配置联合类型
export type WidgetConfig =
  | ChartWidgetConfig
  | TableWidgetConfig
  | KpiWidgetConfig
  | FilterWidgetConfig
  | TextWidgetConfig
  | ImageWidgetConfig
  | ContainerWidgetConfig;

// 基础 Widget 配置
export interface BaseWidgetConfig {
  title?: string;
  description?: string;
  backgroundColor?: string;
  borderRadius?: number;
  padding?: number;
  shadow?: boolean;
}

// 图表 Widget 配置
export interface ChartWidgetConfig extends BaseWidgetConfig {
  type: 'chart';
  datasetId: string;
  chartConfig: ChartConfigBase;
  refreshInterval?: number;
  enableDrillDown?: boolean;
  drillDownPath?: DrillDownPath[];
}

// 钻取路径
export interface DrillDownPath {
  fieldId: string;
  value: unknown;
  label: string;
}

// 表格 Widget 配置
export interface TableWidgetConfig extends BaseWidgetConfig {
  type: 'table';
  datasetId: string;
  columns: TableColumn[];
  pageSize?: number;
  sortable?: boolean;
  filterable?: boolean;
  exportable?: boolean;
}

// 表格列
export interface TableColumn {
  fieldId: string;
  label: string;
  width?: number;
  align?: 'left' | 'center' | 'right';
  format?: string;
  sortable?: boolean;
  filterable?: boolean;
}

// KPI Widget 配置
export interface KpiWidgetConfig extends BaseWidgetConfig {
  type: 'kpi';
  datasetId: string;
  measureFieldId: string;
  aggregation: string;
  prefix?: string;
  suffix?: string;
  decimals?: number;
  comparison?: KpiComparison;
  sparkline?: KpiSparkline;
  thresholds?: KpiThreshold[];
}

// KPI 对比配置
export interface KpiComparison {
  enabled: boolean;
  type: 'previous_period' | 'same_period_last_year' | 'target' | 'custom';
  targetValue?: number;
  fieldId?: string;
  showPercentage?: boolean;
  showAbsolute?: boolean;
  invertColors?: boolean;
}

// KPI 迷你图配置
export interface KpiSparkline {
  enabled: boolean;
  type: 'line' | 'bar' | 'area';
  fieldId: string;
  dateFieldId: string;
  periods?: number;
  color?: string;
}

// KPI 阈值
export interface KpiThreshold {
  value: number;
  color: string;
  label?: string;
}

// 过滤器 Widget 配置
export interface FilterWidgetConfig extends BaseWidgetConfig {
  type: 'filter';
  filterType: FilterType;
  datasetId: string;
  fieldId: string;
  label?: string;
  placeholder?: string;
  defaultValue?: unknown;
  allowMultiple?: boolean;
  required?: boolean;
  cascadeFrom?: string;
  targetWidgets?: string[];
  options?: FilterOption[];
}

// 过滤器类型
export type FilterType =
  | 'dropdown'
  | 'multi_select'
  | 'date_picker'
  | 'date_range'
  | 'slider'
  | 'range_slider'
  | 'search'
  | 'tree'
  | 'checkbox'
  | 'radio';

// 过滤器选项
export interface FilterOption {
  label: string;
  value: unknown;
  count?: number;
  children?: FilterOption[];
}

// 文本 Widget 配置
export interface TextWidgetConfig extends BaseWidgetConfig {
  type: 'text';
  content: string;
  format: 'plain' | 'markdown' | 'html';
  fontSize?: number;
  fontWeight?: 'normal' | 'bold';
  textAlign?: 'left' | 'center' | 'right';
  color?: string;
  lineHeight?: number;
}

// 图片 Widget 配置
export interface ImageWidgetConfig extends BaseWidgetConfig {
  type: 'image';
  src: string;
  alt?: string;
  fit: 'contain' | 'cover' | 'fill' | 'none';
  link?: string;
}

// 容器 Widget 配置
export interface ContainerWidgetConfig extends BaseWidgetConfig {
  type: 'container';
  layout: 'horizontal' | 'vertical' | 'grid';
  gap?: number;
  children?: string[];
}

// Widget 数据
export interface WidgetData {
  widgetId: string;
  loading: boolean;
  error?: string;
  data?: unknown;
  lastUpdated?: string;
}

// Widget 事件
export interface WidgetEvent {
  type: 'click' | 'drill_down' | 'filter' | 'refresh' | 'resize' | 'move';
  widgetId: string;
  payload?: unknown;
}

// Widget 交互
export interface WidgetInteraction {
  sourceWidgetId: string;
  targetWidgetId: string;
  interactionType: 'filter' | 'highlight' | 'drill_down';
  fieldMapping?: Record<string, string>;
}

// 筛选值类型
export interface FilterValue {
  selected?: string;
  selectedMultiple?: string[];
  dateRange?: {
    startDate: string;
    endDate: string;
    relative?: string;
  };
  searchText?: string;
  rangeValue?: {
    min: number;
    max: number;
  };
}

// 仪表板筛选器（用于筛选器栏组件）
export interface DashboardFilter {
  id: string;
  field: string;
  label?: string;
  type: 'select' | 'multiselect' | 'dateRange' | 'search';
  placeholder?: string;
  options?: Array<{
    label: string;
    value: string;
  }>;
  defaultValue?: FilterValue;
}

// 简化的配置类型别名（用于 Widget 组件）
export type ChartConfig = ChartWidgetConfig['chartConfig'] & {
  chartType?: string;
  showLegend?: boolean;
  showLabel?: boolean;
  smooth?: boolean;
  stacked?: boolean;
  horizontal?: boolean;
  donut?: boolean;
  roseType?: string;
  showArea?: boolean;
  showRegression?: boolean;
  radarShape?: 'polygon' | 'circle';
  funnelSort?: 'ascending' | 'descending' | 'none';
  funnelOrient?: 'vertical' | 'horizontal';
  gaugeMin?: number;
  gaugeMax?: number;
  unit?: string;
  showProgress?: boolean;
};

export type TableConfig = Omit<TableWidgetConfig, 'type' | 'datasetId'> & {
  columns?: Array<{
    field: string;
    header?: string;
    width?: number;
    sortable?: boolean;
  }>;
  selectable?: boolean;
};

export type KPIConfig = Omit<KpiWidgetConfig, 'type' | 'datasetId'> & {
  unit?: string;
  precision?: number;
  prefix?: string;
  suffix?: string;
  icon?: string;
  color?: string;
  showSparkline?: boolean;
  sparklineType?: 'line' | 'bar' | 'area';
  trendLabel?: string;
};

export type TextConfig = Omit<TextWidgetConfig, 'type'> & {
  padding?: number;
  backgroundColor?: string;
  textColor?: string;
  fontStyle?: 'normal' | 'italic';
};

export type ImageConfig = Omit<ImageWidgetConfig, 'type'> & {
  objectFit?: 'contain' | 'cover' | 'fill' | 'none';
  padding?: number;
  borderRadius?: number;
};

export type FilterConfig = Omit<FilterWidgetConfig, 'type'> & {
  filterType?: 'select' | 'multiselect' | 'dateRange' | 'search';
};

// Widget 模板
export interface WidgetTemplate {
  id: string;
  name: string;
  description: string;
  category: string;
  thumbnail: string;
  widgetType: WidgetType;
  defaultConfig: Partial<WidgetConfig>;
  tags?: string[];
}

// 预定义 Widget 模板
export const WIDGET_TEMPLATES: WidgetTemplate[] = [
  {
    id: 'bar-chart',
    name: '柱状图',
    description: '展示分类数据对比',
    category: '基础图表',
    thumbnail: '/templates/bar-chart.png',
    widgetType: 'chart',
    defaultConfig: {
      type: 'chart',
      chartConfig: {
        type: 'bar',
        dimensions: [],
        measures: [],
      },
    },
    tags: ['图表', '对比'],
  },
  {
    id: 'line-chart',
    name: '折线图',
    description: '展示趋势变化',
    category: '基础图表',
    thumbnail: '/templates/line-chart.png',
    widgetType: 'chart',
    defaultConfig: {
      type: 'chart',
      chartConfig: {
        type: 'line',
        dimensions: [],
        measures: [],
      },
    },
    tags: ['图表', '趋势'],
  },
  {
    id: 'pie-chart',
    name: '饼图',
    description: '展示占比分布',
    category: '基础图表',
    thumbnail: '/templates/pie-chart.png',
    widgetType: 'chart',
    defaultConfig: {
      type: 'chart',
      chartConfig: {
        type: 'pie',
        dimensions: [],
        measures: [],
      },
    },
    tags: ['图表', '占比'],
  },
  {
    id: 'kpi-card',
    name: 'KPI 卡片',
    description: '展示关键指标',
    category: 'KPI',
    thumbnail: '/templates/kpi-card.png',
    widgetType: 'kpi',
    defaultConfig: {
      type: 'kpi',
      decimals: 0,
    },
    tags: ['KPI', '指标'],
  },
  {
    id: 'data-table',
    name: '数据表格',
    description: '展示明细数据',
    category: '表格',
    thumbnail: '/templates/data-table.png',
    widgetType: 'table',
    defaultConfig: {
      type: 'table',
      columns: [],
      pageSize: 10,
      sortable: true,
    },
    tags: ['表格', '明细'],
  },
  {
    id: 'dropdown-filter',
    name: '下拉筛选器',
    description: '单选筛选',
    category: '筛选器',
    thumbnail: '/templates/dropdown-filter.png',
    widgetType: 'filter',
    defaultConfig: {
      type: 'filter',
      filterType: 'dropdown',
    },
    tags: ['筛选器'],
  },
  {
    id: 'date-range-filter',
    name: '日期范围筛选器',
    description: '日期范围选择',
    category: '筛选器',
    thumbnail: '/templates/date-range-filter.png',
    widgetType: 'filter',
    defaultConfig: {
      type: 'filter',
      filterType: 'date_range',
    },
    tags: ['筛选器', '日期'],
  },
  {
    id: 'text-box',
    name: '文本框',
    description: '显示文本内容',
    category: '内容',
    thumbnail: '/templates/text-box.png',
    widgetType: 'text',
    defaultConfig: {
      type: 'text',
      content: '',
      format: 'markdown',
    },
    tags: ['文本'],
  },
];

// 获取 Widget 模板
export function getWidgetTemplates(category?: string): WidgetTemplate[] {
  if (!category) {
    return WIDGET_TEMPLATES;
  }
  return WIDGET_TEMPLATES.filter((t) => t.category === category);
}

// 创建默认 Widget
export function createDefaultWidget(
  widgetType: WidgetType,
  position: Position,
  size?: Partial<Size>
): WidgetLayout {
  const defaultSizes: Record<WidgetType, Size> = {
    chart: { width: 6, height: 4 },
    table: { width: 8, height: 6 },
    kpi: { width: 3, height: 2 },
    filter: { width: 3, height: 1 },
    text: { width: 4, height: 2 },
    image: { width: 4, height: 3 },
    container: { width: 12, height: 6 },
  };

  const defaultConfig: Record<WidgetType, WidgetConfig> = {
    chart: {
      type: 'chart',
      datasetId: '',
      chartConfig: {
        type: 'bar',
        dimensions: [],
        measures: [],
      },
    },
    table: {
      type: 'table',
      datasetId: '',
      columns: [],
      pageSize: 10,
    },
    kpi: {
      type: 'kpi',
      datasetId: '',
      measureFieldId: '',
      aggregation: 'sum',
    },
    filter: {
      type: 'filter',
      filterType: 'dropdown',
      datasetId: '',
      fieldId: '',
    },
    text: {
      type: 'text',
      content: '双击编辑文本',
      format: 'markdown',
    },
    image: {
      type: 'image',
      src: '',
      fit: 'contain',
    },
    container: {
      type: 'container',
      layout: 'horizontal',
      children: [],
    },
  };

  return {
    id: `widget_${Date.now()}_${Math.random().toString(36).substr(2, 9)}`,
    type: widgetType,
    widgetType,
    position,
    size: { ...defaultSizes[widgetType], ...size },
    config: defaultConfig[widgetType],
  };
}
