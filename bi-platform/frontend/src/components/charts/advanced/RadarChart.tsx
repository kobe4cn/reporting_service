/**
 * 雷达图组件
 */

import React, { useMemo } from 'react';
import { BaseChart, type BaseChartRef } from '../BaseChart';
import { ChartContainer } from '../ChartContainer';
import { useChartOptions, type ChartData } from '../useChartOptions';
import type { ChartConfig } from '@/types';

export interface RadarChartProps {
  data: ChartData;
  config?: Partial<ChartConfig>;
  loading?: boolean;
  error?: string | null;
  height?: number | string;
  title?: string;
  subtitle?: string;
  onPointClick?: (params: { name: string; value: number[]; seriesName: string }) => void;
  onRetry?: () => void;
}

export const RadarChart = React.forwardRef<BaseChartRef, RadarChartProps>(
  (
    {
      data,
      config = {},
      loading = false,
      error = null,
      height = 300,
      title,
      subtitle,
      onPointClick,
      onRetry,
    },
    ref
  ) => {
    const option = useChartOptions({
      type: 'radar',
      data,
      config: {
        ...config,
        title,
        subtitle,
      },
    });

    const events = useMemo(
      () =>
        onPointClick
          ? {
              click: (params: { name: string; value: number[]; seriesName: string }) => {
                onPointClick({
                  name: params.name,
                  value: params.value,
                  seriesName: params.seriesName,
                });
              },
            }
          : undefined,
      [onPointClick]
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

RadarChart.displayName = 'RadarChart';

export default RadarChart;
