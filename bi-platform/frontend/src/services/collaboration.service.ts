/**
 * 协作功能服务
 * 对接后端: /api/v1/collaboration/*
 * 提供分享、评论、通知、活动日志、告警等协作功能
 */

import { apiClient } from './api';
import type { PageRequest, PageResponse } from '@/types';

// ============ 分享相关类型 ============

// 分享权限级别
export type SharePermissionLevel = 'view' | 'edit' | 'admin';

// 分享目标类型
export type ShareTargetType = 'user' | 'group' | 'role' | 'public';

// 资源类型
export type ShareableResourceType = 'dashboard' | 'report' | 'dataset' | 'datasource';

// 分享项
export interface ShareItem {
  id: string;
  targetType: ShareTargetType;
  targetId: string;
  targetName: string;
  targetEmail?: string;
  targetAvatarUrl?: string;
  permission: SharePermissionLevel;
  createdAt: string;
  createdBy: string;
  expiresAt?: string;
}

// 分享链接
export interface ShareLink {
  id: string;
  url: string;
  token: string;
  permission: SharePermissionLevel;
  requiresPassword: boolean;
  password?: string;
  expiresAt?: string;
  maxViews?: number;
  currentViews: number;
  allowDownload: boolean;
  createdAt: string;
  createdBy: string;
  isActive: boolean;
}

// 分享设置
export interface ShareSettings {
  resourceType: ShareableResourceType;
  resourceId: string;
  shares: ShareItem[];
  publicLink?: ShareLink;
  inheritedFrom?: string;
  allowReshare: boolean;
}

// 创建分享请求
export interface CreateShareRequest {
  resourceType: ShareableResourceType;
  resourceId: string;
  targetType: ShareTargetType;
  targetId: string;
  permission: SharePermissionLevel;
  expiresAt?: string;
  message?: string;
  notifyRecipient?: boolean;
}

// 创建分享链接请求
export interface CreateShareLinkRequest {
  resourceType: ShareableResourceType;
  resourceId: string;
  permission: SharePermissionLevel;
  password?: string;
  expiresAt?: string;
  maxViews?: number;
  allowDownload?: boolean;
}

// 用户/组搜索结果（用于分享时选择目标）
export interface ShareableTarget {
  id: string;
  type: ShareTargetType;
  name: string;
  email?: string;
  avatarUrl?: string;
  description?: string;
}

// ============ 评论相关类型 ============

// 评论状态
export type CommentStatus = 'active' | 'resolved' | 'deleted';

// 评论
export interface Comment {
  id: string;
  resourceType: ShareableResourceType;
  resourceId: string;
  parentId?: string;
  content: string;
  mentions: CommentMention[];
  attachments?: CommentAttachment[];
  status: CommentStatus;
  position?: CommentPosition;
  reactions?: CommentReaction[];
  replyCount: number;
  createdAt: string;
  createdBy: string;
  createdByName: string;
  createdByAvatarUrl?: string;
  updatedAt?: string;
  resolvedAt?: string;
  resolvedBy?: string;
}

// 评论位置（用于在仪表板/图表上精确定位评论）
export interface CommentPosition {
  widgetId?: string;
  x?: number;
  y?: number;
  dataPoint?: Record<string, unknown>;
}

// 评论中的 @提及
export interface CommentMention {
  userId: string;
  userName: string;
  startIndex: number;
  endIndex: number;
}

// 评论附件
export interface CommentAttachment {
  id: string;
  name: string;
  url: string;
  type: string;
  size: number;
}

// 评论反应
export interface CommentReaction {
  emoji: string;
  count: number;
  users: Array<{ id: string; name: string }>;
  hasReacted: boolean;
}

// 创建评论请求
export interface CreateCommentRequest {
  resourceType: ShareableResourceType;
  resourceId: string;
  parentId?: string;
  content: string;
  mentions?: Array<{ userId: string; startIndex: number; endIndex: number }>;
  position?: CommentPosition;
}

// 更新评论请求
export interface UpdateCommentRequest {
  content?: string;
  mentions?: Array<{ userId: string; startIndex: number; endIndex: number }>;
  status?: CommentStatus;
}

// 评论线程
export interface CommentThread {
  rootComment: Comment;
  replies: Comment[];
  totalReplies: number;
  hasMore: boolean;
}

// ============ 通知相关类型 ============

// 通知类型
export type NotificationType =
  | 'share_received'
  | 'share_accepted'
  | 'comment_added'
  | 'comment_reply'
  | 'comment_mention'
  | 'comment_resolved'
  | 'alert_triggered'
  | 'alert_resolved'
  | 'report_ready'
  | 'dashboard_updated'
  | 'permission_changed'
  | 'system_announcement';

// 通知优先级
export type NotificationPriority = 'low' | 'normal' | 'high' | 'urgent';

// 通知
export interface Notification {
  id: string;
  type: NotificationType;
  priority: NotificationPriority;
  title: string;
  message: string;
  resourceType?: ShareableResourceType;
  resourceId?: string;
  resourceName?: string;
  actorId?: string;
  actorName?: string;
  actorAvatarUrl?: string;
  data?: Record<string, unknown>;
  isRead: boolean;
  readAt?: string;
  createdAt: string;
  expiresAt?: string;
  actionUrl?: string;
  actions?: NotificationAction[];
}

// 通知操作按钮
export interface NotificationAction {
  id: string;
  label: string;
  type: 'primary' | 'secondary' | 'danger';
  url?: string;
  action?: string;
}

// 通知统计
export interface NotificationStats {
  total: number;
  unread: number;
  byType: Record<NotificationType, number>;
  byPriority: Record<NotificationPriority, number>;
}

// 通知偏好设置
export interface NotificationPreferences {
  email: {
    enabled: boolean;
    digestFrequency: 'instant' | 'hourly' | 'daily' | 'weekly' | 'never';
    types: Partial<Record<NotificationType, boolean>>;
  };
  push: {
    enabled: boolean;
    types: Partial<Record<NotificationType, boolean>>;
  };
  inApp: {
    enabled: boolean;
    playSound: boolean;
    showDesktopNotification: boolean;
    types: Partial<Record<NotificationType, boolean>>;
  };
}

// ============ 活动日志相关类型 ============

// 活动类型
export type ActivityType =
  | 'created'
  | 'updated'
  | 'deleted'
  | 'published'
  | 'unpublished'
  | 'shared'
  | 'unshared'
  | 'viewed'
  | 'exported'
  | 'commented'
  | 'duplicated'
  | 'restored'
  | 'permission_changed'
  | 'settings_changed';

// 活动日志项
export interface ActivityItem {
  id: string;
  type: ActivityType;
  resourceType: ShareableResourceType;
  resourceId: string;
  resourceName: string;
  actorId: string;
  actorName: string;
  actorAvatarUrl?: string;
  description: string;
  changes?: ActivityChange[];
  metadata?: Record<string, unknown>;
  createdAt: string;
  ipAddress?: string;
  userAgent?: string;
}

// 活动变更详情
export interface ActivityChange {
  field: string;
  fieldLabel: string;
  oldValue?: unknown;
  newValue?: unknown;
}

// 活动日志查询参数
export interface ActivityListParams extends PageRequest {
  resourceType?: ShareableResourceType;
  resourceId?: string;
  actorId?: string;
  types?: ActivityType[];
  startDate?: string;
  endDate?: string;
}

// ============ 告警相关类型 ============

// 告警规则条件操作符
export type AlertConditionOperator =
  | 'equals'
  | 'not_equals'
  | 'greater_than'
  | 'greater_than_or_equals'
  | 'less_than'
  | 'less_than_or_equals'
  | 'between'
  | 'not_between'
  | 'contains'
  | 'not_contains'
  | 'is_null'
  | 'is_not_null'
  | 'change_percent'
  | 'anomaly';

// 告警规则条件
export interface AlertCondition {
  id: string;
  field: string;
  fieldLabel: string;
  operator: AlertConditionOperator;
  value: unknown;
  value2?: unknown;
  aggregation?: 'sum' | 'avg' | 'min' | 'max' | 'count';
  timeWindow?: number;
  timeWindowUnit?: 'minutes' | 'hours' | 'days';
}

// 告警规则触发器
export interface AlertTrigger {
  conditions: AlertCondition[];
  logic: 'and' | 'or';
  consecutiveCount?: number;
  cooldownMinutes?: number;
}

// 告警通知渠道
export type AlertChannelType = 'email' | 'slack' | 'webhook' | 'sms' | 'in_app';

// 告警通知渠道配置
export interface AlertChannel {
  id: string;
  type: AlertChannelType;
  name: string;
  config: Record<string, unknown>;
  enabled: boolean;
}

// 告警规则
export interface AlertRule {
  id: string;
  name: string;
  description?: string;
  resourceType: ShareableResourceType;
  resourceId: string;
  resourceName: string;
  trigger: AlertTrigger;
  channels: AlertChannel[];
  severity: 'info' | 'warning' | 'error' | 'critical';
  enabled: boolean;
  schedule?: {
    frequency: 'realtime' | 'hourly' | 'daily' | 'weekly';
    time?: string;
    timezone?: string;
  };
  createdAt: string;
  createdBy: string;
  updatedAt: string;
  lastTriggeredAt?: string;
  lastCheckedAt?: string;
}

// 告警实例
export interface AlertInstance {
  id: string;
  ruleId: string;
  ruleName: string;
  resourceType: ShareableResourceType;
  resourceId: string;
  resourceName: string;
  severity: 'info' | 'warning' | 'error' | 'critical';
  status: 'triggered' | 'acknowledged' | 'resolved' | 'snoozed';
  message: string;
  details: Record<string, unknown>;
  triggeredAt: string;
  acknowledgedAt?: string;
  acknowledgedBy?: string;
  resolvedAt?: string;
  resolvedBy?: string;
  snoozedUntil?: string;
  notifications: AlertNotification[];
}

// 告警通知记录
export interface AlertNotification {
  channelId: string;
  channelType: AlertChannelType;
  status: 'pending' | 'sent' | 'failed';
  sentAt?: string;
  error?: string;
}

// 创建告警规则请求
export interface CreateAlertRuleRequest {
  name: string;
  description?: string;
  resourceType: ShareableResourceType;
  resourceId: string;
  trigger: AlertTrigger;
  channels: Array<Omit<AlertChannel, 'id'>>;
  severity: AlertRule['severity'];
  enabled?: boolean;
  schedule?: AlertRule['schedule'];
}

// 更新告警规则请求
export interface UpdateAlertRuleRequest extends Partial<CreateAlertRuleRequest> {}

// 告警列表查询参数
export interface AlertListParams extends PageRequest {
  resourceType?: ShareableResourceType;
  resourceId?: string;
  severity?: AlertRule['severity'][];
  status?: AlertInstance['status'][];
  startDate?: string;
  endDate?: string;
}

// ============ WebSocket 实时消息类型 ============

// 协作 WebSocket 消息类型
export type CollaborationMessageType =
  | 'comment_added'
  | 'comment_updated'
  | 'comment_deleted'
  | 'notification_received'
  | 'share_updated'
  | 'alert_triggered'
  | 'alert_status_changed'
  | 'user_presence'
  | 'cursor_move'
  | 'typing_indicator';

// 协作 WebSocket 消息
export interface CollaborationMessage {
  type: CollaborationMessageType;
  resourceType?: ShareableResourceType;
  resourceId?: string;
  payload: unknown;
  timestamp: string;
  actorId?: string;
}

// 用户在线状态
export interface UserPresence {
  userId: string;
  userName: string;
  avatarUrl?: string;
  resourceType: ShareableResourceType;
  resourceId: string;
  status: 'viewing' | 'editing';
  cursor?: { x: number; y: number };
  lastActiveAt: string;
}

const BASE_PATH = '/collaboration';

// ============ WebSocket 连接管理 ============

class CollaborationWebSocket {
  private ws: WebSocket | null = null;
  private reconnectAttempts = 0;
  private maxReconnectAttempts = 5;
  private reconnectDelay = 1000;
  private messageHandlers: Map<CollaborationMessageType, Set<(msg: CollaborationMessage) => void>> = new Map();
  private isConnecting = false;

  connect(resourceType: ShareableResourceType, resourceId: string): void {
    if (this.ws?.readyState === WebSocket.OPEN || this.isConnecting) {
      return;
    }

    this.isConnecting = true;
    const protocol = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
    const baseUrl = import.meta.env.VITE_API_BASE_URL || '/api/v1';
    const wsUrl = `${protocol}//${window.location.host}${baseUrl}${BASE_PATH}/ws/${resourceType}/${resourceId}`;

    this.ws = new WebSocket(wsUrl);

    this.ws.onopen = () => {
      this.reconnectAttempts = 0;
      this.isConnecting = false;
    };

    this.ws.onmessage = (event) => {
      try {
        const message = JSON.parse(event.data) as CollaborationMessage;
        const handlers = this.messageHandlers.get(message.type);
        handlers?.forEach((handler) => handler(message));
      } catch (err) {
        console.error('解析协作消息失败:', err);
      }
    };

    this.ws.onclose = () => {
      this.isConnecting = false;
      this.handleReconnect(resourceType, resourceId);
    };

    this.ws.onerror = () => {
      this.isConnecting = false;
    };
  }

  private handleReconnect(resourceType: ShareableResourceType, resourceId: string): void {
    if (this.reconnectAttempts < this.maxReconnectAttempts) {
      setTimeout(() => {
        this.reconnectAttempts++;
        this.connect(resourceType, resourceId);
      }, this.reconnectDelay * Math.pow(2, this.reconnectAttempts));
    }
  }

  disconnect(): void {
    if (this.ws) {
      this.ws.close();
      this.ws = null;
    }
    this.reconnectAttempts = 0;
    this.isConnecting = false;
  }

  subscribe(type: CollaborationMessageType, handler: (msg: CollaborationMessage) => void): () => void {
    if (!this.messageHandlers.has(type)) {
      this.messageHandlers.set(type, new Set());
    }
    this.messageHandlers.get(type)!.add(handler);

    return () => {
      this.messageHandlers.get(type)?.delete(handler);
    };
  }

  send(message: Omit<CollaborationMessage, 'timestamp'>): boolean {
    if (this.ws?.readyState === WebSocket.OPEN) {
      this.ws.send(JSON.stringify({ ...message, timestamp: new Date().toISOString() }));
      return true;
    }
    return false;
  }

  getStatus(): 'connected' | 'connecting' | 'disconnected' {
    if (!this.ws) return 'disconnected';
    switch (this.ws.readyState) {
      case WebSocket.OPEN:
        return 'connected';
      case WebSocket.CONNECTING:
        return 'connecting';
      default:
        return 'disconnected';
    }
  }
}

const collaborationWs = new CollaborationWebSocket();

// ============ 协作服务 ============

export const collaborationService = {
  // ============ 分享功能 ============

  /**
   * 获取资源的分享设置
   * GET /api/v1/collaboration/shares/:resourceType/:resourceId
   */
  getShareSettings: (resourceType: ShareableResourceType, resourceId: string): Promise<ShareSettings> =>
    apiClient.get<ShareSettings>(`${BASE_PATH}/shares/${resourceType}/${resourceId}`),

  /**
   * 搜索可分享的目标（用户/组/角色）
   * GET /api/v1/collaboration/shares/targets/search
   */
  searchShareableTargets: (query: string, types?: ShareTargetType[]): Promise<ShareableTarget[]> =>
    apiClient.get<ShareableTarget[]>(`${BASE_PATH}/shares/targets/search`, {
      params: { query, types: types?.join(',') },
    }),

  /**
   * 创建分享
   * POST /api/v1/collaboration/shares
   */
  createShare: (data: CreateShareRequest): Promise<ShareItem> =>
    apiClient.post<ShareItem>(`${BASE_PATH}/shares`, data),

  /**
   * 更新分享权限
   * PUT /api/v1/collaboration/shares/:shareId
   */
  updateShare: (shareId: string, permission: SharePermissionLevel, expiresAt?: string): Promise<ShareItem> =>
    apiClient.put<ShareItem>(`${BASE_PATH}/shares/${shareId}`, { permission, expiresAt }),

  /**
   * 删除分享
   * DELETE /api/v1/collaboration/shares/:shareId
   */
  deleteShare: (shareId: string): Promise<void> =>
    apiClient.delete(`${BASE_PATH}/shares/${shareId}`),

  /**
   * 创建公开分享链接
   * POST /api/v1/collaboration/shares/links
   */
  createShareLink: (data: CreateShareLinkRequest): Promise<ShareLink> =>
    apiClient.post<ShareLink>(`${BASE_PATH}/shares/links`, data),

  /**
   * 更新分享链接
   * PUT /api/v1/collaboration/shares/links/:linkId
   */
  updateShareLink: (
    linkId: string,
    data: Partial<Pick<CreateShareLinkRequest, 'password' | 'expiresAt' | 'maxViews' | 'allowDownload'>>
  ): Promise<ShareLink> =>
    apiClient.put<ShareLink>(`${BASE_PATH}/shares/links/${linkId}`, data),

  /**
   * 禁用分享链接
   * DELETE /api/v1/collaboration/shares/links/:linkId
   */
  disableShareLink: (linkId: string): Promise<void> =>
    apiClient.delete(`${BASE_PATH}/shares/links/${linkId}`),

  /**
   * 验证分享链接密码
   * POST /api/v1/collaboration/shares/links/:token/verify
   */
  verifyShareLinkPassword: (token: string, password: string): Promise<{ valid: boolean; resource?: unknown }> =>
    apiClient.post(`${BASE_PATH}/shares/links/${token}/verify`, { password }),

  // ============ 评论功能 ============

  /**
   * 获取资源的评论列表
   * GET /api/v1/collaboration/comments/:resourceType/:resourceId
   */
  getComments: (
    resourceType: ShareableResourceType,
    resourceId: string,
    params?: { status?: CommentStatus; parentId?: string } & PageRequest
  ): Promise<PageResponse<Comment>> =>
    apiClient.get<PageResponse<Comment>>(`${BASE_PATH}/comments/${resourceType}/${resourceId}`, { params }),

  /**
   * 获取评论线程（含回复）
   * GET /api/v1/collaboration/comments/:commentId/thread
   */
  getCommentThread: (commentId: string, params?: PageRequest): Promise<CommentThread> =>
    apiClient.get<CommentThread>(`${BASE_PATH}/comments/${commentId}/thread`, { params }),

  /**
   * 创建评论
   * POST /api/v1/collaboration/comments
   */
  createComment: (data: CreateCommentRequest): Promise<Comment> =>
    apiClient.post<Comment>(`${BASE_PATH}/comments`, data),

  /**
   * 更新评论
   * PUT /api/v1/collaboration/comments/:commentId
   */
  updateComment: (commentId: string, data: UpdateCommentRequest): Promise<Comment> =>
    apiClient.put<Comment>(`${BASE_PATH}/comments/${commentId}`, data),

  /**
   * 删除评论
   * DELETE /api/v1/collaboration/comments/:commentId
   */
  deleteComment: (commentId: string): Promise<void> =>
    apiClient.delete(`${BASE_PATH}/comments/${commentId}`),

  /**
   * 解决评论
   * POST /api/v1/collaboration/comments/:commentId/resolve
   */
  resolveComment: (commentId: string): Promise<Comment> =>
    apiClient.post<Comment>(`${BASE_PATH}/comments/${commentId}/resolve`),

  /**
   * 重新打开评论
   * POST /api/v1/collaboration/comments/:commentId/reopen
   */
  reopenComment: (commentId: string): Promise<Comment> =>
    apiClient.post<Comment>(`${BASE_PATH}/comments/${commentId}/reopen`),

  /**
   * 添加反应
   * POST /api/v1/collaboration/comments/:commentId/reactions
   */
  addReaction: (commentId: string, emoji: string): Promise<CommentReaction[]> =>
    apiClient.post<CommentReaction[]>(`${BASE_PATH}/comments/${commentId}/reactions`, { emoji }),

  /**
   * 移除反应
   * DELETE /api/v1/collaboration/comments/:commentId/reactions/:emoji
   */
  removeReaction: (commentId: string, emoji: string): Promise<CommentReaction[]> =>
    apiClient.delete<CommentReaction[]>(`${BASE_PATH}/comments/${commentId}/reactions/${encodeURIComponent(emoji)}`),

  /**
   * 搜索可 @提及的用户
   * GET /api/v1/collaboration/comments/mentions/search
   */
  searchMentionableUsers: (
    query: string,
    resourceType: ShareableResourceType,
    resourceId: string
  ): Promise<Array<{ id: string; name: string; email: string; avatarUrl?: string }>> =>
    apiClient.get(`${BASE_PATH}/comments/mentions/search`, {
      params: { query, resourceType, resourceId },
    }),

  // ============ 通知功能 ============

  /**
   * 获取通知列表
   * GET /api/v1/collaboration/notifications
   */
  getNotifications: (params?: {
    isRead?: boolean;
    types?: NotificationType[];
    priority?: NotificationPriority[];
  } & PageRequest): Promise<PageResponse<Notification>> =>
    apiClient.get<PageResponse<Notification>>(`${BASE_PATH}/notifications`, {
      params: {
        ...params,
        types: params?.types?.join(','),
        priority: params?.priority?.join(','),
      },
    }),

  /**
   * 获取通知统计
   * GET /api/v1/collaboration/notifications/stats
   */
  getNotificationStats: (): Promise<NotificationStats> =>
    apiClient.get<NotificationStats>(`${BASE_PATH}/notifications/stats`),

  /**
   * 标记通知为已读
   * POST /api/v1/collaboration/notifications/:notificationId/read
   */
  markAsRead: (notificationId: string): Promise<Notification> =>
    apiClient.post<Notification>(`${BASE_PATH}/notifications/${notificationId}/read`),

  /**
   * 批量标记通知为已读
   * POST /api/v1/collaboration/notifications/read
   */
  markAllAsRead: (notificationIds?: string[]): Promise<{ count: number }> =>
    apiClient.post(`${BASE_PATH}/notifications/read`, { notificationIds }),

  /**
   * 删除通知
   * DELETE /api/v1/collaboration/notifications/:notificationId
   */
  deleteNotification: (notificationId: string): Promise<void> =>
    apiClient.delete(`${BASE_PATH}/notifications/${notificationId}`),

  /**
   * 批量删除通知
   * DELETE /api/v1/collaboration/notifications
   */
  deleteNotifications: (notificationIds: string[]): Promise<{ count: number }> =>
    apiClient.delete(`${BASE_PATH}/notifications`, { data: { notificationIds } }),

  /**
   * 获取通知偏好设置
   * GET /api/v1/collaboration/notifications/preferences
   */
  getNotificationPreferences: (): Promise<NotificationPreferences> =>
    apiClient.get<NotificationPreferences>(`${BASE_PATH}/notifications/preferences`),

  /**
   * 更新通知偏好设置
   * PUT /api/v1/collaboration/notifications/preferences
   */
  updateNotificationPreferences: (preferences: Partial<NotificationPreferences>): Promise<NotificationPreferences> =>
    apiClient.put<NotificationPreferences>(`${BASE_PATH}/notifications/preferences`, preferences),

  // ============ 活动日志 ============

  /**
   * 获取活动日志列表
   * GET /api/v1/collaboration/activities
   */
  getActivities: (params?: ActivityListParams): Promise<PageResponse<ActivityItem>> =>
    apiClient.get<PageResponse<ActivityItem>>(`${BASE_PATH}/activities`, {
      params: {
        ...params,
        types: params?.types?.join(','),
      },
    }),

  /**
   * 获取资源的活动日志
   * GET /api/v1/collaboration/activities/:resourceType/:resourceId
   */
  getResourceActivities: (
    resourceType: ShareableResourceType,
    resourceId: string,
    params?: PageRequest
  ): Promise<PageResponse<ActivityItem>> =>
    apiClient.get<PageResponse<ActivityItem>>(
      `${BASE_PATH}/activities/${resourceType}/${resourceId}`,
      { params }
    ),

  // ============ 告警功能 ============

  /**
   * 获取告警规则列表
   * GET /api/v1/collaboration/alerts/rules
   */
  getAlertRules: (params?: {
    resourceType?: ShareableResourceType;
    resourceId?: string;
    enabled?: boolean;
  } & PageRequest): Promise<PageResponse<AlertRule>> =>
    apiClient.get<PageResponse<AlertRule>>(`${BASE_PATH}/alerts/rules`, { params }),

  /**
   * 获取告警规则详情
   * GET /api/v1/collaboration/alerts/rules/:ruleId
   */
  getAlertRule: (ruleId: string): Promise<AlertRule> =>
    apiClient.get<AlertRule>(`${BASE_PATH}/alerts/rules/${ruleId}`),

  /**
   * 创建告警规则
   * POST /api/v1/collaboration/alerts/rules
   */
  createAlertRule: (data: CreateAlertRuleRequest): Promise<AlertRule> =>
    apiClient.post<AlertRule>(`${BASE_PATH}/alerts/rules`, data),

  /**
   * 更新告警规则
   * PUT /api/v1/collaboration/alerts/rules/:ruleId
   */
  updateAlertRule: (ruleId: string, data: UpdateAlertRuleRequest): Promise<AlertRule> =>
    apiClient.put<AlertRule>(`${BASE_PATH}/alerts/rules/${ruleId}`, data),

  /**
   * 删除告警规则
   * DELETE /api/v1/collaboration/alerts/rules/:ruleId
   */
  deleteAlertRule: (ruleId: string): Promise<void> =>
    apiClient.delete(`${BASE_PATH}/alerts/rules/${ruleId}`),

  /**
   * 启用/禁用告警规则
   * POST /api/v1/collaboration/alerts/rules/:ruleId/toggle
   */
  toggleAlertRule: (ruleId: string, enabled: boolean): Promise<AlertRule> =>
    apiClient.post<AlertRule>(`${BASE_PATH}/alerts/rules/${ruleId}/toggle`, { enabled }),

  /**
   * 测试告警规则
   * POST /api/v1/collaboration/alerts/rules/:ruleId/test
   */
  testAlertRule: (ruleId: string): Promise<{ triggered: boolean; message: string; data?: unknown }> =>
    apiClient.post(`${BASE_PATH}/alerts/rules/${ruleId}/test`),

  /**
   * 获取告警实例列表
   * GET /api/v1/collaboration/alerts/instances
   */
  getAlertInstances: (params?: AlertListParams): Promise<PageResponse<AlertInstance>> =>
    apiClient.get<PageResponse<AlertInstance>>(`${BASE_PATH}/alerts/instances`, {
      params: {
        ...params,
        severity: params?.severity?.join(','),
        status: params?.status?.join(','),
      },
    }),

  /**
   * 获取告警实例详情
   * GET /api/v1/collaboration/alerts/instances/:instanceId
   */
  getAlertInstance: (instanceId: string): Promise<AlertInstance> =>
    apiClient.get<AlertInstance>(`${BASE_PATH}/alerts/instances/${instanceId}`),

  /**
   * 确认告警
   * POST /api/v1/collaboration/alerts/instances/:instanceId/acknowledge
   */
  acknowledgeAlert: (instanceId: string, message?: string): Promise<AlertInstance> =>
    apiClient.post<AlertInstance>(`${BASE_PATH}/alerts/instances/${instanceId}/acknowledge`, { message }),

  /**
   * 解决告警
   * POST /api/v1/collaboration/alerts/instances/:instanceId/resolve
   */
  resolveAlert: (instanceId: string, message?: string): Promise<AlertInstance> =>
    apiClient.post<AlertInstance>(`${BASE_PATH}/alerts/instances/${instanceId}/resolve`, { message }),

  /**
   * 暂停告警
   * POST /api/v1/collaboration/alerts/instances/:instanceId/snooze
   */
  snoozeAlert: (instanceId: string, duration: number): Promise<AlertInstance> =>
    apiClient.post<AlertInstance>(`${BASE_PATH}/alerts/instances/${instanceId}/snooze`, { duration }),

  /**
   * 获取可用的告警通知渠道
   * GET /api/v1/collaboration/alerts/channels
   */
  getAvailableChannels: (): Promise<Array<{ type: AlertChannelType; name: string; configSchema: unknown }>> =>
    apiClient.get(`${BASE_PATH}/alerts/channels`),

  // ============ WebSocket 实时连接 ============

  /**
   * 连接协作 WebSocket
   */
  connect: (resourceType: ShareableResourceType, resourceId: string): void => {
    collaborationWs.connect(resourceType, resourceId);
  },

  /**
   * 断开 WebSocket 连接
   */
  disconnect: (): void => {
    collaborationWs.disconnect();
  },

  /**
   * 订阅消息
   */
  subscribe: (type: CollaborationMessageType, handler: (msg: CollaborationMessage) => void): (() => void) => {
    return collaborationWs.subscribe(type, handler);
  },

  /**
   * 发送消息
   */
  send: (message: Omit<CollaborationMessage, 'timestamp'>): boolean => {
    return collaborationWs.send(message);
  },

  /**
   * 获取 WebSocket 连接状态
   */
  getConnectionStatus: (): 'connected' | 'connecting' | 'disconnected' => {
    return collaborationWs.getStatus();
  },

  /**
   * 更新用户在线状态
   */
  updatePresence: (resourceType: ShareableResourceType, resourceId: string, status: 'viewing' | 'editing'): boolean => {
    return collaborationWs.send({
      type: 'user_presence',
      resourceType,
      resourceId,
      payload: { status },
    });
  },

  /**
   * 发送光标位置
   */
  sendCursorPosition: (resourceType: ShareableResourceType, resourceId: string, x: number, y: number): boolean => {
    return collaborationWs.send({
      type: 'cursor_move',
      resourceType,
      resourceId,
      payload: { x, y },
    });
  },

  /**
   * 发送输入指示器
   */
  sendTypingIndicator: (resourceType: ShareableResourceType, resourceId: string, isTyping: boolean): boolean => {
    return collaborationWs.send({
      type: 'typing_indicator',
      resourceType,
      resourceId,
      payload: { isTyping },
    });
  },
};
