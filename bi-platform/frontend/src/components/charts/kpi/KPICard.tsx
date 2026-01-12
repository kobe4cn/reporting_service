/**
 * KPI 卡片组件
 * 展示关键指标，支持对比、趋势、阈值
 */

import React from 'react';
import { Box, SpaceBetween, Icon } from '@cloudscape-design/components';
import { formatNumber, formatCompactNumber, formatPercent } from '@/utils';
import { useUIStore } from '@/stores';

export interface KPICardProps {
  title: string;
  value: number;
  prefix?: string;
  suffix?: string;
  decimals?: number;
  compact?: boolean;
  comparison?: {
    previousValue: number;
    showPercentage?: boolean;
    showAbsolute?: boolean;
    invertColors?: boolean;
  };
  sparkline?: React.ReactNode;
  thresholds?: Array<{
    value: number;
    color: string;
  }>;
  loading?: boolean;
  error?: string | null;
  onClick?: () => void;
  style?: React.CSSProperties;
  className?: string;
}

/**
 * KPI 卡片组件
 */
export const KPICard: React.FC<KPICardProps> = ({
  title,
  value,
  prefix = '',
  suffix = '',
  decimals = 0,
  compact = false,
  comparison,
  sparkline,
  thresholds,
  loading = false,
  error = null,
  onClick,
  style,
  className,
}) => {
  const { resolvedTheme } = useUIStore();

  // 格式化主值
  const formattedValue = compact
    ? formatCompactNumber(value)
    : formatNumber(value, { maximumFractionDigits: decimals });

  // 计算对比变化
  const changeInfo = comparison
    ? calculateChange(value, comparison.previousValue, comparison.invertColors)
    : null;

  // 根据阈值获取颜色
  const valueColor = getThresholdColor(value, thresholds, resolvedTheme);

  // Loading 状态
  if (loading) {
    return (
      <div
        className={className}
        style={{
          padding: '16px',
          backgroundColor: resolvedTheme === 'dark' ? '#192534' : '#ffffff',
          borderRadius: '8px',
          border: `1px solid ${resolvedTheme === 'dark' ? '#354150' : '#e9ebed'}`,
          ...style,
        }}
      >
        <Box color="text-status-inactive">
          <SpaceBetween size="xs">
            <div
              style={{
                height: 14,
                width: '60%',
                backgroundColor: resolvedTheme === 'dark' ? '#354150' : '#e9ebed',
                borderRadius: 4,
              }}
            />
            <div
              style={{
                height: 32,
                width: '80%',
                backgroundColor: resolvedTheme === 'dark' ? '#354150' : '#e9ebed',
                borderRadius: 4,
              }}
            />
          </SpaceBetween>
        </Box>
      </div>
    );
  }

  // Error 状态
  if (error) {
    return (
      <div
        className={className}
        style={{
          padding: '16px',
          backgroundColor: resolvedTheme === 'dark' ? '#192534' : '#ffffff',
          borderRadius: '8px',
          border: `1px solid ${resolvedTheme === 'dark' ? '#354150' : '#e9ebed'}`,
          ...style,
        }}
      >
        <Box color="text-status-error">
          <SpaceBetween size="xs">
            <Box fontSize="body-s">{title}</Box>
            <Box fontSize="body-s">加载失败</Box>
          </SpaceBetween>
        </Box>
      </div>
    );
  }

  return (
    <div
      className={className}
      onClick={onClick}
      style={{
        padding: '16px',
        backgroundColor: resolvedTheme === 'dark' ? '#192534' : '#ffffff',
        borderRadius: '8px',
        border: `1px solid ${resolvedTheme === 'dark' ? '#354150' : '#e9ebed'}`,
        cursor: onClick ? 'pointer' : 'default',
        transition: 'box-shadow 0.2s ease',
        ...style,
      }}
      onMouseEnter={(e) => {
        if (onClick) {
          e.currentTarget.style.boxShadow = '0 2px 8px rgba(0, 0, 0, 0.1)';
        }
      }}
      onMouseLeave={(e) => {
        e.currentTarget.style.boxShadow = 'none';
      }}
    >
      <SpaceBetween size="xs">
        {/* 标题 */}
        <Box
          fontSize="body-s"
          color="text-status-inactive"
          fontWeight="bold"
        >
          {title}
        </Box>

        {/* 主值 */}
        <div style={{ display: 'flex', alignItems: 'baseline', gap: 4 }}>
          {prefix && (
            <span
              style={{
                fontSize: 14,
                color: resolvedTheme === 'dark' ? '#8d99a8' : '#5f6b7a',
              }}
            >
              {prefix}
            </span>
          )}
          <span
            style={{
              fontSize: 32,
              fontWeight: 700,
              color: valueColor,
              lineHeight: 1,
            }}
          >
            {formattedValue}
          </span>
          {suffix && (
            <span
              style={{
                fontSize: 14,
                color: resolvedTheme === 'dark' ? '#8d99a8' : '#5f6b7a',
              }}
            >
              {suffix}
            </span>
          )}
        </div>

        {/* 对比信息 */}
        {changeInfo && (
          <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
            <span
              style={{
                display: 'flex',
                alignItems: 'center',
                gap: 4,
                color: changeInfo.color,
                fontSize: 14,
              }}
            >
              <Icon
                name={
                  changeInfo.direction === 'up'
                    ? 'caret-up-filled'
                    : changeInfo.direction === 'down'
                    ? 'caret-down-filled'
                    : 'status-in-progress'
                }
              />
              {comparison?.showPercentage !== false && (
                <span>{formatPercent(Math.abs(changeInfo.percentChange))}</span>
              )}
              {comparison?.showAbsolute && (
                <span>
                  ({changeInfo.absoluteChange > 0 ? '+' : ''}
                  {formatCompactNumber(changeInfo.absoluteChange)})
                </span>
              )}
            </span>
            <span
              style={{
                fontSize: 12,
                color: resolvedTheme === 'dark' ? '#8d99a8' : '#5f6b7a',
              }}
            >
              vs 上期
            </span>
          </div>
        )}

        {/* 迷你图 */}
        {sparkline && <div style={{ marginTop: 8 }}>{sparkline}</div>}
      </SpaceBetween>
    </div>
  );
};

// 计算变化
function calculateChange(
  current: number,
  previous: number,
  invertColors = false
): {
  percentChange: number;
  absoluteChange: number;
  direction: 'up' | 'down' | 'flat';
  color: string;
} {
  const absoluteChange = current - previous;
  const percentChange = previous !== 0 ? absoluteChange / previous : 0;

  let direction: 'up' | 'down' | 'flat';
  if (absoluteChange > 0) {
    direction = 'up';
  } else if (absoluteChange < 0) {
    direction = 'down';
  } else {
    direction = 'flat';
  }

  // 确定颜色 (默认上升为绿色，下降为红色)
  let color: string;
  if (direction === 'flat') {
    color = '#5f6b7a';
  } else {
    const isPositive = (direction === 'up' && !invertColors) || (direction === 'down' && invertColors);
    color = isPositive ? '#037f0c' : '#d91515';
  }

  return {
    percentChange,
    absoluteChange,
    direction,
    color,
  };
}

// 根据阈值获取颜色
function getThresholdColor(
  value: number,
  thresholds: KPICardProps['thresholds'],
  theme: 'light' | 'dark'
): string {
  if (!thresholds || thresholds.length === 0) {
    return theme === 'dark' ? '#d1d5db' : '#000716';
  }

  // 按阈值从高到低排序
  const sortedThresholds = [...thresholds].sort((a, b) => b.value - a.value);

  for (const threshold of sortedThresholds) {
    if (value >= threshold.value) {
      return threshold.color;
    }
  }

  return theme === 'dark' ? '#d1d5db' : '#000716';
}

export default KPICard;
