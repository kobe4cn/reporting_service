/**
 * 图表配置生成 Hook
 * 根据数据和配置生成 ECharts option
 */

import { useMemo } from 'react';
import type { EChartsOption } from 'echarts';
import type { ChartConfig, ChartType } from '@/types';
import { useUIStore } from '@/stores';
import { getChartPalette, createAreaStyle } from './chartTheme';
import { formatNumber, formatCompactNumber } from '@/utils';

export interface ChartData {
  dimensions: string[];
  measures: Array<{
    name: string;
    data: number[];
  }>;
  categories?: string[];
}

export interface UseChartOptionsProps {
  type: ChartType;
  data: ChartData;
  config?: Partial<ChartConfig>;
}

/**
 * 生成基础图表配置
 */
export function useChartOptions({
  type,
  data,
  config = {},
}: UseChartOptionsProps): EChartsOption {
  const { resolvedTheme } = useUIStore();
  const palette = getChartPalette(resolvedTheme);

  return useMemo(() => {
    const baseOption: EChartsOption = {
      tooltip: {
        trigger: type === 'pie' || type === 'radar' ? 'item' : 'axis',
        confine: true,
      },
      legend: config.showLegend !== false ? {
        type: 'scroll',
        bottom: 0,
      } : undefined,
      grid: {
        left: '3%',
        right: '4%',
        bottom: config.showLegend !== false ? 50 : '3%',
        top: config.title ? 60 : 30,
        containLabel: true,
      },
    };

    // 添加标题
    if (config.title) {
      baseOption.title = {
        text: config.title,
        subtext: config.subtitle,
        left: 'center',
      };
    }

    // 根据图表类型生成特定配置
    switch (type) {
      case 'bar':
        return generateBarOption(baseOption, data, config, palette);
      case 'bar_stacked':
        return generateStackedBarOption(baseOption, data, config, palette);
      case 'bar_horizontal':
        return generateHorizontalBarOption(baseOption, data, config, palette);
      case 'line':
        return generateLineOption(baseOption, data, config, palette);
      case 'line_smooth':
        return generateLineOption(baseOption, data, { ...config, smooth: true }, palette);
      case 'area':
        return generateAreaOption(baseOption, data, config, palette);
      case 'area_stacked':
        return generateStackedAreaOption(baseOption, data, config, palette);
      case 'pie':
        return generatePieOption(baseOption, data, config, palette);
      case 'donut':
        return generateDonutOption(baseOption, data, config, palette);
      case 'scatter':
        return generateScatterOption(baseOption, data, config, palette);
      case 'radar':
        return generateRadarOption(baseOption, data, config, palette);
      case 'funnel':
        return generateFunnelOption(baseOption, data, config, palette);
      case 'gauge':
        return generateGaugeOption(baseOption, data, config, palette);
      case 'heatmap':
        return generateHeatmapOption(baseOption, data, config, palette);
      default:
        return generateBarOption(baseOption, data, config, palette);
    }
  }, [type, data, config, palette, resolvedTheme]);
}

// 柱状图
function generateBarOption(
  baseOption: EChartsOption,
  data: ChartData,
  config: Partial<ChartConfig>,
  palette: string[]
): EChartsOption {
  return {
    ...baseOption,
    xAxis: {
      type: 'category',
      data: data.dimensions,
      axisLabel: {
        rotate: data.dimensions.length > 10 ? 45 : 0,
      },
    },
    yAxis: {
      type: 'value',
      axisLabel: {
        formatter: (value: number) => formatCompactNumber(value),
      },
    },
    series: data.measures.map((measure, index) => ({
      name: measure.name,
      type: 'bar',
      data: measure.data,
      itemStyle: {
        color: palette[index % palette.length],
      },
      barMaxWidth: 50,
    })),
  };
}

// 堆叠柱状图
function generateStackedBarOption(
  baseOption: EChartsOption,
  data: ChartData,
  config: Partial<ChartConfig>,
  palette: string[]
): EChartsOption {
  return {
    ...baseOption,
    xAxis: {
      type: 'category',
      data: data.dimensions,
    },
    yAxis: {
      type: 'value',
      axisLabel: {
        formatter: (value: number) => formatCompactNumber(value),
      },
    },
    series: data.measures.map((measure, index) => ({
      name: measure.name,
      type: 'bar',
      stack: 'total',
      data: measure.data,
      itemStyle: {
        color: palette[index % palette.length],
      },
    })),
  };
}

// 横向柱状图
function generateHorizontalBarOption(
  baseOption: EChartsOption,
  data: ChartData,
  config: Partial<ChartConfig>,
  palette: string[]
): EChartsOption {
  return {
    ...baseOption,
    xAxis: {
      type: 'value',
      axisLabel: {
        formatter: (value: number) => formatCompactNumber(value),
      },
    },
    yAxis: {
      type: 'category',
      data: data.dimensions,
    },
    series: data.measures.map((measure, index) => ({
      name: measure.name,
      type: 'bar',
      data: measure.data,
      itemStyle: {
        color: palette[index % palette.length],
      },
    })),
  };
}

// 折线图
function generateLineOption(
  baseOption: EChartsOption,
  data: ChartData,
  config: Partial<ChartConfig> & { smooth?: boolean },
  palette: string[]
): EChartsOption {
  return {
    ...baseOption,
    xAxis: {
      type: 'category',
      data: data.dimensions,
      boundaryGap: false,
    },
    yAxis: {
      type: 'value',
      axisLabel: {
        formatter: (value: number) => formatCompactNumber(value),
      },
    },
    series: data.measures.map((measure, index) => ({
      name: measure.name,
      type: 'line',
      data: measure.data,
      smooth: config.smooth ?? false,
      itemStyle: {
        color: palette[index % palette.length],
      },
      symbolSize: 6,
    })),
  };
}

// 面积图
function generateAreaOption(
  baseOption: EChartsOption,
  data: ChartData,
  config: Partial<ChartConfig>,
  palette: string[]
): EChartsOption {
  return {
    ...baseOption,
    xAxis: {
      type: 'category',
      data: data.dimensions,
      boundaryGap: false,
    },
    yAxis: {
      type: 'value',
      axisLabel: {
        formatter: (value: number) => formatCompactNumber(value),
      },
    },
    series: data.measures.map((measure, index) => ({
      name: measure.name,
      type: 'line',
      data: measure.data,
      smooth: true,
      areaStyle: createAreaStyle(palette[index % palette.length]),
      itemStyle: {
        color: palette[index % palette.length],
      },
    })),
  };
}

// 堆叠面积图
function generateStackedAreaOption(
  baseOption: EChartsOption,
  data: ChartData,
  config: Partial<ChartConfig>,
  palette: string[]
): EChartsOption {
  return {
    ...baseOption,
    xAxis: {
      type: 'category',
      data: data.dimensions,
      boundaryGap: false,
    },
    yAxis: {
      type: 'value',
      axisLabel: {
        formatter: (value: number) => formatCompactNumber(value),
      },
    },
    series: data.measures.map((measure, index) => ({
      name: measure.name,
      type: 'line',
      stack: 'total',
      data: measure.data,
      smooth: true,
      areaStyle: {},
      itemStyle: {
        color: palette[index % palette.length],
      },
    })),
  };
}

// 饼图
function generatePieOption(
  baseOption: EChartsOption,
  data: ChartData,
  config: Partial<ChartConfig>,
  palette: string[]
): EChartsOption {
  const pieData = data.dimensions.map((dim, index) => ({
    name: dim,
    value: data.measures[0]?.data[index] ?? 0,
  }));

  return {
    ...baseOption,
    tooltip: {
      trigger: 'item',
      formatter: '{b}: {c} ({d}%)',
    },
    series: [
      {
        type: 'pie',
        radius: '60%',
        center: ['50%', '50%'],
        data: pieData,
        emphasis: {
          itemStyle: {
            shadowBlur: 10,
            shadowOffsetX: 0,
            shadowColor: 'rgba(0, 0, 0, 0.5)',
          },
        },
        label: {
          formatter: '{b}: {d}%',
        },
      },
    ],
  };
}

// 环形图
function generateDonutOption(
  baseOption: EChartsOption,
  data: ChartData,
  config: Partial<ChartConfig>,
  palette: string[]
): EChartsOption {
  const pieData = data.dimensions.map((dim, index) => ({
    name: dim,
    value: data.measures[0]?.data[index] ?? 0,
  }));

  return {
    ...baseOption,
    tooltip: {
      trigger: 'item',
      formatter: '{b}: {c} ({d}%)',
    },
    series: [
      {
        type: 'pie',
        radius: ['40%', '70%'],
        center: ['50%', '50%'],
        data: pieData,
        emphasis: {
          itemStyle: {
            shadowBlur: 10,
            shadowOffsetX: 0,
            shadowColor: 'rgba(0, 0, 0, 0.5)',
          },
        },
        label: {
          formatter: '{b}: {d}%',
        },
      },
    ],
  };
}

// 散点图
function generateScatterOption(
  baseOption: EChartsOption,
  data: ChartData,
  config: Partial<ChartConfig>,
  palette: string[]
): EChartsOption {
  return {
    ...baseOption,
    xAxis: {
      type: 'value',
      scale: true,
    },
    yAxis: {
      type: 'value',
      scale: true,
    },
    series: data.measures.map((measure, index) => ({
      name: measure.name,
      type: 'scatter',
      data: measure.data.map((value, i) => [
        data.dimensions[i] ? parseFloat(data.dimensions[i]) : i,
        value,
      ]),
      itemStyle: {
        color: palette[index % palette.length],
      },
      symbolSize: 10,
    })),
  };
}

// 雷达图
function generateRadarOption(
  baseOption: EChartsOption,
  data: ChartData,
  config: Partial<ChartConfig>,
  palette: string[]
): EChartsOption {
  const maxValue = Math.max(...data.measures.flatMap((m) => m.data));

  return {
    ...baseOption,
    radar: {
      indicator: data.dimensions.map((dim) => ({
        name: dim,
        max: maxValue * 1.2,
      })),
    },
    series: [
      {
        type: 'radar',
        data: data.measures.map((measure, index) => ({
          name: measure.name,
          value: measure.data,
          itemStyle: {
            color: palette[index % palette.length],
          },
          areaStyle: {
            opacity: 0.2,
          },
        })),
      },
    ],
  };
}

// 漏斗图
function generateFunnelOption(
  baseOption: EChartsOption,
  data: ChartData,
  config: Partial<ChartConfig>,
  palette: string[]
): EChartsOption {
  const funnelData = data.dimensions.map((dim, index) => ({
    name: dim,
    value: data.measures[0]?.data[index] ?? 0,
  }));

  return {
    ...baseOption,
    series: [
      {
        type: 'funnel',
        left: '10%',
        width: '80%',
        label: {
          position: 'inside',
          formatter: '{b}: {c}',
        },
        data: funnelData.sort((a, b) => b.value - a.value),
      },
    ],
  };
}

// 仪表盘
function generateGaugeOption(
  baseOption: EChartsOption,
  data: ChartData,
  config: Partial<ChartConfig>,
  palette: string[]
): EChartsOption {
  const value = data.measures[0]?.data[0] ?? 0;

  return {
    ...baseOption,
    series: [
      {
        type: 'gauge',
        progress: {
          show: true,
          width: 18,
        },
        axisLine: {
          lineStyle: {
            width: 18,
          },
        },
        axisTick: {
          show: false,
        },
        splitLine: {
          length: 15,
          lineStyle: {
            width: 2,
          },
        },
        axisLabel: {
          distance: 25,
          fontSize: 10,
        },
        pointer: {
          show: true,
        },
        anchor: {
          show: true,
          showAbove: true,
          size: 25,
          itemStyle: {
            borderWidth: 10,
          },
        },
        title: {
          show: true,
          offsetCenter: [0, '70%'],
        },
        detail: {
          valueAnimation: true,
          fontSize: 24,
          offsetCenter: [0, '45%'],
          formatter: (value: number) => formatNumber(value, { maximumFractionDigits: 0 }),
        },
        data: [
          {
            value,
            name: data.dimensions[0] ?? '',
          },
        ],
      },
    ],
  };
}

// 热力图
function generateHeatmapOption(
  baseOption: EChartsOption,
  data: ChartData,
  config: Partial<ChartConfig>,
  palette: string[]
): EChartsOption {
  const heatmapData: [number, number, number][] = [];
  const yCategories = data.categories ?? data.measures.map((m) => m.name);

  data.measures.forEach((measure, yIndex) => {
    measure.data.forEach((value, xIndex) => {
      heatmapData.push([xIndex, yIndex, value]);
    });
  });

  const maxValue = Math.max(...heatmapData.map((d) => d[2]));
  const minValue = Math.min(...heatmapData.map((d) => d[2]));

  return {
    ...baseOption,
    xAxis: {
      type: 'category',
      data: data.dimensions,
      splitArea: {
        show: true,
      },
    },
    yAxis: {
      type: 'category',
      data: yCategories,
      splitArea: {
        show: true,
      },
    },
    visualMap: {
      min: minValue,
      max: maxValue,
      calculable: true,
      orient: 'horizontal',
      left: 'center',
      bottom: 0,
      inRange: {
        color: ['#f4f4f4', palette[0]],
      },
    },
    series: [
      {
        type: 'heatmap',
        data: heatmapData,
        label: {
          show: true,
          // eslint-disable-next-line @typescript-eslint/no-explicit-any
          formatter: (params: any) =>
            formatCompactNumber(params.value?.[2] ?? 0),
        },
        emphasis: {
          itemStyle: {
            shadowBlur: 10,
          },
        },
      },
    ],
  };
}

export default useChartOptions;
