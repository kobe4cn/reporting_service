/**
 * 通知徽章组件
 * 显示未读通知数量
 */

import React from 'react';
import { Badge, Box, Icon, Button, Popover } from '@cloudscape-design/components';

export interface NotificationBadgeProps {
  /** 未读数量 */
  count: number;
  /** 最大显示数量 */
  maxCount?: number;
  /** 点击回调 */
  onClick?: () => void;
  /** 是否显示动画效果 */
  animated?: boolean;
  /** 尺寸 */
  size?: 'small' | 'normal' | 'large';
}

/**
 * 通知徽章组件
 */
export default function NotificationBadge({
  count,
  maxCount = 99,
  onClick,
  animated = true,
  size = 'normal',
}: NotificationBadgeProps) {
  const displayCount = count > maxCount ? `${maxCount}+` : count.toString();
  const hasNotifications = count > 0;

  // 尺寸映射
  const sizeMap = {
    small: { icon: 'small' as const, badge: 's' as const },
    normal: { icon: 'normal' as const, badge: 'm' as const },
    large: { icon: 'big' as const, badge: 'l' as const },
  };

  const iconSize = sizeMap[size].icon;

  return (
    <div
      style={{
        position: 'relative',
        display: 'inline-flex',
        alignItems: 'center',
        justifyContent: 'center',
        cursor: onClick ? 'pointer' : 'default',
      }}
      onClick={onClick}
      role={onClick ? 'button' : undefined}
      tabIndex={onClick ? 0 : undefined}
      onKeyDown={(e) => {
        if (onClick && (e.key === 'Enter' || e.key === ' ')) {
          e.preventDefault();
          onClick();
        }
      }}
    >
      <Icon name="notification" size={iconSize} />
      {hasNotifications && (
        <div
          style={{
            position: 'absolute',
            top: '-6px',
            right: '-8px',
            backgroundColor: 'var(--color-background-status-error)',
            color: 'white',
            borderRadius: '10px',
            minWidth: '18px',
            height: '18px',
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'center',
            fontSize: '11px',
            fontWeight: 'bold',
            padding: '0 5px',
            animation: animated ? 'pulse 2s infinite' : undefined,
          }}
        >
          {displayCount}
        </div>
      )}
      <style>
        {`
          @keyframes pulse {
            0% {
              transform: scale(1);
            }
            50% {
              transform: scale(1.1);
            }
            100% {
              transform: scale(1);
            }
          }
        `}
      </style>
    </div>
  );
}

// 通知按钮组件（带下拉预览）
export interface NotificationButtonProps {
  /** 未读数量 */
  count: number;
  /** 点击查看全部 */
  onViewAll: () => void;
  /** 预览内容 */
  previewContent?: React.ReactNode;
  /** 是否显示预览 */
  showPreview?: boolean;
}

export function NotificationButton({
  count,
  onViewAll,
  previewContent,
  showPreview = true,
}: NotificationButtonProps) {
  if (!showPreview) {
    return (
      <Button variant="icon" onClick={onViewAll} ariaLabel={`通知 ${count} 条未读`}>
        <NotificationBadge count={count} onClick={undefined} />
      </Button>
    );
  }

  return (
    <Popover
      position="bottom"
      size="large"
      triggerType="custom"
      dismissButton={false}
      content={
        <div style={{ width: '360px', maxHeight: '400px', overflow: 'auto' }}>
          {previewContent}
          <Box padding="s" textAlign="center">
            <Button variant="link" onClick={onViewAll}>
              查看全部通知
            </Button>
          </Box>
        </div>
      }
    >
      <div style={{ cursor: 'pointer' }}>
        <NotificationBadge count={count} />
      </div>
    </Popover>
  );
}

// 简单的数字徽章
export interface CountBadgeProps {
  count: number;
  color?: 'blue' | 'red' | 'green' | 'grey';
  showZero?: boolean;
}

export function CountBadge({ count, color = 'blue', showZero = false }: CountBadgeProps) {
  if (count === 0 && !showZero) {
    return null;
  }

  return <Badge color={color}>{count}</Badge>;
}

// 状态徽章
export interface StatusBadgeProps {
  status: 'info' | 'success' | 'warning' | 'error';
  text?: string;
  showIcon?: boolean;
}

export function StatusBadge({ status, text, showIcon = true }: StatusBadgeProps) {
  const statusConfig = {
    info: { color: 'blue' as const, icon: 'status-info' as const },
    success: { color: 'green' as const, icon: 'status-positive' as const },
    warning: { color: 'grey' as const, icon: 'status-warning' as const },
    error: { color: 'red' as const, icon: 'status-negative' as const },
  };

  const config = statusConfig[status];

  return (
    <Badge color={config.color}>
      {showIcon && <Icon name={config.icon} size="small" />}
      {text && <span style={{ marginLeft: showIcon ? '4px' : 0 }}>{text}</span>}
    </Badge>
  );
}
