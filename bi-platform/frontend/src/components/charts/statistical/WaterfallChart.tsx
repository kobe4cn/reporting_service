/**
 * 瀑布图组件
 * 用于展示数据的累积变化过程
 */

import React, { useMemo } from 'react';
import type { EChartsOption } from 'echarts';
import { BaseChart } from '../BaseChart';

export interface WaterfallDataItem {
  name: string;
  value: number;
  isTotal?: boolean; // 是否为合计行
}

export interface WaterfallChartProps {
  data: WaterfallDataItem[];
  title?: string;
  height?: number | string;
  loading?: boolean;
  horizontal?: boolean;
  positiveColor?: string;
  negativeColor?: string;
  totalColor?: string;
  showLabel?: boolean;
  labelPosition?: 'top' | 'inside' | 'bottom';
  onBarClick?: (item: WaterfallDataItem) => void;
}

export function WaterfallChart({
  data,
  title,
  height = 400,
  loading = false,
  horizontal = false,
  positiveColor = '#52c41a',
  negativeColor = '#ff4d4f',
  totalColor = '#1890ff',
  showLabel = true,
  labelPosition = 'top',
  onBarClick,
}: WaterfallChartProps) {
  // 处理瀑布图数据
  const processedData = useMemo(() => {
    const categories: string[] = [];
    const baseData: (number | '-')[] = []; // 底部透明柱子
    const positiveData: (number | '-')[] = [];
    const negativeData: (number | '-')[] = [];
    const totalData: (number | '-')[] = [];

    let cumulative = 0;

    data.forEach((item, index) => {
      categories.push(item.name);

      if (item.isTotal) {
        // 合计行从 0 开始
        baseData.push('-');
        positiveData.push('-');
        negativeData.push('-');
        totalData.push(cumulative);
      } else {
        if (item.value >= 0) {
          // 正值
          baseData.push(cumulative);
          positiveData.push(item.value);
          negativeData.push('-');
          totalData.push('-');
        } else {
          // 负值
          baseData.push(cumulative + item.value);
          positiveData.push('-');
          negativeData.push(Math.abs(item.value));
          totalData.push('-');
        }
        cumulative += item.value;
      }
    });

    return { categories, baseData, positiveData, negativeData, totalData };
  }, [data]);

  const option: EChartsOption = useMemo(() => {
    const categoryAxis = {
      type: 'category' as const,
      data: processedData.categories,
      axisLine: {
        lineStyle: {
          color: '#ccc',
        },
      },
      axisLabel: {
        rotate: horizontal ? 0 : 30,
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

    const labelConfig = showLabel ? {
      show: true,
      position: labelPosition,
      formatter: (params: any) => {
        const val = params.value;
        if (val === '-' || val === 0) return '';
        return val.toLocaleString();
      },
    } : { show: false };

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
          type: 'shadow',
        },
        formatter: (params: any) => {
          const index = params[0]?.dataIndex;
          if (index === undefined) return '';
          const item = data[index];
          return `
            <div style="padding: 8px;">
              <div style="font-weight: 600; margin-bottom: 4px;">${item.name}</div>
              <div>值: ${item.value >= 0 ? '+' : ''}${item.value.toLocaleString()}</div>
            </div>
          `;
        },
      },
      legend: {
        show: false,
      },
      grid: {
        left: '3%',
        right: '4%',
        bottom: '15%',
        containLabel: true,
      },
      xAxis: horizontal ? valueAxis : categoryAxis,
      yAxis: horizontal ? categoryAxis : valueAxis,
      series: [
        {
          name: 'base',
          type: 'bar',
          stack: 'waterfall',
          itemStyle: {
            color: 'transparent',
            borderColor: 'transparent',
          },
          emphasis: {
            itemStyle: {
              color: 'transparent',
              borderColor: 'transparent',
            },
          },
          data: processedData.baseData,
        },
        {
          name: 'positive',
          type: 'bar',
          stack: 'waterfall',
          itemStyle: {
            color: positiveColor,
            borderRadius: [4, 4, 0, 0],
          },
          label: labelConfig,
          data: processedData.positiveData,
        },
        {
          name: 'negative',
          type: 'bar',
          stack: 'waterfall',
          itemStyle: {
            color: negativeColor,
            borderRadius: [4, 4, 0, 0],
          },
          label: {
            ...labelConfig,
            formatter: (params: any) => {
              const val = params.value;
              if (val === '-' || val === 0) return '';
              return `-${val.toLocaleString()}`;
            },
          },
          data: processedData.negativeData,
        },
        {
          name: 'total',
          type: 'bar',
          stack: 'waterfall',
          itemStyle: {
            color: totalColor,
            borderRadius: [4, 4, 0, 0],
          },
          label: labelConfig,
          data: processedData.totalData,
        },
      ],
    };
  }, [processedData, data, title, horizontal, positiveColor, negativeColor, totalColor, showLabel, labelPosition]);

  const handleEvents = useMemo(() => {
    if (!onBarClick) return undefined;
    return {
      click: (params: any) => {
        const index = params.dataIndex;
        if (index !== undefined) {
          onBarClick(data[index]);
        }
      },
    };
  }, [onBarClick, data]);

  return (
    <BaseChart
      option={option}
      height={height}
      loading={loading}
      onEvents={handleEvents}
    />
  );
}
