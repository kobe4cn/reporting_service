/**
 * 图表容器组件
 * 处理 loading、error、empty 状态的展示
 */

import React from 'react';
import {
  Box,
  Spinner,
  StatusIndicator,
  Button,
  SpaceBetween,
} from '@cloudscape-design/components';

export interface ChartContainerProps {
  children: React.ReactNode;
  loading?: boolean;
  error?: string | null;
  empty?: boolean;
  emptyMessage?: string;
  onRetry?: () => void;
  height?: number | string;
  title?: string;
  subtitle?: string;
  actions?: React.ReactNode;
  className?: string;
  style?: React.CSSProperties;
}

/**
 * 图表容器组件
 */
export const ChartContainer: React.FC<ChartContainerProps> = ({
  children,
  loading = false,
  error = null,
  empty = false,
  emptyMessage = '暂无数据',
  onRetry,
  height = 300,
  title,
  subtitle,
  actions,
  className,
  style,
}) => {
  // 渲染 loading 状态
  if (loading) {
    return (
      <Box
        className={className}
        padding="l"
        textAlign="center"
        color="text-status-inactive"
      >
        <div
          style={{
            display: 'flex',
            flexDirection: 'column',
            alignItems: 'center',
            justifyContent: 'center',
            height: typeof height === 'number' ? `${height}px` : height,
            ...style,
          }}
        >
          <Spinner size="large" />
          <Box margin={{ top: 'm' }} color="text-status-inactive">
            加载中...
          </Box>
        </div>
      </Box>
    );
  }

  // 渲染 error 状态
  if (error) {
    return (
      <Box
        className={className}
        padding="l"
        textAlign="center"
      >
        <div
          style={{
            display: 'flex',
            flexDirection: 'column',
            alignItems: 'center',
            justifyContent: 'center',
            height: typeof height === 'number' ? `${height}px` : height,
            ...style,
          }}
        >
          <SpaceBetween direction="vertical" size="m" alignItems="center">
            <StatusIndicator type="error">加载失败</StatusIndicator>
            <Box color="text-status-inactive" fontSize="body-s">
              {error}
            </Box>
            {onRetry && (
              <Button onClick={onRetry} iconName="refresh">
                重试
              </Button>
            )}
          </SpaceBetween>
        </div>
      </Box>
    );
  }

  // 渲染 empty 状态
  if (empty) {
    return (
      <Box
        className={className}
        padding="l"
        textAlign="center"
        color="text-status-inactive"
      >
        <div
          style={{
            display: 'flex',
            flexDirection: 'column',
            alignItems: 'center',
            justifyContent: 'center',
            height: typeof height === 'number' ? `${height}px` : height,
            ...style,
          }}
        >
          <SpaceBetween direction="vertical" size="m" alignItems="center">
            <Box fontSize="heading-m" color="text-status-inactive">
              {emptyMessage}
            </Box>
            <Box fontSize="body-s" color="text-status-inactive">
              请检查数据源配置或筛选条件
            </Box>
          </SpaceBetween>
        </div>
      </Box>
    );
  }

  // 渲染正常内容
  return (
    <div className={className} style={style}>
      {(title || subtitle || actions) && (
        <Box padding={{ bottom: 's' }}>
          <SpaceBetween direction="horizontal" size="xs" alignItems="center">
            <div style={{ flex: 1 }}>
              {title && (
                <Box fontSize="heading-s" fontWeight="bold">
                  {title}
                </Box>
              )}
              {subtitle && (
                <Box fontSize="body-s" color="text-status-inactive">
                  {subtitle}
                </Box>
              )}
            </div>
            {actions && <div>{actions}</div>}
          </SpaceBetween>
        </Box>
      )}
      <div
        style={{
          height: typeof height === 'number' ? `${height}px` : height,
        }}
      >
        {children}
      </div>
    </div>
  );
};

export default ChartContainer;
