/**
 * 平行坐标图组件
 * 用于展示多维数据的分布和关系
 */

import React, { useMemo } from 'react';
import type { EChartsOption } from 'echarts';
import { BaseChart } from '../BaseChart';

export interface ParallelAxis {
  name: string;
  type?: 'value' | 'category';
  min?: number;
  max?: number;
  data?: string[];  // category 类型时使用
}

export interface ParallelDataItem {
  name?: string;
  values: (number | string)[];
  lineStyle?: {
    color?: string;
    opacity?: number;
    width?: number;
  };
}

export interface ParallelChartProps {
  axes: ParallelAxis[];
  data: ParallelDataItem[];
  title?: string;
  height?: number | string;
  loading?: boolean;
  smooth?: boolean;
  lineOpacity?: number;
  colorBy?: 'series' | 'data';
  colors?: string[];
  showAxisLabel?: boolean;
  onLineClick?: (item: ParallelDataItem, index: number) => void;
}

export function ParallelChart({
  axes,
  data,
  title,
  height = 400,
  loading = false,
  smooth = false,
  lineOpacity = 0.5,
  colorBy = 'data',
  colors = ['#5470c6', '#91cc75', '#fac858', '#ee6666', '#73c0de', '#3ba272', '#fc8452', '#9a60b4'],
  showAxisLabel = true,
  onLineClick,
}: ParallelChartProps) {
  const option: EChartsOption = useMemo(() => {
    const parallelAxis = axes.map((axis, index) => ({
      dim: index,
      name: axis.name,
      type: axis.type || 'value',
      min: axis.min,
      max: axis.max,
      data: axis.data,
      axisLabel: {
        show: showAxisLabel,
      },
    }));

    const seriesData = data.map((item, index) => ({
      name: item.name,
      value: item.values,
      lineStyle: {
        color: item.lineStyle?.color || colors[index % colors.length],
        opacity: item.lineStyle?.opacity || lineOpacity,
        width: item.lineStyle?.width || 1,
      },
    }));

    return {
      title: title ? {
        text: title,
        left: 'center',
        textStyle: { fontSize: 14, fontWeight: 500 },
      } : undefined,
      tooltip: {
        trigger: 'item',
        formatter: (params: any) => {
          const item = data[params.dataIndex];
          let content = `<div style="padding: 8px;">`;
          if (item.name) {
            content += `<div style="font-weight: 600; margin-bottom: 8px;">${item.name}</div>`;
          }
          axes.forEach((axis, i) => {
            content += `<div>${axis.name}: ${item.values[i]}</div>`;
          });
          content += '</div>';
          return content;
        },
      },
      parallelAxis,
      parallel: {
        left: '10%',
        right: '10%',
        bottom: '10%',
        top: title ? '15%' : '10%',
        parallelAxisDefault: {
          type: 'value',
          nameLocation: 'end',
          nameGap: 20,
          nameTextStyle: {
            fontSize: 12,
          },
        },
      },
      series: [
        {
          type: 'parallel',
          smooth,
          lineStyle: {
            opacity: lineOpacity,
          },
          emphasis: {
            lineStyle: {
              opacity: 1,
              width: 3,
            },
          },
          data: seriesData,
        },
      ],
    };
  }, [axes, data, title, smooth, lineOpacity, colors, showAxisLabel]);

  const handleEvents = useMemo(() => {
    if (!onLineClick) return undefined;
    return {
      click: (params: any) => {
        if (params.dataIndex !== undefined) {
          onLineClick(data[params.dataIndex], params.dataIndex);
        }
      },
    };
  }, [onLineClick, data]);

  return (
    <BaseChart option={option} height={height} loading={loading} onEvents={handleEvents} />
  );
}
