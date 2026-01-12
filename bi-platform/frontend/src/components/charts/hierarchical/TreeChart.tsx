/**
 * 树形图组件
 * 用于展示层级结构和组织关系
 */

import React, { useMemo } from 'react';
import type { EChartsOption } from 'echarts';
import { BaseChart } from '../BaseChart';

export interface TreeNodeData {
  name: string;
  value?: number;
  children?: TreeNodeData[];
  collapsed?: boolean;
  itemStyle?: {
    color?: string;
  };
  lineStyle?: {
    color?: string;
    width?: number;
  };
}

export interface TreeChartProps {
  data: TreeNodeData;
  title?: string;
  height?: number | string;
  loading?: boolean;
  orient?: 'LR' | 'RL' | 'TB' | 'BT';  // Left-Right, Right-Left, Top-Bottom, Bottom-Top
  layout?: 'orthogonal' | 'radial';
  symbol?: string;
  symbolSize?: number;
  showLabel?: boolean;
  labelPosition?: 'left' | 'right' | 'top' | 'bottom';
  initialTreeDepth?: number;
  expandAndCollapse?: boolean;
  roam?: boolean;
  onNodeClick?: (node: TreeNodeData) => void;
}

export function TreeChart({
  data,
  title,
  height = 500,
  loading = false,
  orient = 'LR',
  layout = 'orthogonal',
  symbol = 'emptyCircle',
  symbolSize = 10,
  showLabel = true,
  labelPosition = 'right',
  initialTreeDepth = 3,
  expandAndCollapse = true,
  roam = true,
  onNodeClick,
}: TreeChartProps) {
  const option: EChartsOption = useMemo(() => {
    // 根据方向调整标签位置
    const getLabelPosition = () => {
      if (labelPosition) return labelPosition;
      switch (orient) {
        case 'LR': return 'right';
        case 'RL': return 'left';
        case 'TB': return 'bottom';
        case 'BT': return 'top';
        default: return 'right';
      }
    };

    return {
      title: title ? {
        text: title,
        left: 'center',
        textStyle: { fontSize: 14, fontWeight: 500 },
      } : undefined,
      tooltip: {
        trigger: 'item',
        formatter: (params: any) => {
          const { name, value, data: nodeData } = params;
          let content = `<div style="padding: 8px;">`;
          content += `<div style="font-weight: 600;">${name}</div>`;
          if (value !== undefined) {
            content += `<div>值: ${value.toLocaleString()}</div>`;
          }
          if (nodeData.children) {
            content += `<div>子节点: ${nodeData.children.length}</div>`;
          }
          content += '</div>';
          return content;
        },
      },
      series: [
        {
          type: 'tree',
          data: [data],
          layout,
          orient,
          roam,
          symbol,
          symbolSize,
          initialTreeDepth,
          expandAndCollapse,
          animationDuration: 550,
          animationDurationUpdate: 750,
          label: {
            show: showLabel,
            position: getLabelPosition(),
            verticalAlign: 'middle',
            align: orient === 'RL' ? 'right' : 'left',
            fontSize: 12,
          },
          leaves: {
            label: {
              show: showLabel,
              position: getLabelPosition(),
              verticalAlign: 'middle',
              align: orient === 'RL' ? 'right' : 'left',
            },
          },
          emphasis: {
            focus: 'descendant',
          },
          lineStyle: {
            color: '#ccc',
            width: 1.5,
            curveness: 0.5,
          },
          ...(layout === 'radial' ? {
            left: '10%',
            right: '10%',
            top: '10%',
            bottom: '10%',
          } : {
            left: orient === 'RL' ? '20%' : '10%',
            right: orient === 'LR' ? '20%' : '10%',
            top: orient === 'BT' ? '20%' : '10%',
            bottom: orient === 'TB' ? '20%' : '10%',
          }),
        },
      ],
    };
  }, [data, title, orient, layout, symbol, symbolSize, showLabel, labelPosition, initialTreeDepth, expandAndCollapse, roam]);

  const handleEvents = useMemo(() => {
    if (!onNodeClick) return undefined;
    return {
      click: (params: any) => {
        if (params.data) {
          onNodeClick(params.data);
        }
      },
    };
  }, [onNodeClick]);

  return (
    <BaseChart option={option} height={height} loading={loading} onEvents={handleEvents} />
  );
}
