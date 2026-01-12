/**
 * 地图图表组件
 * 用于地理数据可视化
 * 注意：需要注册地图数据才能使用
 */

import React, { useMemo, useEffect } from 'react';
import * as echarts from 'echarts';
import type { EChartsOption } from 'echarts';
import { BaseChart } from '../BaseChart';

export interface MapDataItem {
  name: string;
  value: number;
  itemStyle?: {
    color?: string;
  };
}

export interface MapChartProps {
  data: MapDataItem[];
  mapName: string;
  geoJson?: any;
  title?: string;
  height?: number | string;
  loading?: boolean;
  visualMapMin?: number;
  visualMapMax?: number;
  colorRange?: string[];
  showLabel?: boolean;
  roam?: boolean | 'scale' | 'move';
  zoom?: number;
  center?: [number, number];
  onRegionClick?: (region: MapDataItem) => void;
}

export function MapChart({
  data,
  mapName,
  geoJson,
  title,
  height = 400,
  loading = false,
  visualMapMin,
  visualMapMax,
  colorRange = ['#e0f7fa', '#006064'],
  showLabel = true,
  roam = true,
  zoom = 1,
  center,
  onRegionClick,
}: MapChartProps) {
  // 注册地图数据
  useEffect(() => {
    if (geoJson && mapName) {
      echarts.registerMap(mapName, geoJson);
    }
  }, [mapName, geoJson]);

  // 计算数据范围
  const dataRange = useMemo(() => {
    const values = data.map(d => d.value);
    return {
      min: visualMapMin ?? Math.min(...values, 0),
      max: visualMapMax ?? Math.max(...values, 100),
    };
  }, [data, visualMapMin, visualMapMax]);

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
        trigger: 'item',
        formatter: (params: any) => {
          const { name, value } = params;
          return `
            <div style="padding: 8px;">
              <div style="font-weight: 600; margin-bottom: 4px;">${name}</div>
              <div>值: ${value !== undefined ? value.toLocaleString() : '-'}</div>
            </div>
          `;
        },
      },
      visualMap: {
        type: 'continuous',
        min: dataRange.min,
        max: dataRange.max,
        left: 'left',
        top: 'bottom',
        text: ['高', '低'],
        calculable: true,
        inRange: {
          color: colorRange,
        },
      },
      series: [
        {
          type: 'map',
          map: mapName,
          data,
          roam,
          zoom,
          center,
          label: {
            show: showLabel,
            fontSize: 10,
          },
          emphasis: {
            label: {
              show: true,
              fontSize: 12,
              fontWeight: 'bold',
            },
            itemStyle: {
              areaColor: '#ffd666',
            },
          },
          itemStyle: {
            borderColor: '#fff',
            borderWidth: 1,
          },
          select: {
            label: {
              show: true,
            },
            itemStyle: {
              areaColor: '#1890ff',
            },
          },
        },
      ],
    };
  }, [data, mapName, title, dataRange, colorRange, showLabel, roam, zoom, center]);

  const handleEvents = useMemo(() => {
    if (!onRegionClick) return undefined;
    return {
      click: (params: any) => {
        if (params.data) {
          onRegionClick(params.data);
        }
      },
    };
  }, [onRegionClick]);

  return (
    <BaseChart
      option={option}
      height={height}
      loading={loading}
      onEvents={handleEvents}
    />
  );
}
