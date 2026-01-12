/**
 * 地理热力图组件
 * 用于在地图上展示热力分布
 */

import React, { useMemo, useEffect } from 'react';
import * as echarts from 'echarts';
import type { EChartsOption } from 'echarts';
import { BaseChart } from '../BaseChart';

export interface HeatmapGeoDataItem {
  name?: string;
  value: [number, number, number]; // [经度, 纬度, 热力值]
}

export interface HeatmapGeoChartProps {
  data: HeatmapGeoDataItem[];
  mapName: string;
  geoJson?: any;
  title?: string;
  height?: number | string;
  loading?: boolean;
  blurSize?: number;
  pointSize?: number;
  minOpacity?: number;
  maxOpacity?: number;
  colorRange?: string[];
  roam?: boolean | 'scale' | 'move';
  zoom?: number;
  center?: [number, number];
}

export function HeatmapGeoChart({
  data,
  mapName,
  geoJson,
  title,
  height = 400,
  loading = false,
  blurSize = 20,
  pointSize = 10,
  minOpacity = 0.2,
  maxOpacity = 0.8,
  colorRange = ['#313695', '#4575b4', '#74add1', '#abd9e9', '#e0f3f8', '#ffffbf', '#fee090', '#fdae61', '#f46d43', '#d73027', '#a50026'],
  roam = true,
  zoom = 1,
  center,
}: HeatmapGeoChartProps) {
  // 注册地图数据
  useEffect(() => {
    if (geoJson && mapName) {
      echarts.registerMap(mapName, geoJson);
    }
  }, [mapName, geoJson]);

  // 计算数据范围
  const dataRange = useMemo(() => {
    const values = data.map(d => d.value[2]);
    return {
      min: Math.min(...values, 0),
      max: Math.max(...values, 100),
    };
  }, [data]);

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
          const { value } = params;
          if (!value) return '';
          return `
            <div style="padding: 8px;">
              <div>经度: ${value[0]?.toFixed(4)}</div>
              <div>纬度: ${value[1]?.toFixed(4)}</div>
              <div>热力值: ${value[2]?.toLocaleString()}</div>
            </div>
          `;
        },
      },
      visualMap: {
        show: true,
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
      geo: {
        map: mapName,
        roam,
        zoom,
        center,
        label: {
          show: false,
        },
        emphasis: {
          label: {
            show: false,
          },
          itemStyle: {
            areaColor: 'transparent',
          },
        },
        itemStyle: {
          borderColor: '#ccc',
          borderWidth: 0.5,
          areaColor: '#f7f7f7',
        },
      },
      series: [
        {
          type: 'heatmap',
          coordinateSystem: 'geo',
          data: data.map(item => item.value),
          blurSize,
          pointSize,
          minOpacity,
          maxOpacity,
        },
      ],
    };
  }, [data, mapName, title, dataRange, colorRange, blurSize, pointSize, minOpacity, maxOpacity, roam, zoom, center]);

  return (
    <BaseChart
      option={option}
      height={height}
      loading={loading}
    />
  );
}
