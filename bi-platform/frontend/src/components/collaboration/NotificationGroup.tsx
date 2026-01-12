/**
 * 通知分组组件
 * 将相似通知分组显示，支持展开/折叠和批量操作
 */

import { useState, useCallback, useMemo } from 'react';
import {
  SpaceBetween,
  Box,
  Button,
  Icon,
  Badge,
  ExpandableSection,
  ButtonDropdown,
} from '@cloudscape-design/components';
import NotificationItem from './NotificationItem';
import type {
  Notification,
  NotificationType,
} from '@/services/collaboration.service';
import { formatDistanceToNow } from 'date-fns';
import { zhCN } from 'date-fns/locale';

export interface NotificationGroupProps {
  /** 通知列表 */
  notifications: Notification[];
  /** 标记单条已读 */
  onMarkRead: (id: string) => void;
  /** 标记分组全部已读 */
  onMarkAllRead: (ids: string[]) => void;
  /** 清除单条通知 */
  onClear: (id: string) => void;
  /** 清除分组全部通知 */
  onClearAll: (ids: string[]) => void;
  /** 点击通知 */
  onNotificationClick?: (notification: Notification) => void;
  /** 分组方式 */
  groupBy?: 'type' | 'resource' | 'time' | 'actor';
  /** 是否默认展开分组 */
  defaultExpanded?: boolean;
  /** 是否显示批量操作 */
  showBatchActions?: boolean;
  /** 最大折叠显示数量，超过则折叠 */
  collapseThreshold?: number;
}

// 通知类型配置
const NOTIFICATION_TYPE_CONFIG: Record<
  NotificationType,
  {
    label: string;
    pluralLabel: string;
    icon: string;
    color: string;
  }
> = {
  share_received: {
    label: '收到分享',
    pluralLabel: '条分享',
    icon: 'share',
    color: 'var(--color-text-status-info)',
  },
  share_accepted: {
    label: '分享已接受',
    pluralLabel: '条分享被接受',
    icon: 'status-positive',
    color: 'var(--color-text-status-success)',
  },
  comment_added: {
    label: '新评论',
    pluralLabel: '条新评论',
    icon: 'contact',
    color: 'var(--color-text-status-info)',
  },
  comment_reply: {
    label: '评论回复',
    pluralLabel: '条评论回复',
    icon: 'contact',
    color: 'var(--color-text-status-info)',
  },
  comment_mention: {
    label: '被提及',
    pluralLabel: '次被提及',
    icon: 'user-profile',
    color: 'var(--color-text-status-warning)',
  },
  comment_resolved: {
    label: '评论已解决',
    pluralLabel: '条评论已解决',
    icon: 'status-positive',
    color: 'var(--color-text-status-success)',
  },
  alert_triggered: {
    label: '告警触发',
    pluralLabel: '条告警',
    icon: 'status-warning',
    color: 'var(--color-text-status-error)',
  },
  alert_resolved: {
    label: '告警已解决',
    pluralLabel: '条告警已解决',
    icon: 'status-positive',
    color: 'var(--color-text-status-success)',
  },
  report_ready: {
    label: '报表就绪',
    pluralLabel: '份报表就绪',
    icon: 'file',
    color: 'var(--color-text-status-info)',
  },
  dashboard_updated: {
    label: '仪表板更新',
    pluralLabel: '个仪表板更新',
    icon: 'edit',
    color: 'var(--color-text-status-info)',
  },
  permission_changed: {
    label: '权限变更',
    pluralLabel: '项权限变更',
    icon: 'security',
    color: 'var(--color-text-status-warning)',
  },
  system_announcement: {
    label: '系统公告',
    pluralLabel: '条系统公告',
    icon: 'notification',
    color: 'var(--color-text-status-info)',
  },
};

// 分组接口
interface NotificationGroup {
  id: string;
  label: string;
  icon?: string;
  color?: string;
  notifications: Notification[];
  unreadCount: number;
  latestTime: string;
}

/**
 * 按类型分组通知
 */
function groupByType(notifications: Notification[]): NotificationGroup[] {
  const groups: Record<string, Notification[]> = {};

  notifications.forEach((notification) => {
    const key = notification.type;
    if (!groups[key]) {
      groups[key] = [];
    }
    groups[key].push(notification);
  });

  return Object.entries(groups).map(([type, items]) => {
    const config = NOTIFICATION_TYPE_CONFIG[type as NotificationType];
    const unreadCount = items.filter((n) => !n.isRead).length;
    const latestTime = items.reduce((latest, n) =>
      new Date(n.createdAt) > new Date(latest) ? n.createdAt : latest
    , items[0]?.createdAt || '');

    return {
      id: type,
      label: items.length === 1 ? config?.label : `${items.length} ${config?.pluralLabel}`,
      icon: config?.icon,
      color: config?.color,
      notifications: items.sort((a, b) =>
        new Date(b.createdAt).getTime() - new Date(a.createdAt).getTime()
      ),
      unreadCount,
      latestTime,
    };
  }).sort((a, b) => new Date(b.latestTime).getTime() - new Date(a.latestTime).getTime());
}

/**
 * 按资源分组通知
 */
function groupByResource(notifications: Notification[]): NotificationGroup[] {
  const groups: Record<string, Notification[]> = {};

  notifications.forEach((notification) => {
    const key = notification.resourceId
      ? `${notification.resourceType}:${notification.resourceId}`
      : 'other';
    if (!groups[key]) {
      groups[key] = [];
    }
    groups[key].push(notification);
  });

  return Object.entries(groups).map(([_key, items]) => {
    const first = items[0];
    const resourceName = first?.resourceName || '其他通知';
    const unreadCount = items.filter((n) => !n.isRead).length;
    const latestTime = items.reduce((latest, n) =>
      new Date(n.createdAt) > new Date(latest) ? n.createdAt : latest
    , items[0]?.createdAt || '');

    return {
      id: _key,
      label: items.length === 1 ? resourceName : `${resourceName} (${items.length} 条)`,
      notifications: items.sort((a, b) =>
        new Date(b.createdAt).getTime() - new Date(a.createdAt).getTime()
      ),
      unreadCount,
      latestTime,
    };
  }).sort((a, b) => new Date(b.latestTime).getTime() - new Date(a.latestTime).getTime());
}

/**
 * 按时间分组通知
 */
function groupByTime(notifications: Notification[]): NotificationGroup[] {
  const now = new Date();
  const today = new Date(now.getFullYear(), now.getMonth(), now.getDate());
  const yesterday = new Date(today.getTime() - 24 * 60 * 60 * 1000);
  const lastWeek = new Date(today.getTime() - 7 * 24 * 60 * 60 * 1000);

  const groups: Record<string, Notification[]> = {
    today: [],
    yesterday: [],
    thisWeek: [],
    earlier: [],
  };

  notifications.forEach((notification) => {
    const date = new Date(notification.createdAt);
    if (date >= today) {
      groups.today.push(notification);
    } else if (date >= yesterday) {
      groups.yesterday.push(notification);
    } else if (date >= lastWeek) {
      groups.thisWeek.push(notification);
    } else {
      groups.earlier.push(notification);
    }
  });

  const timeLabels: Record<string, string> = {
    today: '今天',
    yesterday: '昨天',
    thisWeek: '本周',
    earlier: '更早',
  };

  return Object.entries(groups)
    .filter(([_, items]) => items.length > 0)
    .map(([key, items]) => {
      const unreadCount = items.filter((n) => !n.isRead).length;
      const latestTime = items.reduce((latest, n) =>
        new Date(n.createdAt) > new Date(latest) ? n.createdAt : latest
      , items[0]?.createdAt || '');

      return {
        id: key,
        label: `${timeLabels[key]} (${items.length} 条)`,
        notifications: items.sort((a, b) =>
          new Date(b.createdAt).getTime() - new Date(a.createdAt).getTime()
        ),
        unreadCount,
        latestTime,
      };
    });
}

/**
 * 按发起者分组通知
 */
function groupByActor(notifications: Notification[]): NotificationGroup[] {
  const groups: Record<string, Notification[]> = {};

  notifications.forEach((notification) => {
    const key = notification.actorId || 'system';
    if (!groups[key]) {
      groups[key] = [];
    }
    groups[key].push(notification);
  });

  return Object.entries(groups).map(([_key, items]) => {
    const first = items[0];
    const actorName = first?.actorName || '系统';
    const unreadCount = items.filter((n) => !n.isRead).length;
    const latestTime = items.reduce((latest, n) =>
      new Date(n.createdAt) > new Date(latest) ? n.createdAt : latest
    , items[0]?.createdAt || '');

    return {
      id: _key,
      label: items.length === 1 ? actorName : `${actorName} (${items.length} 条)`,
      notifications: items.sort((a, b) =>
        new Date(b.createdAt).getTime() - new Date(a.createdAt).getTime()
      ),
      unreadCount,
      latestTime,
    };
  }).sort((a, b) => new Date(b.latestTime).getTime() - new Date(a.latestTime).getTime());
}

/**
 * 通知分组组件
 */
export default function NotificationGroup({
  notifications,
  onMarkRead,
  onMarkAllRead,
  onClear,
  onClearAll,
  onNotificationClick,
  groupBy = 'type',
  defaultExpanded = true,
  showBatchActions = true,
  collapseThreshold = 3,
}: NotificationGroupProps) {
  // 展开状态
  const [expandedGroups, setExpandedGroups] = useState<Record<string, boolean>>({});

  // 选中的通知（用于批量操作）
  const [selectedIds, setSelectedIds] = useState<Set<string>>(new Set());

  // 根据分组方式对通知进行分组
  const groups = useMemo(() => {
    switch (groupBy) {
      case 'type':
        return groupByType(notifications);
      case 'resource':
        return groupByResource(notifications);
      case 'time':
        return groupByTime(notifications);
      case 'actor':
        return groupByActor(notifications);
      default:
        return groupByType(notifications);
    }
  }, [notifications, groupBy]);

  // 切换分组展开状态
  const toggleGroup = useCallback((groupId: string) => {
    setExpandedGroups((prev) => ({
      ...prev,
      [groupId]: prev[groupId] === undefined ? !defaultExpanded : !prev[groupId],
    }));
  }, [defaultExpanded]);

  // 判断分组是否展开
  const isGroupExpanded = useCallback(
    (groupId: string) => {
      return expandedGroups[groupId] ?? defaultExpanded;
    },
    [expandedGroups, defaultExpanded]
  );

  // 标记分组全部已读
  const handleMarkGroupRead = useCallback(
    (group: NotificationGroup) => {
      const unreadIds = group.notifications
        .filter((n) => !n.isRead)
        .map((n) => n.id);
      if (unreadIds.length > 0) {
        onMarkAllRead(unreadIds);
      }
    },
    [onMarkAllRead]
  );

  // 清除分组全部通知
  const handleClearGroup = useCallback(
    (group: NotificationGroup) => {
      const ids = group.notifications.map((n) => n.id);
      onClearAll(ids);
    },
    [onClearAll]
  );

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

  // 渲染分组头部
  const renderGroupHeader = (group: NotificationGroup) => {
    const isExpanded = isGroupExpanded(group.id);
    const hasUnread = group.unreadCount > 0;

    return (
      <div
        style={{
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'space-between',
          padding: '12px 16px',
          backgroundColor: hasUnread
            ? 'var(--color-background-notification-blue)'
            : 'var(--color-background-container-header)',
          borderRadius: '8px 8px 0 0',
          cursor: 'pointer',
        }}
        onClick={() => toggleGroup(group.id)}
      >
        <SpaceBetween direction="horizontal" size="xs">
          {/* 图标 */}
          {group.icon && (
            <span style={{ color: group.color }}>
              <Icon name={group.icon as any} size="normal" />
            </span>
          )}

          {/* 标签 */}
          <Box fontWeight="bold">{group.label}</Box>

          {/* 未读徽章 */}
          {hasUnread && <Badge color="blue">{group.unreadCount} 未读</Badge>}
        </SpaceBetween>

        <SpaceBetween direction="horizontal" size="xs">
          {/* 时间 */}
          <Box variant="small" color="text-body-secondary">
            {formatTime(group.latestTime)}
          </Box>

          {/* 批量操作 */}
          {showBatchActions && (
            <ButtonDropdown
              items={[
                {
                  id: 'markRead',
                  text: '全部标记已读',
                  disabled: group.unreadCount === 0,
                },
                {
                  id: 'clearAll',
                  text: '清除全部',
                },
              ]}
              onItemClick={({ detail }) => {
                if (detail.id === 'markRead') {
                  handleMarkGroupRead(group);
                } else if (detail.id === 'clearAll') {
                  handleClearGroup(group);
                }
              }}
              variant="icon"
              ariaLabel="分组操作"
            />
          )}

          {/* 展开/折叠图标 */}
          <Icon name={isExpanded ? 'angle-up' : 'angle-down'} />
        </SpaceBetween>
      </div>
    );
  };

  // 渲染分组内容
  const renderGroupContent = (group: NotificationGroup) => {
    const isExpanded = isGroupExpanded(group.id);
    const shouldCollapse = group.notifications.length > collapseThreshold;
    const [showAll, setShowAll] = useState(false);

    const displayedNotifications =
      shouldCollapse && !showAll
        ? group.notifications.slice(0, collapseThreshold)
        : group.notifications;

    if (!isExpanded) return null;

    return (
      <div
        style={{
          borderLeft: '1px solid var(--color-border-divider-default)',
          borderRight: '1px solid var(--color-border-divider-default)',
          borderBottom: '1px solid var(--color-border-divider-default)',
          borderRadius: '0 0 8px 8px',
        }}
      >
        <SpaceBetween size="xs">
          {displayedNotifications.map((notification) => (
            <NotificationItem
              key={notification.id}
              notification={notification}
              onMarkAsRead={onMarkRead}
              onDelete={onClear}
              onClick={onNotificationClick}
              compact
            />
          ))}

          {/* 展开更多按钮 */}
          {shouldCollapse && (
            <Box textAlign="center" padding="s">
              <Button
                variant="link"
                onClick={() => setShowAll(!showAll)}
              >
                {showAll
                  ? '收起'
                  : `查看更多 (${group.notifications.length - collapseThreshold} 条)`}
              </Button>
            </Box>
          )}
        </SpaceBetween>
      </div>
    );
  };

  // 全局批量操作
  const handleGlobalMarkAllRead = useCallback(() => {
    const allUnreadIds = notifications.filter((n) => !n.isRead).map((n) => n.id);
    if (allUnreadIds.length > 0) {
      onMarkAllRead(allUnreadIds);
    }
  }, [notifications, onMarkAllRead]);

  const handleGlobalClearAll = useCallback(() => {
    const allIds = notifications.map((n) => n.id);
    onClearAll(allIds);
  }, [notifications, onClearAll]);

  // 空状态
  if (notifications.length === 0) {
    return (
      <Box textAlign="center" padding="xl" color="text-body-secondary">
        <Icon name="notification" size="big" />
        <Box margin={{ top: 's' }}>暂无通知</Box>
      </Box>
    );
  }

  // 计算总未读数
  const totalUnread = notifications.filter((n) => !n.isRead).length;

  return (
    <SpaceBetween size="m">
      {/* 全局操作栏 */}
      {showBatchActions && (
        <Box float="right">
          <SpaceBetween direction="horizontal" size="xs">
            <Button
              onClick={handleGlobalMarkAllRead}
              disabled={totalUnread === 0}
              iconName="check"
            >
              全部标记已读
            </Button>
            <Button
              onClick={handleGlobalClearAll}
              iconName="remove"
            >
              清除全部
            </Button>
          </SpaceBetween>
        </Box>
      )}

      {/* 分组列表 */}
      {groups.map((group) => (
        <div key={group.id}>
          {renderGroupHeader(group)}
          {renderGroupContent(group)}
        </div>
      ))}
    </SpaceBetween>
  );
}

// 单独的分组摘要组件（用于紧凑展示）
export interface NotificationGroupSummaryProps {
  /** 通知列表 */
  notifications: Notification[];
  /** 最大显示分组数 */
  maxGroups?: number;
  /** 点击分组 */
  onGroupClick?: (type: NotificationType) => void;
  /** 点击查看全部 */
  onViewAll?: () => void;
}

export function NotificationGroupSummary({
  notifications,
  maxGroups = 4,
  onGroupClick,
  onViewAll,
}: NotificationGroupSummaryProps) {
  const groups = useMemo(() => groupByType(notifications), [notifications]);
  const displayedGroups = groups.slice(0, maxGroups);
  const hasMore = groups.length > maxGroups;
  const totalUnread = notifications.filter((n) => !n.isRead).length;

  return (
    <SpaceBetween size="s">
      {/* 摘要头部 */}
      <SpaceBetween direction="horizontal" size="xs">
        <Box fontWeight="bold">
          {totalUnread > 0 ? `${totalUnread} 条未读通知` : '通知摘要'}
        </Box>
        {onViewAll && (
          <Button variant="link" onClick={onViewAll}>
            查看全部
          </Button>
        )}
      </SpaceBetween>

      {/* 分组列表 */}
      <SpaceBetween size="xs">
        {displayedGroups.map((group) => {
          const config = NOTIFICATION_TYPE_CONFIG[group.id as NotificationType];
          return (
            <div
              key={group.id}
              onClick={() => onGroupClick?.(group.id as NotificationType)}
              style={{
                display: 'flex',
                alignItems: 'center',
                padding: '8px 12px',
                backgroundColor:
                  group.unreadCount > 0
                    ? 'var(--color-background-notification-blue)'
                    : 'var(--color-background-container-content)',
                borderRadius: '4px',
                cursor: onGroupClick ? 'pointer' : 'default',
              }}
            >
              <span style={{ color: config?.color, marginRight: '8px' }}>
                <Icon name={config?.icon as any} size="small" />
              </span>
              <div style={{ flex: 1 }}>{group.label}</div>
              {group.unreadCount > 0 && (
                <Badge color="blue">{group.unreadCount}</Badge>
              )}
            </div>
          );
        })}
      </SpaceBetween>

      {/* 更多提示 */}
      {hasMore && (
        <Box variant="small" color="text-body-secondary" textAlign="center">
          还有 {groups.length - maxGroups} 个分组
        </Box>
      )}
    </SpaceBetween>
  );
}
