/**
 * 双轴图组件
 * 用于在同一图表中展示不同量级的数据
 */

import React, { useMemo } from 'react';
import type { EChartsOption } from 'echarts';
import { BaseChart } from '../BaseChart';

export interface DualAxisSeries {
  name: string;
  data: number[];
  type: 'bar' | 'line';
  yAxisIndex: 0 | 1;
  color?: string;
  smooth?: boolean;
  showSymbol?: boolean;
  areaStyle?: boolean;
  stack?: string;
}

export interface DualAxisChartProps {
  categories: string[];
  series: DualAxisSeries[];
  title?: string;
  height?: number | string;
  loading?: boolean;
  leftAxisName?: string;
  rightAxisName?: string;
  showLegend?: boolean;
  legendPosition?: 'top' | 'bottom';
  onSeriesClick?: (seriesName: string, dataIndex: number, value: number) => void;
}

export function DualAxisChart({
  categories,
  series,
  title,
  height = 400,
  loading = false,
  leftAxisName,
  rightAxisName,
  showLegend = true,
  legendPosition = 'top',
  onSeriesClick,
}: DualAxisChartProps) {
  const option: EChartsOption = useMemo(() => {
    return {
      title: title ? {
        text: title,
        left: 'center',
        textStyle: {
          fontSize: 14,
          fontWeight: 500,
        },
      } : undefined,
      tooltip: {
        trigger: 'axis',
        axisPointer: {
          type: 'cross',
          crossStyle: {
            color: '#999',
          },
        },
        formatter: (params: any) => {
          if (!Array.isArray(params) || params.length === 0) return '';

          let content = `<div style="padding: 8px;">`;
          content += `<div style="font-weight: 600; margin-bottom: 8px;">${params[0].axisValue}</div>`;

          params.forEach((param: any) => {
            const marker = `<span style="display:inline-block;width:10px;height:10px;border-radius:50%;background:${param.color};margin-right:8px;"></span>`;
            content += `<div>${marker}${param.seriesName}: ${param.value?.toLocaleString() || '-'}</div>`;
          });

          content += '</div>';
          return content;
        },
      },
      legend: showLegend ? {
        data: series.map(s => s.name),
        top: legendPosition === 'top' ? 'top' : 'bottom',
        bottom: legendPosition === 'bottom' ? 0 : undefined,
      } : undefined,
      grid: {
        left: '3%',
        right: '4%',
        bottom: legendPosition === 'bottom' ? '15%' : '10%',
        top: title ? '15%' : '10%',
        containLabel: true,
      },
      xAxis: {
        type: 'category',
        data: categories,
        axisPointer: {
          type: 'shadow',
        },
        axisLabel: {
          rotate: categories.length > 10 ? 30 : 0,
        },
      },
      yAxis: [
        {
          type: 'value',
          name: leftAxisName,
          position: 'left',
          axisLine: {
            show: true,
            lineStyle: {
              color: '#5470c6',
            },
          },
          splitLine: {
            lineStyle: {
              type: 'dashed',
            },
          },
        },
        {
          type: 'value',
          name: rightAxisName,
          position: 'right',
          axisLine: {
            show: true,
            lineStyle: {
              color: '#91cc75',
            },
          },
          splitLine: {
            show: false,
          },
        },
      ],
      series: series.map(s => ({
        name: s.name,
        type: s.type,
        yAxisIndex: s.yAxisIndex,
        data: s.data,
        smooth: s.smooth,
        showSymbol: s.showSymbol ?? (s.type === 'line'),
        stack: s.stack,
        itemStyle: s.color ? {
          color: s.color,
        } : undefined,
        lineStyle: s.color ? {
          color: s.color,
        } : undefined,
        areaStyle: s.areaStyle ? {
          opacity: 0.3,
        } : undefined,
        ...(s.type === 'bar' ? {
          barMaxWidth: 40,
        } : {}),
      })),
    };
  }, [categories, series, title, leftAxisName, rightAxisName, showLegend, legendPosition]);

  const handleEvents = useMemo(() => {
    if (!onSeriesClick) return undefined;
    return {
      click: (params: any) => {
        onSeriesClick(params.seriesName, params.dataIndex, params.value);
      },
    };
  }, [onSeriesClick]);

  return (
    <BaseChart
      option={option}
      height={height}
      loading={loading}
      onEvents={handleEvents}
    />
  );
}
