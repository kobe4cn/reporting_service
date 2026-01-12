/**
 * 类型定义统一导出
 */

// 通用类型
export * from './common';

// 认证相关 - 使用显式导出避免与 permission.ts 的 ResourceType 冲突
export type {
  UserStatus,
  UserRole,
  User,
  UserPreferences,
  NotificationPreferences,
  LoginRequest,
  LoginResponse,
  RefreshTokenRequest,
  RefreshTokenResponse,
  RegisterRequest,
  ForgotPasswordRequest,
  ResetPasswordRequest,
  ChangePasswordRequest,
  JwtClaims,
  Permission,
  TenantStatus,
  TenantPlan,
  Tenant,
  TenantSettings,
  SsoConfig,
  TenantQuotas
} from './auth';
export type { ResourceType as AuthResourceType } from './auth';
export type { ActionType as AuthActionType } from './auth';

// 数据源
export * from './datasource';

// 数据集 - 使用显式导出避免与 chart.ts 和 widget.ts 的 TableConfig 冲突
export type {
  DataType,
  FieldType,
  FormatType,
  RelationshipType,
  DatasetStatus,
  Dataset,
  DatasetSchemaConfig,
  FieldConfig,
  SemanticType,
  FieldFormat,
  RelationshipConfig,
  CalculatedField,
  Hierarchy,
  HierarchyLevel,
  RefreshSchedule,
  CreateDatasetRequest,
  CreateTableConfig,
  CreateFieldConfig,
  UpdateDatasetRequest,
  AddFieldRequest,
  UpdateFieldRequest,
  AddRelationshipRequest,
  AddCalculatedFieldRequest,
  ValidateExpressionRequest,
  ValidateExpressionResult,
  DataPreviewRequest,
  PreviewFilter,
  DataPreviewResult,
  PreviewColumn,
  FieldStatistics,
  DatasetAnalysis,
  RelationshipAnalysis,
  AnalysisSuggestion,
  ExpressionFunction,
  ExpressionParameter
} from './dataset';
export type { TableConfig as DatasetTableConfig } from './dataset';
export type { AggregationType, DateGranularity } from './chart';

// 图表 - 使用显式导出避免与 widget.ts 的 ChartConfig 和 TableConfig 冲突
export type {
  ChartType,
  ChartCategory,
  ChartTypeInfo,
  ChartConfig,
  ChartData,
  ChartSeries,
  DimensionMapping,
  MeasureMapping,
  DateGranularity as ChartDateGranularity,
  AggregationType as ChartAggregationType,
  ChartStyleConfig,
  ChartInteractionConfig,
  ClickAction,
  LegendConfig,
  AxisConfig,
  AxisLabelConfig,
  TooltipConfig,
  TextStyle,
  LineStyle,
  BarChartConfig,
  LineChartConfig,
  PieChartConfig,
  KpiConfig,
  GaugeConfig
} from './chart';
export type { ChartConfig as ChartBasicConfig } from './chart';
export type { TableConfig as ChartTableConfig } from './chart';

// Widget - 使用显式导出避免与 chart.ts 的 ChartConfig 和 TableConfig 冲突
export type {
  WidgetType,
  WidgetLayout,
  WidgetConfig,
  BaseWidgetConfig,
  ChartWidgetConfig,
  DrillDownPath,
  TableWidgetConfig,
  TableColumn,
  KpiWidgetConfig,
  KpiComparison,
  KpiSparkline,
  KpiThreshold,
  FilterWidgetConfig,
  FilterType,
  FilterOption,
  TextWidgetConfig,
  ImageWidgetConfig,
  ContainerWidgetConfig,
  WidgetData,
  WidgetEvent,
  WidgetInteraction,
  FilterValue,
  DashboardFilter,
  ChartConfig as WidgetChartConfig,
  TableConfig as WidgetTableConfig,
  KPIConfig,
  TextConfig,
  ImageConfig,
  FilterConfig,
  WidgetTemplate
} from './widget';

// 仪表板
export * from './dashboard';

// 查询 - 使用显式导出避免与 common.ts 的 SortDirection 冲突
export type {
  QueryRequest,
  QueryResult,
  QueryOptions,
  QueryJob,
  QueryError,
  QueryHistory,
  QueryStatus,
  QueryMetadata,
  ColumnMeta,
  DimensionQuery,
  MeasureQuery,
  FilterQuery,
  SortQuery,
  FilterOperator,
  ExecuteQueryOptions,
  CacheStats,
  ExecutionPlan,
  ExecutionPlanNode,
  ExecutionPlanNodeType,
  ExecutionPlanSummary,
  ExecutionPlanAnalysis,
  ExecutionPlanWarning,
  ExecutionPlanSuggestion,
  ColumnMetadata,
  TableMetadata,
  SchemaMetadata,
  QueryExplainResult,
} from './query';
export type { SortDirection as QuerySortDirection } from './query';
export {
  QueryBuilder,
  FILTER_OPERATORS,
  getApplicableOperators,
  getNodeTypeLabel,
  isBottleneckNode,
  hasRowEstimationError,
} from './query';

// 报表
export * from './report';

// 自然语言查询
export * from './nlq';

// 权限管理 - 使用显式导出避免与 auth.ts 的 ResourceType 冲突
export type { ResourceType as PermissionResourceType } from './permission';

// 数据治理
export type {
  DataAssetType,
  DataAssetStatus,
  DataClassification,
  UpdateFrequency,
  DataAssetTag,
  TagCategory,
  DataAssetMetadata,
  DataAssetOwner,
  ColumnDataType,
  ColumnInfo,
  ColumnStatistics,
  DataAsset,
  DataAssetSummary,
  LineageNodeType,
  LineageNode,
  LineageEdge,
  LineageGraph,
  LineageQueryParams,
  CatalogNodeType,
  CatalogNode,
  CatalogTree,
  DataAssetSearchFilters,
  DataAssetSearchParams,
  SearchHighlight,
  DataAssetSearchResult,
  SearchAggregation,
  DataAssetSearchResponse,
  QualityRuleType,
  QualityRule,
  QualityCheckResult,
  AssetQualityReport,
  CreateTagRequest,
  UpdateTagRequest,
  UpdateAssetTagsRequest,
  UpdateAssetMetadataRequest,
  AssetUsageStats,
  RelatedAsset,
} from './governance';

// 实时流处理
export type {
  StreamSourceType,
  CDCConnectorType,
  KafkaAuthType,
  NatsAuthType,
  StreamSinkType,
  WindowType,
  AggregateFunction,
  StreamJobStatus,
  StreamJobHealth,
  KafkaSourceConfig,
  NatsJetStreamSourceConfig,
  WebSocketSourceConfig,
  CDCSourceConfig,
  StreamSourceConfig,
  KafkaSinkConfig,
  ClickHouseSinkConfig,
  PostgreSQLSinkConfig,
  ElasticsearchSinkConfig,
  RedisSinkConfig,
  HttpSinkConfig,
  WebSocketSinkConfig,
  StreamSinkConfig,
  FieldTransform,
  FilterCondition,
  ProcessorType,
  BaseProcessorConfig,
  FilterProcessor,
  TransformProcessor,
  EnrichProcessor,
  DeduplicateProcessor,
  CustomProcessor,
  ProcessorConfig,
  TumblingWindowConfig,
  SlidingWindowConfig,
  SessionWindowConfig,
  WindowConfig,
  AggregateField,
  WindowAggregateConfig,
  StreamJobMetrics,
  StreamJobCheckpoint,
  StreamJobError,
  StreamJobConfig,
  StreamJob,
  CreateStreamJobRequest,
  UpdateStreamJobRequest,
  StreamJobListParams,
  StreamJobOperationResult,
  TestSourceConnectionRequest,
  TestSourceConnectionResult,
  TestSinkConnectionRequest,
  TestSinkConnectionResult,
  ValidateProcessorRequest,
  ValidateProcessorResult,
  StreamSourceTypeInfo,
  StreamSinkTypeInfo,
  WindowTypeInfo,
} from './streaming';
export {
  STREAM_SOURCE_TYPES,
  STREAM_SINK_TYPES,
  WINDOW_TYPES,
  AGGREGATE_FUNCTIONS,
  getStreamJobStatusInfo,
  getStreamJobHealthInfo,
} from './streaming';
// 流处理中的 FilterConfig 与 widget.ts 冲突，使用别名
export type { FilterConfig as StreamFilterConfig } from './streaming';

// 合规管理
export * from './compliance';

// 数据质量
export * from './dataQuality';

// ETL 可视化设计器
export * from './etl';
