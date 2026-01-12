/**
 * 关系图组件
 * 用于展示实体之间的关系网络
 */

import React, { useMemo } from 'react';
import type { EChartsOption } from 'echarts';
import { BaseChart } from '../BaseChart';

export interface GraphNode {
  id: string;
  name: string;
  value?: number;
  category?: number;
  symbolSize?: number;
  x?: number;
  y?: number;
  itemStyle?: {
    color?: string;
  };
  label?: {
    show?: boolean;
  };
}

export interface GraphLink {
  source: string;
  target: string;
  value?: number;
  lineStyle?: {
    color?: string;
    width?: number;
    curveness?: number;
  };
}

export interface GraphCategory {
  name: string;
  itemStyle?: {
    color?: string;
  };
}

export interface GraphChartProps {
  nodes: GraphNode[];
  links: GraphLink[];
  categories?: GraphCategory[];
  title?: string;
  height?: number | string;
  loading?: boolean;
  layout?: 'force' | 'circular' | 'none';
  roam?: boolean;
  draggable?: boolean;
  focusNodeAdjacency?: boolean;
  edgeSymbol?: [string, string];
  showLabel?: boolean;
  labelPosition?: 'inside' | 'top' | 'bottom' | 'left' | 'right';
  onNodeClick?: (node: GraphNode) => void;
  onLinkClick?: (link: GraphLink) => void;
}

export function GraphChart({
  nodes,
  links,
  categories = [],
  title,
  height = 500,
  loading = false,
  layout = 'force',
  roam = true,
  draggable = true,
  focusNodeAdjacency = true,
  edgeSymbol = ['none', 'arrow'],
  showLabel = true,
  labelPosition = 'right',
  onNodeClick,
  onLinkClick,
}: GraphChartProps) {
  const option: EChartsOption = useMemo(() => {
    // 根据节点值计算大小
    const values = nodes.map(n => n.value || 1);
    const maxValue = Math.max(...values);
    const minValue = Math.min(...values);
    const sizeScale = (value: number) => {
      if (maxValue === minValue) return 30;
      return 15 + ((value - minValue) / (maxValue - minValue)) * 40;
    };

    const processedNodes = nodes.map(node => ({
      ...node,
      symbolSize: node.symbolSize || sizeScale(node.value || 1),
      label: {
        show: showLabel,
        position: labelPosition,
        ...node.label,
      },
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
          if (params.dataType === 'edge') {
            return `
              <div style="padding: 8px;">
                <div>${params.data.source} → ${params.data.target}</div>
                ${params.data.value ? `<div>权重: ${params.data.value}</div>` : ''}
              </div>
            `;
          }
          return `
            <div style="padding: 8px;">
              <div style="font-weight: 600;">${params.data.name}</div>
              ${params.data.value ? `<div>值: ${params.data.value}</div>` : ''}
              ${params.data.category !== undefined && categories[params.data.category]
                ? `<div>类别: ${categories[params.data.category].name}</div>`
                : ''}
            </div>
          `;
        },
      },
      legend: categories.length > 0 ? {
        data: categories.map(c => c.name),
        orient: 'vertical',
        left: 'left',
        top: 'middle',
      } : undefined,
      series: [
        {
          type: 'graph',
          layout,
          data: processedNodes,
          links,
          categories,
          roam,
          draggable,
          edgeSymbol,
          edgeSymbolSize: [4, 10],
          label: {
            show: showLabel,
            position: labelPosition,
            fontSize: 12,
          },
          lineStyle: {
            color: 'source',
            curveness: 0.3,
            opacity: 0.7,
          },
          emphasis: {
            focus: focusNodeAdjacency ? 'adjacency' : 'none',
            lineStyle: {
              width: 4,
            },
          },
          ...(layout === 'force' ? {
            force: {
              repulsion: 500,
              edgeLength: [50, 200],
              gravity: 0.1,
            },
          } : {}),
          ...(layout === 'circular' ? {
            circular: {
              rotateLabel: true,
            },
          } : {}),
        },
      ],
    };
  }, [nodes, links, categories, title, layout, roam, draggable, focusNodeAdjacency, edgeSymbol, showLabel, labelPosition]);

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
    <BaseChart option={option} height={height} loading={loading} onEvents={handleEvents} />
  );
}
