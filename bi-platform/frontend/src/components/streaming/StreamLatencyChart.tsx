/**
 * 流延迟图表组件
 * 实时展示处理延迟的各个百分位数据
 */

import React, { useEffect, useRef, useMemo } from 'react';
import * as echarts from 'echarts';
import { Box, SpaceBetween, Badge } from '@cloudscape-design/components';
import { useUIStore } from '@/stores';
import { formatNumber } from '@/utils';
import { getChartTheme, getChartPalette } from '../charts/chartTheme';
import type { StreamLatencyChartProps, LatencyDataPoint } from './types';

// 百分位配置
const PERCENTILE_CONFIG = {
  p50: { label: 'P50', description: '50% 请求延迟' },
  p90: { label: 'P90', description: '90% 请求延迟' },
  p99: { label: 'P99', description: '99% 请求延迟' },
  avg: { label: '平均', description: '平均延迟' },
  max: { label: '最大', description: '最大延迟' },
};

/**
 * 流延迟图表
 */
export function StreamLatencyChart({
  data,
  height = 300,
  percentiles = ['p50', 'p90', 'p99'],
  theme: themeProp,
  loading = false,
}: StreamLatencyChartProps) {
  const chartRef = useRef<HTMLDivElement>(null);
  const chartInstance = useRef<echarts.ECharts | null>(null);
  const { resolvedTheme } = useUIStore();
  const theme = themeProp || resolvedTheme;

  // 初始化图表
  useEffect(() => {
    if (!chartRef.current) return;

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
  }, [theme]);

  // 计算当前延迟统计
  const currentStats = useMemo(() => {
    if (data.length === 0) {
      return { p50: 0, p90: 0, p99: 0, avg: 0, max: 0 };
    }

    const latest = data[data.length - 1];
    return {
      p50: latest.p50,
      p90: latest.p90,
      p99: latest.p99,
      avg: latest.avg,
      max: latest.max,
    };
  }, [data]);

  // 获取延迟状态颜色
  const getLatencyStatus = (value: number): 'success' | 'warning' | 'error' => {
    if (value < 100) return 'success';
    if (value < 500) return 'warning';
    return 'error';
  };

  // 更新图表配置
  useEffect(() => {
    if (!chartInstance.current) return;

    if (loading) {
      chartInstance.current.showLoading('default', {
        text: '加载中...',
        color: theme === 'dark' ? '#539fe5' : '#0972d3',
        textColor: theme === 'dark' ? '#d1d5db' : '#000716',
        maskColor: theme === 'dark' ? 'rgba(15, 27, 42, 0.8)' : 'rgba(255, 255, 255, 0.8)',
      });
      return;
    }

    chartInstance.current.hideLoading();

    if (data.length === 0) {
      chartInstance.current.setOption({
        title: {
          text: '暂无数据',
          left: 'center',
          top: 'center',
          textStyle: {
            fontSize: 14,
            color: theme === 'dark' ? '#8d99a8' : '#5f6b7a',
          },
        },
        xAxis: { show: false },
        yAxis: { show: false },
        series: [],
      });
      return;
    }

    const palette = getChartPalette(theme);
    const xData = data.map((d) => {
      const date = new Date(d.timestamp);
      return date.toLocaleTimeString('zh-CN', { hour: '2-digit', minute: '2-digit', second: '2-digit' });
    });

    // 根据选择的百分位生成数据系列
    const series: echarts.SeriesOption[] = percentiles.map((percentile, index) => ({
      name: PERCENTILE_CONFIG[percentile].label,
      type: 'line',
      data: data.map((d) => d[percentile]),
      smooth: true,
      showSymbol: false,
      lineStyle: { color: palette[index], width: 2 },
      itemStyle: { color: palette[index] },
      emphasis: {
        focus: 'series',
      },
    }));

    // 添加阈值标记线
    const markLine = {
      silent: true,
      symbol: 'none',
      lineStyle: {
        type: 'dashed' as const,
        width: 1,
      },
      data: [
        {
          yAxis: 100,
          label: {
            formatter: '良好 (100ms)',
            position: 'end' as const,
          },
          lineStyle: {
            color: '#037f0c',
          },
        },
        {
          yAxis: 500,
          label: {
            formatter: '警告 (500ms)',
            position: 'end' as const,
          },
          lineStyle: {
            color: '#f59e0b',
          },
        },
        {
          yAxis: 1000,
          label: {
            formatter: '严重 (1000ms)',
            position: 'end' as const,
          },
          lineStyle: {
            color: '#d91515',
          },
        },
      ],
    };

    // 为最后一个系列添加标记线
    if (series.length > 0) {
      (series[series.length - 1] as any).markLine = markLine;
    }

    const option: echarts.EChartsOption = {
      title: {
        text: '处理延迟',
        left: 'left',
        textStyle: {
          fontSize: 14,
          fontWeight: 600,
        },
      },
      tooltip: {
        trigger: 'axis',
        axisPointer: {
          type: 'cross',
          animation: false,
        },
        formatter: (params: any) => {
          const time = params[0].axisValue;
          let html = `<div style="font-weight: 600; margin-bottom: 4px;">${time}</div>`;

          params.forEach((param: any) => {
            const value = formatNumber(param.value, { maximumFractionDigits: 1 });
            html += `<div style="display: flex; align-items: center; gap: 6px;">
              <span style="display: inline-block; width: 10px; height: 10px; border-radius: 50%; background: ${param.color};"></span>
              <span>${param.seriesName}: <strong>${value}ms</strong></span>
            </div>`;
          });

          return html;
        },
      },
      legend: {
        top: 0,
        right: 0,
        data: percentiles.map((p) => PERCENTILE_CONFIG[p].label),
      },
      grid: {
        left: '8%',
        right: '5%',
        top: '15%',
        bottom: '15%',
      },
      xAxis: {
        type: 'category',
        data: xData,
        boundaryGap: false,
        axisLabel: {
          rotate: 0,
          fontSize: 10,
          interval: Math.floor(data.length / 6),
        },
      },
      yAxis: {
        type: 'value',
        name: '延迟 (ms)',
        min: 0,
        axisLabel: {
          formatter: (value: number) => `${formatNumber(value, { maximumFractionDigits: 0 })}`,
        },
        splitLine: {
          lineStyle: {
            color: theme === 'dark' ? '#232f3e' : '#f4f4f4',
          },
        },
      },
      series,
      animation: false,
      dataZoom: [
        {
          type: 'inside',
          start: 0,
          end: 100,
          zoomLock: false,
        },
      ],
    };

    chartInstance.current.setOption(option, { replaceMerge: ['series'] });
  }, [data, percentiles, theme, loading]);

  // 获取 Badge 颜色
  const getBadgeColor = (status: 'success' | 'warning' | 'error'): 'green' | 'blue' | 'red' => {
    switch (status) {
      case 'success':
        return 'green';
      case 'warning':
        return 'blue';
      case 'error':
        return 'red';
      default:
        return 'blue';
    }
  };

  return (
    <Box>
      {/* 当前延迟统计 */}
      <Box padding={{ bottom: 's' }}>
        <SpaceBetween direction="horizontal" size="l">
          {percentiles.map((percentile) => {
            const value = currentStats[percentile];
            const status = getLatencyStatus(value);
            const config = PERCENTILE_CONFIG[percentile];

            return (
              <Box key={percentile}>
                <Box fontSize="body-s" color="text-status-inactive">
                  {config.label}
                </Box>
                <SpaceBetween direction="horizontal" size="xs">
                  <Box fontSize="heading-m" fontWeight="bold">
                    {formatNumber(value, { maximumFractionDigits: 1 })}ms
                  </Box>
                  <Badge color={getBadgeColor(status)}>
                    {status === 'success' ? '良好' : status === 'warning' ? '一般' : '慢'}
                  </Badge>
                </SpaceBetween>
              </Box>
            );
          })}
        </SpaceBetween>
      </Box>

      {/* 图表 */}
      <div
        ref={chartRef}
        style={{
          width: '100%',
          height: typeof height === 'number' ? `${height}px` : height,
        }}
      />
    </Box>
  );
}

export default StreamLatencyChart;
