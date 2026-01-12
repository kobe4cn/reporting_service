/**
 * 实时折线图组件
 * 支持 WebSocket/SSE 数据流的动态更新折线图
 */

import React, { useEffect, useRef, useMemo } from 'react';
import * as echarts from 'echarts';
import { Box, StatusIndicator, SpaceBetween } from '@cloudscape-design/components';
import { useStreamData, UseStreamDataOptions } from '@/hooks';
import { StreamDataPoint } from '@/services';
import { getChartTheme, getChartPalette } from '../chartTheme';

export interface RealtimeLineChartProps {
  /** 流 ID */
  streamId: string;
  /** 连接类型 */
  connectionType?: 'websocket' | 'sse';
  /** 图表高度 */
  height?: number | string;
  /** 图表标题 */
  title?: string;
  /** 是否显示区域填充 */
  showArea?: boolean;
  /** 是否平滑曲线 */
  smooth?: boolean;
  /** 最大数据点数 */
  maxDataPoints?: number;
  /** Y 轴标签 */
  yAxisLabel?: string;
  /** 数值格式化函数 */
  valueFormatter?: (value: number) => string;
  /** 主题 */
  theme?: 'light' | 'dark';
  /** 线条颜色 */
  lineColor?: string;
  /** 是否显示连接状态 */
  showStatus?: boolean;
  /** 是否自动连接 */
  autoConnect?: boolean;
  /** 数据回调 */
  onData?: (point: StreamDataPoint) => void;
}

export function RealtimeLineChart({
  streamId,
  connectionType = 'websocket',
  height = 300,
  title,
  showArea = true,
  smooth = true,
  maxDataPoints = 60,
  yAxisLabel,
  valueFormatter = (v) => v.toFixed(2),
  theme = 'light',
  lineColor,
  showStatus = true,
  autoConnect = true,
  onData,
}: RealtimeLineChartProps) {
  const chartRef = useRef<HTMLDivElement>(null);
  const chartInstance = useRef<echarts.ECharts | null>(null);

  // 订阅流数据
  const streamOptions: UseStreamDataOptions = useMemo(() => ({
    streamId,
    type: connectionType,
    autoConnect,
    maxDataPoints,
    onData,
  }), [streamId, connectionType, autoConnect, maxDataPoints, onData]);

  const { data, status, messageCount, latestPoint } = useStreamData(streamOptions);

  // 初始化图表
  useEffect(() => {
    if (!chartRef.current) return;

    const chartTheme = getChartTheme(theme);
    chartInstance.current = echarts.init(chartRef.current, chartTheme);

    const handleResize = () => {
      chartInstance.current?.resize();
    };
    window.addEventListener('resize', handleResize);

    return () => {
      window.removeEventListener('resize', handleResize);
      chartInstance.current?.dispose();
    };
  }, [theme]);

  // 更新图表数据
  useEffect(() => {
    if (!chartInstance.current || data.length === 0) return;

    const palette = getChartPalette(theme);
    const color = lineColor || palette[0];

    const xData = data.map((p) => {
      const date = new Date(p.timestamp);
      return date.toLocaleTimeString();
    });

    const yData = data.map((p) => p.value);

    const option: echarts.EChartsOption = {
      title: title ? {
        text: title,
        left: 'center',
        textStyle: { fontSize: 14 },
      } : undefined,
      tooltip: {
        trigger: 'axis',
        formatter: (params: any) => {
          const point = params[0];
          return `${point.name}<br/>${valueFormatter(point.value)}`;
        },
      },
      grid: {
        left: '10%',
        right: '5%',
        top: title ? '15%' : '10%',
        bottom: '15%',
      },
      xAxis: {
        type: 'category',
        data: xData,
        axisLabel: {
          rotate: 45,
          fontSize: 10,
        },
      },
      yAxis: {
        type: 'value',
        name: yAxisLabel,
        axisLabel: {
          formatter: valueFormatter,
        },
      },
      series: [{
        type: 'line',
        data: yData,
        smooth,
        showSymbol: false,
        lineStyle: { color, width: 2 },
        itemStyle: { color },
        areaStyle: showArea ? {
          color: new echarts.graphic.LinearGradient(0, 0, 0, 1, [
            { offset: 0, color: color + '80' },
            { offset: 1, color: color + '10' },
          ]),
        } : undefined,
        animation: false,
      }],
      animation: false,
    };

    chartInstance.current.setOption(option, {
      replaceMerge: ['series'],
    });
  }, [data, title, showArea, smooth, yAxisLabel, valueFormatter, theme, lineColor]);

  // 状态指示器
  const statusIndicator = useMemo(() => {
    switch (status) {
      case 'connected':
        return <StatusIndicator type="success">已连接</StatusIndicator>;
      case 'connecting':
        return <StatusIndicator type="loading">连接中...</StatusIndicator>;
      case 'error':
        return <StatusIndicator type="error">连接错误</StatusIndicator>;
      default:
        return <StatusIndicator type="stopped">未连接</StatusIndicator>;
    }
  }, [status]);

  return (
    <Box>
      {showStatus && (
        <Box padding={{ bottom: 'xs' }}>
          <SpaceBetween direction="horizontal" size="m">
            {statusIndicator}
            <Box color="text-body-secondary" fontSize="body-s">
              消息数: {messageCount}
            </Box>
            {latestPoint && (
              <Box color="text-body-secondary" fontSize="body-s">
                最新值: {valueFormatter(latestPoint.value)}
              </Box>
            )}
          </SpaceBetween>
        </Box>
      )}
      <div
        ref={chartRef}
        style={{ width: '100%', height: typeof height === 'number' ? `${height}px` : height }}
      />
    </Box>
  );
}
