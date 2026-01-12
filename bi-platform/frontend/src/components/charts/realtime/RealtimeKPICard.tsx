/**
 * 实时 KPI 卡片组件
 * 显示实时数值指标，支持趋势和变化百分比
 */

import React, { useMemo, useState, useEffect } from 'react';
import { Box, SpaceBetween, Icon, StatusIndicator } from '@cloudscape-design/components';
import { useStreamData, UseStreamDataOptions } from '@/hooks';
import { StreamDataPoint } from '@/services';

export interface RealtimeKPICardProps {
  /** 流 ID */
  streamId: string;
  /** 连接类型 */
  connectionType?: 'websocket' | 'sse';
  /** 标题 */
  title: string;
  /** 单位 */
  unit?: string;
  /** 数值格式化函数 */
  valueFormatter?: (value: number) => string;
  /** 是否显示趋势 */
  showTrend?: boolean;
  /** 计算趋势的窗口大小 */
  trendWindowSize?: number;
  /** 是否显示迷你图 */
  showSparkline?: boolean;
  /** 是否显示连接状态 */
  showStatus?: boolean;
  /** 是否自动连接 */
  autoConnect?: boolean;
  /** 高度 */
  height?: number | string;
  /** 背景色 */
  backgroundColor?: string;
  /** 数据回调 */
  onData?: (point: StreamDataPoint) => void;
}

export function RealtimeKPICard({
  streamId,
  connectionType = 'websocket',
  title,
  unit = '',
  valueFormatter = (v) => v.toLocaleString(),
  showTrend = true,
  trendWindowSize = 10,
  showSparkline = true,
  showStatus = false,
  autoConnect = true,
  height = 120,
  backgroundColor = '#ffffff',
  onData,
}: RealtimeKPICardProps) {
  const [previousValue, setPreviousValue] = useState<number | null>(null);

  // 订阅流数据
  const streamOptions: UseStreamDataOptions = useMemo(() => ({
    streamId,
    type: connectionType,
    autoConnect,
    maxDataPoints: Math.max(trendWindowSize, 30),
    onData,
  }), [streamId, connectionType, autoConnect, trendWindowSize, onData]);

  const { data, latestPoint, status } = useStreamData(streamOptions);

  // 保存上一个值用于计算变化
  useEffect(() => {
    if (data.length >= 2) {
      setPreviousValue(data[data.length - 2].value);
    }
  }, [data]);

  // 计算变化百分比
  const changePercentage = useMemo(() => {
    if (latestPoint && previousValue !== null && previousValue !== 0) {
      return ((latestPoint.value - previousValue) / previousValue) * 100;
    }
    return null;
  }, [latestPoint, previousValue]);

  // 计算趋势
  const trend = useMemo(() => {
    if (data.length < 2) return 'stable';
    const windowData = data.slice(-trendWindowSize);
    const firstHalf = windowData.slice(0, Math.floor(windowData.length / 2));
    const secondHalf = windowData.slice(Math.floor(windowData.length / 2));

    const firstAvg = firstHalf.reduce((a, b) => a + b.value, 0) / firstHalf.length;
    const secondAvg = secondHalf.reduce((a, b) => a + b.value, 0) / secondHalf.length;

    const diff = secondAvg - firstAvg;
    const threshold = Math.abs(firstAvg) * 0.02;

    if (diff > threshold) return 'up';
    if (diff < -threshold) return 'down';
    return 'stable';
  }, [data, trendWindowSize]);

  // 迷你图路径
  const sparklinePath = useMemo(() => {
    if (data.length < 2) return '';

    const width = 80;
    const sparkHeight = 30;
    const padding = 2;

    const values = data.map((p) => p.value);
    const minVal = Math.min(...values);
    const maxVal = Math.max(...values);
    const range = maxVal - minVal || 1;

    const points = data.map((p, i) => {
      const x = padding + (i / (data.length - 1)) * (width - padding * 2);
      const y = sparkHeight - padding - ((p.value - minVal) / range) * (sparkHeight - padding * 2);
      return `${i === 0 ? 'M' : 'L'}${x},${y}`;
    });

    return points.join(' ');
  }, [data]);

  // 趋势图标
  const trendIcon = useMemo(() => {
    switch (trend) {
      case 'up':
        return <Icon name="caret-up-filled" variant="success" />;
      case 'down':
        return <Icon name="caret-down-filled" variant="error" />;
      default:
        return <Icon name="status-pending" variant="subtle" />;
    }
  }, [trend]);

  // 状态指示器
  const statusIndicator = useMemo(() => {
    switch (status) {
      case 'connected':
        return <StatusIndicator type="success" />;
      case 'connecting':
        return <StatusIndicator type="loading" />;
      case 'error':
        return <StatusIndicator type="error" />;
      default:
        return <StatusIndicator type="stopped" />;
    }
  }, [status]);

  return (
    <div
      style={{
        padding: '16px',
        borderRadius: '8px',
        backgroundColor,
        border: '1px solid #d9d9d9',
        height: typeof height === 'number' ? `${height}px` : height,
      }}
    >
      <SpaceBetween size="xs">
        {/* 标题和状态 */}
        <div style={{ display: 'flex', alignItems: 'center' }}>
          <span style={{ flex: 1, color: 'var(--color-text-body-secondary)', fontSize: '14px' }}>
            {title}
          </span>
          {showStatus && statusIndicator}
        </div>

        {/* 主要数值 */}
        <div style={{ display: 'flex', alignItems: 'baseline' }}>
          <Box fontSize="heading-xl" fontWeight="bold">
            {latestPoint ? valueFormatter(latestPoint.value) : '--'}
          </Box>
          {unit && (
            <Box fontSize="body-s" color="text-body-secondary" margin={{ left: 'xs' }}>
              {unit}
            </Box>
          )}
        </div>

        {/* 趋势和变化 */}
        <div style={{ display: 'flex', alignItems: 'center' }}>
          {showTrend && (
            <div style={{ display: 'flex', alignItems: 'center', marginRight: '16px' }}>
              {trendIcon}
              {changePercentage !== null && (
                <Box
                  fontSize="body-s"
                  color={changePercentage >= 0 ? 'text-status-success' : 'text-status-error'}
                  margin={{ left: 'xxs' }}
                >
                  {changePercentage >= 0 ? '+' : ''}
                  {changePercentage.toFixed(1)}%
                </Box>
              )}
            </div>
          )}

          {/* 迷你图 */}
          {showSparkline && sparklinePath && (
            <div style={{ flex: 1, textAlign: 'right' }}>
              <svg width="80" height="30" viewBox="0 0 80 30">
                <path
                  d={sparklinePath}
                  fill="none"
                  stroke={trend === 'up' ? '#067f5b' : trend === 'down' ? '#d91515' : '#5f6b7a'}
                  strokeWidth="1.5"
                />
              </svg>
            </div>
          )}
        </div>
      </SpaceBetween>
    </div>
  );
}
