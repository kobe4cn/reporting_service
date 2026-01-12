/**
 * 词云图组件
 * 用于展示文本关键词的频率分布
 * 注意：需要安装 echarts-wordcloud 扩展
 */

import React, { useMemo, useEffect } from 'react';
import * as echarts from 'echarts';
import 'echarts-wordcloud';
import type { EChartsOption } from 'echarts';
import { BaseChart } from '../BaseChart';

export interface WordCloudDataItem {
  name: string;
  value: number;
  textStyle?: {
    color?: string;
  };
}

export interface WordCloudChartProps {
  data: WordCloudDataItem[];
  title?: string;
  height?: number | string;
  loading?: boolean;
  shape?: 'circle' | 'cardioid' | 'diamond' | 'triangle' | 'star' | 'pentagon';
  sizeRange?: [number, number];
  rotationRange?: [number, number];
  gridSize?: number;
  colorPalette?: string[];
  maskImage?: string;
  onWordClick?: (word: WordCloudDataItem) => void;
}

export function WordCloudChart({
  data,
  title,
  height = 400,
  loading = false,
  shape = 'circle',
  sizeRange = [12, 60],
  rotationRange = [-45, 45],
  gridSize = 8,
  colorPalette = ['#1890ff', '#52c41a', '#faad14', '#f5222d', '#722ed1', '#13c2c2', '#eb2f96'],
  maskImage,
  onWordClick,
}: WordCloudChartProps) {
  const option: EChartsOption = useMemo(() => {
    return {
      title: title ? {
        text: title,
        left: 'center',
        textStyle: { fontSize: 14, fontWeight: 500 },
      } : undefined,
      tooltip: {
        trigger: 'item',
        formatter: (params: any) => {
          return `
            <div style="padding: 8px;">
              <div style="font-weight: 600;">${params.name}</div>
              <div>频次: ${params.value.toLocaleString()}</div>
            </div>
          `;
        },
      },
      series: [
        {
          type: 'wordCloud',
          shape,
          left: 'center',
          top: 'center',
          width: '90%',
          height: '90%',
          sizeRange,
          rotationRange,
          rotationStep: 15,
          gridSize,
          drawOutOfBound: false,
          layoutAnimation: true,
          textStyle: {
            fontFamily: 'sans-serif',
            fontWeight: 'bold',
            color: () => {
              return colorPalette[Math.floor(Math.random() * colorPalette.length)];
            },
          },
          emphasis: {
            focus: 'self',
            textStyle: {
              textShadowBlur: 10,
              textShadowColor: '#333',
            },
          },
          data: data.map(item => ({
            name: item.name,
            value: item.value,
            textStyle: item.textStyle,
          })),
        },
      ],
    } as EChartsOption;
  }, [data, title, shape, sizeRange, rotationRange, gridSize, colorPalette]);

  const handleEvents = useMemo(() => {
    if (!onWordClick) return undefined;
    return {
      click: (params: any) => {
        onWordClick({ name: params.name, value: params.value });
      },
    };
  }, [onWordClick]);

  return (
    <BaseChart option={option} height={height} loading={loading} onEvents={handleEvents} />
  );
}
