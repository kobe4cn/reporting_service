/**
 * 状态管理统一导出
 */

// Auth Store
export { useAuthStore } from './authStore';
export type { User, AuthState } from './authStore';

// Dashboard Store
export {
  useDashboardStore,
  selectSelectedWidgets,
  selectWidgetById,
} from './dashboardStore';
export type {
  EditorMode,
  Selection,
  HistoryState,
  Clipboard,
  DragState,
  DashboardState,
} from './dashboardStore';

// DataSource Store
export {
  useDataSourceStore,
  selectDataSourceById,
  selectDataSourcesByType,
  selectActiveDataSources,
} from './dataSourceStore';
export type {
  ConnectionTestState,
  DataSourceState,
} from './dataSourceStore';

// Dataset Store
export {
  useDatasetStore,
  selectDatasetById,
  selectFieldsByType,
  selectAllFields,
} from './datasetStore';
export type {
  FieldEditState,
  RelationshipEditState,
  DatasetState,
} from './datasetStore';

// UI Store
export {
  useUIStore,
  showSuccessNotification,
  showErrorNotification,
  showWarningNotification,
  showInfoNotification,
} from './uiStore';
export type {
  ThemeMode,
  Notification,
  ModalState,
  ConfirmDialog,
  UIState,
} from './uiStore';

// Query Store
export {
  useQueryStore,
  selectRecentExecutions,
  selectSuccessfulExecutions,
  selectExecutionById,
  selectIsQueryRunning,
} from './queryStore';
export type {
  QueryStatus,
  QueryExecution,
  QueryState,
} from './queryStore';
