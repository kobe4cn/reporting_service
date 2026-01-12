/**
 * InsightFlow 嵌入式分析 SDK 类型定义
 * 为嵌入式仪表板、图表和表格提供完整的类型支持
 */

import type React from 'react';
import type { ChartType, ChartConfig } from '@/types/chart';
import type { DashboardTheme, ThemeColors, Typography } from '@/types/dashboard';

// ============================================================================
// 核心配置类型
// ============================================================================

/**
 * SDK 初始化配置
 */
export interface InsightFlowSDKConfig {
  /** 嵌入令牌，用于身份验证 */
  token: string;
  /** API 基础 URL */
  baseUrl?: string;
  /** 租户 ID */
  tenantId?: string;
  /** 语言设置 */
  locale?: SupportedLocale;
  /** 调试模式 */
  debug?: boolean;
}

/**
 * 支持的语言
 */
export type SupportedLocale = 'zh-CN' | 'en-US' | 'ja-JP';

/**
 * 嵌入配置基类
 */
export interface EmbedConfigBase {
  /** 嵌入令牌 */
  token: string;
  /** 主题配置 */
  theme?: EmbedThemeConfig;
  /** 加载完成回调 */
  onLoad?: () => void;
  /** 错误回调 */
  onError?: (error: EmbedError) => void;
  /** 交互回调 */
  onInteract?: (event: InteractionEvent) => void;
  /** RLS 上下文 - 行级安全过滤条件 */
  rlsContext?: RLSContext;
  /** 白标配置 */
  whiteLabel?: WhiteLabelConfig;
  /** 响应式配置 */
  responsive?: ResponsiveConfig;
  /** 是否自动刷新 */
  autoRefresh?: boolean;
  /** 自动刷新间隔（毫秒） */
  refreshInterval?: number;
}

/**
 * 仪表板嵌入配置
 */
export interface DashboardEmbedConfig extends EmbedConfigBase {
  /** 仪表板 ID */
  dashboardId: string;
  /** 初始过滤器值 */
  initialFilters?: Record<string, FilterValue>;
  /** 是否显示过滤器栏 */
  showFilters?: boolean;
  /** 是否允许全屏 */
  allowFullscreen?: boolean;
  /** 是否允许导出 */
  allowExport?: boolean;
  /** 需要隐藏的 Widget ID 列表 */
  hiddenWidgets?: string[];
  /** 布局模式 */
  layoutMode?: 'fixed' | 'responsive';
}

/**
 * 图表嵌入配置
 */
export interface ChartEmbedConfig extends EmbedConfigBase {
  /** 图表 ID */
  chartId?: string;
  /** Widget ID (当嵌入单个 Widget 时) */
  widgetId?: string;
  /** 数据集 ID */
  datasetId?: string;
  /** 图表配置 (用于动态创建图表) */
  chartConfig?: ChartConfig;
  /** 图表高度 */
  height?: number | string;
  /** 图表宽度 */
  width?: number | string;
  /** 是否显示工具栏 */
  showToolbar?: boolean;
  /** 是否允许钻取 */
  allowDrillDown?: boolean;
}

/**
 * 表格嵌入配置
 */
export interface TableEmbedConfig extends EmbedConfigBase {
  /** 表格/Widget ID */
  tableId?: string;
  /** Widget ID */
  widgetId?: string;
  /** 数据集 ID */
  datasetId?: string;
  /** 列配置 */
  columns?: TableColumnConfig[];
  /** 分页配置 */
  pagination?: PaginationConfig;
  /** 是否允许排序 */
  allowSort?: boolean;
  /** 是否允许筛选 */
  allowFilter?: boolean;
  /** 是否允许导出 */
  allowExport?: boolean;
  /** 表格高度 */
  height?: number | string;
}

// ============================================================================
// 主题相关类型
// ============================================================================

/**
 * 嵌入主题配置
 */
export interface EmbedThemeConfig {
  /** 主题模式 */
  mode?: 'light' | 'dark' | 'auto';
  /** 主色 */
  primaryColor?: string;
  /** 次要色 */
  secondaryColor?: string;
  /** 背景色 */
  backgroundColor?: string;
  /** 表面色 */
  surfaceColor?: string;
  /** 文本色 */
  textColor?: string;
  /** 边框色 */
  borderColor?: string;
  /** 图表调色板 */
  chartPalette?: string[];
  /** 字体家族 */
  fontFamily?: string;
  /** 字体大小配置 */
  fontSize?: {
    small?: number;
    medium?: number;
    large?: number;
    xlarge?: number;
  };
  /** 圆角配置 */
  borderRadius?: {
    small?: number;
    medium?: number;
    large?: number;
  };
  /** 自定义 CSS */
  customCss?: string;
}

/**
 * 完整主题对象（运行时使用）
 */
export interface ResolvedTheme {
  mode: 'light' | 'dark';
  colors: ThemeColors;
  typography: Typography;
  borderRadius: {
    small: number;
    medium: number;
    large: number;
  };
  customCss?: string;
}

// ============================================================================
// 认证相关类型
// ============================================================================

/**
 * 嵌入令牌负载
 */
export interface EmbedTokenPayload {
  /** 令牌类型 */
  type: 'embed';
  /** 租户 ID */
  tenantId: string;
  /** 用户 ID（可选，用于匿名访问） */
  userId?: string;
  /** 授权的资源 */
  resources: EmbedResourceGrant[];
  /** RLS 配置 */
  rls?: RLSConfig;
  /** 权限 */
  permissions: EmbedPermission[];
  /** 过期时间 (Unix 时间戳) */
  exp: number;
  /** 签发时间 */
  iat: number;
}

/**
 * 嵌入资源授权
 */
export interface EmbedResourceGrant {
  /** 资源类型 */
  type: 'dashboard' | 'chart' | 'widget' | 'dataset';
  /** 资源 ID */
  id: string;
  /** 授权操作 */
  actions: ('view' | 'interact' | 'export' | 'drill_down')[];
}

/**
 * 嵌入权限
 */
export type EmbedPermission =
  | 'view_dashboard'
  | 'interact_filter'
  | 'drill_down'
  | 'export_data'
  | 'export_image'
  | 'fullscreen';

/**
 * RLS 配置
 */
export interface RLSConfig {
  /** 是否启用 RLS */
  enabled: boolean;
  /** 策略列表 */
  policies: RLSPolicy[];
}

/**
 * RLS 策略
 */
export interface RLSPolicy {
  /** 数据集 ID */
  datasetId: string;
  /** 字段名 */
  field: string;
  /** 操作符 */
  operator: 'eq' | 'in' | 'gte' | 'lte' | 'between' | 'like';
  /** 值 */
  value: unknown;
}

/**
 * RLS 运行时上下文
 */
export interface RLSContext {
  /** 用户属性，用于动态 RLS */
  userAttributes?: Record<string, unknown>;
  /** 静态过滤条件 */
  filters?: RLSPolicy[];
  /** 外部用户 ID */
  externalUserId?: string;
  /** 外部租户 ID */
  externalTenantId?: string;
  /** 角色标签 */
  roleTags?: string[];
}

// ============================================================================
// 白标相关类型
// ============================================================================

/**
 * 白标配置
 */
export interface WhiteLabelConfig {
  /** 是否隐藏 InsightFlow 标识 */
  hideBranding?: boolean;
  /** 是否隐藏 "Powered by" 标记 */
  hidePoweredBy?: boolean;
  /** 自定义 Logo URL */
  logoUrl?: string;
  /** 自定义产品名称 */
  productName?: string;
  /** 自定义页脚文本 */
  footerText?: string;
  /** 自定义 favicon */
  faviconUrl?: string;
}

// ============================================================================
// 响应式相关类型
// ============================================================================

/**
 * 响应式配置
 */
export interface ResponsiveConfig {
  /** 断点配置 */
  breakpoints?: BreakpointConfig;
  /** 是否在移动端隐藏某些元素 */
  hideOnMobile?: ('filters' | 'toolbar' | 'legend')[];
  /** 最小高度 */
  minHeight?: number;
  /** 最小宽度 */
  minWidth?: number;
}

/**
 * 断点配置
 */
export interface BreakpointConfig {
  xs?: number;
  sm?: number;
  md?: number;
  lg?: number;
  xl?: number;
}

// ============================================================================
// 事件相关类型
// ============================================================================

/**
 * 交互事件
 */
export interface InteractionEvent {
  /** 事件类型 */
  type: InteractionEventType;
  /** 来源 Widget ID */
  widgetId?: string;
  /** 来源图表 ID */
  chartId?: string;
  /** 事件负载 */
  payload: InteractionEventPayload;
  /** 时间戳 */
  timestamp: number;
}

/**
 * 交互事件类型
 */
export type InteractionEventType =
  | 'click'
  | 'hover'
  | 'select'
  | 'filter_change'
  | 'drill_down'
  | 'drill_up'
  | 'zoom'
  | 'brush_select'
  | 'export'
  | 'fullscreen_enter'
  | 'fullscreen_exit';

/**
 * 交互事件负载
 */
export interface InteractionEventPayload {
  /** 点击的数据点 */
  dataPoint?: DataPointInfo;
  /** 选中的数据点列表 */
  selectedPoints?: DataPointInfo[];
  /** 过滤器变更 */
  filterChange?: {
    filterId: string;
    previousValue?: FilterValue;
    newValue: FilterValue;
  };
  /** 钻取信息 */
  drillInfo?: {
    level: number;
    dimension: string;
    value: unknown;
    path: Array<{ dimension: string; value: unknown }>;
  };
  /** 导出信息 */
  exportInfo?: {
    format: 'csv' | 'xlsx' | 'png' | 'pdf';
    success: boolean;
  };
  /** 原始事件数据 */
  rawData?: unknown;
}

/**
 * 数据点信息
 */
export interface DataPointInfo {
  /** 维度值映射 */
  dimensions: Record<string, unknown>;
  /** 度量值映射 */
  measures: Record<string, number>;
  /** 系列名称 */
  seriesName?: string;
  /** 数据索引 */
  dataIndex?: number;
}

// ============================================================================
// 错误相关类型
// ============================================================================

/**
 * 嵌入错误
 */
export interface EmbedError {
  /** 错误代码 */
  code: EmbedErrorCode;
  /** 错误消息 */
  message: string;
  /** 详细信息 */
  details?: Record<string, unknown>;
  /** 原始错误 */
  originalError?: Error;
  /** 是否可重试 */
  retryable?: boolean;
}

/**
 * 错误代码
 */
export type EmbedErrorCode =
  | 'INVALID_TOKEN'
  | 'TOKEN_EXPIRED'
  | 'UNAUTHORIZED'
  | 'RESOURCE_NOT_FOUND'
  | 'PERMISSION_DENIED'
  | 'NETWORK_ERROR'
  | 'API_ERROR'
  | 'RENDER_ERROR'
  | 'DATA_ERROR'
  | 'CONFIG_ERROR'
  | 'UNKNOWN_ERROR';

// ============================================================================
// 过滤器相关类型
// ============================================================================

/**
 * 过滤器值类型
 */
export type FilterValue =
  | string
  | number
  | boolean
  | Date
  | string[]
  | number[]
  | { from: unknown; to: unknown }
  | null;

/**
 * 过滤器状态
 */
export interface FilterState {
  /** 过滤器 ID */
  id: string;
  /** 当前值 */
  value: FilterValue;
  /** 是否应用 */
  applied: boolean;
}

// ============================================================================
// 表格相关类型
// ============================================================================

/**
 * 表格列配置
 */
export interface TableColumnConfig {
  /** 列键 */
  key: string;
  /** 显示标题 */
  title: string;
  /** 列宽 */
  width?: number | string;
  /** 是否可排序 */
  sortable?: boolean;
  /** 是否可筛选 */
  filterable?: boolean;
  /** 格式化函数 */
  formatter?: (value: unknown, row: Record<string, unknown>) => string;
  /** 对齐方式 */
  align?: 'left' | 'center' | 'right';
  /** 是否固定 */
  fixed?: 'left' | 'right';
  /** 是否隐藏 */
  hidden?: boolean;
}

/**
 * 分页配置
 */
export interface PaginationConfig {
  /** 是否启用 */
  enabled: boolean;
  /** 每页条数 */
  pageSize?: number;
  /** 可选每页条数 */
  pageSizeOptions?: number[];
  /** 是否显示快速跳转 */
  showQuickJumper?: boolean;
  /** 是否显示总数 */
  showTotal?: boolean;
}

// ============================================================================
// 实例方法类型
// ============================================================================

/**
 * 嵌入实例接口
 */
export interface EmbedInstance {
  /** 实例 ID */
  readonly id: string;
  /** 是否已初始化 */
  readonly initialized: boolean;
  /** 刷新数据 */
  refresh(): Promise<void>;
  /** 销毁实例 */
  destroy(): void;
  /** 更新配置 */
  updateConfig(config: Partial<EmbedConfigBase>): void;
  /** 设置过滤器 */
  setFilter(filterId: string, value: FilterValue): void;
  /** 清除过滤器 */
  clearFilters(): void;
  /** 获取当前过滤器状态 */
  getFilterState(): Record<string, FilterState>;
  /** 导出数据 */
  exportData(format: 'csv' | 'xlsx'): Promise<Blob>;
  /** 导出图片 */
  exportImage(format: 'png' | 'pdf'): Promise<Blob>;
  /** 进入全屏 */
  enterFullscreen(): void;
  /** 退出全屏 */
  exitFullscreen(): void;
  /** 添加事件监听 */
  on(event: InteractionEventType, handler: (event: InteractionEvent) => void): void;
  /** 移除事件监听 */
  off(event: InteractionEventType, handler?: (event: InteractionEvent) => void): void;
}

/**
 * Dashboard 实例扩展方法
 */
export interface DashboardInstance extends EmbedInstance {
  /** 获取 Widget 实例 */
  getWidget(widgetId: string): WidgetInstance | null;
  /** 获取所有 Widget ID */
  getWidgetIds(): string[];
  /** 刷新特定 Widget */
  refreshWidget(widgetId: string): Promise<void>;
}

/**
 * Widget 实例
 */
export interface WidgetInstance {
  /** Widget ID */
  readonly id: string;
  /** Widget 类型 */
  readonly type: string;
  /** 刷新数据 */
  refresh(): Promise<void>;
  /** 获取数据 */
  getData(): unknown;
}

// ============================================================================
// React 组件 Props 类型
// ============================================================================

/**
 * Dashboard 组件 Props
 */
export interface InsightFlowDashboardProps extends DashboardEmbedConfig {
  /** CSS 类名 */
  className?: string;
  /** 内联样式 */
  style?: React.CSSProperties;
  /** 加载中占位内容 */
  loadingContent?: React.ReactNode;
  /** 错误占位内容 */
  errorContent?: React.ReactNode | ((error: EmbedError) => React.ReactNode);
  /** ref 回调，获取实例 */
  instanceRef?: React.RefCallback<DashboardInstance> | React.MutableRefObject<DashboardInstance | null>;
}

/**
 * Chart 组件 Props
 */
export interface InsightFlowChartProps extends ChartEmbedConfig {
  /** CSS 类名 */
  className?: string;
  /** 内联样式 */
  style?: React.CSSProperties;
  /** 加载中占位内容 */
  loadingContent?: React.ReactNode;
  /** 错误占位内容 */
  errorContent?: React.ReactNode | ((error: EmbedError) => React.ReactNode);
  /** ref 回调，获取实例 */
  instanceRef?: React.RefCallback<EmbedInstance> | React.MutableRefObject<EmbedInstance | null>;
}

/**
 * Table 组件 Props
 */
export interface InsightFlowTableProps extends TableEmbedConfig {
  /** CSS 类名 */
  className?: string;
  /** 内联样式 */
  style?: React.CSSProperties;
  /** 加载中占位内容 */
  loadingContent?: React.ReactNode;
  /** 错误占位内容 */
  errorContent?: React.ReactNode | ((error: EmbedError) => React.ReactNode);
  /** ref 回调，获取实例 */
  instanceRef?: React.RefCallback<EmbedInstance> | React.MutableRefObject<EmbedInstance | null>;
}

// ============================================================================
// Vanilla JS API 类型
// ============================================================================

/**
 * Vanilla JS 嵌入选项
 */
export interface VanillaEmbedOptions extends EmbedConfigBase {
  /** 容器选择器或 DOM 元素 */
  container: string | HTMLElement;
}

/**
 * Dashboard 嵌入选项
 */
export interface VanillaDashboardOptions extends VanillaEmbedOptions, Omit<DashboardEmbedConfig, keyof EmbedConfigBase> {}

/**
 * Chart 嵌入选项
 */
export interface VanillaChartOptions extends VanillaEmbedOptions, Omit<ChartEmbedConfig, keyof EmbedConfigBase> {}

/**
 * Table 嵌入选项
 */
export interface VanillaTableOptions extends VanillaEmbedOptions, Omit<TableEmbedConfig, keyof EmbedConfigBase> {}

// ============================================================================
// React 组件 Props 类型
// ============================================================================

/**
 * 嵌入式仪表板组件 Props
 */
export interface EmbeddedDashboardProps {
  /** 嵌入令牌 */
  token: string;
  /** 仪表板 ID */
  dashboardId: string;
  /** 嵌入 ID */
  embedId?: string;
  /** 认证配置 */
  auth?: { type: string; token?: string };
  /** RLS 上下文 */
  rls?: RLSContext;
  /** 语言区域 */
  locale?: string;
  /** 时区 */
  timezone?: string;
  /** 响应式配置 */
  responsive?: ResponsiveConfig;
  /** 刷新间隔 (秒) */
  refreshInterval?: number;
  /** 显示工具栏 */
  showToolbar?: boolean;
  /** 显示筛选器 */
  showFilters?: boolean;
  /** 允许导出 */
  allowExport?: boolean;
  /** 允许全屏 */
  allowFullscreen?: boolean;
  /** 初始筛选器 */
  initialFilters?: Record<string, unknown>;
  /** 容器样式 */
  containerStyle?: React.CSSProperties;
  /** 容器类名 */
  containerClassName?: string;
  /** 布局模式 */
  layoutMode?: 'auto' | 'fixed' | 'responsive';
  /** 显示标题 */
  showTitle?: boolean;
  /** 显示描述 */
  showDescription?: boolean;
  /** 允许布局编辑 */
  allowLayoutEdit?: boolean;
  /** 隐藏的图表 ID 列表 */
  hiddenCharts?: string[];
  /** 高亮显示的图表 ID */
  highlightedChart?: string;
  /** 最大列数 */
  maxColumns?: number;
  /** 图表间距 */
  chartGap?: number;
  /** 主题配置 */
  theme?: Partial<EmbedThemeConfig>;
  /** 高度 */
  height?: string | number;
  /** 宽度 */
  width?: string | number;
  /** 是否只读 */
  readOnly?: boolean;
  /** 加载回调 */
  onLoad?: (info: DashboardInfo) => void;
  /** 错误回调 */
  onError?: (error: EmbedError) => void;
  /** 交互回调 */
  onInteract?: (event: InteractionEvent) => void;
  /** 筛选器变更回调 */
  onFilterChange?: (filters: Record<string, unknown>) => void;
  /** 图表点击回调 */
  onChartClick?: (event: ChartClickEvent) => void;
  /** 下钻回调 */
  onDrill?: (event: DrillEvent) => void;
  /** 数据刷新回调 */
  onDataRefresh?: () => void;
}

/**
 * 仪表板信息
 */
export interface DashboardInfo {
  id: string;
  name: string;
  description?: string;
  chartCount: number;
  filterCount: number;
  lastUpdated: string;
}

/**
 * 图表点击事件
 */
export interface ChartClickEvent {
  chartId: string;
  chartType: string;
  dataPoint: {
    x: unknown;
    y: unknown;
    seriesName?: string;
    dataIndex?: number;
  };
  originalEvent: MouseEvent;
}

/**
 * 下钻事件
 */
export interface DrillEvent {
  chartId: string;
  drillType: 'down' | 'up' | 'through';
  dimension: string;
  value: unknown;
  path: Array<{ dimension: string; value: unknown }>;
}

// ============================================================================
// 导出所有类型
// ============================================================================

export type {
  ChartType,
  ChartConfig,
  DashboardTheme,
  ThemeColors,
  Typography,
};
