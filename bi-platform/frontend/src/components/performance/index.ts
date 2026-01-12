/**
 * 性能监控组件导出
 * 物化视图管理、缓存监控、查询分析和优化建议
 */

// 物化视图管理
export {
  MaterializedViewManager,
  MaterializedViewDetail,
} from './MaterializedViewManager';
export type {
  MaterializedView,
  MaterializedViewManagerProps,
  MaterializedViewDetailProps,
} from './MaterializedViewManager';

// 缓存监控
export {
  CacheMonitorDashboard,
  CacheStatsCard,
} from './CacheMonitorDashboard';
export type {
  CacheLayer,
  CacheEntry,
  TimeSeriesPoint,
  CacheMonitorDashboardProps,
  CacheStatsCardProps,
} from './CacheMonitorDashboard';

// 查询性能分析
export {
  QueryPerformancePanel,
  SlowQueryAnalysis,
} from './QueryPerformancePanel';
export type {
  QueryExecution,
  QueryPlanNode,
  QueryStats,
  QueryPerformancePanelProps,
  SlowQueryAnalysisProps,
} from './QueryPerformancePanel';

// 优化建议
export {
  OptimizationSuggestions,
  SuggestionDetailPanel,
} from './OptimizationSuggestions';
export type {
  SuggestionType,
  SuggestionPriority,
  OptimizationSuggestion,
  SystemHealthSummary,
  OptimizationSuggestionsProps,
  SuggestionDetailPanelProps,
} from './OptimizationSuggestions';
