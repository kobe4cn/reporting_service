/**
 * 箱线图组件
 * 用于展示数据分布的统计特征
 */

import React, { useMemo } from 'react';
import type { EChartsOption } from 'echarts';
import { BaseChart } from '../BaseChart';

export interface BoxPlotDataItem {
  name: string;
  // [min, Q1, median, Q3, max] 或原始数据数组
  data: number[] | [number, number, number, number, number];
}

export interface BoxPlotChartProps {
  data: BoxPlotDataItem[];
  title?: string;
  height?: number | string;
  loading?: boolean;
  horizontal?: boolean;
  showOutliers?: boolean;
  boxWidth?: string;
  color?: string;
  onBoxClick?: (item: BoxPlotDataItem) => void;
}

// 计算箱线图统计值
function calculateBoxPlotData(values: number[]): [number, number, number, number, number] {
  const sorted = [...values].sort((a, b) => a - b);
  const n = sorted.length;

  const min = sorted[0];
  const max = sorted[n - 1];
  const median = n % 2 === 0
    ? (sorted[n / 2 - 1] + sorted[n / 2]) / 2
    : sorted[Math.floor(n / 2)];

  const q1Index = Math.floor(n * 0.25);
  const q3Index = Math.floor(n * 0.75);
  const q1 = sorted[q1Index];
  const q3 = sorted[q3Index];

  return [min, q1, median, q3, max];
}

export function BoxPlotChart({
  data,
  title,
  height = 400,
  loading = false,
  horizontal = false,
  showOutliers = true,
  boxWidth = '50%',
  color = '#5470c6',
  onBoxClick,
}: BoxPlotChartProps) {
  // 处理数据
  const processedData = useMemo(() => {
    const categories: string[] = [];
    const boxData: Array<[number, number, number, number, number]> = [];
    const outliers: Array<[number, number]> = [];

    data.forEach((item, index) => {
      categories.push(item.name);

      let stats: [number, number, number, number, number];
      if (item.data.length === 5) {
        stats = item.data as [number, number, number, number, number];
      } else {
        stats = calculateBoxPlotData(item.data as number[]);

        // 计算异常值
        if (showOutliers && item.data.length > 5) {
          const iqr = stats[3] - stats[1];
          const lowerBound = stats[1] - 1.5 * iqr;
          const upperBound = stats[3] + 1.5 * iqr;

          (item.data as number[]).forEach(val => {
            if (val < lowerBound || val > upperBound) {
              outliers.push([index, val]);
            }
          });
        }
      }

      boxData.push(stats);
    });

    return { categories, boxData, outliers };
  }, [data, showOutliers]);

  const option: EChartsOption = useMemo(() => {
    const categoryAxis = {
      type: 'category' as const,
      data: processedData.categories,
      axisLine: {
        lineStyle: {
          color: '#ccc',
        },
      },
    };

    const valueAxis = {
      type: 'value' as const,
      splitLine: {
        lineStyle: {
          type: 'dashed' as const,
        },
      },
    };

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
        trigger: 'item',
        formatter: (params: any) => {
          if (params.seriesType === 'boxplot') {
            const { name, data: d } = params;
            return `
              <div style="padding: 8px;">
                <div style="font-weight: 600; margin-bottom: 8px;">${name}</div>
                <div>最大值: ${d[5]?.toLocaleString()}</div>
                <div>Q3: ${d[4]?.toLocaleString()}</div>
                <div>中位数: ${d[3]?.toLocaleString()}</div>
                <div>Q1: ${d[2]?.toLocaleString()}</div>
                <div>最小值: ${d[1]?.toLocaleString()}</div>
              </div>
            `;
          }
          return `异常值: ${params.data[1]?.toLocaleString()}`;
        },
      },
      grid: {
        left: '10%',
        right: '10%',
        bottom: '15%',
        containLabel: true,
      },
      xAxis: horizontal ? valueAxis : categoryAxis,
      yAxis: horizontal ? categoryAxis : valueAxis,
      series: [
        {
          name: 'boxplot',
          type: 'boxplot',
          data: processedData.boxData,
          itemStyle: {
            color,
            borderColor: color,
          },
          boxWidth: [boxWidth, boxWidth],
        },
        ...(showOutliers && processedData.outliers.length > 0 ? [{
          name: 'outliers',
          type: 'scatter' as const,
          data: processedData.outliers,
          itemStyle: {
            color: '#ff4d4f',
          },
          symbolSize: 6,
        }] : []),
      ],
    };
  }, [processedData, title, horizontal, boxWidth, color, showOutliers]);

  const handleEvents = useMemo(() => {
    if (!onBoxClick) return undefined;
    return {
      click: (params: any) => {
        if (params.seriesType === 'boxplot') {
          const index = params.dataIndex;
          onBoxClick(data[index]);
        }
      },
    };
  }, [onBoxClick, data]);

  return (
    <BaseChart
      option={option}
      height={height}
      loading={loading}
      onEvents={handleEvents}
    />
  );
}
