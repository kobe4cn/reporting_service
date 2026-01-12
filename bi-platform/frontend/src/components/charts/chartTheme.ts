/**
 * ECharts 主题配置
 * 基于 Cloudscape Design System 的配色方案
 */

import type { EChartsOption } from 'echarts';

// 浅色主题调色板
export const lightPalette = [
  '#0972d3', // Primary blue
  '#2ea597', // Teal
  '#8b5cf6', // Purple
  '#ec4899', // Pink
  '#f59e0b', // Amber
  '#10b981', // Emerald
  '#6366f1', // Indigo
  '#ef4444', // Red
  '#06b6d4', // Cyan
  '#84cc16', // Lime
];

// 深色主题调色板
export const darkPalette = [
  '#539fe5', // Primary blue
  '#4ecdc4', // Teal
  '#a78bfa', // Purple
  '#f472b6', // Pink
  '#fbbf24', // Amber
  '#34d399', // Emerald
  '#818cf8', // Indigo
  '#f87171', // Red
  '#22d3ee', // Cyan
  '#a3e635', // Lime
];

// 浅色主题配置
export const lightTheme: EChartsOption = {
  color: lightPalette,
  backgroundColor: 'transparent',
  textStyle: {
    fontFamily: '"Amazon Ember", "Helvetica Neue", Roboto, Arial, sans-serif',
    color: '#000716',
  },
  title: {
    textStyle: {
      color: '#000716',
      fontSize: 16,
      fontWeight: 700,
    },
    subtextStyle: {
      color: '#5f6b7a',
      fontSize: 12,
    },
  },
  legend: {
    textStyle: {
      color: '#000716',
      fontSize: 12,
    },
    pageTextStyle: {
      color: '#5f6b7a',
    },
  },
  tooltip: {
    backgroundColor: '#ffffff',
    borderColor: '#e9ebed',
    borderWidth: 1,
    textStyle: {
      color: '#000716',
      fontSize: 12,
    },
    extraCssText: 'box-shadow: 0 2px 8px rgba(0, 0, 0, 0.15);',
  },
  axisPointer: {
    lineStyle: {
      color: '#5f6b7a',
    },
  },
  xAxis: {
    axisLine: {
      lineStyle: {
        color: '#e9ebed',
      },
    },
    axisTick: {
      lineStyle: {
        color: '#e9ebed',
      },
    },
    axisLabel: {
      color: '#5f6b7a',
      fontSize: 11,
    },
    splitLine: {
      lineStyle: {
        color: '#f4f4f4',
      },
    },
    nameTextStyle: {
      color: '#5f6b7a',
      fontSize: 12,
    },
  },
  yAxis: {
    axisLine: {
      lineStyle: {
        color: '#e9ebed',
      },
    },
    axisTick: {
      lineStyle: {
        color: '#e9ebed',
      },
    },
    axisLabel: {
      color: '#5f6b7a',
      fontSize: 11,
    },
    splitLine: {
      lineStyle: {
        color: '#f4f4f4',
      },
    },
    nameTextStyle: {
      color: '#5f6b7a',
      fontSize: 12,
    },
  },
  grid: {
    borderColor: '#e9ebed',
  },
  dataZoom: {
    backgroundColor: '#f4f4f4',
    borderColor: '#e9ebed',
    fillerColor: 'rgba(9, 114, 211, 0.1)',
    handleStyle: {
      color: '#0972d3',
    },
    textStyle: {
      color: '#5f6b7a',
    },
  },
  visualMap: {
    textStyle: {
      color: '#5f6b7a',
    },
  },
};

// 深色主题配置
export const darkTheme: EChartsOption = {
  color: darkPalette,
  backgroundColor: 'transparent',
  textStyle: {
    fontFamily: '"Amazon Ember", "Helvetica Neue", Roboto, Arial, sans-serif',
    color: '#d1d5db',
  },
  title: {
    textStyle: {
      color: '#d1d5db',
      fontSize: 16,
      fontWeight: 700,
    },
    subtextStyle: {
      color: '#8d99a8',
      fontSize: 12,
    },
  },
  legend: {
    textStyle: {
      color: '#d1d5db',
      fontSize: 12,
    },
    pageTextStyle: {
      color: '#8d99a8',
    },
  },
  tooltip: {
    backgroundColor: '#192534',
    borderColor: '#354150',
    borderWidth: 1,
    textStyle: {
      color: '#d1d5db',
      fontSize: 12,
    },
    extraCssText: 'box-shadow: 0 2px 8px rgba(0, 0, 0, 0.3);',
  },
  axisPointer: {
    lineStyle: {
      color: '#8d99a8',
    },
  },
  xAxis: {
    axisLine: {
      lineStyle: {
        color: '#354150',
      },
    },
    axisTick: {
      lineStyle: {
        color: '#354150',
      },
    },
    axisLabel: {
      color: '#8d99a8',
      fontSize: 11,
    },
    splitLine: {
      lineStyle: {
        color: '#232f3e',
      },
    },
    nameTextStyle: {
      color: '#8d99a8',
      fontSize: 12,
    },
  },
  yAxis: {
    axisLine: {
      lineStyle: {
        color: '#354150',
      },
    },
    axisTick: {
      lineStyle: {
        color: '#354150',
      },
    },
    axisLabel: {
      color: '#8d99a8',
      fontSize: 11,
    },
    splitLine: {
      lineStyle: {
        color: '#232f3e',
      },
    },
    nameTextStyle: {
      color: '#8d99a8',
      fontSize: 12,
    },
  },
  grid: {
    borderColor: '#354150',
  },
  dataZoom: {
    backgroundColor: '#192534',
    borderColor: '#354150',
    fillerColor: 'rgba(83, 159, 229, 0.2)',
    handleStyle: {
      color: '#539fe5',
    },
    textStyle: {
      color: '#8d99a8',
    },
  },
  visualMap: {
    textStyle: {
      color: '#8d99a8',
    },
  },
};

/**
 * 获取主题配置
 */
export function getChartTheme(mode: 'light' | 'dark'): EChartsOption {
  return mode === 'dark' ? darkTheme : lightTheme;
}

/**
 * 获取调色板
 */
export function getChartPalette(mode: 'light' | 'dark'): string[] {
  return mode === 'dark' ? darkPalette : lightPalette;
}

/**
 * 渐变色生成
 */
export function createGradient(
  color: string,
  direction: 'vertical' | 'horizontal' = 'vertical'
): {
  type: 'linear';
  x: number;
  y: number;
  x2: number;
  y2: number;
  colorStops: Array<{ offset: number; color: string }>;
} {
  return {
    type: 'linear',
    x: 0,
    y: 0,
    x2: direction === 'horizontal' ? 1 : 0,
    y2: direction === 'vertical' ? 1 : 0,
    colorStops: [
      { offset: 0, color: color },
      { offset: 1, color: `${color}33` }, // 20% opacity
    ],
  };
}

/**
 * 区域填充样式
 */
export function createAreaStyle(color: string): {
  color: ReturnType<typeof createGradient>;
} {
  return {
    color: createGradient(color),
  };
}
