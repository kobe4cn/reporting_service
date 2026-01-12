/**
 * 流吞吐量图表组件
 * 实时展示消息吞吐量和字节吞吐量
 */

import React, { useEffect, useRef, useMemo } from 'react';
import * as echarts from 'echarts';
import { Box, SpaceBetween } from '@cloudscape-design/components';
import { useUIStore } from '@/stores';
import { formatCompactNumber, formatFileSize } from '@/utils';
import { getChartTheme, getChartPalette } from '../charts/chartTheme';
import type { StreamThroughputChartProps, ThroughputDataPoint } from './types';

/**
 * 流吞吐量图表
 */
export function StreamThroughputChart({
  data,
  height = 300,
  showBytes = true,
  theme: themeProp,
  loading = false,
}: StreamThroughputChartProps) {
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

    // ResizeObserver 监听容器大小变化
    const resizeObserver = new ResizeObserver(handleResize);
    resizeObserver.observe(chartRef.current);

    return () => {
      resizeObserver.disconnect();
      chartInstance.current?.dispose();
    };
  }, [theme]);

  // 计算统计数据
  const stats = useMemo(() => {
    if (data.length === 0) {
      return { avgThroughput: 0, maxThroughput: 0, totalRecords: 0 };
    }

    const throughputs = data.map((d) => d.messagesPerSecond);
    const avgThroughput = throughputs.reduce((a, b) => a + b, 0) / throughputs.length;
    const maxThroughput = Math.max(...throughputs);
    const totalRecords = data.reduce((sum, d) => sum + d.recordsProcessed, 0);

    return { avgThroughput, maxThroughput, totalRecords };
  }, [data]);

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

    const messagesData = data.map((d) => d.messagesPerSecond);
    const bytesData = data.map((d) => d.bytesPerSecond);

    const series: echarts.SeriesOption[] = [
      {
        name: '消息吞吐量',
        type: 'line',
        data: messagesData,
        smooth: true,
        showSymbol: false,
        lineStyle: { color: palette[0], width: 2 },
        itemStyle: { color: palette[0] },
        areaStyle: {
          color: new echarts.graphic.LinearGradient(0, 0, 0, 1, [
            { offset: 0, color: palette[0] + '60' },
            { offset: 1, color: palette[0] + '10' },
          ]),
        },
        yAxisIndex: 0,
      },
    ];

    // 双 Y 轴配置
    const yAxis: echarts.YAXisComponentOption[] = [
      {
        type: 'value',
        name: '消息/秒',
        position: 'left',
        axisLabel: {
          formatter: (value: number) => formatCompactNumber(value),
        },
        splitLine: {
          lineStyle: {
            color: theme === 'dark' ? '#232f3e' : '#f4f4f4',
          },
        },
      },
    ];

    if (showBytes) {
      series.push({
        name: '字节吞吐量',
        type: 'line',
        data: bytesData,
        smooth: true,
        showSymbol: false,
        lineStyle: { color: palette[1], width: 2 },
        itemStyle: { color: palette[1] },
        yAxisIndex: 1,
      });

      yAxis.push({
        type: 'value',
        name: '字节/秒',
        position: 'right',
        axisLabel: {
          formatter: (value: number) => formatFileSize(value),
        },
        splitLine: { show: false },
      });
    }

    const option: echarts.EChartsOption = {
      title: {
        text: '实时吞吐量',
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
            const value =
              param.seriesName === '消息吞吐量'
                ? `${formatCompactNumber(param.value)}/s`
                : `${formatFileSize(param.value)}/s`;
            html += `<div style="display: flex; align-items: center; gap: 6px;">
              <span style="display: inline-block; width: 10px; height: 10px; border-radius: 50%; background: ${param.color};"></span>
              <span>${param.seriesName}: <strong>${value}</strong></span>
            </div>`;
          });

          return html;
        },
      },
      legend: {
        show: showBytes,
        top: 0,
        right: 0,
        data: ['消息吞吐量', '字节吞吐量'],
      },
      grid: {
        left: '10%',
        right: showBytes ? '10%' : '5%',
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
      yAxis,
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

    chartInstance.current.setOption(option, { replaceMerge: ['series', 'yAxis'] });
  }, [data, showBytes, theme, loading]);

  return (
    <Box>
      {/* 统计摘要 */}
      <Box padding={{ bottom: 's' }}>
        <SpaceBetween direction="horizontal" size="l">
          <Box>
            <Box fontSize="body-s" color="text-status-inactive">
              平均吞吐量
            </Box>
            <Box fontSize="heading-m" fontWeight="bold">
              {formatCompactNumber(stats.avgThroughput)}/s
            </Box>
          </Box>
          <Box>
            <Box fontSize="body-s" color="text-status-inactive">
              峰值吞吐量
            </Box>
            <Box fontSize="heading-m" fontWeight="bold">
              {formatCompactNumber(stats.maxThroughput)}/s
            </Box>
          </Box>
          <Box>
            <Box fontSize="body-s" color="text-status-inactive">
              总处理记录
            </Box>
            <Box fontSize="heading-m" fontWeight="bold">
              {formatCompactNumber(stats.totalRecords)}
            </Box>
          </Box>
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

export default StreamThroughputChart;
