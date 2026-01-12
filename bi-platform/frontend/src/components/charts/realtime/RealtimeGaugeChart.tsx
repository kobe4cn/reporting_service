/**
 * 实时仪表盘组件
 * 显示实时数值的仪表盘图表
 */

import React, { useEffect, useRef, useMemo } from 'react';
import * as echarts from 'echarts';
import { Box, StatusIndicator, SpaceBetween } from '@cloudscape-design/components';
import { useStreamData, UseStreamDataOptions } from '@/hooks';
import { StreamDataPoint } from '@/services';
import { getChartTheme, getChartPalette } from '../chartTheme';

export interface RealtimeGaugeChartProps {
  /** 流 ID */
  streamId: string;
  /** 连接类型 */
  connectionType?: 'websocket' | 'sse';
  /** 图表高度 */
  height?: number | string;
  /** 图表标题 */
  title?: string;
  /** 最小值 */
  min?: number;
  /** 最大值 */
  max?: number;
  /** 单位 */
  unit?: string;
  /** 数值格式化函数 */
  valueFormatter?: (value: number) => string;
  /** 主题 */
  theme?: 'light' | 'dark';
  /** 颜色范围 */
  colorRange?: Array<[number, string]>;
  /** 是否显示连接状态 */
  showStatus?: boolean;
  /** 是否自动连接 */
  autoConnect?: boolean;
  /** 数据回调 */
  onData?: (point: StreamDataPoint) => void;
}

export function RealtimeGaugeChart({
  streamId,
  connectionType = 'websocket',
  height = 250,
  title,
  min = 0,
  max = 100,
  unit = '',
  valueFormatter = (v) => v.toFixed(1),
  theme = 'light',
  colorRange,
  showStatus = true,
  autoConnect = true,
  onData,
}: RealtimeGaugeChartProps) {
  const chartRef = useRef<HTMLDivElement>(null);
  const chartInstance = useRef<echarts.ECharts | null>(null);

  // 订阅流数据
  const streamOptions: UseStreamDataOptions = useMemo(() => ({
    streamId,
    type: connectionType,
    autoConnect,
    maxDataPoints: 10,
    onData,
  }), [streamId, connectionType, autoConnect, onData]);

  const { latestPoint, status, messageCount } = useStreamData(streamOptions);

  // 默认颜色范围
  const defaultColorRange: Array<[number, string]> = [
    [0.3, '#67e0e3'],
    [0.7, '#37a2da'],
    [1, '#fd666d'],
  ];

  const colors = colorRange || defaultColorRange;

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
    if (!chartInstance.current) return;

    const value = latestPoint?.value ?? min;

    const option: echarts.EChartsOption = {
      series: [{
        type: 'gauge',
        min,
        max,
        progress: { show: true, width: 18 },
        axisLine: {
          lineStyle: {
            width: 18,
            color: colors,
          },
        },
        axisTick: { show: false },
        splitLine: { length: 15, lineStyle: { width: 2 } },
        axisLabel: { distance: 25, fontSize: 12 },
        anchor: {
          show: true,
          size: 25,
          itemStyle: { borderWidth: 10 },
        },
        title: {
          show: !!title,
          offsetCenter: [0, '70%'],
          fontSize: 14,
        },
        detail: {
          valueAnimation: true,
          fontSize: 24,
          offsetCenter: [0, '40%'],
          formatter: (v: number) => `${valueFormatter(v)}${unit}`,
        },
        data: [{ value, name: title || '' }],
      }],
    };

    chartInstance.current.setOption(option);
  }, [latestPoint, title, min, max, unit, valueFormatter, colors]);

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
              更新次数: {messageCount}
            </Box>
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
