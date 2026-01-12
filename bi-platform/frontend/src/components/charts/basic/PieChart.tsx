/**
 * 饼图/环形图组件
 */

import React, { useMemo } from 'react';
import { BaseChart, type BaseChartRef } from '../BaseChart';
import { ChartContainer } from '../ChartContainer';
import { useChartOptions, type ChartData } from '../useChartOptions';
import type { ChartConfig } from '@/types';

export interface PieChartProps {
  data: ChartData;
  config?: Partial<ChartConfig>;
  loading?: boolean;
  error?: string | null;
  height?: number | string;
  title?: string;
  subtitle?: string;
  donut?: boolean;
  onSliceClick?: (params: { name: string; value: number; percent: number }) => void;
  onRetry?: () => void;
}

export const PieChart = React.forwardRef<BaseChartRef, PieChartProps>(
  (
    {
      data,
      config = {},
      loading = false,
      error = null,
      height = 300,
      title,
      subtitle,
      donut = false,
      onSliceClick,
      onRetry,
    },
    ref
  ) => {
    const option = useChartOptions({
      type: donut ? 'donut' : 'pie',
      data,
      config: {
        ...config,
        title,
        subtitle,
      },
    });

    const events = useMemo(
      () =>
        onSliceClick
          ? {
              click: (params: { name: string; value: number; percent: number }) => {
                onSliceClick({
                  name: params.name,
                  value: params.value as number,
                  percent: params.percent,
                });
              },
            }
          : undefined,
      [onSliceClick]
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

PieChart.displayName = 'PieChart';

export default PieChart;
