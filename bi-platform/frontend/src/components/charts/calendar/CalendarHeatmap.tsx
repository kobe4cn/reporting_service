/**
 * 日历热力图组件
 * 用于展示时间维度上的数据分布
 */

import React, { useMemo } from 'react';
import type { EChartsOption } from 'echarts';
import { BaseChart } from '../BaseChart';

export interface CalendarDataItem {
  date: string;  // YYYY-MM-DD 格式
  value: number;
}

export interface CalendarHeatmapProps {
  data: CalendarDataItem[];
  year?: number | number[];  // 显示的年份，默认从数据推断
  title?: string;
  height?: number | string;
  loading?: boolean;
  colorRange?: string[];
  cellSize?: number | [number, number];
  orient?: 'horizontal' | 'vertical';
  showMonthLabel?: boolean;
  showDayLabel?: boolean;
  onCellClick?: (item: CalendarDataItem) => void;
}

export function CalendarHeatmap({
  data,
  year,
  title,
  height = 200,
  loading = false,
  colorRange = ['#ebedf0', '#c6e48b', '#7bc96f', '#239a3b', '#196127'],
  cellSize = 13,
  orient = 'horizontal',
  showMonthLabel = true,
  showDayLabel = true,
  onCellClick,
}: CalendarHeatmapProps) {
  // 计算年份范围
  const years = useMemo(() => {
    if (year) {
      return Array.isArray(year) ? year : [year];
    }
    const yearsSet = new Set(data.map(d => parseInt(d.date.split('-')[0])));
    return Array.from(yearsSet).sort();
  }, [data, year]);

  // 计算数据范围
  const dataRange = useMemo(() => {
    const values = data.map(d => d.value);
    return {
      min: Math.min(...values, 0),
      max: Math.max(...values, 1),
    };
  }, [data]);

  const option: EChartsOption = useMemo(() => {
    const calendarHeight = typeof height === 'number' ? height : 200;
    const calendarConfigs = years.map((y, index) => ({
      top: title ? 60 + index * (calendarHeight - 30) : 30 + index * (calendarHeight - 30),
      left: 50,
      right: 30,
      cellSize,
      range: y,
      orient,
      itemStyle: {
        borderWidth: 0.5,
        borderColor: '#fff',
      },
      splitLine: {
        show: true,
        lineStyle: {
          color: '#ccc',
          width: 1,
        },
      },
      yearLabel: {
        show: years.length > 1,
        position: orient === 'horizontal' ? 'left' : 'top',
      },
      monthLabel: {
        show: showMonthLabel,
        nameMap: 'ZH',
      },
      dayLabel: {
        show: showDayLabel,
        nameMap: 'ZH',
        firstDay: 1,
      },
    }));

    const seriesConfigs = years.map((y, index) => ({
      type: 'heatmap',
      coordinateSystem: 'calendar',
      calendarIndex: index,
      data: data
        .filter(d => d.date.startsWith(String(y)))
        .map(d => [d.date, d.value]),
    }));

    return {
      title: title ? {
        text: title,
        left: 'center',
        textStyle: { fontSize: 14, fontWeight: 500 },
      } : undefined,
      tooltip: {
        trigger: 'item',
        formatter: (params: any) => {
          const [date, value] = params.data;
          return `
            <div style="padding: 8px;">
              <div style="font-weight: 600; margin-bottom: 4px;">${date}</div>
              <div>值: ${value.toLocaleString()}</div>
            </div>
          `;
        },
      },
      visualMap: {
        type: 'continuous',
        min: dataRange.min,
        max: dataRange.max,
        calculable: true,
        orient: 'horizontal',
        left: 'center',
        bottom: 0,
        inRange: {
          color: colorRange,
        },
      },
      calendar: calendarConfigs,
      series: seriesConfigs,
    } as EChartsOption;
  }, [data, years, title, colorRange, cellSize, orient, showMonthLabel, showDayLabel, dataRange, height]);

  const handleEvents = useMemo(() => {
    if (!onCellClick) return undefined;
    return {
      click: (params: any) => {
        if (params.data) {
          const [date, value] = params.data;
          onCellClick({ date, value });
        }
      },
    };
  }, [onCellClick]);

  // 计算实际高度
  const actualHeight = typeof height === 'number'
    ? height * years.length
    : height;

  return (
    <BaseChart option={option} height={actualHeight} loading={loading} onEvents={handleEvents} />
  );
}
