/**
 * 通知项组件
 * 显示单条通知的详细信息
 */

import React, { useCallback } from 'react';
import {
  SpaceBetween,
  Box,
  Button,
  Icon,
  Link,
  Badge,
} from '@cloudscape-design/components';
import type {
  Notification,
  NotificationType,
  NotificationPriority,
} from '@/services/collaboration.service';
import { formatDistanceToNow } from 'date-fns';
import { zhCN } from 'date-fns/locale';

// 通知类型配置
const NOTIFICATION_TYPE_CONFIG: Record<
  NotificationType,
  {
    icon: string;
    label: string;
    color: string;
  }
> = {
  share_received: {
    icon: 'share',
    label: '收到分享',
    color: 'var(--color-text-status-info)',
  },
  share_accepted: {
    icon: 'status-positive',
    label: '分享已接受',
    color: 'var(--color-text-status-success)',
  },
  comment_added: {
    icon: 'contact',
    label: '新评论',
    color: 'var(--color-text-status-info)',
  },
  comment_reply: {
    icon: 'contact',
    label: '评论回复',
    color: 'var(--color-text-status-info)',
  },
  comment_mention: {
    icon: 'user-profile',
    label: '被提及',
    color: 'var(--color-text-status-warning)',
  },
  comment_resolved: {
    icon: 'status-positive',
    label: '评论已解决',
    color: 'var(--color-text-status-success)',
  },
  alert_triggered: {
    icon: 'status-warning',
    label: '告警触发',
    color: 'var(--color-text-status-error)',
  },
  alert_resolved: {
    icon: 'status-positive',
    label: '告警已解决',
    color: 'var(--color-text-status-success)',
  },
  report_ready: {
    icon: 'file',
    label: '报表就绪',
    color: 'var(--color-text-status-info)',
  },
  dashboard_updated: {
    icon: 'edit',
    label: '仪表板更新',
    color: 'var(--color-text-status-info)',
  },
  permission_changed: {
    icon: 'security',
    label: '权限变更',
    color: 'var(--color-text-status-warning)',
  },
  system_announcement: {
    icon: 'notification',
    label: '系统公告',
    color: 'var(--color-text-status-info)',
  },
};

// 优先级配置
const PRIORITY_CONFIG: Record<
  NotificationPriority,
  {
    color: 'blue' | 'grey' | 'red' | 'green';
    label: string;
  }
> = {
  low: { color: 'grey', label: '低' },
  normal: { color: 'blue', label: '普通' },
  high: { color: 'red', label: '高' },
  urgent: { color: 'red', label: '紧急' },
};

export interface NotificationItemProps {
  /** 通知数据 */
  notification: Notification;
  /** 标记已读回调 */
  onMarkAsRead?: (id: string) => void;
  /** 删除回调 */
  onDelete?: (id: string) => void;
  /** 点击通知回调 */
  onClick?: (notification: Notification) => void;
  /** 执行操作回调 */
  onAction?: (notificationId: string, actionId: string) => void;
  /** 是否紧凑模式 */
  compact?: boolean;
  /** 是否显示操作按钮 */
  showActions?: boolean;
}

/**
 * 通知项组件
 */
export default function NotificationItem({
  notification,
  onMarkAsRead,
  onDelete,
  onClick,
  onAction,
  compact = false,
  showActions = true,
}: NotificationItemProps) {
  const typeConfig = NOTIFICATION_TYPE_CONFIG[notification.type];
  const priorityConfig = PRIORITY_CONFIG[notification.priority];

  // 格式化时间
  const formatTime = (dateString: string) => {
    try {
      return formatDistanceToNow(new Date(dateString), {
        addSuffix: true,
        locale: zhCN,
      });
    } catch {
      return dateString;
    }
  };

  // 处理点击
  const handleClick = useCallback(() => {
    if (onClick) {
      onClick(notification);
    }
    if (!notification.isRead && onMarkAsRead) {
      onMarkAsRead(notification.id);
    }
  }, [notification, onClick, onMarkAsRead]);

  // 处理操作按钮点击
  const handleAction = useCallback(
    (actionId: string, e: React.MouseEvent) => {
      e.stopPropagation();
      onAction?.(notification.id, actionId);
    },
    [notification.id, onAction]
  );

  if (compact) {
    return (
      <div
        onClick={handleClick}
        style={{
          padding: '8px 12px',
          cursor: 'pointer',
          backgroundColor: notification.isRead
            ? 'transparent'
            : 'var(--color-background-notification-blue)',
          borderBottom: '1px solid var(--color-border-divider-default)',
        }}
      >
        <SpaceBetween direction="horizontal" size="xs">
          <span style={{ color: typeConfig.color }}>
            <Icon name={typeConfig.icon as any} size="small" />
          </span>
          <div style={{ flex: 1 }}>
            <Box fontWeight={notification.isRead ? 'normal' : 'bold'}>
              {notification.title}
            </Box>
            <Box variant="small" color="text-body-secondary">
              {formatTime(notification.createdAt)}
            </Box>
          </div>
          {!notification.isRead && (
            <div
              style={{
                width: '8px',
                height: '8px',
                borderRadius: '50%',
                backgroundColor: 'var(--color-background-status-info)',
              }}
            />
          )}
        </SpaceBetween>
      </div>
    );
  }

  return (
    <div
      style={{
        padding: '16px',
        backgroundColor: notification.isRead
          ? 'var(--color-background-container-content)'
          : 'var(--color-background-notification-blue)',
        borderRadius: '8px',
        border: '1px solid var(--color-border-divider-default)',
        cursor: onClick ? 'pointer' : 'default',
      }}
      onClick={handleClick}
    >
      <SpaceBetween size="s">
        {/* 头部 */}
        <SpaceBetween direction="horizontal" size="xs">
          {/* 图标 */}
          <span style={{ color: typeConfig.color }}>
            <Icon name={typeConfig.icon as any} size="normal" />
          </span>

          {/* 标题和类型 */}
          <div style={{ flex: 1 }}>
            <SpaceBetween direction="horizontal" size="xs">
              <Box fontWeight="bold">{notification.title}</Box>
              {notification.priority === 'high' || notification.priority === 'urgent' ? (
                <Badge color={priorityConfig.color}>{priorityConfig.label}</Badge>
              ) : null}
            </SpaceBetween>
            <Box variant="small" color="text-body-secondary">
              {typeConfig.label}
            </Box>
          </div>

          {/* 时间和操作 */}
          <Box textAlign="right">
            <Box variant="small" color="text-body-secondary">
              {formatTime(notification.createdAt)}
            </Box>
            {showActions && (
              <SpaceBetween direction="horizontal" size="xxs">
                {!notification.isRead && onMarkAsRead && (
                  <Button
                    variant="icon"
                    iconName="check"
                    onClick={(e) => {
                      e.stopPropagation();
                      onMarkAsRead(notification.id);
                    }}
                    ariaLabel="标记已读"
                  />
                )}
                {onDelete && (
                  <Button
                    variant="icon"
                    iconName="remove"
                    onClick={(e) => {
                      e.stopPropagation();
                      onDelete(notification.id);
                    }}
                    ariaLabel="删除"
                  />
                )}
              </SpaceBetween>
            )}
          </Box>
        </SpaceBetween>

        {/* 消息内容 */}
        <Box>{notification.message}</Box>

        {/* 发起者信息 */}
        {notification.actorName && (
          <SpaceBetween direction="horizontal" size="xs">
            {notification.actorAvatarUrl ? (
              <img
                src={notification.actorAvatarUrl}
                alt={notification.actorName}
                style={{
                  width: '24px',
                  height: '24px',
                  borderRadius: '50%',
                  objectFit: 'cover',
                }}
              />
            ) : (
              <Icon name="user-profile" size="small" />
            )}
            <Box variant="small">{notification.actorName}</Box>
          </SpaceBetween>
        )}

        {/* 资源链接 */}
        {notification.resourceName && notification.actionUrl && (
          <Link href={notification.actionUrl} external={false}>
            <SpaceBetween direction="horizontal" size="xxs">
              <Icon name="external" size="small" />
              <span>{notification.resourceName}</span>
            </SpaceBetween>
          </Link>
        )}

        {/* 操作按钮 */}
        {notification.actions && notification.actions.length > 0 && (
          <SpaceBetween direction="horizontal" size="xs">
            {notification.actions.map((action) => (
              <Button
                key={action.id}
                variant={action.type === 'primary' ? 'primary' : 'normal'}
                onClick={(e) => handleAction(action.id, e as any)}
              >
                {action.label}
              </Button>
            ))}
          </SpaceBetween>
        )}
      </SpaceBetween>
    </div>
  );
}

// 通知骨架屏
export function NotificationItemSkeleton() {
  return (
    <div
      style={{
        padding: '16px',
        backgroundColor: 'var(--color-background-container-content)',
        borderRadius: '8px',
        border: '1px solid var(--color-border-divider-default)',
      }}
    >
      <SpaceBetween size="s">
        <SpaceBetween direction="horizontal" size="xs">
          <div
            style={{
              width: '24px',
              height: '24px',
              borderRadius: '50%',
              backgroundColor: 'var(--color-background-control-disabled)',
            }}
          />
          <div style={{ flex: 1 }}>
            <div
              style={{
                width: '60%',
                height: '16px',
                backgroundColor: 'var(--color-background-control-disabled)',
                borderRadius: '4px',
              }}
            />
            <div
              style={{
                width: '30%',
                height: '12px',
                backgroundColor: 'var(--color-background-control-disabled)',
                borderRadius: '4px',
                marginTop: '4px',
              }}
            />
          </div>
        </SpaceBetween>
        <div
          style={{
            width: '100%',
            height: '14px',
            backgroundColor: 'var(--color-background-control-disabled)',
            borderRadius: '4px',
          }}
        />
      </SpaceBetween>
    </div>
  );
}

// 空通知提示
export interface EmptyNotificationsProps {
  message?: string;
}

export function EmptyNotifications({ message = '暂无通知' }: EmptyNotificationsProps) {
  return (
    <Box textAlign="center" padding="xl" color="text-body-secondary">
      <Icon name="notification" size="big" />
      <Box margin={{ top: 's' }}>{message}</Box>
    </Box>
  );
}
