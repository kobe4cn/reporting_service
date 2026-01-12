/**
 * 组合图组件
 * 支持在同一图表中混合多种图表类型
 */

import React, { useMemo } from 'react';
import type { EChartsOption, SeriesOption } from 'echarts';
import { BaseChart } from '../BaseChart';

export type ComboSeriesType = 'bar' | 'line' | 'area' | 'scatter';

export interface ComboSeriesConfig {
  name: string;
  data: number[];
  type: ComboSeriesType;
  color?: string;
  smooth?: boolean;
  stack?: string;
  barWidth?: number | string;
  symbolSize?: number;
  emphasis?: boolean;
}

export interface ComboChartProps {
  categories: string[];
  series: ComboSeriesConfig[];
  title?: string;
  height?: number | string;
  loading?: boolean;
  yAxisName?: string;
  showLegend?: boolean;
  legendPosition?: 'top' | 'bottom' | 'left' | 'right';
  showDataZoom?: boolean;
  onSeriesClick?: (seriesName: string, dataIndex: number, value: number) => void;
}

export function ComboChart({
  categories,
  series,
  title,
  height = 400,
  loading = false,
  yAxisName,
  showLegend = true,
  legendPosition = 'top',
  showDataZoom = false,
  onSeriesClick,
}: ComboChartProps) {
  const option: EChartsOption = useMemo(() => {
    const legendConfig = showLegend ? {
      data: series.map(s => s.name),
      ...(legendPosition === 'top' && { top: 'top' }),
      ...(legendPosition === 'bottom' && { bottom: 0 }),
      ...(legendPosition === 'left' && { left: 0, orient: 'vertical' as const }),
      ...(legendPosition === 'right' && { right: 0, orient: 'vertical' as const }),
    } : undefined;

    const seriesData: SeriesOption[] = series.map(s => {
      const baseConfig = {
        name: s.name,
        data: s.data,
        itemStyle: s.color ? { color: s.color } : undefined,
        emphasis: s.emphasis !== false ? {
          focus: 'series' as const,
        } : undefined,
      };

      switch (s.type) {
        case 'bar':
          return {
            ...baseConfig,
            type: 'bar' as const,
            stack: s.stack,
            barMaxWidth: s.barWidth || 40,
            itemStyle: {
              ...baseConfig.itemStyle,
              borderRadius: [4, 4, 0, 0],
            },
          };

        case 'line':
          return {
            ...baseConfig,
            type: 'line' as const,
            smooth: s.smooth,
            showSymbol: true,
            symbolSize: s.symbolSize || 6,
            lineStyle: s.color ? { color: s.color } : undefined,
          };

        case 'area':
          return {
            ...baseConfig,
            type: 'line' as const,
            smooth: s.smooth,
            showSymbol: false,
            stack: s.stack || 'area',
            areaStyle: {
              opacity: 0.5,
            },
            lineStyle: s.color ? { color: s.color } : undefined,
          };

        case 'scatter':
          return {
            ...baseConfig,
            type: 'scatter' as const,
            symbolSize: s.symbolSize || 10,
          };

        default:
          return baseConfig as SeriesOption;
      }
    });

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
          type: 'cross',
        },
        formatter: (params: any) => {
          if (!Array.isArray(params) || params.length === 0) return '';

          let content = `<div style="padding: 8px;">`;
          content += `<div style="font-weight: 600; margin-bottom: 8px;">${params[0].axisValue}</div>`;

          params.forEach((param: any) => {
            const marker = `<span style="display:inline-block;width:10px;height:10px;border-radius:50%;background:${param.color};margin-right:8px;"></span>`;
            content += `<div>${marker}${param.seriesName}: ${param.value?.toLocaleString() || '-'}</div>`;
          });

          content += '</div>';
          return content;
        },
      },
      legend: legendConfig,
      grid: {
        left: '3%',
        right: '4%',
        bottom: showDataZoom ? '20%' : '10%',
        top: title ? '15%' : '10%',
        containLabel: true,
      },
      xAxis: {
        type: 'category',
        data: categories,
        boundaryGap: true,
        axisLabel: {
          rotate: categories.length > 12 ? 45 : 0,
        },
      },
      yAxis: {
        type: 'value',
        name: yAxisName,
        splitLine: {
          lineStyle: {
            type: 'dashed',
          },
        },
      },
      dataZoom: showDataZoom ? [
        {
          type: 'inside',
          start: 0,
          end: 100,
        },
        {
          type: 'slider',
          start: 0,
          end: 100,
          bottom: 0,
        },
      ] : undefined,
      series: seriesData,
    };
  }, [categories, series, title, yAxisName, showLegend, legendPosition, showDataZoom]);

  const handleEvents = useMemo(() => {
    if (!onSeriesClick) return undefined;
    return {
      click: (params: any) => {
        onSeriesClick(params.seriesName, params.dataIndex, params.value);
      },
    };
  }, [onSeriesClick]);

  return (
    <BaseChart
      option={option}
      height={height}
      loading={loading}
      onEvents={handleEvents}
    />
  );
}
