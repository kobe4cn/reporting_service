/**
 * 热力图组件
 */

import React, { useMemo } from 'react';
import { BaseChart, type BaseChartRef } from '../BaseChart';
import { ChartContainer } from '../ChartContainer';
import { useChartOptions, type ChartData } from '../useChartOptions';
import type { ChartConfig } from '@/types';

export interface HeatmapChartProps {
  data: ChartData;
  config?: Partial<ChartConfig>;
  loading?: boolean;
  error?: string | null;
  height?: number | string;
  title?: string;
  subtitle?: string;
  onCellClick?: (params: { x: string; y: string; value: number }) => void;
  onRetry?: () => void;
}

export const HeatmapChart = React.forwardRef<BaseChartRef, HeatmapChartProps>(
  (
    {
      data,
      config = {},
      loading = false,
      error = null,
      height = 300,
      title,
      subtitle,
      onCellClick,
      onRetry,
    },
    ref
  ) => {
    const option = useChartOptions({
      type: 'heatmap',
      data,
      config: {
        ...config,
        title,
        subtitle,
      },
    });

    const events = useMemo(
      () =>
        onCellClick
          ? {
              click: (params: { value: [number, number, number] }) => {
                const [xIndex, yIndex, value] = params.value;
                onCellClick({
                  x: data.dimensions[xIndex] ?? '',
                  y: data.categories?.[yIndex] ?? data.measures[yIndex]?.name ?? '',
                  value,
                });
              },
            }
          : undefined,
      [onCellClick, data]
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

HeatmapChart.displayName = 'HeatmapChart';

export default HeatmapChart;
