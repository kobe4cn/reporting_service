/**
 * 直方图组件
 * 用于展示数据分布的频率
 */

import React, { useMemo } from 'react';
import type { EChartsOption } from 'echarts';
import { BaseChart } from '../BaseChart';

export interface HistogramChartProps {
  data: number[];
  title?: string;
  height?: number | string;
  loading?: boolean;
  bins?: number;
  color?: string;
  showDensityCurve?: boolean;
  densityColor?: string;
  xAxisName?: string;
  yAxisName?: string;
  onBinClick?: (range: { min: number; max: number; count: number }) => void;
}

// 计算直方图的 bins
function calculateHistogramBins(
  data: number[],
  numBins: number
): Array<{ min: number; max: number; count: number }> {
  if (data.length === 0) return [];

  const min = Math.min(...data);
  const max = Math.max(...data);
  const binWidth = (max - min) / numBins;

  const bins: Array<{ min: number; max: number; count: number }> = [];

  for (let i = 0; i < numBins; i++) {
    const binMin = min + i * binWidth;
    const binMax = min + (i + 1) * binWidth;
    bins.push({
      min: binMin,
      max: binMax,
      count: 0,
    });
  }

  // 计算每个 bin 的数量
  data.forEach(value => {
    const binIndex = Math.min(Math.floor((value - min) / binWidth), numBins - 1);
    if (binIndex >= 0 && binIndex < numBins) {
      bins[binIndex].count++;
    }
  });

  return bins;
}

// 计算正态分布曲线
function calculateDensityCurve(
  data: number[],
  bins: Array<{ min: number; max: number; count: number }>,
  points: number = 100
): Array<[number, number]> {
  const n = data.length;
  const mean = data.reduce((a, b) => a + b, 0) / n;
  const variance = data.reduce((sum, val) => sum + Math.pow(val - mean, 2), 0) / n;
  const stdDev = Math.sqrt(variance);

  const minX = bins[0].min;
  const maxX = bins[bins.length - 1].max;
  const step = (maxX - minX) / points;
  const binWidth = bins[0].max - bins[0].min;

  const result: Array<[number, number]> = [];

  for (let i = 0; i <= points; i++) {
    const x = minX + i * step;
    // 正态分布概率密度函数
    const pdf = (1 / (stdDev * Math.sqrt(2 * Math.PI))) *
      Math.exp(-0.5 * Math.pow((x - mean) / stdDev, 2));
    // 将概率密度转换为频数（与直方图同量级）
    const y = pdf * n * binWidth;
    result.push([x, y]);
  }

  return result;
}

export function HistogramChart({
  data,
  title,
  height = 400,
  loading = false,
  bins: numBins = 10,
  color = '#5470c6',
  showDensityCurve = false,
  densityColor = '#ff7875',
  xAxisName,
  yAxisName = '频数',
  onBinClick,
}: HistogramChartProps) {
  // 计算直方图数据
  const histogramData = useMemo(() => {
    return calculateHistogramBins(data, numBins);
  }, [data, numBins]);

  // 计算密度曲线
  const densityCurveData = useMemo(() => {
    if (!showDensityCurve || histogramData.length === 0) return [];
    return calculateDensityCurve(data, histogramData);
  }, [data, histogramData, showDensityCurve]);

  const option: EChartsOption = useMemo(() => {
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
          type: 'shadow',
        },
        formatter: (params: any) => {
          const barParam = params.find((p: any) => p.seriesType === 'bar');
          if (!barParam) return '';
          const bin = histogramData[barParam.dataIndex];
          return `
            <div style="padding: 8px;">
              <div style="font-weight: 600; margin-bottom: 4px;">
                [${bin.min.toFixed(2)}, ${bin.max.toFixed(2)})
              </div>
              <div>频数: ${bin.count}</div>
              <div>占比: ${((bin.count / data.length) * 100).toFixed(1)}%</div>
            </div>
          `;
        },
      },
      grid: {
        left: '3%',
        right: '4%',
        bottom: '10%',
        containLabel: true,
      },
      xAxis: {
        type: 'category',
        data: histogramData.map(bin => `${bin.min.toFixed(1)}`),
        name: xAxisName,
        axisLabel: {
          rotate: 30,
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
      series: [
        {
          name: 'frequency',
          type: 'bar',
          data: histogramData.map(bin => bin.count),
          barWidth: '90%',
          itemStyle: {
            color,
            borderRadius: [2, 2, 0, 0],
          },
        },
        ...(showDensityCurve ? [{
          name: 'density',
          type: 'line' as const,
          data: densityCurveData,
          smooth: true,
          symbol: 'none',
          lineStyle: {
            color: densityColor,
            width: 2,
          },
          xAxisIndex: 0,
          // 使用原始值作为 x 轴
          encode: {
            x: 0,
            y: 1,
          },
        }] : []),
      ],
    };
  }, [histogramData, densityCurveData, title, color, showDensityCurve, densityColor, xAxisName, yAxisName, data.length]);

  const handleEvents = useMemo(() => {
    if (!onBinClick) return undefined;
    return {
      click: (params: any) => {
        if (params.seriesType === 'bar') {
          const bin = histogramData[params.dataIndex];
          onBinClick(bin);
        }
      },
    };
  }, [onBinClick, histogramData]);

  return (
    <BaseChart
      option={option}
      height={height}
      loading={loading}
      onEvents={handleEvents}
    />
  );
}
