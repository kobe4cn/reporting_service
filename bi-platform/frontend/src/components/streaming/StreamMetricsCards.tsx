/**
 * 流监控指标卡片组件
 * 展示流处理的关键指标概览
 */

import React, { useMemo } from 'react';
import {
  Box,
  Grid,
  SpaceBetween,
  StatusIndicator,
  Icon,
} from '@cloudscape-design/components';
import { useUIStore } from '@/stores';
import { formatNumber, formatCompactNumber, formatDuration } from '@/utils';
import type {
  StreamMetricsCardsProps,
  StreamMetricsSummary,
  BackpressureLevel,
  StreamProcessingStatus,
} from './types';

/**
 * 指标卡片组件
 */
interface MetricCardProps {
  title: string;
  value: string;
  trend?: number;
  showTrend?: boolean;
  status?: 'success' | 'warning' | 'error' | 'info' | 'loading';
  subtitle?: string;
  icon?: React.ReactNode;
  theme: 'light' | 'dark';
}

function MetricCard({
  title,
  value,
  trend,
  showTrend = true,
  status,
  subtitle,
  icon,
  theme,
}: MetricCardProps) {
  const isDark = theme === 'dark';

  const trendInfo = useMemo(() => {
    if (trend === undefined || !showTrend) return null;

    const isPositive = trend > 0;
    const isNegative = trend < 0;
    const trendColor = isPositive
      ? '#037f0c'
      : isNegative
      ? '#d91515'
      : isDark
      ? '#8d99a8'
      : '#5f6b7a';

    return {
      icon: isPositive
        ? 'caret-up-filled'
        : isNegative
        ? 'caret-down-filled'
        : 'status-in-progress',
      color: trendColor,
      text: `${trend > 0 ? '+' : ''}${formatNumber(trend, { maximumFractionDigits: 1 })}%`,
    };
  }, [trend, showTrend, isDark]);

  return (
    <div
      style={{
        padding: '16px',
        backgroundColor: isDark ? '#192534' : '#ffffff',
        borderRadius: '8px',
        border: `1px solid ${isDark ? '#354150' : '#e9ebed'}`,
        height: '100%',
      }}
    >
      <SpaceBetween size="xs">
        <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
          {icon}
          <Box fontSize="body-s" color="text-status-inactive" fontWeight="bold">
            {title}
          </Box>
          {status && (
            <StatusIndicator
              type={
                status === 'success'
                  ? 'success'
                  : status === 'warning'
                  ? 'warning'
                  : status === 'error'
                  ? 'error'
                  : status === 'loading'
                  ? 'loading'
                  : 'info'
              }
            />
          )}
        </div>

        <div style={{ display: 'flex', alignItems: 'baseline', gap: '8px' }}>
          <span
            style={{
              fontSize: '28px',
              fontWeight: 700,
              color: isDark ? '#d1d5db' : '#000716',
              lineHeight: 1,
            }}
          >
            {value}
          </span>

          {trendInfo && (
            <span
              style={{
                display: 'flex',
                alignItems: 'center',
                gap: '2px',
                color: trendInfo.color,
                fontSize: '14px',
              }}
            >
              <Icon name={trendInfo.icon as any} />
              {trendInfo.text}
            </span>
          )}
        </div>

        {subtitle && (
          <Box fontSize="body-s" color="text-body-secondary">
            {subtitle}
          </Box>
        )}
      </SpaceBetween>
    </div>
  );
}

/**
 * 获取背压状态配置
 */
function getBackpressureStatus(level: BackpressureLevel): {
  status: 'success' | 'warning' | 'error';
  label: string;
  color: string;
} {
  switch (level) {
    case 'none':
      return { status: 'success', label: '正常', color: '#037f0c' };
    case 'low':
      return { status: 'success', label: '低', color: '#2ea597' };
    case 'medium':
      return { status: 'warning', label: '中等', color: '#f59e0b' };
    case 'high':
      return { status: 'warning', label: '较高', color: '#f97316' };
    case 'critical':
      return { status: 'error', label: '严重', color: '#d91515' };
    default:
      return { status: 'success', label: '未知', color: '#5f6b7a' };
  }
}

/**
 * 获取流状态配置
 */
function getStreamStatus(status: StreamProcessingStatus): {
  type: 'success' | 'warning' | 'error' | 'info' | 'loading';
  label: string;
} {
  switch (status) {
    case 'running':
      return { type: 'success', label: '运行中' };
    case 'stopped':
      return { type: 'error', label: '已停止' };
    case 'paused':
      return { type: 'warning', label: '已暂停' };
    case 'error':
      return { type: 'error', label: '错误' };
    case 'restarting':
      return { type: 'loading', label: '重启中' };
    default:
      return { type: 'info', label: '未知' };
  }
}

/**
 * 流监控指标卡片组
 */
export function StreamMetricsCards({
  metrics,
  loading = false,
  showTrend = true,
  theme: themeProp,
}: StreamMetricsCardsProps) {
  const { resolvedTheme } = useUIStore();
  const theme = themeProp || resolvedTheme;

  // 加载状态骨架屏
  if (loading || !metrics) {
    return (
      <Grid
        gridDefinition={[
          { colspan: { default: 12, s: 6, l: 3 } },
          { colspan: { default: 12, s: 6, l: 3 } },
          { colspan: { default: 12, s: 6, l: 3 } },
          { colspan: { default: 12, s: 6, l: 3 } },
          { colspan: { default: 12, s: 6, l: 3 } },
          { colspan: { default: 12, s: 6, l: 3 } },
          { colspan: { default: 12, s: 6, l: 3 } },
          { colspan: { default: 12, s: 6, l: 3 } },
        ]}
      >
        {Array.from({ length: 8 }).map((_, i) => (
          <div
            key={i}
            style={{
              padding: '16px',
              backgroundColor: theme === 'dark' ? '#192534' : '#ffffff',
              borderRadius: '8px',
              border: `1px solid ${theme === 'dark' ? '#354150' : '#e9ebed'}`,
              height: '100px',
            }}
          >
            <SpaceBetween size="xs">
              <div
                style={{
                  height: 14,
                  width: '60%',
                  backgroundColor: theme === 'dark' ? '#354150' : '#e9ebed',
                  borderRadius: 4,
                }}
              />
              <div
                style={{
                  height: 28,
                  width: '80%',
                  backgroundColor: theme === 'dark' ? '#354150' : '#e9ebed',
                  borderRadius: 4,
                }}
              />
            </SpaceBetween>
          </div>
        ))}
      </Grid>
    );
  }

  const backpressureInfo = getBackpressureStatus(metrics.backpressure);
  const streamStatusInfo = getStreamStatus(metrics.status);

  return (
    <Grid
      gridDefinition={[
        { colspan: { default: 12, s: 6, l: 3 } },
        { colspan: { default: 12, s: 6, l: 3 } },
        { colspan: { default: 12, s: 6, l: 3 } },
        { colspan: { default: 12, s: 6, l: 3 } },
        { colspan: { default: 12, s: 6, l: 3 } },
        { colspan: { default: 12, s: 6, l: 3 } },
        { colspan: { default: 12, s: 6, l: 3 } },
        { colspan: { default: 12, s: 6, l: 3 } },
      ]}
    >
      {/* 消息吞吐量 */}
      <MetricCard
        title="消息吞吐量"
        value={`${formatCompactNumber(metrics.throughput)}/s`}
        trend={showTrend ? metrics.throughputTrend : undefined}
        showTrend={showTrend}
        subtitle="messages/second"
        theme={theme}
      />

      {/* 平均延迟 */}
      <MetricCard
        title="平均延迟"
        value={`${formatNumber(metrics.avgLatency, { maximumFractionDigits: 1 })}ms`}
        trend={showTrend ? -metrics.latencyTrend : undefined}
        showTrend={showTrend}
        subtitle="processing latency"
        theme={theme}
      />

      {/* 背压状态 */}
      <MetricCard
        title="背压状态"
        value={backpressureInfo.label}
        status={backpressureInfo.status}
        subtitle={`缓冲区使用: ${formatNumber(metrics.bufferUsage * 100, { maximumFractionDigits: 0 })}%`}
        theme={theme}
      />

      {/* 消费者 Lag */}
      <MetricCard
        title="消费者延迟"
        value={formatCompactNumber(metrics.totalLag)}
        trend={showTrend ? -metrics.lagTrend : undefined}
        showTrend={showTrend}
        subtitle="total consumer lag"
        theme={theme}
      />

      {/* 检查点 */}
      <MetricCard
        title="最近检查点"
        value={formatDuration(metrics.lastCheckpointDuration)}
        subtitle={`失败率: ${formatNumber(metrics.checkpointFailureRate * 100, { maximumFractionDigits: 1 })}%`}
        status={metrics.checkpointFailureRate > 0.1 ? 'warning' : 'success'}
        theme={theme}
      />

      {/* 错误率 */}
      <MetricCard
        title="错误率"
        value={`${formatNumber(metrics.errorRate * 100, { maximumFractionDigits: 2 })}%`}
        subtitle={`总计 ${metrics.errorCount} 个错误`}
        status={
          metrics.errorRate > 0.05
            ? 'error'
            : metrics.errorRate > 0.01
            ? 'warning'
            : 'success'
        }
        theme={theme}
      />

      {/* 运行状态 */}
      <MetricCard
        title="运行状态"
        value={streamStatusInfo.label}
        status={streamStatusInfo.type}
        subtitle={`运行时间: ${formatDuration(metrics.uptime)}`}
        theme={theme}
      />

      {/* 资源使用 */}
      <MetricCard
        title="资源使用"
        value={`${formatNumber(metrics.cpuUsage * 100, { maximumFractionDigits: 0 })}%`}
        subtitle={`内存: ${formatNumber(metrics.memoryUsage * 100, { maximumFractionDigits: 0 })}%`}
        status={
          metrics.cpuUsage > 0.9 || metrics.memoryUsage > 0.9
            ? 'error'
            : metrics.cpuUsage > 0.7 || metrics.memoryUsage > 0.7
            ? 'warning'
            : 'success'
        }
        theme={theme}
      />
    </Grid>
  );
}

export default StreamMetricsCards;
