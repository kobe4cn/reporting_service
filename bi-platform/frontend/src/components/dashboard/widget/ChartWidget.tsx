/**
 * 图表 Widget 组件
 * 渲染各种类型的 ECharts 图表
 */

import React, { useMemo } from 'react';
import type { WidgetLayout, ChartType, ChartWidgetConfig } from '@/types';
import { useWidgetChartData } from '@/hooks';
import { WidgetContent } from './WidgetContent';
import {
  BarChart,
  LineChart,
  AreaChart,
  PieChart,
  ScatterChart,
  RadarChart,
  FunnelChart,
  GaugeChart,
  HeatmapChart,
} from '@/components/charts';
import type { ChartData } from '@/components/charts/useChartOptions';

export interface ChartWidgetProps {
  widget: WidgetLayout;
  width: number;
  height: number;
}

/**
 * 图表 Widget 组件
 */
export const ChartWidget: React.FC<ChartWidgetProps> = ({
  widget,
  width,
  height,
}) => {
  const config = widget.config as ChartWidgetConfig | undefined;
  const chartConfig = config?.chartConfig;
  const chartType = chartConfig?.type || 'bar';

  // 获取图表数据
  const { data, isLoading, error } = useWidgetChartData(
    widget.id,
    config?.datasetId ?? widget.datasetId,
    chartConfig
  );

  // 计算内容区域高度（减去头部）
  const contentHeight = height - 48;

  // 转换数据为 ChartData 格式
  const chartData: ChartData = useMemo(() => {
    if (!data) {
      return { dimensions: [], measures: [] };
    }

    // 如果数据已经是正确的格式
    if ('dimensions' in data && 'measures' in data) {
      return data as ChartData;
    }

    // 尝试从 xAxisData 和 series 转换
    const rawData = data as {
      xAxisData?: string[];
      series?: Array<{ name: string; data: unknown[] }>;
      value?: number;
      indicators?: Array<{ name: string; max: number }>;
      heatmapData?: [number, number, number][];
      yAxisData?: string[];
    };

    return {
      dimensions: rawData.xAxisData ?? [],
      measures: (rawData.series ?? []).map((s) => ({
        name: s.name,
        data: s.data as number[],
      })),
      categories: rawData.yAxisData,
    };
  }, [data]);

  // 渲染对应类型的图表
  const chartComponent = useMemo(() => {
    const commonProps = {
      data: chartData,
      height: contentHeight,
      title: undefined, // 标题在 WidgetHeader 中显示
    };

    switch (chartType as ChartType) {
      case 'bar':
      case 'bar_stacked':
      case 'bar_horizontal':
        return (
          <BarChart
            {...commonProps}
            stacked={chartType === 'bar_stacked' || chartConfig?.stacked}
            horizontal={chartType === 'bar_horizontal' || chartConfig?.horizontal}
          />
        );

      case 'line':
      case 'line_smooth':
        return (
          <LineChart
            {...commonProps}
            smooth={chartType === 'line_smooth' || chartConfig?.smooth}
          />
        );

      case 'area':
      case 'area_stacked':
        return (
          <AreaChart
            {...commonProps}
            stacked={chartType === 'area_stacked' || chartConfig?.stacked}
          />
        );

      case 'pie':
      case 'donut':
        return (
          <PieChart
            {...commonProps}
            donut={chartType === 'donut' || chartConfig?.donut}
          />
        );

      case 'scatter':
        return <ScatterChart {...commonProps} />;

      case 'radar':
        return (
          <RadarChart
            {...commonProps}
            config={{ radarShape: chartConfig?.radarShape ?? 'polygon' }}
          />
        );

      case 'funnel':
        return (
          <FunnelChart
            {...commonProps}
            config={{
              funnelSort: chartConfig?.funnelSort ?? 'descending',
              funnelOrient: chartConfig?.funnelOrient ?? 'vertical',
            }}
          />
        );

      case 'gauge':
        // Gauge 使用 value 而不是 data
        return (
          <GaugeChart
            data={{
              dimensions: [],
              measures: [{ name: 'value', data: [data?.value ?? 0] }],
            }}
            height={contentHeight}
            min={chartConfig?.gaugeMin ?? 0}
            max={chartConfig?.gaugeMax ?? 100}
          />
        );

      case 'heatmap':
        return (
          <HeatmapChart
            {...commonProps}
          />
        );

      default:
        return (
          <BarChart {...commonProps} />
        );
    }
  }, [chartType, chartData, contentHeight, chartConfig, data]);

  return (
    <WidgetContent
      isLoading={isLoading}
      error={error?.message}
      isEmpty={chartData.dimensions.length === 0 && chartData.measures.length === 0}
      emptyMessage="请配置数据源"
      minHeight={contentHeight}
    >
      {chartComponent}
    </WidgetContent>
  );
};

export default ChartWidget;
