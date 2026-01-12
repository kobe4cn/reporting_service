/**
 * 流背压指示器组件
 * 可视化展示背压状态和缓冲区使用情况
 */

import React, { useEffect, useRef, useMemo } from 'react';
import * as echarts from 'echarts';
import { Box, SpaceBetween, ProgressBar, StatusIndicator } from '@cloudscape-design/components';
import { useUIStore } from '@/stores';
import { formatNumber, formatCompactNumber } from '@/utils';
import { getChartTheme, getChartPalette } from '../charts/chartTheme';
import type {
  StreamBackpressureIndicatorProps,
  BackpressureLevel,
  BackpressureDataPoint,
} from './types';

// 背压级别配置
const BACKPRESSURE_CONFIG: Record<
  BackpressureLevel,
  { label: string; color: string; status: 'success' | 'warning' | 'error' }
> = {
  none: { label: '无背压', color: '#037f0c', status: 'success' },
  low: { label: '低背压', color: '#2ea597', status: 'success' },
  medium: { label: '中等背压', color: '#f59e0b', status: 'warning' },
  high: { label: '较高背压', color: '#f97316', status: 'warning' },
  critical: { label: '严重背压', color: '#d91515', status: 'error' },
};

/**
 * 背压仪表盘组件
 */
interface BackpressureGaugeProps {
  level: BackpressureLevel;
  bufferUsage: number;
  theme: 'light' | 'dark';
}

function BackpressureGauge({ level, bufferUsage, theme }: BackpressureGaugeProps) {
  const gaugeRef = useRef<HTMLDivElement>(null);
  const gaugeInstance = useRef<echarts.ECharts | null>(null);

  useEffect(() => {
    if (!gaugeRef.current) return;

    const chartTheme = getChartTheme(theme);
    gaugeInstance.current = echarts.init(gaugeRef.current, chartTheme);

    const handleResize = () => {
      gaugeInstance.current?.resize();
    };

    const resizeObserver = new ResizeObserver(handleResize);
    resizeObserver.observe(gaugeRef.current);

    return () => {
      resizeObserver.disconnect();
      gaugeInstance.current?.dispose();
    };
  }, [theme]);

  useEffect(() => {
    if (!gaugeInstance.current) return;

    const config = BACKPRESSURE_CONFIG[level];
    const value = bufferUsage * 100;

    const option: echarts.EChartsOption = {
      series: [
        {
          type: 'gauge',
          startAngle: 200,
          endAngle: -20,
          min: 0,
          max: 100,
          splitNumber: 5,
          itemStyle: {
            color: config.color,
          },
          progress: {
            show: true,
            width: 20,
          },
          pointer: {
            show: false,
          },
          axisLine: {
            lineStyle: {
              width: 20,
              color: [[1, theme === 'dark' ? '#354150' : '#e9ebed']],
            },
          },
          axisTick: {
            show: false,
          },
          splitLine: {
            show: false,
          },
          axisLabel: {
            show: true,
            distance: -30,
            color: theme === 'dark' ? '#8d99a8' : '#5f6b7a',
            fontSize: 10,
            formatter: (val: number) => {
              if (val === 0 || val === 50 || val === 100) {
                return `${val}%`;
              }
              return '';
            },
          },
          anchor: {
            show: false,
          },
          title: {
            show: true,
            offsetCenter: [0, '35%'],
            fontSize: 12,
            color: theme === 'dark' ? '#8d99a8' : '#5f6b7a',
          },
          detail: {
            valueAnimation: true,
            fontSize: 24,
            fontWeight: 'bold',
            offsetCenter: [0, '0%'],
            formatter: (val: number) => `${formatNumber(val, { maximumFractionDigits: 0 })}%`,
            color: config.color,
          },
          data: [
            {
              value,
              name: '缓冲区使用率',
            },
          ],
        },
      ],
    };

    gaugeInstance.current.setOption(option);
  }, [level, bufferUsage, theme]);

  return <div ref={gaugeRef} style={{ width: '200px', height: '160px' }} />;
}

/**
 * 流背压指示器
 */
export function StreamBackpressureIndicator({
  data,
  currentLevel,
  bufferUsage,
  theme: themeProp,
  showHistory = true,
  height = 200,
}: StreamBackpressureIndicatorProps) {
  const chartRef = useRef<HTMLDivElement>(null);
  const chartInstance = useRef<echarts.ECharts | null>(null);
  const { resolvedTheme } = useUIStore();
  const theme = themeProp || resolvedTheme;

  const config = BACKPRESSURE_CONFIG[currentLevel];

  // 计算统计数据
  const stats = useMemo(() => {
    if (data.length === 0) {
      return { avgUsage: 0, maxUsage: 0, totalBlockedTime: 0, pendingRecords: 0 };
    }

    const usages = data.map((d) => d.bufferUsagePercent);
    const avgUsage = usages.reduce((a, b) => a + b, 0) / usages.length;
    const maxUsage = Math.max(...usages);
    const totalBlockedTime = data.reduce((sum, d) => sum + d.blockedTime, 0);
    const pendingRecords = data[data.length - 1]?.pendingRecords || 0;

    return { avgUsage, maxUsage, totalBlockedTime, pendingRecords };
  }, [data]);

  // 初始化历史图表
  useEffect(() => {
    if (!showHistory || !chartRef.current) return;

    const chartTheme = getChartTheme(theme);
    chartInstance.current = echarts.init(chartRef.current, chartTheme);

    const handleResize = () => {
      chartInstance.current?.resize();
    };

    const resizeObserver = new ResizeObserver(handleResize);
    resizeObserver.observe(chartRef.current);

    return () => {
      resizeObserver.disconnect();
      chartInstance.current?.dispose();
    };
  }, [theme, showHistory]);

  // 更新历史图表
  useEffect(() => {
    if (!showHistory || !chartInstance.current || data.length === 0) return;

    const palette = getChartPalette(theme);
    const xData = data.map((d) => {
      const date = new Date(d.timestamp);
      return date.toLocaleTimeString('zh-CN', { hour: '2-digit', minute: '2-digit', second: '2-digit' });
    });

    // 根据背压级别映射数值用于区域着色
    const levelToValue = (level: BackpressureLevel): number => {
      switch (level) {
        case 'none':
          return 0;
        case 'low':
          return 25;
        case 'medium':
          return 50;
        case 'high':
          return 75;
        case 'critical':
          return 100;
        default:
          return 0;
      }
    };

    const option: echarts.EChartsOption = {
      title: {
        text: '背压历史',
        left: 'left',
        textStyle: {
          fontSize: 12,
          fontWeight: 600,
        },
      },
      tooltip: {
        trigger: 'axis',
        formatter: (params: any) => {
          const time = params[0].axisValue;
          const dataIndex = params[0].dataIndex;
          const point = data[dataIndex];
          const levelConfig = BACKPRESSURE_CONFIG[point.level];

          return `
            <div style="font-weight: 600; margin-bottom: 4px;">${time}</div>
            <div>背压级别: <span style="color: ${levelConfig.color}; font-weight: 600;">${levelConfig.label}</span></div>
            <div>缓冲区使用: <strong>${formatNumber(point.bufferUsagePercent, { maximumFractionDigits: 1 })}%</strong></div>
            <div>待处理记录: <strong>${formatCompactNumber(point.pendingRecords)}</strong></div>
            <div>阻塞时间: <strong>${formatNumber(point.blockedTime, { maximumFractionDigits: 0 })}ms</strong></div>
          `;
        },
      },
      grid: {
        left: '10%',
        right: '5%',
        top: '20%',
        bottom: '15%',
      },
      xAxis: {
        type: 'category',
        data: xData,
        axisLabel: {
          fontSize: 10,
          interval: Math.floor(data.length / 4),
        },
      },
      yAxis: {
        type: 'value',
        name: '缓冲区 %',
        min: 0,
        max: 100,
        axisLabel: {
          formatter: '{value}%',
        },
        splitLine: {
          lineStyle: {
            color: theme === 'dark' ? '#232f3e' : '#f4f4f4',
          },
        },
      },
      visualMap: {
        show: false,
        pieces: [
          { gte: 0, lt: 30, color: '#037f0c' },
          { gte: 30, lt: 60, color: '#f59e0b' },
          { gte: 60, lt: 80, color: '#f97316' },
          { gte: 80, lte: 100, color: '#d91515' },
        ],
        outOfRange: {
          color: '#999',
        },
      },
      series: [
        {
          type: 'line',
          data: data.map((d) => d.bufferUsagePercent),
          smooth: true,
          showSymbol: false,
          lineStyle: { width: 2 },
          areaStyle: {
            opacity: 0.3,
          },
          markLine: {
            silent: true,
            symbol: 'none',
            lineStyle: { type: 'dashed', width: 1 },
            data: [
              { yAxis: 30, label: { formatter: '低', position: 'end' }, lineStyle: { color: '#2ea597' } },
              { yAxis: 60, label: { formatter: '中', position: 'end' }, lineStyle: { color: '#f59e0b' } },
              { yAxis: 80, label: { formatter: '高', position: 'end' }, lineStyle: { color: '#f97316' } },
            ],
          },
        },
      ],
      animation: false,
    };

    chartInstance.current.setOption(option, { replaceMerge: ['series'] });
  }, [data, theme, showHistory]);

  return (
    <Box>
      <SpaceBetween size="m">
        {/* 头部状态 */}
        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
            flexWrap: 'wrap',
            gap: '16px',
          }}
        >
          {/* 仪表盘 */}
          <div style={{ display: 'flex', alignItems: 'center', gap: '24px' }}>
            <BackpressureGauge level={currentLevel} bufferUsage={bufferUsage} theme={theme} />

            <div>
              <SpaceBetween size="xs">
                <StatusIndicator type={config.status}>
                  <Box fontSize="heading-m" fontWeight="bold" color={undefined}>
                    {config.label}
                  </Box>
                </StatusIndicator>

                <Box fontSize="body-s" color="text-body-secondary">
                  待处理记录: {formatCompactNumber(stats.pendingRecords)}
                </Box>
              </SpaceBetween>
            </div>
          </div>

          {/* 统计信息 */}
          <div style={{ display: 'flex', gap: '32px' }}>
            <Box>
              <Box fontSize="body-s" color="text-status-inactive">
                平均使用率
              </Box>
              <Box fontSize="heading-s" fontWeight="bold">
                {formatNumber(stats.avgUsage, { maximumFractionDigits: 1 })}%
              </Box>
            </Box>
            <Box>
              <Box fontSize="body-s" color="text-status-inactive">
                峰值使用率
              </Box>
              <Box fontSize="heading-s" fontWeight="bold">
                {formatNumber(stats.maxUsage, { maximumFractionDigits: 1 })}%
              </Box>
            </Box>
            <Box>
              <Box fontSize="body-s" color="text-status-inactive">
                累计阻塞时间
              </Box>
              <Box fontSize="heading-s" fontWeight="bold">
                {formatNumber(stats.totalBlockedTime, { maximumFractionDigits: 0 })}ms
              </Box>
            </Box>
          </div>
        </div>

        {/* 缓冲区使用进度条 */}
        <Box>
          <Box fontSize="body-s" color="text-status-inactive" padding={{ bottom: 'xs' }}>
            缓冲区使用详情
          </Box>
          <ProgressBar
            value={bufferUsage * 100}
            status={
              bufferUsage > 0.8
                ? 'error'
                : bufferUsage > 0.6
                ? 'in-progress'
                : 'success'
            }
            additionalInfo={`${formatNumber(bufferUsage * 100, { maximumFractionDigits: 1 })}% 已使用`}
          />
        </Box>

        {/* 历史图表 */}
        {showHistory && (
          <div
            ref={chartRef}
            style={{
              width: '100%',
              height: typeof height === 'number' ? `${height}px` : height,
            }}
          />
        )}
      </SpaceBetween>
    </Box>
  );
}

export default StreamBackpressureIndicator;
