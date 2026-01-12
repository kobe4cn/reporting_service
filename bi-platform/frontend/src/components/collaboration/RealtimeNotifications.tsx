/**
 * 实时通知推送组件
 * 使用 WebSocket 或 SSE 连接后端，提供实时通知功能
 */

import { useEffect, useRef, useState, useCallback, useMemo } from 'react';
import { Flashbar, FlashbarProps } from '@cloudscape-design/components';
import type {
  Notification,
  NotificationType,
  CollaborationMessage,
} from '@/services/collaboration.service';
import { collaborationService } from '@/services/collaboration.service';

export interface RealtimeNotificationsProps {
  /** 用户 ID */
  userId: string;
  /** 收到通知回调 */
  onNotification?: (notification: Notification) => void;
  /** 是否启用实时通知 */
  enabled?: boolean;
  /** 是否启用提示音 */
  soundEnabled?: boolean;
  /** 提示音 URL，默认使用内置音效 */
  soundUrl?: string;
  /** 未读计数变更回调 */
  onUnreadCountChange?: (count: number) => void;
  /** 自动隐藏 Toast 的延迟时间（毫秒），0 表示不自动隐藏 */
  autoHideDelay?: number;
  /** 最大同时显示的 Toast 数量 */
  maxToasts?: number;
  /** 是否显示桌面通知 */
  showDesktopNotification?: boolean;
  /** 免打扰时间配置 */
  doNotDisturb?: {
    enabled: boolean;
    startTime: string;
    endTime: string;
  };
  /** 连接状态变更回调 */
  onConnectionStatusChange?: (status: 'connected' | 'connecting' | 'disconnected') => void;
}

// 通知类型的中文标签和图标映射
const NOTIFICATION_TYPE_CONFIG: Record<
  NotificationType,
  {
    label: string;
    type: FlashbarProps.Type;
  }
> = {
  share_received: { label: '收到分享', type: 'info' },
  share_accepted: { label: '分享已接受', type: 'success' },
  comment_added: { label: '新评论', type: 'info' },
  comment_reply: { label: '评论回复', type: 'info' },
  comment_mention: { label: '被提及', type: 'warning' },
  comment_resolved: { label: '评论已解决', type: 'success' },
  alert_triggered: { label: '告警触发', type: 'error' },
  alert_resolved: { label: '告警已解决', type: 'success' },
  report_ready: { label: '报表就绪', type: 'info' },
  dashboard_updated: { label: '仪表板更新', type: 'info' },
  permission_changed: { label: '权限变更', type: 'warning' },
  system_announcement: { label: '系统公告', type: 'info' },
};

// 默认通知音效（Base64 编码的短提示音）
const DEFAULT_NOTIFICATION_SOUND =
  'data:audio/wav;base64,UklGRnoGAABXQVZFZm10IBAAAAABAAEAQB8AAEAfAAABAAgAZGF0YQoGAACBhYqFbF1fdJivrJBhNjVgodDbq2EcBj+a2teleDAXaK/CuZNVM3qMqKCYi3lqcXuGhoR/enl8gIODgX56eX+Bg4WGhYOAf35+gIOFh4iHhYJ/fn+BhIeJiomHhYKAf4CDhomLjIuKh4SAf4CChouNjoyLiYaDgYCBhIiMjo2Mi4mGhIKBgoWJjY+OjYuJhoSCgoWIjI6Oj42LiIaEgoOGiY2Pj46Mi4iGhIOEh4qNj4+OjYuJh4WDhIeKjY+Pjo2LiYeFhISHio2Pjo6NjImHhYSEiIuNj4+OjYuIhoWEhYiLjo+PjoyLiYeFhIWIi46Pjo2Mi4mHhYSFiIuOj4+NjIuJh4WFhYmLjo6OjYyKiIaFhYWJi42Ojo2MioiGhYWGiYyOjo6NjIqIhoWGhomMjo6OjYyKiIaGhomLjY6OjYyKiYeGhoeJjI6OjY2MioiHhoaHioyOjY2NjIqJh4aGiIqMjY2NjYyKiYiHhoeJi42NjY2MioqIh4aHiYuNjY2NjIuJiIeHh4mLjY2NjYyLiomIh4iJi4yNjY2Mi4qJiIeIiYuMjY2NjIuKiYiIiImLjI2NjYyLiomJiIiJiouMjI2MjIuKiYmIiYmKi4yMjIyMi4qKiYmJiouMjIyMjIuLioqJiYmKi4yMjIyMi4uKiomJioqLjIyMjIyLi4qKiomKiouMjIyMjIuLi4qKiomKi4uMjIyMi4uLioqKioqLi4yMjIyLi4uLioqKiouLi4yMi4uLi4uKioqKi4uLi4yLi4uLi4uKioqLi4uLi4uLi4uLi4uKi4uLi4uLi4uLi4uLi4uLi4uLi4uLi4uLi4uLi4uLi4uLi4uLi4uLi4uLi4uLi4uLi4uLi4uLi4uLi4uLi4uLi4uLi4uLi4uLi4uLi4uLi4uLi4uLi4uLi4uLi4uLi4uLi4uLi4uLi4uLi4uLi4uLi4uLi4s=';

/**
 * 检查当前是否在免打扰时间内
 */
function isInDoNotDisturbPeriod(config?: {
  enabled: boolean;
  startTime: string;
  endTime: string;
}): boolean {
  if (!config?.enabled) return false;

  const now = new Date();
  const currentMinutes = now.getHours() * 60 + now.getMinutes();

  const [startHour, startMin] = config.startTime.split(':').map(Number);
  const [endHour, endMin] = config.endTime.split(':').map(Number);

  const startMinutes = startHour * 60 + startMin;
  const endMinutes = endHour * 60 + endMin;

  // 处理跨天的情况，例如 22:00 到 08:00
  if (startMinutes > endMinutes) {
    return currentMinutes >= startMinutes || currentMinutes < endMinutes;
  }

  return currentMinutes >= startMinutes && currentMinutes < endMinutes;
}

/**
 * 实时通知推送组件
 */
export default function RealtimeNotifications({
  userId,
  onNotification,
  enabled = true,
  soundEnabled = true,
  soundUrl,
  onUnreadCountChange,
  autoHideDelay = 5000,
  maxToasts = 5,
  showDesktopNotification = false,
  doNotDisturb,
  onConnectionStatusChange,
}: RealtimeNotificationsProps) {
  // Toast 通知列表
  const [toasts, setToasts] = useState<FlashbarProps.MessageDefinition[]>([]);

  // 连接状态
  const [connectionStatus, setConnectionStatus] = useState<'connected' | 'connecting' | 'disconnected'>('disconnected');

  // 未读计数
  const [unreadCount, setUnreadCount] = useState(0);

  // 音频元素引用
  const audioRef = useRef<HTMLAudioElement | null>(null);

  // 重连计时器
  const reconnectTimerRef = useRef<NodeJS.Timeout | null>(null);

  // 重连次数
  const reconnectAttemptRef = useRef(0);

  // 最大重连次数
  const maxReconnectAttempts = 5;

  // 重连间隔（指数退避）
  const getReconnectDelay = useCallback(() => {
    return Math.min(1000 * Math.pow(2, reconnectAttemptRef.current), 30000);
  }, []);

  // 播放通知音效
  const playSound = useCallback(() => {
    if (!soundEnabled || isInDoNotDisturbPeriod(doNotDisturb)) return;

    try {
      if (!audioRef.current) {
        audioRef.current = new Audio(soundUrl || DEFAULT_NOTIFICATION_SOUND);
        audioRef.current.volume = 0.5;
      }
      audioRef.current.currentTime = 0;
      audioRef.current.play().catch(() => {
        // 忽略自动播放限制错误
      });
    } catch (error) {
      console.warn('播放通知音效失败:', error);
    }
  }, [soundEnabled, soundUrl, doNotDisturb]);

  // 显示桌面通知
  const showDesktopNotificationFn = useCallback(
    (notification: Notification) => {
      if (!showDesktopNotification || isInDoNotDisturbPeriod(doNotDisturb)) return;

      if ('Notification' in window && Notification.permission === 'granted') {
        const config = NOTIFICATION_TYPE_CONFIG[notification.type];
        new Notification(config?.label || notification.title, {
          body: notification.message,
          icon: '/favicon.ico',
          tag: notification.id,
        });
      }
    },
    [showDesktopNotification, doNotDisturb]
  );

  // 请求桌面通知权限
  useEffect(() => {
    if (showDesktopNotification && 'Notification' in window && Notification.permission === 'default') {
      Notification.requestPermission();
    }
  }, [showDesktopNotification]);

  // 添加 Toast 通知
  const addToast = useCallback(
    (notification: Notification) => {
      if (isInDoNotDisturbPeriod(doNotDisturb)) return;

      const config = NOTIFICATION_TYPE_CONFIG[notification.type];
      const newToast: FlashbarProps.MessageDefinition = {
        id: notification.id,
        type: config?.type || 'info',
        header: notification.title,
        content: notification.message,
        dismissible: true,
        onDismiss: () => {
          setToasts((prev) => prev.filter((t) => t.id !== notification.id));
        },
      };

      setToasts((prev) => {
        const updated = [newToast, ...prev];
        // 限制最大显示数量
        return updated.slice(0, maxToasts);
      });

      // 自动隐藏
      if (autoHideDelay > 0) {
        setTimeout(() => {
          setToasts((prev) => prev.filter((t) => t.id !== notification.id));
        }, autoHideDelay);
      }
    },
    [autoHideDelay, maxToasts, doNotDisturb]
  );

  // 处理收到的通知
  const handleNotification = useCallback(
    (notification: Notification) => {
      // 更新未读计数
      if (!notification.isRead) {
        setUnreadCount((prev) => prev + 1);
        onUnreadCountChange?.(unreadCount + 1);
      }

      // 播放音效
      playSound();

      // 显示 Toast
      addToast(notification);

      // 显示桌面通知
      showDesktopNotificationFn(notification);

      // 触发回调
      onNotification?.(notification);
    },
    [playSound, addToast, showDesktopNotificationFn, onNotification, onUnreadCountChange, unreadCount]
  );

  // 处理 WebSocket 消息
  const handleWebSocketMessage = useCallback(
    (message: CollaborationMessage) => {
      if (message.type === 'notification_received') {
        const notification = message.payload as Notification;
        handleNotification(notification);
      }
    },
    [handleNotification]
  );

  // 更新连接状态
  const updateConnectionStatus = useCallback(
    (status: 'connected' | 'connecting' | 'disconnected') => {
      setConnectionStatus(status);
      onConnectionStatusChange?.(status);
    },
    [onConnectionStatusChange]
  );

  // 连接 WebSocket
  const connect = useCallback(() => {
    if (!enabled || !userId) return;

    updateConnectionStatus('connecting');

    // 订阅通知消息
    const unsubscribe = collaborationService.subscribe('notification_received', handleWebSocketMessage);

    // 定期检查连接状态
    const checkStatus = () => {
      const status = collaborationService.getConnectionStatus();
      if (status !== connectionStatus) {
        updateConnectionStatus(status);

        if (status === 'disconnected' && reconnectAttemptRef.current < maxReconnectAttempts) {
          // 尝试重连
          const delay = getReconnectDelay();
          reconnectTimerRef.current = setTimeout(() => {
            reconnectAttemptRef.current++;
            connect();
          }, delay);
        }
      }

      if (status === 'connected') {
        reconnectAttemptRef.current = 0;
      }
    };

    const statusInterval = setInterval(checkStatus, 1000);

    return () => {
      unsubscribe();
      clearInterval(statusInterval);
      if (reconnectTimerRef.current) {
        clearTimeout(reconnectTimerRef.current);
      }
    };
  }, [enabled, userId, handleWebSocketMessage, connectionStatus, updateConnectionStatus, getReconnectDelay]);

  // 组件挂载时连接
  useEffect(() => {
    if (!enabled) {
      updateConnectionStatus('disconnected');
      return;
    }

    const cleanup = connect();

    return () => {
      cleanup?.();
      collaborationService.disconnect();
    };
  }, [enabled, connect, updateConnectionStatus]);

  // 暴露方法供外部调用
  useEffect(() => {
    // 更新未读计数时通知外部
    onUnreadCountChange?.(unreadCount);
  }, [unreadCount, onUnreadCountChange]);

  // Flashbar 配置
  const flashbarItems = useMemo(() => toasts, [toasts]);

  return (
    <div
      style={{
        position: 'fixed',
        top: '60px',
        right: '20px',
        zIndex: 1000,
        maxWidth: '400px',
        width: '100%',
      }}
    >
      <Flashbar items={flashbarItems} />
    </div>
  );
}

// 导出 Hook 用于更灵活的集成
export function useRealtimeNotifications(options: Omit<RealtimeNotificationsProps, 'userId'> & { userId?: string }) {
  const [notifications, setNotifications] = useState<Notification[]>([]);
  const [unreadCount, setUnreadCount] = useState(0);
  const [connectionStatus, setConnectionStatus] = useState<'connected' | 'connecting' | 'disconnected'>('disconnected');

  const handleNotification = useCallback((notification: Notification) => {
    setNotifications((prev) => [notification, ...prev]);
    if (!notification.isRead) {
      setUnreadCount((prev) => prev + 1);
    }
    options.onNotification?.(notification);
  }, [options]);

  const markAsRead = useCallback((notificationId: string) => {
    setNotifications((prev) =>
      prev.map((n) => (n.id === notificationId ? { ...n, isRead: true } : n))
    );
    setUnreadCount((prev) => Math.max(0, prev - 1));
  }, []);

  const markAllAsRead = useCallback(() => {
    setNotifications((prev) => prev.map((n) => ({ ...n, isRead: true })));
    setUnreadCount(0);
  }, []);

  const clearAll = useCallback(() => {
    setNotifications([]);
    setUnreadCount(0);
  }, []);

  return {
    notifications,
    unreadCount,
    connectionStatus,
    markAsRead,
    markAllAsRead,
    clearAll,
    // 渲染组件
    render: options.userId ? (
      <RealtimeNotifications
        {...options}
        userId={options.userId}
        onNotification={handleNotification}
        onUnreadCountChange={setUnreadCount}
        onConnectionStatusChange={setConnectionStatus}
      />
    ) : null,
  };
}

// 连接状态指示器组件
export interface ConnectionStatusIndicatorProps {
  status: 'connected' | 'connecting' | 'disconnected';
  showLabel?: boolean;
}

export function ConnectionStatusIndicator({
  status,
  showLabel = true,
}: ConnectionStatusIndicatorProps) {
  const statusConfig = {
    connected: {
      color: 'var(--color-text-status-success)',
      label: '已连接',
    },
    connecting: {
      color: 'var(--color-text-status-warning)',
      label: '连接中...',
    },
    disconnected: {
      color: 'var(--color-text-status-error)',
      label: '未连接',
    },
  };

  const config = statusConfig[status];

  return (
    <div style={{ display: 'flex', alignItems: 'center', gap: '6px' }}>
      <div
        style={{
          width: '8px',
          height: '8px',
          borderRadius: '50%',
          backgroundColor: config.color,
          animation: status === 'connecting' ? 'pulse 1.5s infinite' : undefined,
        }}
      />
      {showLabel && (
        <span style={{ fontSize: '12px', color: 'var(--color-text-body-secondary)' }}>
          {config.label}
        </span>
      )}
      <style>
        {`
          @keyframes pulse {
            0%, 100% { opacity: 1; }
            50% { opacity: 0.5; }
          }
        `}
      </style>
    </div>
  );
}
