/**
 * 活动项组件
 * 显示单条活动日志
 */

import React from 'react';
import {
  SpaceBetween,
  Box,
  Icon,
  Link,
  ExpandableSection,
  Badge,
  ColumnLayout,
} from '@cloudscape-design/components';
import type {
  ActivityItem as ActivityItemType,
  ActivityType,
  ActivityChange,
  ShareableResourceType,
} from '@/services/collaboration.service';
import { formatDistanceToNow, format } from 'date-fns';
import { zhCN } from 'date-fns/locale';

// 活动类型配置
const ACTIVITY_TYPE_CONFIG: Record<
  ActivityType,
  {
    icon: string;
    label: string;
    color: string;
    verb: string;
  }
> = {
  created: {
    icon: 'add-plus',
    label: '创建',
    color: 'var(--color-text-status-success)',
    verb: '创建了',
  },
  updated: {
    icon: 'edit',
    label: '更新',
    color: 'var(--color-text-status-info)',
    verb: '更新了',
  },
  deleted: {
    icon: 'remove',
    label: '删除',
    color: 'var(--color-text-status-error)',
    verb: '删除了',
  },
  published: {
    icon: 'upload',
    label: '发布',
    color: 'var(--color-text-status-success)',
    verb: '发布了',
  },
  unpublished: {
    icon: 'download',
    label: '取消发布',
    color: 'var(--color-text-status-warning)',
    verb: '取消发布了',
  },
  shared: {
    icon: 'share',
    label: '分享',
    color: 'var(--color-text-status-info)',
    verb: '分享了',
  },
  unshared: {
    icon: 'close',
    label: '取消分享',
    color: 'var(--color-text-status-warning)',
    verb: '取消了分享',
  },
  viewed: {
    icon: 'view-full',
    label: '查看',
    color: 'var(--color-text-body-secondary)',
    verb: '查看了',
  },
  exported: {
    icon: 'download',
    label: '导出',
    color: 'var(--color-text-status-info)',
    verb: '导出了',
  },
  commented: {
    icon: 'contact',
    label: '评论',
    color: 'var(--color-text-status-info)',
    verb: '评论了',
  },
  duplicated: {
    icon: 'copy',
    label: '复制',
    color: 'var(--color-text-status-info)',
    verb: '复制了',
  },
  restored: {
    icon: 'undo',
    label: '恢复',
    color: 'var(--color-text-status-success)',
    verb: '恢复了',
  },
  permission_changed: {
    icon: 'security',
    label: '权限变更',
    color: 'var(--color-text-status-warning)',
    verb: '修改了权限',
  },
  settings_changed: {
    icon: 'settings',
    label: '设置变更',
    color: 'var(--color-text-status-info)',
    verb: '修改了设置',
  },
};

// 资源类型标签
const RESOURCE_TYPE_LABELS: Record<ShareableResourceType, string> = {
  dashboard: '仪表板',
  report: '报表',
  dataset: '数据集',
  datasource: '数据源',
};

export interface ActivityItemProps {
  /** 活动数据 */
  activity: ActivityItemType;
  /** 点击用户回调 */
  onUserClick?: (userId: string) => void;
  /** 点击资源回调 */
  onResourceClick?: (resourceType: ShareableResourceType, resourceId: string) => void;
  /** 是否显示详细变更 */
  showChanges?: boolean;
  /** 是否紧凑模式 */
  compact?: boolean;
  /** 时间显示格式 */
  timeFormat?: 'relative' | 'absolute';
}

/**
 * 活动项组件
 */
export default function ActivityItem({
  activity,
  onUserClick,
  onResourceClick,
  showChanges = true,
  compact = false,
  timeFormat = 'relative',
}: ActivityItemProps) {
  const typeConfig = ACTIVITY_TYPE_CONFIG[activity.type];
  const resourceLabel = RESOURCE_TYPE_LABELS[activity.resourceType];

  // 格式化时间
  const formatTime = (dateString: string) => {
    try {
      const date = new Date(dateString);
      if (timeFormat === 'absolute') {
        return format(date, 'yyyy-MM-dd HH:mm', { locale: zhCN });
      }
      return formatDistanceToNow(date, {
        addSuffix: true,
        locale: zhCN,
      });
    } catch {
      return dateString;
    }
  };

  // 紧凑模式
  if (compact) {
    return (
      <div
        style={{
          display: 'flex',
          alignItems: 'center',
          gap: '8px',
          padding: '8px 0',
          borderBottom: '1px solid var(--color-border-divider-default)',
        }}
      >
        <span style={{ color: typeConfig.color }}>
          <Icon name={typeConfig.icon as any} size="small" />
        </span>
        <div style={{ flex: 1 }}>
          <Box variant="span">
            <Link
              variant="secondary"
              onFollow={(e) => {
                e.preventDefault();
                onUserClick?.(activity.actorId);
              }}
            >
              {activity.actorName}
            </Link>
            {' '}{typeConfig.verb}{' '}
            <Link
              variant="secondary"
              onFollow={(e) => {
                e.preventDefault();
                onResourceClick?.(activity.resourceType, activity.resourceId);
              }}
            >
              {activity.resourceName}
            </Link>
          </Box>
        </div>
        <Box variant="small" color="text-body-secondary">
          {formatTime(activity.createdAt)}
        </Box>
      </div>
    );
  }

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
        {/* 头部 */}
        <SpaceBetween direction="horizontal" size="xs">
          {/* 用户头像 */}
          {activity.actorAvatarUrl ? (
            <img
              src={activity.actorAvatarUrl}
              alt={activity.actorName}
              style={{
                width: '40px',
                height: '40px',
                borderRadius: '50%',
                objectFit: 'cover',
              }}
            />
          ) : (
            <div
              style={{
                width: '40px',
                height: '40px',
                borderRadius: '50%',
                backgroundColor: 'var(--color-background-button-normal-default)',
                display: 'flex',
                alignItems: 'center',
                justifyContent: 'center',
              }}
            >
              <Icon name="user-profile" />
            </div>
          )}

          {/* 活动描述 */}
          <div style={{ flex: 1 }}>
            <Box>
              <Link
                variant="secondary"
                onFollow={(e) => {
                  e.preventDefault();
                  onUserClick?.(activity.actorId);
                }}
              >
                <Box fontWeight="bold" variant="span">
                  {activity.actorName}
                </Box>
              </Link>
            </Box>
            <Box variant="small" color="text-body-secondary">
              {activity.description}
            </Box>
          </div>

          {/* 活动类型标签和时间 */}
          <Box textAlign="right">
            <SpaceBetween direction="horizontal" size="xxs">
              <Badge color={activity.type === 'deleted' ? 'red' : 'blue'}>
                {typeConfig.label}
              </Badge>
            </SpaceBetween>
            <Box variant="small" color="text-body-secondary" margin={{ top: 'xxs' }}>
              {formatTime(activity.createdAt)}
            </Box>
          </Box>
        </SpaceBetween>

        {/* 资源信息 */}
        <Box>
          <SpaceBetween direction="horizontal" size="xs">
            <span style={{ color: typeConfig.color }}>
              <Icon name={typeConfig.icon as any} size="small" />
            </span>
            <Box variant="span">{resourceLabel}:</Box>
            <Link
              onFollow={(e) => {
                e.preventDefault();
                onResourceClick?.(activity.resourceType, activity.resourceId);
              }}
            >
              {activity.resourceName}
            </Link>
          </SpaceBetween>
        </Box>

        {/* 变更详情 */}
        {showChanges && activity.changes && activity.changes.length > 0 && (
          <ExpandableSection headerText="变更详情" variant="footer">
            <ActivityChanges changes={activity.changes} />
          </ExpandableSection>
        )}

        {/* 元数据 */}
        {activity.metadata && Object.keys(activity.metadata).length > 0 && (
          <Box variant="small" color="text-body-secondary">
            {Object.entries(activity.metadata).map(([key, value]) => (
              <span key={key} style={{ marginRight: '12px' }}>
                {key}: {String(value)}
              </span>
            ))}
          </Box>
        )}
      </SpaceBetween>
    </div>
  );
}

// 变更详情组件
interface ActivityChangesProps {
  changes: ActivityChange[];
}

function ActivityChanges({ changes }: ActivityChangesProps) {
  return (
    <div style={{ fontSize: '14px' }}>
      <ColumnLayout columns={3} variant="text-grid">
        {changes.map((change, index) => (
          <React.Fragment key={index}>
            <div>
              <Box fontWeight="bold">{change.fieldLabel}</Box>
            </div>
            <div>
              {change.oldValue !== undefined ? (
                <Box color="text-status-error">
                  <del>{formatValue(change.oldValue)}</del>
                </Box>
              ) : (
                <Box color="text-body-secondary">-</Box>
              )}
            </div>
            <div>
              {change.newValue !== undefined ? (
                <Box color="text-status-success">
                  {formatValue(change.newValue)}
                </Box>
              ) : (
                <Box color="text-body-secondary">-</Box>
              )}
            </div>
          </React.Fragment>
        ))}
      </ColumnLayout>
    </div>
  );
}

// 格式化值显示
function formatValue(value: unknown): string {
  if (value === null || value === undefined) {
    return '-';
  }
  if (typeof value === 'boolean') {
    return value ? '是' : '否';
  }
  if (typeof value === 'object') {
    return JSON.stringify(value);
  }
  return String(value);
}

// 活动骨架屏
export function ActivityItemSkeleton() {
  return (
    <div
      style={{
        padding: '16px',
        backgroundColor: 'var(--color-background-container-content)',
        borderRadius: '8px',
        border: '1px solid var(--color-border-divider-default)',
      }}
    >
      <SpaceBetween direction="horizontal" size="xs">
        <div
          style={{
            width: '40px',
            height: '40px',
            borderRadius: '50%',
            backgroundColor: 'var(--color-background-control-disabled)',
          }}
        />
        <div style={{ flex: 1 }}>
          <div
            style={{
              width: '50%',
              height: '16px',
              backgroundColor: 'var(--color-background-control-disabled)',
              borderRadius: '4px',
            }}
          />
          <div
            style={{
              width: '80%',
              height: '14px',
              backgroundColor: 'var(--color-background-control-disabled)',
              borderRadius: '4px',
              marginTop: '8px',
            }}
          />
        </div>
      </SpaceBetween>
    </div>
  );
}

// 空活动提示
export function EmptyActivity({ message = '暂无活动记录' }: { message?: string }) {
  return (
    <Box textAlign="center" padding="xl" color="text-body-secondary">
      <Icon name="status-info" size="big" />
      <Box margin={{ top: 's' }}>{message}</Box>
    </Box>
  );
}

// 活动类型图标组件
export interface ActivityTypeIconProps {
  type: ActivityType;
  size?: 'small' | 'normal' | 'big';
}

export function ActivityTypeIcon({ type, size = 'normal' }: ActivityTypeIconProps) {
  const config = ACTIVITY_TYPE_CONFIG[type];
  return (
    <span style={{ color: config.color }}>
      <Icon name={config.icon as any} size={size} />
    </span>
  );
}

// 获取活动类型标签
export function getActivityTypeLabel(type: ActivityType): string {
  return ACTIVITY_TYPE_CONFIG[type]?.label || type;
}

// 获取活动动词
export function getActivityVerb(type: ActivityType): string {
  return ACTIVITY_TYPE_CONFIG[type]?.verb || type;
}
