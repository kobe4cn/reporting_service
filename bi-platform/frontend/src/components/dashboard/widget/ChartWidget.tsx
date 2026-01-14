/**
 * 图表 Widget 组件
 * 渲染各种类型的 ECharts 图表
 *
 * 支持两种配置格式：
 * 1. 旧格式: widget.config.chartConfig.type / dimensions / measures
 * 2. 新格式: widget.config.chartType / dimensions / measures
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

// 扩展的配置类型，支持新的配置格式
interface ExtendedChartConfig extends Record<string, unknown> {
  chartType?: ChartType;
  dimensions?: string[];
  measures?: string[];
  showLegend?: boolean;
  showLabel?: boolean;
  smooth?: boolean;
  stacked?: boolean;
  horizontal?: boolean;
  donut?: boolean;
  radarShape?: 'polygon' | 'circle';
  funnelSort?: 'ascending' | 'descending' | 'none';
  funnelOrient?: 'vertical' | 'horizontal';
  gaugeMin?: number;
  gaugeMax?: number;
}

/**
 * 图表 Widget 组件
 */
export const ChartWidget: React.FC<ChartWidgetProps> = ({
  widget,
  width,
  height,
}) => {
  const rawConfig = widget.config as (ChartWidgetConfig & ExtendedChartConfig) | undefined;

  // 兼容新旧配置格式
  const chartConfig = rawConfig?.chartConfig;
  // 优先使用新格式的 chartType，其次使用旧格式的 chartConfig.type
  const chartType = (rawConfig?.chartType || chartConfig?.type || 'bar') as ChartType;

  // 合并配置：新格式覆盖旧格式
  const mergedConfig = useMemo(() => ({
    type: chartType,
    dimensions: rawConfig?.dimensions || chartConfig?.dimensions || [],
    measures: rawConfig?.measures || chartConfig?.measures || [],
    showLegend: rawConfig?.showLegend ?? chartConfig?.showLegend ?? true,
    showLabel: rawConfig?.showLabel ?? chartConfig?.showLabel ?? false,
    smooth: rawConfig?.smooth ?? chartConfig?.smooth ?? false,
    stacked: rawConfig?.stacked ?? chartConfig?.stacked ?? false,
    horizontal: rawConfig?.horizontal ?? chartConfig?.horizontal ?? false,
    donut: rawConfig?.donut ?? chartConfig?.donut ?? false,
    radarShape: rawConfig?.radarShape ?? chartConfig?.radarShape ?? 'polygon',
    funnelSort: rawConfig?.funnelSort ?? chartConfig?.funnelSort ?? 'descending',
    funnelOrient: rawConfig?.funnelOrient ?? chartConfig?.funnelOrient ?? 'vertical',
    gaugeMin: rawConfig?.gaugeMin ?? chartConfig?.gaugeMin ?? 0,
    gaugeMax: rawConfig?.gaugeMax ?? chartConfig?.gaugeMax ?? 100,
  }), [rawConfig, chartConfig, chartType]);

  // 获取图表数据 - 传递合并后的配置
  const { data, isLoading, error } = useWidgetChartData(
    widget.id,
    rawConfig?.datasetId ?? widget.datasetId,
    mergedConfig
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
            stacked={chartType === 'bar_stacked' || mergedConfig.stacked}
            horizontal={chartType === 'bar_horizontal' || mergedConfig.horizontal}
          />
        );

      case 'line':
      case 'line_smooth':
        return (
          <LineChart
            {...commonProps}
            smooth={chartType === 'line_smooth' || mergedConfig.smooth}
          />
        );

      case 'area':
      case 'area_stacked':
        return (
          <AreaChart
            {...commonProps}
            stacked={chartType === 'area_stacked' || mergedConfig.stacked}
          />
        );

      case 'pie':
      case 'donut':
        return (
          <PieChart
            {...commonProps}
            donut={chartType === 'donut' || mergedConfig.donut}
          />
        );

      case 'scatter':
        return <ScatterChart {...commonProps} />;

      case 'radar':
        return (
          <RadarChart
            {...commonProps}
            config={{ radarShape: mergedConfig.radarShape }}
          />
        );

      case 'funnel':
        return (
          <FunnelChart
            {...commonProps}
            config={{
              funnelSort: mergedConfig.funnelSort,
              funnelOrient: mergedConfig.funnelOrient,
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
            min={mergedConfig.gaugeMin}
            max={mergedConfig.gaugeMax}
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
  }, [chartType, chartData, contentHeight, mergedConfig, data]);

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
