/**
 * K线图组件
 * 用于展示金融数据的开盘、收盘、最高、最低价格
 */

import React, { useMemo } from 'react';
import type { EChartsOption } from 'echarts';
import { BaseChart } from '../BaseChart';

export interface CandlestickDataItem {
  date: string;
  open: number;
  close: number;
  low: number;
  high: number;
  volume?: number;
}

export interface CandlestickChartProps {
  data: CandlestickDataItem[];
  title?: string;
  height?: number | string;
  loading?: boolean;
  showVolume?: boolean;
  showMA?: number[];  // 移动平均线周期，如 [5, 10, 20]
  upColor?: string;
  downColor?: string;
  onDataPointClick?: (item: CandlestickDataItem) => void;
}

// 计算移动平均线
function calculateMA(data: number[], period: number): (number | null)[] {
  const result: (number | null)[] = [];
  for (let i = 0; i < data.length; i++) {
    if (i < period - 1) {
      result.push(null);
    } else {
      const sum = data.slice(i - period + 1, i + 1).reduce((a, b) => a + b, 0);
      result.push(sum / period);
    }
  }
  return result;
}

export function CandlestickChart({
  data,
  title,
  height = 500,
  loading = false,
  showVolume = true,
  showMA = [5, 10, 20],
  upColor = '#ec0000',
  downColor = '#00da3c',
  onDataPointClick,
}: CandlestickChartProps) {
  const processedData = useMemo(() => {
    const dates = data.map(d => d.date);
    const ohlc = data.map(d => [d.open, d.close, d.low, d.high]);
    const volumes = data.map(d => d.volume || 0);
    const closes = data.map(d => d.close);

    const maLines = showMA.map(period => ({
      period,
      data: calculateMA(closes, period),
    }));

    return { dates, ohlc, volumes, closes, maLines };
  }, [data, showMA]);

  const option: EChartsOption = useMemo(() => {
    const maColors = ['#5470c6', '#91cc75', '#fac858', '#ee6666', '#73c0de'];

    const gridConfig = showVolume
      ? [
          { left: '10%', right: '8%', top: '10%', height: '50%' },
          { left: '10%', right: '8%', top: '68%', height: '16%' },
        ]
      : [{ left: '10%', right: '8%', top: '10%', height: '70%' }];

    const xAxisConfig = showVolume
      ? [
          { type: 'category' as const, data: processedData.dates, gridIndex: 0, boundaryGap: false },
          { type: 'category' as const, data: processedData.dates, gridIndex: 1, boundaryGap: false },
        ]
      : [{ type: 'category' as const, data: processedData.dates, boundaryGap: false }];

    const yAxisConfig = showVolume
      ? [
          { scale: true, gridIndex: 0, splitArea: { show: true } },
          { scale: true, gridIndex: 1, splitNumber: 2, axisLabel: { show: false } },
        ]
      : [{ scale: true, splitArea: { show: true } }];

    const series: any[] = [
      {
        name: 'K线',
        type: 'candlestick',
        data: processedData.ohlc,
        itemStyle: {
          color: upColor,
          color0: downColor,
          borderColor: upColor,
          borderColor0: downColor,
        },
      },
    ];

    // 添加移动平均线
    processedData.maLines.forEach((ma, index) => {
      series.push({
        name: `MA${ma.period}`,
        type: 'line',
        data: ma.data,
        smooth: true,
        showSymbol: false,
        lineStyle: {
          width: 1,
          color: maColors[index % maColors.length],
        },
      });
    });

    // 添加成交量
    if (showVolume) {
      series.push({
        name: '成交量',
        type: 'bar',
        xAxisIndex: 1,
        yAxisIndex: 1,
        data: processedData.volumes.map((vol, i) => ({
          value: vol,
          itemStyle: {
            color: processedData.ohlc[i][1] >= processedData.ohlc[i][0] ? upColor : downColor,
          },
        })),
      });
    }

    return {
      title: title ? {
        text: title,
        left: 'center',
        textStyle: { fontSize: 14, fontWeight: 500 },
      } : undefined,
      tooltip: {
        trigger: 'axis',
        axisPointer: { type: 'cross' },
        formatter: (params: any) => {
          const candleParam = params.find((p: any) => p.seriesType === 'candlestick');
          if (!candleParam) return '';
          const d = data[candleParam.dataIndex];
          let content = `
            <div style="padding: 8px;">
              <div style="font-weight: 600; margin-bottom: 8px;">${d.date}</div>
              <div>开盘: ${d.open.toFixed(2)}</div>
              <div>收盘: ${d.close.toFixed(2)}</div>
              <div>最高: ${d.high.toFixed(2)}</div>
              <div>最低: ${d.low.toFixed(2)}</div>
          `;
          if (d.volume !== undefined) {
            content += `<div>成交量: ${d.volume.toLocaleString()}</div>`;
          }
          // 添加MA值
          params.filter((p: any) => p.seriesName.startsWith('MA')).forEach((p: any) => {
            if (p.value !== null) {
              content += `<div>${p.seriesName}: ${p.value.toFixed(2)}</div>`;
            }
          });
          content += '</div>';
          return content;
        },
      },
      legend: {
        data: ['K线', ...processedData.maLines.map(ma => `MA${ma.period}`)],
        top: 'bottom',
      },
      grid: gridConfig,
      xAxis: xAxisConfig,
      yAxis: yAxisConfig,
      dataZoom: [
        { type: 'inside', xAxisIndex: showVolume ? [0, 1] : [0], start: 50, end: 100 },
        { type: 'slider', xAxisIndex: showVolume ? [0, 1] : [0], start: 50, end: 100, top: showVolume ? '88%' : '85%' },
      ],
      series,
    };
  }, [processedData, title, showVolume, upColor, downColor, data]);

  const handleEvents = useMemo(() => {
    if (!onDataPointClick) return undefined;
    return {
      click: (params: any) => {
        if (params.seriesType === 'candlestick') {
          onDataPointClick(data[params.dataIndex]);
        }
      },
    };
  }, [onDataPointClick, data]);

  return (
    <BaseChart option={option} height={height} loading={loading} onEvents={handleEvents} />
  );
}
