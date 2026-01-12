/**
 * InsightFlow 嵌入式分析 SDK 类型定义
 *
 * 提供 EmbeddedDashboard 和 EmbeddedChart 组件的完整 TypeScript 接口规范
 *
 * @packageDocumentation
 */

// ==================== 基础类型 ====================

/**
 * 嵌入资源类型
 */
export type EmbedResourceType = 'dashboard' | 'report' | 'chart' | 'table' | 'metric';

/**
 * 嵌入类型
 */
export type EmbedType = 'iframe' | 'sdk' | 'static_html' | 'api';

/**
 * 主题类型
 */
export type ThemeMode = 'light' | 'dark' | 'auto' | 'custom';

/**
 * 嵌入权限
 */
export type EmbedPermission = 'view' | 'interact' | 'export' | 'filter' | 'drill';

/**
 * 语言区域设置
 */
export type Locale = 'zh-CN' | 'zh-TW' | 'en-US' | 'ja-JP' | 'ko-KR' | string;

// ==================== 认证配置 ====================

/**
 * SDK 认证配置
 *
 * 支持多种认证方式：
 * - JWT Token：适用于服务端生成令牌的场景
 * - API Key + Secret：适用于 SDK 应用认证
 * - SSO：适用于单点登录集成
 */
export interface AuthConfig {
  /**
   * 认证方式
   */
  type: 'token' | 'api_key' | 'sso';

  /**
   * JWT 令牌（type 为 'token' 时必填）
   */
  token?: string;

  /**
   * 刷新令牌（用于自动刷新过期令牌）
   */
  refreshToken?: string;

  /**
   * SDK 应用 Key（type 为 'api_key' 时必填）
   */
  appKey?: string;

  /**
   * SDK 应用 Secret（type 为 'api_key' 时必填）
   * 注意：仅在服务端使用，前端应使用 token 方式
   */
  appSecret?: string;

  /**
   * SSO 配置（type 为 'sso' 时必填）
   */
  sso?: SsoConfig;

  /**
   * 自动刷新令牌
   * @default true
   */
  autoRefresh?: boolean;

  /**
   * 令牌刷新回调
   * 当令牌即将过期时调用，应返回新的令牌
   */
  onTokenRefresh?: () => Promise<string>;

  /**
   * 认证失败回调
   */
  onAuthError?: (error: AuthError) => void;
}

/**
 * SSO 配置
 */
export interface SsoConfig {
  /**
   * SSO 提供商
   */
  provider: 'oauth2' | 'saml' | 'oidc';

  /**
   * 授权端点
   */
  authorizationUrl: string;

  /**
   * 客户端 ID
   */
  clientId: string;

  /**
   * 重定向 URI
   */
  redirectUri: string;

  /**
   * 权限范围
   */
  scope?: string[];
}

/**
 * 认证错误
 */
export interface AuthError {
  /**
   * 错误码
   */
  code: 'TOKEN_EXPIRED' | 'TOKEN_INVALID' | 'UNAUTHORIZED' | 'FORBIDDEN' | 'RATE_LIMITED';

  /**
   * 错误消息
   */
  message: string;

  /**
   * 是否可重试
   */
  retryable: boolean;
}

// ==================== 主题配置 ====================

/**
 * 主题配置
 *
 * 支持完整的主题定制，包括颜色、字体、边框、阴影等
 */
export interface ThemeConfig {
  /**
   * 主题模式
   * @default 'light'
   */
  mode: ThemeMode;

  /**
   * 自定义主题（mode 为 'custom' 时使用）
   */
  custom?: CustomTheme;

  /**
   * 跟随系统主题变化
   * @default false
   */
  followSystem?: boolean;

  /**
   * 主题变化回调
   */
  onThemeChange?: (theme: ThemeMode) => void;
}

/**
 * 自定义主题
 */
export interface CustomTheme {
  /**
   * 颜色配置
   */
  colors: ThemeColors;

  /**
   * 字体配置
   */
  typography?: ThemeTypography;

  /**
   * 边框配置
   */
  borders?: ThemeBorders;

  /**
   * 阴影配置
   */
  shadows?: ThemeShadows;

  /**
   * 自定义 CSS
   */
  customCss?: string;
}

/**
 * 主题颜色
 */
export interface ThemeColors {
  /**
   * 主色
   */
  primary: string;

  /**
   * 次要色
   */
  secondary?: string;

  /**
   * 背景色
   */
  background: string;

  /**
   * 表面色（卡片、面板等）
   */
  surface?: string;

  /**
   * 文本颜色
   */
  text: {
    primary: string;
    secondary?: string;
    disabled?: string;
  };

  /**
   * 边框颜色
   */
  border?: string;

  /**
   * 成功色
   */
  success?: string;

  /**
   * 警告色
   */
  warning?: string;

  /**
   * 错误色
   */
  error?: string;

  /**
   * 信息色
   */
  info?: string;

  /**
   * 图表颜色方案
   */
  chartColors?: string[];
}

/**
 * 主题字体
 */
export interface ThemeTypography {
  /**
   * 字体族
   */
  fontFamily?: string;

  /**
   * 基础字号
   */
  fontSize?: number;

  /**
   * 标题字体
   */
  headingFontFamily?: string;

  /**
   * 代码字体
   */
  codeFontFamily?: string;
}

/**
 * 主题边框
 */
export interface ThemeBorders {
  /**
   * 边框圆角
   */
  radius?: {
    small?: string;
    medium?: string;
    large?: string;
  };

  /**
   * 边框宽度
   */
  width?: string;
}

/**
 * 主题阴影
 */
export interface ThemeShadows {
  /**
   * 小阴影
   */
  small?: string;

  /**
   * 中等阴影
   */
  medium?: string;

  /**
   * 大阴影
   */
  large?: string;
}

// ==================== 行级安全 (RLS) ====================

/**
 * RLS 上下文配置
 *
 * 用于在嵌入场景下注入动态数据过滤条件
 */
export interface RlsConfig {
  /**
   * 外部用户 ID（来自客户系统）
   */
  externalUserId: string;

  /**
   * 外部租户 ID（来自客户系统）
   */
  externalTenantId?: string;

  /**
   * 动态参数（运行时注入的过滤值）
   */
  parameters?: Record<string, unknown>;

  /**
   * 角色标签
   */
  roleTags?: string[];

  /**
   * 数据范围限制
   */
  dataScope?: DataScope;
}

/**
 * 数据范围
 */
export interface DataScope {
  /**
   * 允许的数据集 ID
   */
  allowedDatasets?: string[];

  /**
   * 禁止的数据集 ID
   */
  deniedDatasets?: string[];

  /**
   * 允许的字段（按数据集）
   */
  allowedFields?: Record<string, string[]>;

  /**
   * 禁止的字段（按数据集）
   */
  deniedFields?: Record<string, string[]>;

  /**
   * 行数限制
   */
  rowLimit?: number;

  /**
   * 时间范围限制
   */
  timeRange?: {
    column: string;
    start?: Date;
    end?: Date;
    relative?: {
      unit: 'minutes' | 'hours' | 'days' | 'weeks' | 'months' | 'years';
      value: number;
    };
  };
}

// ==================== 嵌入配置 ====================

/**
 * 基础嵌入配置
 */
export interface BaseEmbedConfig {
  /**
   * 嵌入配置 ID
   */
  embedId: string;

  /**
   * 认证配置
   */
  auth: AuthConfig;

  /**
   * 主题配置
   */
  theme?: ThemeConfig;

  /**
   * RLS 配置
   */
  rls?: RlsConfig;

  /**
   * 语言区域
   * @default 'zh-CN'
   */
  locale?: Locale;

  /**
   * 时区
   */
  timezone?: string;

  /**
   * 是否响应式布局
   * @default true
   */
  responsive?: boolean;

  /**
   * 自动刷新间隔（秒）
   * @default 0 (不自动刷新)
   */
  refreshInterval?: number;

  /**
   * 是否显示工具栏
   * @default true
   */
  showToolbar?: boolean;

  /**
   * 是否显示过滤器
   * @default true
   */
  showFilters?: boolean;

  /**
   * 是否允许导出
   * @default false
   */
  allowExport?: boolean;

  /**
   * 是否允许全屏
   * @default true
   */
  allowFullscreen?: boolean;

  /**
   * 初始过滤器值
   */
  initialFilters?: Record<string, unknown>;

  /**
   * 容器样式
   */
  containerStyle?: React.CSSProperties;

  /**
   * 容器类名
   */
  containerClassName?: string;
}

// ==================== Dashboard 组件 ====================

/**
 * 嵌入仪表板配置
 */
export interface EmbeddedDashboardConfig extends BaseEmbedConfig {
  /**
   * 仪表板 ID
   */
  dashboardId: string;

  /**
   * 布局模式
   * @default 'auto'
   */
  layoutMode?: 'auto' | 'fixed' | 'flow';

  /**
   * 是否显示标题
   * @default true
   */
  showTitle?: boolean;

  /**
   * 是否显示描述
   * @default false
   */
  showDescription?: boolean;

  /**
   * 是否允许布局调整
   * @default false
   */
  allowLayoutEdit?: boolean;

  /**
   * 隐藏的图表 ID 列表
   */
  hiddenCharts?: string[];

  /**
   * 高亮的图表 ID
   */
  highlightedChart?: string;

  /**
   * 最大列数
   */
  maxColumns?: number;

  /**
   * 图表间距
   */
  chartGap?: number;
}

/**
 * 嵌入仪表板 Props
 */
export interface EmbeddedDashboardProps extends EmbeddedDashboardConfig {
  /**
   * 加载完成回调
   */
  onLoad?: (dashboard: DashboardInfo) => void;

  /**
   * 加载错误回调
   */
  onError?: (error: EmbedError) => void;

  /**
   * 过滤器变更回调
   */
  onFilterChange?: (filters: Record<string, unknown>) => void;

  /**
   * 图表点击回调
   */
  onChartClick?: (chart: ChartClickEvent) => void;

  /**
   * 钻取操作回调
   */
  onDrill?: (drill: DrillEvent) => void;

  /**
   * 数据刷新回调
   */
  onDataRefresh?: () => void;
}

/**
 * 仪表板信息
 */
export interface DashboardInfo {
  /**
   * 仪表板 ID
   */
  id: string;

  /**
   * 仪表板名称
   */
  name: string;

  /**
   * 描述
   */
  description?: string;

  /**
   * 包含的图表列表
   */
  charts: ChartInfo[];

  /**
   * 可用的过滤器
   */
  filters: FilterInfo[];

  /**
   * 数据更新时间
   */
  lastUpdated: Date;
}

// ==================== Chart 组件 ====================

/**
 * 嵌入图表配置
 */
export interface EmbeddedChartConfig extends BaseEmbedConfig {
  /**
   * 图表 ID
   */
  chartId: string;

  /**
   * 图表类型覆盖
   */
  chartTypeOverride?: ChartType;

  /**
   * 是否显示图例
   * @default true
   */
  showLegend?: boolean;

  /**
   * 图例位置
   * @default 'bottom'
   */
  legendPosition?: 'top' | 'bottom' | 'left' | 'right';

  /**
   * 是否显示标签
   * @default true
   */
  showLabels?: boolean;

  /**
   * 是否显示值
   * @default true
   */
  showValues?: boolean;

  /**
   * 是否启用缩放
   * @default false
   */
  enableZoom?: boolean;

  /**
   * 是否启用提示框
   * @default true
   */
  enableTooltip?: boolean;

  /**
   * 动画配置
   */
  animation?: AnimationConfig;
}

/**
 * 嵌入图表 Props
 */
export interface EmbeddedChartProps extends EmbeddedChartConfig {
  /**
   * 加载完成回调
   */
  onLoad?: (chart: ChartInfo) => void;

  /**
   * 加载错误回调
   */
  onError?: (error: EmbedError) => void;

  /**
   * 数据点点击回调
   */
  onClick?: (event: ChartClickEvent) => void;

  /**
   * 数据点悬停回调
   */
  onHover?: (event: ChartHoverEvent) => void;

  /**
   * 选择变更回调
   */
  onSelectionChange?: (selection: ChartSelection) => void;

  /**
   * 数据刷新回调
   */
  onDataRefresh?: (data: ChartData) => void;
}

/**
 * 图表类型
 */
export type ChartType =
  | 'line'
  | 'bar'
  | 'column'
  | 'area'
  | 'pie'
  | 'donut'
  | 'scatter'
  | 'bubble'
  | 'heatmap'
  | 'treemap'
  | 'funnel'
  | 'gauge'
  | 'radar'
  | 'waterfall'
  | 'combo'
  | 'map'
  | 'table'
  | 'pivot'
  | 'kpi'
  | 'text';

/**
 * 图表信息
 */
export interface ChartInfo {
  /**
   * 图表 ID
   */
  id: string;

  /**
   * 图表名称
   */
  name: string;

  /**
   * 图表类型
   */
  type: ChartType;

  /**
   * 描述
   */
  description?: string;

  /**
   * 数据集 ID
   */
  datasetId: string;

  /**
   * 维度
   */
  dimensions: string[];

  /**
   * 度量
   */
  measures: string[];

  /**
   * 数据更新时间
   */
  lastUpdated: Date;
}

/**
 * 动画配置
 */
export interface AnimationConfig {
  /**
   * 是否启用动画
   * @default true
   */
  enabled?: boolean;

  /**
   * 动画持续时间（毫秒）
   * @default 300
   */
  duration?: number;

  /**
   * 缓动函数
   * @default 'easeInOut'
   */
  easing?: 'linear' | 'easeIn' | 'easeOut' | 'easeInOut';
}

// ==================== 事件类型 ====================

/**
 * 图表点击事件
 */
export interface ChartClickEvent {
  /**
   * 图表 ID
   */
  chartId: string;

  /**
   * 点击的数据点
   */
  dataPoint: DataPoint;

  /**
   * 鼠标位置
   */
  position: { x: number; y: number };

  /**
   * 原始事件
   */
  nativeEvent: MouseEvent;
}

/**
 * 图表悬停事件
 */
export interface ChartHoverEvent {
  /**
   * 图表 ID
   */
  chartId: string;

  /**
   * 悬停的数据点
   */
  dataPoint: DataPoint | null;

  /**
   * 鼠标位置
   */
  position: { x: number; y: number };
}

/**
 * 数据点
 */
export interface DataPoint {
  /**
   * 维度值
   */
  dimensions: Record<string, unknown>;

  /**
   * 度量值
   */
  measures: Record<string, number>;

  /**
   * 原始数据
   */
  raw?: Record<string, unknown>;
}

/**
 * 图表选择
 */
export interface ChartSelection {
  /**
   * 选中的数据点
   */
  dataPoints: DataPoint[];

  /**
   * 选择类型
   */
  type: 'single' | 'multiple' | 'range';
}

/**
 * 图表数据
 */
export interface ChartData {
  /**
   * 列定义
   */
  columns: ColumnInfo[];

  /**
   * 数据行
   */
  rows: Record<string, unknown>[];

  /**
   * 总行数
   */
  totalRows: number;

  /**
   * 数据更新时间
   */
  updatedAt: Date;
}

/**
 * 列信息
 */
export interface ColumnInfo {
  /**
   * 列名
   */
  name: string;

  /**
   * 显示名称
   */
  displayName: string;

  /**
   * 数据类型
   */
  type: 'string' | 'number' | 'date' | 'boolean';

  /**
   * 是否为维度
   */
  isDimension: boolean;

  /**
   * 格式化选项
   */
  format?: FormatOptions;
}

/**
 * 格式化选项
 */
export interface FormatOptions {
  /**
   * 数字格式
   */
  number?: {
    decimals?: number;
    thousandSeparator?: boolean;
    prefix?: string;
    suffix?: string;
  };

  /**
   * 日期格式
   */
  date?: {
    format: string;
  };

  /**
   * 百分比格式
   */
  percentage?: {
    decimals?: number;
  };
}

/**
 * 钻取事件
 */
export interface DrillEvent {
  /**
   * 钻取类型
   */
  type: 'down' | 'up' | 'through';

  /**
   * 钻取路径
   */
  path: DrillPath[];

  /**
   * 钻取的数据点
   */
  dataPoint: DataPoint;

  /**
   * 目标层级
   */
  targetLevel?: string;
}

/**
 * 钻取路径节点
 */
export interface DrillPath {
  /**
   * 层级名称
   */
  level: string;

  /**
   * 层级值
   */
  value: unknown;
}

/**
 * 过滤器信息
 */
export interface FilterInfo {
  /**
   * 过滤器 ID
   */
  id: string;

  /**
   * 字段名
   */
  field: string;

  /**
   * 显示名称
   */
  displayName: string;

  /**
   * 过滤器类型
   */
  type: 'select' | 'multi_select' | 'date_range' | 'number_range' | 'search';

  /**
   * 可选值（select/multi_select 类型）
   */
  options?: FilterOption[];

  /**
   * 默认值
   */
  defaultValue?: unknown;

  /**
   * 是否必填
   */
  required?: boolean;
}

/**
 * 过滤器选项
 */
export interface FilterOption {
  /**
   * 值
   */
  value: unknown;

  /**
   * 显示标签
   */
  label: string;

  /**
   * 是否禁用
   */
  disabled?: boolean;
}

// ==================== 错误类型 ====================

/**
 * 嵌入错误
 */
export interface EmbedError {
  /**
   * 错误码
   */
  code: EmbedErrorCode;

  /**
   * 错误消息
   */
  message: string;

  /**
   * 详细信息
   */
  details?: unknown;

  /**
   * 是否可重试
   */
  retryable: boolean;

  /**
   * 重试延迟（毫秒）
   */
  retryAfter?: number;
}

/**
 * 嵌入错误码
 */
export type EmbedErrorCode =
  | 'EMBED_NOT_FOUND'
  | 'EMBED_DISABLED'
  | 'AUTH_REQUIRED'
  | 'TOKEN_EXPIRED'
  | 'TOKEN_INVALID'
  | 'PERMISSION_DENIED'
  | 'DOMAIN_NOT_ALLOWED'
  | 'QUOTA_EXCEEDED'
  | 'RATE_LIMITED'
  | 'DATA_ERROR'
  | 'RENDER_ERROR'
  | 'NETWORK_ERROR'
  | 'UNKNOWN_ERROR';

// ==================== SDK 实例 ====================

/**
 * InsightFlow SDK 实例
 */
export interface InsightFlowSDK {
  /**
   * SDK 版本
   */
  readonly version: string;

  /**
   * 初始化 SDK
   */
  init(config: SDKConfig): Promise<void>;

  /**
   * 创建嵌入实例
   */
  embed(container: HTMLElement | string, config: EmbeddedDashboardConfig | EmbeddedChartConfig): EmbedInstance;

  /**
   * 获取认证令牌
   */
  getToken(): string | null;

  /**
   * 刷新令牌
   */
  refreshToken(): Promise<string>;

  /**
   * 销毁 SDK
   */
  destroy(): void;
}

/**
 * SDK 配置
 */
export interface SDKConfig {
  /**
   * API 基础 URL
   */
  baseUrl: string;

  /**
   * SDK 应用 Key
   */
  appKey: string;

  /**
   * 默认认证配置
   */
  auth?: AuthConfig;

  /**
   * 默认主题配置
   */
  theme?: ThemeConfig;

  /**
   * 默认语言
   */
  locale?: Locale;

  /**
   * 是否启用调试模式
   */
  debug?: boolean;

  /**
   * 错误报告配置
   */
  errorReporting?: {
    enabled: boolean;
    endpoint?: string;
  };
}

/**
 * 嵌入实例
 */
export interface EmbedInstance {
  /**
   * 实例 ID
   */
  readonly id: string;

  /**
   * 嵌入配置 ID
   */
  readonly embedId: string;

  /**
   * 资源类型
   */
  readonly resourceType: EmbedResourceType;

  /**
   * 刷新数据
   */
  refresh(): Promise<void>;

  /**
   * 设置过滤器
   */
  setFilters(filters: Record<string, unknown>): void;

  /**
   * 获取当前过滤器
   */
  getFilters(): Record<string, unknown>;

  /**
   * 导出数据
   */
  export(format: 'csv' | 'excel' | 'pdf' | 'png'): Promise<Blob>;

  /**
   * 进入全屏
   */
  enterFullscreen(): void;

  /**
   * 退出全屏
   */
  exitFullscreen(): void;

  /**
   * 更新主题
   */
  updateTheme(theme: ThemeConfig): void;

  /**
   * 销毁实例
   */
  destroy(): void;

  /**
   * 监听事件
   */
  on<T extends keyof EmbedEvents>(event: T, handler: EmbedEvents[T]): () => void;

  /**
   * 移除事件监听
   */
  off<T extends keyof EmbedEvents>(event: T, handler?: EmbedEvents[T]): void;
}

/**
 * 嵌入事件
 */
export interface EmbedEvents {
  load: (info: DashboardInfo | ChartInfo) => void;
  error: (error: EmbedError) => void;
  filterChange: (filters: Record<string, unknown>) => void;
  chartClick: (event: ChartClickEvent) => void;
  drill: (event: DrillEvent) => void;
  refresh: () => void;
  themeChange: (theme: ThemeMode) => void;
  fullscreenChange: (isFullscreen: boolean) => void;
}

// ==================== React 组件声明 ====================

/**
 * EmbeddedDashboard React 组件
 */
export declare const EmbeddedDashboard: React.FC<EmbeddedDashboardProps>;

/**
 * EmbeddedChart React 组件
 */
export declare const EmbeddedChart: React.FC<EmbeddedChartProps>;

/**
 * InsightFlow Provider 组件
 * 用于在 React 应用中提供 SDK 上下文
 */
export interface InsightFlowProviderProps {
  /**
   * SDK 配置
   */
  config: SDKConfig;

  /**
   * 子组件
   */
  children: React.ReactNode;
}

export declare const InsightFlowProvider: React.FC<InsightFlowProviderProps>;

/**
 * 使用 InsightFlow SDK 的 Hook
 */
export declare function useInsightFlow(): InsightFlowSDK;

/**
 * 使用嵌入实例的 Hook
 */
export declare function useEmbed(embedId: string): EmbedInstance | null;
