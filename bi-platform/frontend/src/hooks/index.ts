/**
 * Hooks 统一导出
 */

// Auth Hooks
export {
  useCurrentUser,
  useLogin,
  useLogout,
  useRegister,
  useChangePassword,
  useForgotPassword,
  useResetPassword,
  useUpdateProfile,
  useRefreshToken,
  authKeys,
} from './useAuth';

// Dashboard Hooks
export {
  useDashboards,
  useDashboardsInfinite,
  useDashboard,
  useDashboardWidgets,
  useDashboardVersions,
  useDashboardVersion,
  useDashboardShare,
  useDashboardSubscriptions,
  useRecentDashboards,
  useFavoriteDashboards,
  dashboardKeys,
} from './useDashboards';

// Dashboard Mutation Hooks
export {
  useCreateDashboard,
  useUpdateDashboard,
  useDeleteDashboard,
  useDuplicateDashboard,
  usePublishDashboard,
  useUnpublishDashboard,
  useAddWidget,
  useUpdateWidget,
  useDeleteWidget,
  useUpdateWidgetPositions,
  useUpdateShareSettings,
  useGeneratePublicLink,
  useAddToFavorites,
  useRemoveFromFavorites,
  useExportDashboard,
  useRefreshDashboard,
  useRollbackDashboard,
} from './useDashboardMutations';

// DataSource Hooks
export {
  useDataSources,
  useDataSource,
  useDataSourceSchema,
  useDataSourceTables,
  useDataSourceColumns,
  useDataSourcePreview,
  dataSourceKeys,
} from './useDataSources';

// DataSource Mutation Hooks
export {
  useCreateDataSource,
  useUpdateDataSource,
  useDeleteDataSource,
  useTestConnection,
  useTestNewConnection,
  useSyncMetadata,
  useHealthCheck,
} from './useDataSourceMutations';

// Dataset Hooks
export {
  useDatasets,
  useDataset,
  useDatasetFields,
  useDatasetRelationships,
  useDatasetCalculatedFields,
  useDatasetVersions,
  useDatasetPreview,
  useFieldStatistics,
  datasetKeys,
} from './useDatasets';

// Dataset Mutation Hooks
export {
  useCreateDataset,
  useUpdateDataset,
  useDeleteDataset,
  usePublishDataset,
  useAddField,
  useUpdateField,
  useDeleteField,
  useAddRelationship,
  useUpdateRelationship,
  useDeleteRelationship,
  useAddCalculatedField,
  useUpdateCalculatedField,
  useDeleteCalculatedField,
  useValidateExpression,
  useAnalyzeDataset,
  useValidateDataset,
  useRefreshDataset,
} from './useDatasetMutations';

// Report Hooks
export {
  useReports,
  useReport,
  useReportSchedule,
  useReportExecutions,
  useReportExecution,
  useReportRecipients,
  useReportTemplates,
  reportKeys,
} from './useReports';

// Report Mutation Hooks
export {
  useCreateReport,
  useUpdateReport,
  useDeleteReport,
  useEnableReport,
  useDisableReport,
  useUpdateSchedule,
  usePauseSchedule,
  useResumeSchedule,
  useExecuteReport,
  useDownloadExecution,
  useRetryExecution,
  useCancelExecution,
  useUpdateRecipients,
  usePreviewReport,
  useSendTestEmail,
  useCreateFromTemplate,
} from './useReportMutations';

// Query Hooks
export {
  useExecuteQuery,
  useExecuteSQL,
  useExplainQuery,
  useValidateQuery,
  useCancelQuery,
  useQueryStatus,
  useSubmitAsyncQuery,
  useAsyncQueryResult,
  useQueryHistory,
  useRerunHistoryQuery,
  useClearQueryHistory,
  useSavedQueries,
  useSavedQuery,
  useSaveQuery,
  useUpdateSavedQuery,
  useDeleteSavedQuery,
  useExecuteSavedQuery,
  useQueryAutocomplete,
  useQuerySuggestions,
  queryKeys,
} from './useQueryExecution';

// NLQ Hooks
export {
  useNLQSessions,
  useNLQSession,
  useCreateNLQSession,
  useDeleteNLQSession,
  useClearNLQSessions,
  useNLQMessages,
  useSendNLQMessage,
  useRegenerateNLQResponse,
  useNLQFeedback,
  useQuickNLQ,
  useTranslateToQuery,
  useExplainNLQ,
  useNLQSuggestions,
  useNLQAutocomplete,
  useRelatedQuestions,
  useVisualizationSuggestions,
  useAutoGenerateChart,
  useNLQConfig,
  useUpdateNLQConfig,
  useAvailableModels,
  nlqKeys,
} from './useNLQ';

// Widget Data Hooks
export {
  useWidgetChartData,
  useWidgetTableData,
  useWidgetKPIData,
  widgetDataKeys,
} from './useWidgetData';

// Streaming Data Hooks
export {
  useStreamData,
  useAggregatedStream,
  useMultiStream,
} from './useStreamData';
export type {
  UseStreamDataOptions,
  UseStreamDataReturn,
  UseAggregatedStreamOptions,
  UseMultiStreamOptions,
} from './useStreamData';
