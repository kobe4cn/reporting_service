/**
 * 协作功能全局 Provider
 *
 * 提供统一的协作功能上下文，包括：
 * - WebSocket 连接管理（自动重连）
 * - 实时事件订阅
 * - 通知状态管理
 * - 在线用户状态
 * - 评论/分享状态管理
 */

import {
  createContext,
  useContext,
  useEffect,
  useState,
  useCallback,
  useMemo,
  useRef,
  type ReactNode,
} from 'react';
import {
  collaborationService,
  type CollaborationMessage,
  type CollaborationMessageType,
  type Notification,
  type NotificationStats,
  type UserPresence,
  type ShareableResourceType,
  type Comment,
} from '@/services/collaboration.service';

// ============ 类型定义 ============

/** 连接状态 */
export type ConnectionStatus = 'connected' | 'connecting' | 'disconnected' | 'error';

/** 事件处理器类型 */
export type CollaborationEventHandler<T = unknown> = (payload: T) => void;

/** 协作上下文状态 */
export interface CollaborationState {
  /** WebSocket 连接状态 */
  connectionStatus: ConnectionStatus;
  /** 当前连接的资源类型 */
  resourceType: ShareableResourceType | null;
  /** 当前连接的资源 ID */
  resourceId: string | null;
  /** 未读通知数量 */
  unreadCount: number;
  /** 通知统计信息 */
  notificationStats: NotificationStats | null;
  /** 在线用户列表 */
  onlineUsers: UserPresence[];
  /** 最近的通知 */
  recentNotifications: Notification[];
  /** 最近的评论 */
  recentComments: Comment[];
  /** 是否正在加载 */
  isLoading: boolean;
  /** 错误信息 */
  error: string | null;
}

/** 协作上下文操作 */
export interface CollaborationActions {
  /** 连接到指定资源的协作频道 */
  connect: (resourceType: ShareableResourceType, resourceId: string) => void;
  /** 断开连接 */
  disconnect: () => void;
  /** 订阅事件 */
  subscribe: <T = unknown>(
    type: CollaborationMessageType,
    handler: CollaborationEventHandler<T>
  ) => () => void;
  /** 发送消息 */
  send: (message: Omit<CollaborationMessage, 'timestamp'>) => boolean;
  /** 更新在线状态 */
  updatePresence: (status: 'viewing' | 'editing') => void;
  /** 刷新通知统计 */
  refreshNotificationStats: () => Promise<void>;
  /** 标记通知为已读 */
  markNotificationAsRead: (notificationId: string) => Promise<void>;
  /** 标记所有通知为已读 */
  markAllNotificationsAsRead: () => Promise<void>;
  /** 发送光标位置（用于协同编辑） */
  sendCursorPosition: (x: number, y: number) => void;
  /** 发送输入状态指示器 */
  sendTypingIndicator: (isTyping: boolean) => void;
  /** 添加评论到本地状态 */
  addLocalComment: (comment: Comment) => void;
  /** 移除本地评论 */
  removeLocalComment: (commentId: string) => void;
  /** 清除错误 */
  clearError: () => void;
}

/** 协作上下文值 */
export interface CollaborationContextValue extends CollaborationState, CollaborationActions {}

// ============ Context 创建 ============

const CollaborationContext = createContext<CollaborationContextValue | null>(null);

// ============ Provider Props ============

export interface CollaborationProviderProps {
  children: ReactNode;
  /** 用户 ID（用于追踪在线状态） */
  userId?: string;
  /** 是否自动刷新通知统计，默认 30 秒 */
  autoRefreshInterval?: number;
  /** 是否启用协作功能 */
  enabled?: boolean;
  /** 初始化时是否自动加载通知统计 */
  loadStatsOnMount?: boolean;
  /** 收到通知时的回调 */
  onNotification?: (notification: Notification) => void;
  /** 连接状态变更回调 */
  onConnectionStatusChange?: (status: ConnectionStatus) => void;
  /** 错误回调 */
  onError?: (error: Error) => void;
}

// ============ Provider 实现 ============

export function CollaborationProvider({
  children,
  userId,
  autoRefreshInterval = 30000,
  enabled = true,
  loadStatsOnMount = true,
  onNotification,
  onConnectionStatusChange,
  onError,
}: CollaborationProviderProps) {
  // 状态
  const [connectionStatus, setConnectionStatus] = useState<ConnectionStatus>('disconnected');
  const [resourceType, setResourceType] = useState<ShareableResourceType | null>(null);
  const [resourceId, setResourceId] = useState<string | null>(null);
  const [unreadCount, setUnreadCount] = useState(0);
  const [notificationStats, setNotificationStats] = useState<NotificationStats | null>(null);
  const [onlineUsers, setOnlineUsers] = useState<UserPresence[]>([]);
  const [recentNotifications, setRecentNotifications] = useState<Notification[]>([]);
  const [recentComments, setRecentComments] = useState<Comment[]>([]);
  const [isLoading, setIsLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  // Refs
  const statusCheckIntervalRef = useRef<NodeJS.Timeout | null>(null);
  const statsRefreshIntervalRef = useRef<NodeJS.Timeout | null>(null);
  const eventSubscriptionsRef = useRef<Array<() => void>>([]);
  const isConnectedRef = useRef(false);

  // 清除错误
  const clearError = useCallback(() => {
    setError(null);
  }, []);

  // 刷新通知统计
  const refreshNotificationStats = useCallback(async () => {
    if (!enabled) return;

    try {
      const stats = await collaborationService.getNotificationStats();
      setNotificationStats(stats);
      setUnreadCount(stats.unread);
    } catch (err) {
      console.error('获取通知统计失败:', err);
      const errorMessage = err instanceof Error ? err.message : '获取通知统计失败';
      setError(errorMessage);
      onError?.(err instanceof Error ? err : new Error(errorMessage));
    }
  }, [enabled, onError]);

  // 标记通知为已读
  const markNotificationAsRead = useCallback(async (notificationId: string) => {
    try {
      await collaborationService.markAsRead(notificationId);
      setRecentNotifications((prev) =>
        prev.map((n) => (n.id === notificationId ? { ...n, isRead: true } : n))
      );
      setUnreadCount((prev) => Math.max(0, prev - 1));
    } catch (err) {
      console.error('标记通知失败:', err);
      const errorMessage = err instanceof Error ? err.message : '标记通知失败';
      setError(errorMessage);
    }
  }, []);

  // 标记所有通知为已读
  const markAllNotificationsAsRead = useCallback(async () => {
    try {
      await collaborationService.markAllAsRead();
      setRecentNotifications((prev) => prev.map((n) => ({ ...n, isRead: true })));
      setUnreadCount(0);
    } catch (err) {
      console.error('标记所有通知失败:', err);
      const errorMessage = err instanceof Error ? err.message : '标记所有通知失败';
      setError(errorMessage);
    }
  }, []);

  // 添加本地评论
  const addLocalComment = useCallback((comment: Comment) => {
    setRecentComments((prev) => [comment, ...prev.slice(0, 49)]);
  }, []);

  // 移除本地评论
  const removeLocalComment = useCallback((commentId: string) => {
    setRecentComments((prev) => prev.filter((c) => c.id !== commentId));
  }, []);

  // 处理 WebSocket 消息
  const handleMessage = useCallback(
    (message: CollaborationMessage) => {
      switch (message.type) {
        case 'notification_received': {
          const notification = message.payload as Notification;
          setRecentNotifications((prev) => [notification, ...prev.slice(0, 49)]);
          if (!notification.isRead) {
            setUnreadCount((prev) => prev + 1);
          }
          onNotification?.(notification);
          break;
        }

        case 'comment_added': {
          const comment = message.payload as Comment;
          setRecentComments((prev) => [comment, ...prev.slice(0, 49)]);
          break;
        }

        case 'comment_deleted': {
          const { commentId } = message.payload as { commentId: string };
          setRecentComments((prev) => prev.filter((c) => c.id !== commentId));
          break;
        }

        case 'user_presence': {
          const presence = message.payload as UserPresence;
          setOnlineUsers((prev) => {
            const existing = prev.findIndex((u) => u.userId === presence.userId);
            if (existing >= 0) {
              const updated = [...prev];
              updated[existing] = presence;
              return updated;
            }
            return [...prev, presence];
          });
          break;
        }

        case 'alert_triggered':
        case 'alert_status_changed': {
          // 告警事件可以触发刷新通知统计
          refreshNotificationStats();
          break;
        }

        default:
          // 其他消息类型由具体订阅者处理
          break;
      }
    },
    [onNotification, refreshNotificationStats]
  );

  // 连接到协作频道
  const connect = useCallback(
    (type: ShareableResourceType, id: string) => {
      if (!enabled) return;

      // 如果已经连接到相同资源，跳过
      if (isConnectedRef.current && resourceType === type && resourceId === id) {
        return;
      }

      // 断开现有连接
      if (isConnectedRef.current) {
        collaborationService.disconnect();
        eventSubscriptionsRef.current.forEach((unsub) => unsub());
        eventSubscriptionsRef.current = [];
      }

      setResourceType(type);
      setResourceId(id);
      setConnectionStatus('connecting');
      onConnectionStatusChange?.('connecting');
      setOnlineUsers([]);

      try {
        collaborationService.connect(type, id);

        // 订阅所有消息类型
        const messageTypes: CollaborationMessageType[] = [
          'notification_received',
          'comment_added',
          'comment_updated',
          'comment_deleted',
          'share_updated',
          'alert_triggered',
          'alert_status_changed',
          'user_presence',
          'cursor_move',
          'typing_indicator',
        ];

        messageTypes.forEach((msgType) => {
          const unsub = collaborationService.subscribe(msgType, handleMessage);
          eventSubscriptionsRef.current.push(unsub);
        });

        isConnectedRef.current = true;

        // 定期检查连接状态
        if (statusCheckIntervalRef.current) {
          clearInterval(statusCheckIntervalRef.current);
        }
        statusCheckIntervalRef.current = setInterval(() => {
          const status = collaborationService.getConnectionStatus();
          const mappedStatus: ConnectionStatus =
            status === 'connected' ? 'connected' :
            status === 'connecting' ? 'connecting' : 'disconnected';

          if (mappedStatus !== connectionStatus) {
            setConnectionStatus(mappedStatus);
            onConnectionStatusChange?.(mappedStatus);
          }
        }, 1000);

        // 初始化时更新状态为已连接（假设连接成功）
        setTimeout(() => {
          const status = collaborationService.getConnectionStatus();
          if (status === 'connected') {
            setConnectionStatus('connected');
            onConnectionStatusChange?.('connected');
          }
        }, 100);

      } catch (err) {
        console.error('连接协作频道失败:', err);
        setConnectionStatus('error');
        onConnectionStatusChange?.('error');
        const errorMessage = err instanceof Error ? err.message : '连接失败';
        setError(errorMessage);
        onError?.(err instanceof Error ? err : new Error(errorMessage));
      }
    },
    [enabled, resourceType, resourceId, connectionStatus, handleMessage, onConnectionStatusChange, onError]
  );

  // 断开连接
  const disconnect = useCallback(() => {
    if (statusCheckIntervalRef.current) {
      clearInterval(statusCheckIntervalRef.current);
      statusCheckIntervalRef.current = null;
    }

    eventSubscriptionsRef.current.forEach((unsub) => unsub());
    eventSubscriptionsRef.current = [];

    collaborationService.disconnect();
    isConnectedRef.current = false;

    setConnectionStatus('disconnected');
    setResourceType(null);
    setResourceId(null);
    setOnlineUsers([]);
    onConnectionStatusChange?.('disconnected');
  }, [onConnectionStatusChange]);

  // 订阅事件
  const subscribe = useCallback(
    <T = unknown>(
      type: CollaborationMessageType,
      handler: CollaborationEventHandler<T>
    ): (() => void) => {
      const wrappedHandler = (message: CollaborationMessage) => {
        handler(message.payload as T);
      };
      const unsub = collaborationService.subscribe(type, wrappedHandler);
      eventSubscriptionsRef.current.push(unsub);
      return unsub;
    },
    []
  );

  // 发送消息
  const send = useCallback(
    (message: Omit<CollaborationMessage, 'timestamp'>): boolean => {
      return collaborationService.send(message);
    },
    []
  );

  // 更新在线状态
  const updatePresence = useCallback(
    (status: 'viewing' | 'editing') => {
      if (resourceType && resourceId) {
        collaborationService.updatePresence(resourceType, resourceId, status);
      }
    },
    [resourceType, resourceId]
  );

  // 发送光标位置
  const sendCursorPosition = useCallback(
    (x: number, y: number) => {
      if (resourceType && resourceId) {
        collaborationService.sendCursorPosition(resourceType, resourceId, x, y);
      }
    },
    [resourceType, resourceId]
  );

  // 发送输入状态指示器
  const sendTypingIndicator = useCallback(
    (isTyping: boolean) => {
      if (resourceType && resourceId) {
        collaborationService.sendTypingIndicator(resourceType, resourceId, isTyping);
      }
    },
    [resourceType, resourceId]
  );

  // 初始化时加载通知统计
  useEffect(() => {
    if (enabled && loadStatsOnMount) {
      setIsLoading(true);
      refreshNotificationStats().finally(() => setIsLoading(false));
    }
  }, [enabled, loadStatsOnMount, refreshNotificationStats]);

  // 定期刷新通知统计
  useEffect(() => {
    if (!enabled || autoRefreshInterval <= 0) return;

    statsRefreshIntervalRef.current = setInterval(() => {
      refreshNotificationStats();
    }, autoRefreshInterval);

    return () => {
      if (statsRefreshIntervalRef.current) {
        clearInterval(statsRefreshIntervalRef.current);
      }
    };
  }, [enabled, autoRefreshInterval, refreshNotificationStats]);

  // 清理
  useEffect(() => {
    return () => {
      disconnect();
      if (statsRefreshIntervalRef.current) {
        clearInterval(statsRefreshIntervalRef.current);
      }
    };
  }, [disconnect]);

  // 清理在线用户（移除超过 30 秒未活动的用户）
  useEffect(() => {
    const cleanupInterval = setInterval(() => {
      const now = new Date().getTime();
      setOnlineUsers((prev) =>
        prev.filter((u) => {
          const lastActive = new Date(u.lastActiveAt).getTime();
          return now - lastActive < 30000;
        })
      );
    }, 10000);

    return () => clearInterval(cleanupInterval);
  }, []);

  // 构建上下文值
  const contextValue = useMemo<CollaborationContextValue>(
    () => ({
      // State
      connectionStatus,
      resourceType,
      resourceId,
      unreadCount,
      notificationStats,
      onlineUsers,
      recentNotifications,
      recentComments,
      isLoading,
      error,
      // Actions
      connect,
      disconnect,
      subscribe,
      send,
      updatePresence,
      refreshNotificationStats,
      markNotificationAsRead,
      markAllNotificationsAsRead,
      sendCursorPosition,
      sendTypingIndicator,
      addLocalComment,
      removeLocalComment,
      clearError,
    }),
    [
      connectionStatus,
      resourceType,
      resourceId,
      unreadCount,
      notificationStats,
      onlineUsers,
      recentNotifications,
      recentComments,
      isLoading,
      error,
      connect,
      disconnect,
      subscribe,
      send,
      updatePresence,
      refreshNotificationStats,
      markNotificationAsRead,
      markAllNotificationsAsRead,
      sendCursorPosition,
      sendTypingIndicator,
      addLocalComment,
      removeLocalComment,
      clearError,
    ]
  );

  return (
    <CollaborationContext.Provider value={contextValue}>
      {children}
    </CollaborationContext.Provider>
  );
}

// ============ Hook ============

/**
 * 使用协作上下文
 * @throws 如果在 CollaborationProvider 外部使用会抛出错误
 */
export function useCollaboration(): CollaborationContextValue {
  const context = useContext(CollaborationContext);
  if (!context) {
    throw new Error('useCollaboration must be used within a CollaborationProvider');
  }
  return context;
}

/**
 * 获取协作上下文（可选，如果不在 Provider 内则返回 null）
 */
export function useCollaborationOptional(): CollaborationContextValue | null {
  return useContext(CollaborationContext);
}

/**
 * 订阅特定资源的协作事件
 */
export function useResourceCollaboration(
  resourceType: ShareableResourceType,
  resourceId: string,
  options?: {
    autoConnect?: boolean;
    onNotification?: (notification: Notification) => void;
  }
) {
  const collaboration = useCollaboration();
  const { autoConnect = true, onNotification } = options || {};

  // 自动连接到资源
  useEffect(() => {
    if (autoConnect && resourceType && resourceId) {
      collaboration.connect(resourceType, resourceId);
    }

    return () => {
      // 组件卸载时不自动断开，由 Provider 管理
    };
  }, [autoConnect, resourceType, resourceId, collaboration]);

  // 订阅通知
  useEffect(() => {
    if (!onNotification) return;

    const unsub = collaboration.subscribe<Notification>('notification_received', onNotification);
    return unsub;
  }, [collaboration, onNotification]);

  return {
    ...collaboration,
    isConnectedToResource:
      collaboration.resourceType === resourceType && collaboration.resourceId === resourceId,
  };
}

/**
 * 获取未读通知数量
 */
export function useUnreadCount(): number {
  const collaboration = useCollaborationOptional();
  return collaboration?.unreadCount ?? 0;
}

/**
 * 获取在线用户列表
 */
export function useOnlineUsers(): UserPresence[] {
  const collaboration = useCollaborationOptional();
  return collaboration?.onlineUsers ?? [];
}

/**
 * 获取连接状态
 */
export function useConnectionStatus(): ConnectionStatus {
  const collaboration = useCollaborationOptional();
  return collaboration?.connectionStatus ?? 'disconnected';
}

export default CollaborationProvider;
