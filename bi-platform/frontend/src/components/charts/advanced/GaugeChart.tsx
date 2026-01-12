/**
 * 仪表盘组件
 */

import React from 'react';
import { BaseChart, type BaseChartRef } from '../BaseChart';
import { ChartContainer } from '../ChartContainer';
import { useChartOptions, type ChartData } from '../useChartOptions';
import type { ChartConfig } from '@/types';

export interface GaugeChartProps {
  data: ChartData;
  config?: Partial<ChartConfig>;
  loading?: boolean;
  error?: string | null;
  height?: number | string;
  title?: string;
  subtitle?: string;
  min?: number;
  max?: number;
  onRetry?: () => void;
}

export const GaugeChart = React.forwardRef<BaseChartRef, GaugeChartProps>(
  (
    {
      data,
      config = {},
      loading = false,
      error = null,
      height = 300,
      title,
      subtitle,
      min = 0,
      max = 100,
      onRetry,
    },
    ref
  ) => {
    const option = useChartOptions({
      type: 'gauge',
      data,
      config: {
        ...config,
        title,
        subtitle,
      },
    });

    const isEmpty = data.measures.length === 0 || data.measures[0]?.data.length === 0;

    return (
      <ChartContainer
        loading={loading}
        error={error}
        empty={isEmpty}
        height={height}
        onRetry={onRetry}
      >
        <BaseChart ref={ref} option={option} loading={loading} />
      </ChartContainer>
    );
  }
);

GaugeChart.displayName = 'GaugeChart';

export default GaugeChart;
