/**
 * 迷你折线图组件
 * 用于 KPI 卡片中展示趋势
 */

import React, { useMemo } from 'react';
import { BaseChart } from '../BaseChart';
import { useUIStore } from '@/stores';
import { getChartPalette } from '../chartTheme';
import type { EChartsOption } from 'echarts';

export interface SparklineChartProps {
  data: number[];
  labels?: string[];
  width?: number | string;
  height?: number;
  color?: string;
  type?: 'line' | 'bar' | 'area';
  showTooltip?: boolean;
}

/**
 * 迷你折线图组件
 */
export const SparklineChart: React.FC<SparklineChartProps> = ({
  data,
  labels,
  width = '100%',
  height = 40,
  color,
  type = 'line',
  showTooltip = true,
}) => {
  const { resolvedTheme } = useUIStore();
  const palette = getChartPalette(resolvedTheme);
  const chartColor = color ?? palette[0];

  const option: EChartsOption = useMemo(() => {
    const baseOption: EChartsOption = {
      grid: {
        left: 0,
        right: 0,
        top: 2,
        bottom: 2,
      },
      xAxis: {
        type: 'category',
        show: false,
        data: labels ?? data.map((_, i) => i.toString()),
        boundaryGap: type === 'bar',
      },
      yAxis: {
        type: 'value',
        show: false,
        min: (value) => value.min - (value.max - value.min) * 0.1,
        max: (value) => value.max + (value.max - value.min) * 0.1,
      },
      tooltip: showTooltip
        ? {
            trigger: 'axis',
            formatter: (params: unknown) => {
              const p = params as Array<{ name: string; value: number }>;
              if (p && p[0]) {
                return `${p[0].name}: ${p[0].value}`;
              }
              return '';
            },
            backgroundColor: resolvedTheme === 'dark' ? '#192534' : '#ffffff',
            borderColor: resolvedTheme === 'dark' ? '#354150' : '#e9ebed',
            textStyle: {
              color: resolvedTheme === 'dark' ? '#d1d5db' : '#000716',
              fontSize: 11,
            },
          }
        : undefined,
    };

    if (type === 'line') {
      return {
        ...baseOption,
        series: [
          {
            type: 'line',
            data,
            smooth: true,
            symbol: 'none',
            lineStyle: {
              color: chartColor,
              width: 2,
            },
          },
        ],
      };
    }

    if (type === 'area') {
      return {
        ...baseOption,
        series: [
          {
            type: 'line',
            data,
            smooth: true,
            symbol: 'none',
            lineStyle: {
              color: chartColor,
              width: 2,
            },
            areaStyle: {
              color: {
                type: 'linear',
                x: 0,
                y: 0,
                x2: 0,
                y2: 1,
                colorStops: [
                  { offset: 0, color: chartColor },
                  { offset: 1, color: `${chartColor}10` },
                ],
              },
            },
          },
        ],
      };
    }

    // bar
    return {
      ...baseOption,
      series: [
        {
          type: 'bar',
          data: data.map((value) => ({
            value,
            itemStyle: {
              color: chartColor,
            },
          })),
          barWidth: '60%',
        },
      ],
    };
  }, [data, labels, type, chartColor, showTooltip, resolvedTheme]);

  if (data.length === 0) {
    return null;
  }

  return (
    <div style={{ width, height }}>
      <BaseChart
        option={option}
        style={{ width: '100%', height: '100%' }}
        autoResize
      />
    </div>
  );
};

export default SparklineChart;
