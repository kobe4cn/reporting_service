/**
 * 漏斗图组件
 */

import React, { useMemo } from 'react';
import { BaseChart, type BaseChartRef } from '../BaseChart';
import { ChartContainer } from '../ChartContainer';
import { useChartOptions, type ChartData } from '../useChartOptions';
import type { ChartConfig } from '@/types';

export interface FunnelChartProps {
  data: ChartData;
  config?: Partial<ChartConfig>;
  loading?: boolean;
  error?: string | null;
  height?: number | string;
  title?: string;
  subtitle?: string;
  onSliceClick?: (params: { name: string; value: number }) => void;
  onRetry?: () => void;
}

export const FunnelChart = React.forwardRef<BaseChartRef, FunnelChartProps>(
  (
    {
      data,
      config = {},
      loading = false,
      error = null,
      height = 300,
      title,
      subtitle,
      onSliceClick,
      onRetry,
    },
    ref
  ) => {
    const option = useChartOptions({
      type: 'funnel',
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
              click: (params: { name: string; value: number }) => {
                onSliceClick({
                  name: params.name,
                  value: params.value as number,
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

FunnelChart.displayName = 'FunnelChart';

export default FunnelChart;
