/**
 * InsightFlow 嵌入式分析 SDK
 *
 * 提供多种方式将 InsightFlow BI 的仪表板、图表和表格嵌入到您的应用中：
 *
 * 1. React 组件
 * 2. Vue 组件
 * 3. Vanilla JavaScript API
 *
 * @example React 使用示例
 * ```tsx
 * import { InsightFlowDashboard } from '@insightflow/sdk/react';
 *
 * function App() {
 *   return (
 *     <InsightFlowDashboard
 *       token="your-embed-token"
 *       dashboardId="dash-123"
 *       theme={{ primaryColor: '#1890ff' }}
 *       onInteract={(event) => console.log(event)}
 *     />
 *   );
 * }
 * ```
 *
 * @example Vue 使用示例
 * ```vue
 * <template>
 *   <InsightFlowDashboard
 *     token="your-embed-token"
 *     dashboard-id="dash-123"
 *     :theme="{ primaryColor: '#1890ff' }"
 *     @interact="handleInteract"
 *   />
 * </template>
 *
 * <script setup>
 * import { InsightFlowDashboard } from '@insightflow/sdk/vue';
 * </script>
 * ```
 *
 * @example Vanilla JS 使用示例
 * ```html
 * <div id="dashboard"></div>
 * <script src="https://cdn.example.com/insightflow-sdk.umd.js"></script>
 * <script>
 *   InsightFlow.embed({
 *     container: '#dashboard',
 *     token: 'your-embed-token',
 *     dashboardId: 'dash-123'
 *   });
 * </script>
 * ```
 *
 * @packageDocumentation
 */

// ============================================================================
// 核心导出
// ============================================================================

export {
  InsightFlowEmbed,
  getInsightFlow,
  initInsightFlow,
} from './core/InsightFlowEmbed';

export {
  embedConfigManager,
  validateToken,
  validateDashboardConfig,
  validateChartConfig,
  validateTableConfig,
  normalizeDashboardConfig,
  normalizeChartConfig,
  normalizeTableConfig,
  DEFAULT_BASE_URL,
  DEFAULT_LOCALE,
  DEFAULT_REFRESH_INTERVAL,
  DEFAULT_BREAKPOINTS,
  DEFAULT_PAGINATION,
  DEFAULT_THEME_CONFIG,
} from './core/EmbedConfig';

export {
  AuthHandler,
  getAuthHandler,
  createAuthHandler,
  initializeAuth,
  clearAuth,
} from './core/AuthHandler';

export {
  ThemeProvider,
  getThemeProvider,
  createThemeProvider,
  initializeTheme,
  clearTheme,
  resolveTheme,
  generateCSSVariables,
  generateThemeStyles,
  detectSystemDarkMode,
} from './core/ThemeProvider';

// ============================================================================
// 类型导出
// ============================================================================

export type {
  // SDK 配置
  InsightFlowSDKConfig,
  SupportedLocale,

  // 嵌入配置
  EmbedConfigBase,
  DashboardEmbedConfig,
  ChartEmbedConfig,
  TableEmbedConfig,

  // 主题
  EmbedThemeConfig,
  ResolvedTheme,

  // 认证
  EmbedTokenPayload,
  EmbedResourceGrant,
  EmbedPermission,
  RLSConfig,
  RLSPolicy,
  RLSContext,

  // 白标
  WhiteLabelConfig,

  // 响应式
  ResponsiveConfig,
  BreakpointConfig,

  // 事件
  InteractionEvent,
  InteractionEventType,
  InteractionEventPayload,
  DataPointInfo,

  // 错误
  EmbedError,
  EmbedErrorCode,

  // 过滤器
  FilterValue,
  FilterState,

  // 表格
  TableColumnConfig,
  PaginationConfig,

  // 实例
  EmbedInstance,
  DashboardInstance,
  WidgetInstance,

  // React Props
  InsightFlowDashboardProps,
  InsightFlowChartProps,
  InsightFlowTableProps,

  // Vanilla JS Options
  VanillaEmbedOptions,
  VanillaDashboardOptions,
  VanillaChartOptions,
  VanillaTableOptions,

  // 图表类型
  ChartType,
  ChartConfig,
  DashboardTheme,
  ThemeColors,
  Typography,
} from './types';

// ============================================================================
// Vanilla JS 导出
// ============================================================================

export {
  embedDashboard,
  embedChart,
  embedTable,
} from './vanilla';

// ============================================================================
// 版本信息
// ============================================================================

export const VERSION = '1.0.0';

// ============================================================================
// 全局对象（用于 UMD 构建）
// ============================================================================

import { InsightFlowEmbed, initInsightFlow } from './core/InsightFlowEmbed';
import { embedDashboard, embedChart, embedTable } from './vanilla';

/**
 * 全局 InsightFlow 对象
 * 用于 Vanilla JS 和 UMD 使用场景
 */
export const InsightFlow = {
  /** SDK 版本 */
  version: VERSION,

  /** 初始化 SDK */
  init: initInsightFlow,

  /** 获取 SDK 实例 */
  getInstance: () => InsightFlowEmbed.getInstance(),

  /** 嵌入 Dashboard */
  embed: embedDashboard,

  /** 嵌入 Dashboard（别名） */
  embedDashboard,

  /** 嵌入 Chart */
  embedChart,

  /** 嵌入 Table */
  embedTable,
};

// 在浏览器环境中自动挂载到 window
if (typeof window !== 'undefined') {
  (window as any).InsightFlow = InsightFlow;
}

export default InsightFlow;
