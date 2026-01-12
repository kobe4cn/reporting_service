/**
 * 地理散点图组件
 * 用于在地图上展示散点数据
 */

import React, { useMemo, useEffect } from 'react';
import * as echarts from 'echarts';
import type { EChartsOption } from 'echarts';
import { BaseChart } from '../BaseChart';

export interface ScatterMapDataItem {
  name: string;
  value: [number, number, number]; // [经度, 纬度, 值]
  itemStyle?: {
    color?: string;
  };
}

export interface ScatterMapChartProps {
  data: ScatterMapDataItem[];
  mapName: string;
  geoJson?: any;
  title?: string;
  height?: number | string;
  loading?: boolean;
  symbolSize?: number | ((value: number) => number);
  symbolColor?: string;
  showEffectScatter?: boolean;
  roam?: boolean | 'scale' | 'move';
  zoom?: number;
  center?: [number, number];
  onPointClick?: (point: ScatterMapDataItem) => void;
}

export function ScatterMapChart({
  data,
  mapName,
  geoJson,
  title,
  height = 400,
  loading = false,
  symbolSize = 10,
  symbolColor = '#1890ff',
  showEffectScatter = false,
  roam = true,
  zoom = 1,
  center,
  onPointClick,
}: ScatterMapChartProps) {
  // 注册地图数据
  useEffect(() => {
    if (geoJson && mapName) {
      echarts.registerMap(mapName, geoJson);
    }
  }, [mapName, geoJson]);

  // 计算散点大小
  const getSymbolSize = useMemo(() => {
    if (typeof symbolSize === 'function') {
      return symbolSize;
    }
    // 根据值动态计算大小
    const values = data.map(d => d.value[2]);
    const maxValue = Math.max(...values, 1);
    return (val: number[]) => {
      const size = (val[2] / maxValue) * 30 + 5;
      return Math.min(size, 50);
    };
  }, [data, symbolSize]);

  const option: EChartsOption = useMemo(() => {
    const seriesType = showEffectScatter ? 'effectScatter' : 'scatter';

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
              <div>经度: ${value[0]?.toFixed(4)}</div>
              <div>纬度: ${value[1]?.toFixed(4)}</div>
              <div>值: ${value[2]?.toLocaleString()}</div>
            </div>
          `;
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
            areaColor: '#eee',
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
          type: seriesType,
          coordinateSystem: 'geo',
          data: data.map(item => ({
            name: item.name,
            value: item.value,
            itemStyle: item.itemStyle,
          })),
          symbolSize: typeof symbolSize === 'number' ? symbolSize : getSymbolSize,
          itemStyle: {
            color: symbolColor,
            shadowBlur: 10,
            shadowColor: 'rgba(0, 0, 0, 0.3)',
          },
          ...(showEffectScatter ? {
            rippleEffect: {
              brushType: 'stroke',
              scale: 3,
            },
          } : {}),
          emphasis: {
            itemStyle: {
              color: '#ff4d4f',
            },
          },
        },
      ],
    };
  }, [data, mapName, title, roam, zoom, center, symbolSize, symbolColor, showEffectScatter, getSymbolSize]);

  const handleEvents = useMemo(() => {
    if (!onPointClick) return undefined;
    return {
      click: (params: any) => {
        if (params.data) {
          onPointClick({
            name: params.data.name,
            value: params.data.value,
            itemStyle: params.data.itemStyle,
          });
        }
      },
    };
  }, [onPointClick]);

  return (
    <BaseChart
      option={option}
      height={height}
      loading={loading}
      onEvents={handleEvents}
    />
  );
}
