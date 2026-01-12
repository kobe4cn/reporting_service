/**
 * 树图组件
 * 用于展示层级数据的占比分布
 */

import React, { useMemo } from 'react';
import type { EChartsOption } from 'echarts';
import { BaseChart } from '../BaseChart';

export interface TreemapDataItem {
  name: string;
  value: number;
  children?: TreemapDataItem[];
  itemStyle?: {
    color?: string;
  };
}

export interface TreemapChartProps {
  data: TreemapDataItem[];
  title?: string;
  height?: number | string;
  loading?: boolean;
  showBreadcrumb?: boolean;
  leafDepth?: number;
  colorSaturation?: [number, number];
  visibleMin?: number;
  onNodeClick?: (node: TreemapDataItem, path: string[]) => void;
}

export function TreemapChart({
  data,
  title,
  height = 400,
  loading = false,
  showBreadcrumb = true,
  leafDepth = 1,
  colorSaturation = [0.35, 0.5],
  visibleMin = 10,
  onNodeClick,
}: TreemapChartProps) {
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
        formatter: (info: any) => {
          const { name, value, treePathInfo } = info;
          const path = treePathInfo
            .map((item: any) => item.name)
            .filter((name: string) => name)
            .join(' / ');
          return `
            <div style="padding: 8px;">
              <div style="font-weight: 600; margin-bottom: 4px;">${path || name}</div>
              <div>值: ${typeof value === 'number' ? value.toLocaleString() : value}</div>
            </div>
          `;
        },
      },
      series: [
        {
          type: 'treemap',
          data,
          leafDepth,
          visibleMin,
          roam: false,
          nodeClick: 'zoomToNode',
          breadcrumb: {
            show: showBreadcrumb,
            left: 'center',
            top: 'bottom',
            itemStyle: {
              borderWidth: 0,
            },
          },
          label: {
            show: true,
            formatter: '{b}',
            fontSize: 12,
          },
          upperLabel: {
            show: true,
            height: 30,
            formatter: '{b}',
          },
          itemStyle: {
            borderColor: '#fff',
            borderWidth: 2,
            gapWidth: 2,
          },
          levels: [
            {
              itemStyle: {
                borderColor: '#999',
                borderWidth: 4,
                gapWidth: 4,
              },
            },
            {
              colorSaturation,
              itemStyle: {
                borderColorSaturation: 0.7,
                gapWidth: 2,
                borderWidth: 2,
              },
            },
            {
              colorSaturation,
              itemStyle: {
                borderColorSaturation: 0.6,
                gapWidth: 1,
              },
            },
            {
              colorSaturation,
            },
          ],
        },
      ],
    };
  }, [data, title, showBreadcrumb, leafDepth, colorSaturation, visibleMin]);

  const handleEvents = useMemo(() => {
    if (!onNodeClick) return undefined;
    return {
      click: (params: any) => {
        if (params.data) {
          const path = params.treePathInfo?.map((item: any) => item.name) || [];
          onNodeClick(params.data, path);
        }
      },
    };
  }, [onNodeClick]);

  return (
    <BaseChart
      option={option}
      height={height}
      loading={loading}
      onEvents={handleEvents}
    />
  );
}
