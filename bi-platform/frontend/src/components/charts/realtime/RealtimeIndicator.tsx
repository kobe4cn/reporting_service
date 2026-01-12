/**
 * 实时数据指示器组件
 * 显示实时连接状态、数据流量和延迟信息
 */

import React, { useState, useEffect, useMemo } from 'react';
import {
  Box,
  SpaceBetween,
  StatusIndicator,
  Badge,
  Popover,
  Icon,
} from '@cloudscape-design/components';
import { StreamDataPoint } from '@/services';

export interface RealtimeIndicatorProps {
  /** 连接状态 */
  status: 'connected' | 'connecting' | 'disconnected' | 'error';
  /** 消息数量 */
  messageCount: number;
  /** 最新数据点 */
  latestPoint?: StreamDataPoint | null;
  /** 错误信息 */
  error?: string | null;
  /** 是否显示详细信息 */
  showDetails?: boolean;
  /** 自定义标签 */
  label?: string;
  /** 显示尺寸 */
  size?: 'small' | 'normal' | 'large';
  /** 点击回调 */
  onClick?: () => void;
}

export function RealtimeIndicator({
  status,
  messageCount,
  latestPoint,
  error,
  showDetails = true,
  label,
  size = 'normal',
  onClick,
}: RealtimeIndicatorProps) {
  const [throughput, setThroughput] = useState(0);
  const [lastMessageCount, setLastMessageCount] = useState(messageCount);
  const [latency, setLatency] = useState<number | null>(null);

  // 计算吞吐量（每秒消息数）
  useEffect(() => {
    const interval = setInterval(() => {
      const diff = messageCount - lastMessageCount;
      setThroughput(diff);
      setLastMessageCount(messageCount);
    }, 1000);

    return () => clearInterval(interval);
  }, [messageCount, lastMessageCount]);

  // 计算延迟
  useEffect(() => {
    if (latestPoint?.timestamp) {
      const serverTime = new Date(latestPoint.timestamp).getTime();
      const clientTime = Date.now();
      setLatency(Math.max(0, clientTime - serverTime));
    }
  }, [latestPoint]);

  // 状态指示器配置
  const statusConfig = useMemo(() => {
    switch (status) {
      case 'connected':
        return { type: 'success' as const, text: '已连接' };
      case 'connecting':
        return { type: 'loading' as const, text: '连接中...' };
      case 'error':
        return { type: 'error' as const, text: '连接错误' };
      default:
        return { type: 'stopped' as const, text: '未连接' };
    }
  }, [status]);

  // 吞吐量颜色
  const throughputColor = useMemo(() => {
    if (throughput === 0) return 'text-status-inactive';
    if (throughput > 100) return 'text-status-error';
    if (throughput > 50) return 'text-status-warning';
    return 'text-status-success';
  }, [throughput]);

  // 延迟颜色
  const latencyColor = useMemo(() => {
    if (latency === null) return 'text-status-inactive';
    if (latency > 1000) return 'text-status-error';
    if (latency > 500) return 'text-status-warning';
    return 'text-status-success';
  }, [latency]);

  // 格式化延迟
  const formatLatency = (ms: number | null) => {
    if (ms === null) return '--';
    if (ms < 1000) return `${ms}ms`;
    return `${(ms / 1000).toFixed(1)}s`;
  };

  // 格式化时间
  const formatTime = (timestamp: string | undefined) => {
    if (!timestamp) return '--';
    return new Date(timestamp).toLocaleTimeString();
  };

  const indicator = (
    <Box>
      <SpaceBetween direction="horizontal" size="xs">
        <StatusIndicator type={statusConfig.type}>
          {label || statusConfig.text}
        </StatusIndicator>

        {status === 'connected' && showDetails && (
          <>
            <Badge color={throughput > 0 ? 'green' : 'grey'}>
              {throughput} msg/s
            </Badge>

            {latency !== null && (
              <Box color={latencyColor} fontSize={size === 'small' ? 'body-s' : 'body-m'}>
                <Icon name="status-info" size="small" /> {formatLatency(latency)}
              </Box>
            )}
          </>
        )}
      </SpaceBetween>
    </Box>
  );

  if (!showDetails) {
    return (
      <div onClick={onClick} style={{ cursor: onClick ? 'pointer' : 'default' }}>
        {indicator}
      </div>
    );
  }

  return (
    <Popover
      dismissButton={false}
      position="bottom"
      size="medium"
      triggerType="custom"
      content={
        <Box padding="s">
          <SpaceBetween size="s">
            <div>
              <Box variant="awsui-key-label">连接状态</Box>
              <StatusIndicator type={statusConfig.type}>
                {statusConfig.text}
              </StatusIndicator>
            </div>

            <div>
              <Box variant="awsui-key-label">消息统计</Box>
              <Box>总计: {messageCount.toLocaleString()} 条</Box>
              <Box color={throughputColor}>
                吞吐量: {throughput} msg/s
              </Box>
            </div>

            <div>
              <Box variant="awsui-key-label">延迟</Box>
              <Box color={latencyColor}>{formatLatency(latency)}</Box>
            </div>

            {latestPoint && (
              <div>
                <Box variant="awsui-key-label">最新数据</Box>
                <Box>时间: {formatTime(latestPoint.timestamp)}</Box>
                <Box>值: {latestPoint.value.toFixed(2)}</Box>
              </div>
            )}

            {error && (
              <div>
                <Box variant="awsui-key-label" color="text-status-error">
                  错误信息
                </Box>
                <Box color="text-status-error">{error}</Box>
              </div>
            )}
          </SpaceBetween>
        </Box>
      }
    >
      <div onClick={onClick} style={{ cursor: 'pointer' }}>
        {indicator}
      </div>
    </Popover>
  );
}

/**
 * 紧凑型实时指示器 - 仅显示状态点
 */
export interface RealtimeDotIndicatorProps {
  status: 'connected' | 'connecting' | 'disconnected' | 'error';
  size?: number;
  pulse?: boolean;
}

export function RealtimeDotIndicator({
  status,
  size = 8,
  pulse = true,
}: RealtimeDotIndicatorProps) {
  const color = useMemo(() => {
    switch (status) {
      case 'connected':
        return '#1d8102';
      case 'connecting':
        return '#ec7211';
      case 'error':
        return '#d13212';
      default:
        return '#879596';
    }
  }, [status]);

  return (
    <span
      style={{
        display: 'inline-block',
        width: size,
        height: size,
        borderRadius: '50%',
        backgroundColor: color,
        animation: pulse && status === 'connected' ? 'pulse 2s infinite' : 'none',
      }}
    />
  );
}

/**
 * 实时流量图组件 - 显示数据流量的迷你图
 */
export interface RealtimeTrafficChartProps {
  /** 历史吞吐量数据 */
  data: number[];
  /** 宽度 */
  width?: number;
  /** 高度 */
  height?: number;
  /** 颜色 */
  color?: string;
}

export function RealtimeTrafficChart({
  data,
  width = 80,
  height = 24,
  color = '#0073bb',
}: RealtimeTrafficChartProps) {
  const maxValue = Math.max(...data, 1);

  const points = data.map((value, index) => {
    const x = (index / (data.length - 1)) * width;
    const y = height - (value / maxValue) * height;
    return `${x},${y}`;
  }).join(' ');

  return (
    <svg width={width} height={height} style={{ display: 'block' }}>
      <polyline
        fill="none"
        stroke={color}
        strokeWidth="1.5"
        points={points}
      />
      <polyline
        fill={color}
        fillOpacity="0.2"
        stroke="none"
        points={`0,${height} ${points} ${width},${height}`}
      />
    </svg>
  );
}

/**
 * 实时指示器组合钩子 - 提供完整的实时状态追踪
 */
export function useRealtimeIndicator(streamId: string) {
  const [throughputHistory, setThroughputHistory] = useState<number[]>([]);
  const [lastCount, setLastCount] = useState(0);

  const updateThroughput = (currentCount: number) => {
    const diff = currentCount - lastCount;
    setLastCount(currentCount);
    setThroughputHistory((prev) => [...prev.slice(-29), diff]);
  };

  return {
    throughputHistory,
    updateThroughput,
  };
}
