/**
 * 仪表板组件库导出
 */

// 编辑器组件
export {
  DashboardEditor,
  DashboardCanvas,
  WidgetWrapper,
  useDashboardDnd,
  gridToPixel,
  pixelToGrid,
  checkCollision,
  findAvailablePosition,
  calculateCanvasHeight,
  generateGridLines,
} from './editor';
export type {
  DashboardEditorProps,
  DashboardCanvasProps,
  WidgetWrapperProps,
  GridConfig,
} from './editor';

// 调色板组件
export {
  WidgetPalette,
  WidgetPaletteItem,
  WIDGET_DEFINITIONS,
  WIDGET_CATEGORIES,
  getWidgetsByCategory,
  getWidgetDefinition,
  getDefaultSize,
} from './palette';
export type {
  WidgetPaletteProps,
  WidgetPaletteItemProps,
  WidgetDefinition,
  WidgetCategory,
} from './palette';

// Widget 组件
export {
  Widget,
  WidgetHeader,
  WidgetContent,
  WidgetConfigPanel,
  ChartWidget,
  TableWidget,
  KPIWidget,
  TextWidget,
  ImageWidget,
  FilterWidget,
} from './widget';
export type {
  WidgetProps,
  WidgetHeaderProps,
  WidgetContentProps,
  WidgetConfigPanelProps,
  ChartWidgetProps,
  TableWidgetProps,
  KPIWidgetProps,
  TextWidgetProps,
  ImageWidgetProps,
  FilterWidgetProps,
} from './widget';

// 筛选器组件
export {
  DashboardFilters,
  FilterDropdown,
  FilterBookmarks,
  BookmarkSelector,
  FilterProvider,
  useFilterContext,
  useFilter,
  useFilterSubscription,
  useActiveFilters,
} from './filter';
export type {
  DashboardFiltersProps,
  FilterDropdownProps,
  FilterBookmark,
  FilterBookmarksProps,
  BookmarkSelectorProps,
  FilterChangeSource,
  FilterChangeEvent,
  FilterState,
  FilterProviderProps,
} from './filter';

// 钻取分析组件
export {
  DrillDownProvider,
  useDrillDown,
  useWidgetDrill,
  DrillDownPath,
} from './drilldown';
export type {
  DrillLevel,
  DrillPath,
  DrillConfig,
  DrillDownPathProps,
} from './drilldown';

// 图表联动组件
export {
  LinkageProvider,
  useLinkage,
  useWidgetLinkage,
} from './linkage';
export type {
  LinkageType,
  LinkageEvent,
  LinkageConfig,
  HighlightState,
} from './linkage';

// 查看器组件
export {
  DashboardFullscreen,
  FullscreenTrigger,
  useFullscreen,
} from './viewer';
export type {
  FullscreenConfig,
  DashboardFullscreenProps,
  FullscreenTriggerProps,
} from './viewer';
