/**
 * 桑基图组件
 * 用于展示数据流向和转化关系
 */

import React, { useMemo } from 'react';
import type { EChartsOption } from 'echarts';
import { BaseChart } from '../BaseChart';

export interface SankeyNode {
  name: string;
  value?: number;
  depth?: number;
  itemStyle?: {
    color?: string;
  };
}

export interface SankeyLink {
  source: string;
  target: string;
  value: number;
  lineStyle?: {
    color?: string;
    opacity?: number;
  };
}

export interface SankeyChartProps {
  nodes: SankeyNode[];
  links: SankeyLink[];
  title?: string;
  height?: number | string;
  loading?: boolean;
  orient?: 'horizontal' | 'vertical';
  nodeWidth?: number;
  nodeGap?: number;
  draggable?: boolean;
  showLabels?: boolean;
  labelPosition?: 'left' | 'right' | 'top' | 'bottom' | 'inside';
  focusNodeAdjacency?: boolean;
  onNodeClick?: (node: SankeyNode) => void;
  onLinkClick?: (link: SankeyLink) => void;
}

export function SankeyChart({
  nodes,
  links,
  title,
  height = 400,
  loading = false,
  orient = 'horizontal',
  nodeWidth = 20,
  nodeGap = 8,
  draggable = true,
  showLabels = true,
  labelPosition = 'right',
  focusNodeAdjacency = true,
  onNodeClick,
  onLinkClick,
}: SankeyChartProps) {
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
        triggerOn: 'mousemove',
        formatter: (params: any) => {
          if (params.dataType === 'edge') {
            return `
              <div style="padding: 8px;">
                <div style="font-weight: 600; margin-bottom: 4px;">
                  ${params.data.source} → ${params.data.target}
                </div>
                <div>流量: ${params.data.value.toLocaleString()}</div>
              </div>
            `;
          }
          return `
            <div style="padding: 8px;">
              <div style="font-weight: 600;">${params.name}</div>
              ${params.value !== undefined ? `<div>值: ${params.value.toLocaleString()}</div>` : ''}
            </div>
          `;
        },
      },
      series: [
        {
          type: 'sankey',
          data: nodes,
          links,
          orient,
          nodeWidth,
          nodeGap,
          draggable,
          layoutIterations: 32,
          emphasis: {
            focus: focusNodeAdjacency ? 'adjacency' : 'none',
          },
          label: {
            show: showLabels,
            position: labelPosition,
            fontSize: 12,
          },
          lineStyle: {
            color: 'gradient',
            curveness: 0.5,
          },
          itemStyle: {
            borderWidth: 1,
            borderColor: '#fff',
          },
          levels: [
            {
              depth: 0,
              itemStyle: {
                color: '#1890ff',
              },
              lineStyle: {
                color: 'source',
                opacity: 0.6,
              },
            },
            {
              depth: 1,
              itemStyle: {
                color: '#52c41a',
              },
              lineStyle: {
                color: 'source',
                opacity: 0.6,
              },
            },
            {
              depth: 2,
              itemStyle: {
                color: '#faad14',
              },
              lineStyle: {
                color: 'source',
                opacity: 0.6,
              },
            },
            {
              depth: 3,
              itemStyle: {
                color: '#eb2f96',
              },
              lineStyle: {
                color: 'source',
                opacity: 0.6,
              },
            },
          ],
        },
      ],
    };
  }, [nodes, links, title, orient, nodeWidth, nodeGap, draggable, showLabels, labelPosition, focusNodeAdjacency]);

  const handleEvents = useMemo(() => {
    if (!onNodeClick && !onLinkClick) return undefined;
    return {
      click: (params: any) => {
        if (params.dataType === 'edge' && onLinkClick) {
          onLinkClick(params.data);
        } else if (params.dataType === 'node' && onNodeClick) {
          onNodeClick(params.data);
        }
      },
    };
  }, [onNodeClick, onLinkClick]);

  return (
    <BaseChart
      option={option}
      height={height}
      loading={loading}
      onEvents={handleEvents}
    />
  );
}
