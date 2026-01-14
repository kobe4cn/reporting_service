/**
 * 图表组件库统一导出
 */

// 基础组件
export { BaseChart } from './BaseChart';
export type { BaseChartProps, BaseChartRef } from './BaseChart';

export { ChartContainer } from './ChartContainer';
export type { ChartContainerProps } from './ChartContainer';

// 主题与配置
export {
  lightTheme,
  darkTheme,
  lightPalette,
  darkPalette,
  getChartTheme,
  getChartPalette,
  createGradient,
  createAreaStyle,
} from './chartTheme';

export { useChartOptions } from './useChartOptions';
export type { ChartData, UseChartOptionsProps } from './useChartOptions';

// 基础图表
export * from './basic';

// 高级图表
export * from './advanced';

// KPI 组件
export * from './kpi';

// 表格组件
export * from './table';

// 层级图表 (树图、旭日图、桑基图)
export * from './hierarchical';

// 地理图表 (地图、散点地图、地理热力图)
export * from './geo';

// 统计图表 (箱线图、瀑布图、直方图)
export * from './statistical';

// 组合图表 (双轴图、混合图)
export * from './composite';

// 金融图表 (K线图)
export * from './financial';

// 文本分析图表 (词云图)
export * from './text';

// 网络关系图表 (关系图)
export * from './network';

// 日历图表 (日历热力图)
export * from './calendar';

// 进度图表 (水球图)
export * from './progress';

// 实时图表 (WebSocket/SSE 流数据)
export * from './realtime';

// 图表编辑器
export * from './editor';

// 图表工具栏（缩放、导出）
export {
  ChartToolbar,
  ChartWithToolbar,
  chartExportUtils,
} from './ChartToolbar';
export type {
  ChartToolbarProps,
  ChartWithToolbarProps,
} from './ChartToolbar';

// 图表模板
export {
  ChartTemplateGallery,
  CHART_TEMPLATES,
  TEMPLATE_CATEGORIES,
  getTemplatesByCategory,
  getTemplateById,
  getPopularTemplates,
  searchTemplates,
} from './templates';
export type {
  ChartTemplate,
  TemplateField,
  TemplateCategory,
  TemplateChartType,
  EChartsConfigOverride,
  ChartTemplateGalleryProps,
} from './templates';
