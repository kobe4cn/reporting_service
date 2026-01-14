/**
 * 协作组件统一导出
 */

// 协作 Provider
export {
  default as CollaborationProvider,
  useCollaboration,
  useCollaborationOptional,
  useResourceCollaboration,
  useUnreadCount,
  useOnlineUsers,
  useConnectionStatus,
} from './CollaborationProvider';
export type {
  CollaborationProviderProps,
  CollaborationContextValue,
  CollaborationState,
  CollaborationActions,
  ConnectionStatus,
  CollaborationEventHandler,
} from './CollaborationProvider';

// 分享功能组件
export { default as ShareDialog, ShareButton } from './ShareDialog';
export type { ShareDialogProps, ShareButtonProps } from './ShareDialog';

export { default as SharePermissions, PermissionBadge, getPermissionLabel, getPermissionDescription } from './SharePermissions';
export type { SharePermissionsProps, PermissionBadgeProps } from './SharePermissions';

export { default as ShareLink, ShareLinkDisplay } from './ShareLink';
export type { ShareLinkProps, ShareLinkDisplayProps } from './ShareLink';

// 评论系统组件
export { default as CommentThread, CommentList } from './CommentThread';
export type { CommentThreadProps, CommentListProps } from './CommentThread';

export { default as CommentInput, InlineCommentInput } from './CommentInput';
export type { CommentInputProps, InlineCommentInputProps } from './CommentInput';

export {
  default as MentionPicker,
  parseMentions,
  formatMention,
  formatMentionDisplay,
  renderTextWithMentions,
  useMentionInput,
} from './MentionPicker';
export type { MentionPickerProps, MentionableUser, UseMentionInputOptions, UseMentionInputReturn } from './MentionPicker';

// 通知中心组件
export { default as NotificationCenter, NotificationPreview } from './NotificationCenter';
export type { NotificationCenterProps, NotificationFilters, NotificationPreviewProps } from './NotificationCenter';

export { default as NotificationItem, NotificationItemSkeleton, EmptyNotifications } from './NotificationItem';
export type { NotificationItemProps, EmptyNotificationsProps } from './NotificationItem';

export { default as NotificationBadge, NotificationButton, CountBadge, StatusBadge } from './NotificationBadge';
export type { NotificationBadgeProps, NotificationButtonProps, CountBadgeProps, StatusBadgeProps } from './NotificationBadge';

// 活动日志组件
export { default as ActivityFeed, ResourceActivityPanel, ActivityTimeline } from './ActivityFeed';
export type { ActivityFeedProps, ResourceActivityPanelProps, ActivityTimelineProps } from './ActivityFeed';

export {
  default as ActivityItem,
  ActivityItemSkeleton,
  EmptyActivity,
  ActivityTypeIcon,
  getActivityTypeLabel,
  getActivityVerb,
} from './ActivityItem';
export type { ActivityItemProps } from './ActivityItem';

// 告警管理组件
export { default as AlertRuleEditor } from './AlertRuleEditor';
export type { AlertRuleEditorProps } from './AlertRuleEditor';

export { default as AlertList, AlertDetailCard } from './AlertList';
export type { AlertListProps, AlertDetailCardProps } from './AlertList';

// 通知增强组件
export { default as NotificationSettings } from './NotificationSettings';
export type { NotificationSettingsProps, ExtendedNotificationPreferences } from './NotificationSettings';

export {
  default as RealtimeNotifications,
  useRealtimeNotifications,
  ConnectionStatusIndicator,
} from './RealtimeNotifications';
export type { RealtimeNotificationsProps, ConnectionStatusIndicatorProps } from './RealtimeNotifications';

export { default as NotificationGroup, NotificationGroupSummary } from './NotificationGroup';
export type { NotificationGroupProps, NotificationGroupSummaryProps } from './NotificationGroup';
