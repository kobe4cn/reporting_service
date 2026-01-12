/**
 * 水球图组件
 * 用于展示百分比和进度
 * 注意：需要安装 echarts-liquidfill 扩展
 */

import React, { useMemo } from 'react';
import * as echarts from 'echarts';
import 'echarts-liquidfill';
import type { EChartsOption } from 'echarts';
import { BaseChart } from '../BaseChart';

export interface LiquidFillChartProps {
  value: number | number[];  // 0-1 的百分比值，支持多个波浪
  title?: string;
  height?: number | string;
  loading?: boolean;
  shape?: 'circle' | 'rect' | 'roundRect' | 'triangle' | 'diamond' | 'pin' | 'arrow';
  color?: string | string[];
  backgroundColor?: string;
  borderColor?: string;
  borderWidth?: number;
  waveAnimation?: boolean;
  animationDuration?: number;
  showLabel?: boolean;
  labelFontSize?: number;
  labelColor?: string;
  formatter?: (value: number) => string;
  onClick?: (value: number) => void;
}

export function LiquidFillChart({
  value,
  title,
  height = 300,
  loading = false,
  shape = 'circle',
  color = ['#1890ff', '#40a9ff', '#69c0ff'],
  backgroundColor = 'rgba(255, 255, 255, 0.1)',
  borderColor = '#1890ff',
  borderWidth = 2,
  waveAnimation = true,
  animationDuration = 2000,
  showLabel = true,
  labelFontSize = 36,
  labelColor = '#1890ff',
  formatter,
  onClick,
}: LiquidFillChartProps) {
  const values = Array.isArray(value) ? value : [value];
  const colors = Array.isArray(color) ? color : [color];

  const option: EChartsOption = useMemo(() => {
    const defaultFormatter = (v: number) => `${(v * 100).toFixed(0)}%`;

    return {
      title: title ? {
        text: title,
        left: 'center',
        top: 10,
        textStyle: { fontSize: 14, fontWeight: 500 },
      } : undefined,
      series: [
        {
          type: 'liquidFill',
          data: values.map((v, i) => ({
            value: v,
            itemStyle: {
              color: colors[i % colors.length],
            },
          })),
          shape,
          radius: '80%',
          center: ['50%', '50%'],
          backgroundStyle: {
            color: backgroundColor,
            borderColor,
            borderWidth,
          },
          outline: {
            show: true,
            borderDistance: 4,
            itemStyle: {
              borderColor,
              borderWidth,
            },
          },
          label: {
            show: showLabel,
            fontSize: labelFontSize,
            fontWeight: 'bold',
            color: labelColor,
            insideColor: '#fff',
            formatter: formatter || defaultFormatter,
          },
          waveAnimation,
          animationDuration,
          animationDurationUpdate: animationDuration,
          amplitude: 10,
          waveLength: '80%',
        },
      ],
    } as EChartsOption;
  }, [values, title, shape, colors, backgroundColor, borderColor, borderWidth, waveAnimation, animationDuration, showLabel, labelFontSize, labelColor, formatter]);

  const handleEvents = useMemo(() => {
    if (!onClick) return undefined;
    return {
      click: () => {
        onClick(values[0]);
      },
    };
  }, [onClick, values]);

  return (
    <BaseChart option={option} height={height} loading={loading} onEvents={handleEvents} />
  );
}
