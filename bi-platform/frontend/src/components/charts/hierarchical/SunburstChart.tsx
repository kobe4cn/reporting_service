/**
 * 旭日图组件
 * 用于展示层级数据的环形分布
 */

import React, { useMemo } from 'react';
import type { EChartsOption } from 'echarts';
import { BaseChart } from '../BaseChart';

export interface SunburstDataItem {
  name: string;
  value?: number;
  children?: SunburstDataItem[];
  itemStyle?: {
    color?: string;
  };
}

export interface SunburstChartProps {
  data: SunburstDataItem[];
  title?: string;
  height?: number | string;
  loading?: boolean;
  showLabels?: boolean;
  radius?: [string, string];
  highlightPolicy?: 'descendant' | 'ancestor' | 'self' | 'none';
  sort?: 'desc' | 'asc' | null;
  onNodeClick?: (node: SunburstDataItem, path: string[]) => void;
}

export function SunburstChart({
  data,
  title,
  height = 400,
  loading = false,
  showLabels = true,
  radius = ['15%', '80%'],
  highlightPolicy = 'ancestor',
  sort = 'desc',
  onNodeClick,
}: SunburstChartProps) {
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
          const { name, value, treePathInfo } = params;
          const path = treePathInfo
            ?.map((item: any) => item.name)
            .filter((name: string) => name)
            .join(' > ') || name;
          return `
            <div style="padding: 8px;">
              <div style="font-weight: 600; margin-bottom: 4px;">${path}</div>
              ${value !== undefined ? `<div>值: ${value.toLocaleString()}</div>` : ''}
            </div>
          `;
        },
      },
      series: [
        {
          type: 'sunburst',
          data,
          radius,
          sort: sort ?? undefined,
          emphasis: {
            focus: highlightPolicy,
          },
          label: {
            show: showLabels,
            rotate: 'radial',
            minAngle: 15,
            formatter: (params: any) => {
              // 只显示足够大的扇区标签
              if (params.value && params.percent && params.percent > 3) {
                return params.name;
              }
              return '';
            },
          },
          itemStyle: {
            borderWidth: 1,
            borderColor: '#fff',
          },
          levels: [
            {},
            {
              r0: '15%',
              r: '35%',
              itemStyle: {
                borderWidth: 2,
              },
              label: {
                rotate: 'tangential',
              },
            },
            {
              r0: '35%',
              r: '55%',
              label: {
                align: 'right',
              },
            },
            {
              r0: '55%',
              r: '70%',
              label: {
                position: 'outside',
                padding: 3,
                silent: false,
              },
              itemStyle: {
                borderWidth: 3,
              },
            },
            {
              r0: '70%',
              r: '80%',
              label: {
                position: 'outside',
                padding: 3,
              },
            },
          ],
        },
      ],
    };
  }, [data, title, showLabels, radius, highlightPolicy, sort]);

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
