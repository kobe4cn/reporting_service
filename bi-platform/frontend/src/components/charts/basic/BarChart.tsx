/**
 * 柱状图组件
 */

import React, { useMemo } from 'react';
import { BaseChart, type BaseChartRef } from '../BaseChart';
import { ChartContainer } from '../ChartContainer';
import { useChartOptions, type ChartData } from '../useChartOptions';
import type { ChartConfig } from '@/types';

export interface BarChartProps {
  data: ChartData;
  config?: Partial<ChartConfig>;
  loading?: boolean;
  error?: string | null;
  height?: number | string;
  title?: string;
  subtitle?: string;
  stacked?: boolean;
  horizontal?: boolean;
  onBarClick?: (params: { name: string; value: number; seriesName: string }) => void;
  onRetry?: () => void;
}

export const BarChart = React.forwardRef<BaseChartRef, BarChartProps>(
  (
    {
      data,
      config = {},
      loading = false,
      error = null,
      height = 300,
      title,
      subtitle,
      stacked = false,
      horizontal = false,
      onBarClick,
      onRetry,
    },
    ref
  ) => {
    const chartType = stacked
      ? 'bar_stacked'
      : horizontal
      ? 'bar_horizontal'
      : 'bar';

    const option = useChartOptions({
      type: chartType,
      data,
      config: {
        ...config,
        title,
        subtitle,
      },
    });

    const events = useMemo(
      () =>
        onBarClick
          ? {
              click: (params: { name: string; value: number; seriesName: string }) => {
                onBarClick({
                  name: params.name,
                  value: params.value as number,
                  seriesName: params.seriesName,
                });
              },
            }
          : undefined,
      [onBarClick]
    );

    const isEmpty = data.dimensions.length === 0 || data.measures.length === 0;

    return (
      <ChartContainer
        loading={loading}
        error={error}
        empty={isEmpty}
        height={height}
        onRetry={onRetry}
      >
        <BaseChart ref={ref} option={option} loading={loading} onEvents={events} />
      </ChartContainer>
    );
  }
);

BarChart.displayName = 'BarChart';

export default BarChart;
