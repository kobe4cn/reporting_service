/**
 * 服务层统一导出
 */

export { apiClient } from './api';

// 认证服务
export { authService } from './auth.service';

// 数据源服务
export { dataSourceService } from './datasource.service';
export type { DataSourceListParams } from './datasource.service';

// 数据集服务
export { datasetService } from './dataset.service';
export type { DatasetListParams } from './dataset.service';

// 仪表板服务
export { dashboardService } from './dashboard.service';
export type { DashboardListParams } from './dashboard.service';

// Widget 服务
export { widgetService } from './widget.service';
export type {
  WidgetDataRequest,
  BatchWidgetDataRequest,
  WidgetDrillDownRequest,
} from './widget.service';

// 报表服务
export { reportService } from './report.service';
export type {
  ReportListParams,
  CreateReportRequest,
  UpdateReportRequest,
  ExecuteReportRequest,
} from './report.service';

// 查询服务
export { queryService } from './query.service';
export type {
  QueryExecutionOptions,
  QueryHistory,
  SavedQuery,
} from './query.service';

// NLQ 服务
export { nlqService } from './nlq.service';
export type {
  NLQConfig,
  NLQSessionListParams,
} from './nlq.service';

// 实时流数据服务
export { streamingService } from './streaming.service';
export type {
  StreamDataPoint,
  StreamConfig,
  StreamStatus,
  SubscribeOptions,
  StreamMessage,
} from './streaming.service';

// 权限管理服务
export { permissionService } from './permission.service';
export type { PermissionService } from './permission.service';

// 协作功能服务
export { collaborationService } from './collaboration.service';
export type {
  // 分享相关
  SharePermissionLevel,
  ShareTargetType,
  ShareableResourceType,
  ShareItem,
  ShareLink,
  ShareSettings,
  CreateShareRequest,
  CreateShareLinkRequest,
  ShareableTarget,
  // 评论相关
  CommentStatus,
  Comment,
  CommentPosition,
  CommentMention,
  CommentAttachment,
  CommentReaction,
  CreateCommentRequest,
  UpdateCommentRequest,
  CommentThread,
  // 通知相关
  NotificationType,
  NotificationPriority,
  Notification,
  NotificationAction,
  NotificationStats,
  NotificationPreferences,
  // 活动日志相关
  ActivityType,
  ActivityItem,
  ActivityChange,
  ActivityListParams,
  // 告警相关
  AlertConditionOperator,
  AlertCondition,
  AlertTrigger,
  AlertChannelType,
  AlertChannel,
  AlertRule,
  AlertInstance,
  AlertNotification,
  CreateAlertRuleRequest,
  UpdateAlertRuleRequest,
  AlertListParams,
  // WebSocket 相关
  CollaborationMessageType,
  CollaborationMessage,
  UserPresence,
} from './collaboration.service';

// ETL 服务
export { etlService } from './etl.service';
export type {
  CreatePipelineRequest,
  UpdatePipelineRequest,
  ListPipelinesParams,
  ExecutePipelineRequest,
  ValidatePipelineResult,
  PipelinePreviewResult,
} from './etl.service';
