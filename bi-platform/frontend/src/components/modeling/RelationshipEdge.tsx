/**
 * 关系边组件
 *
 * 在 ER 图中展示表之间的关系连线，支持不同的关系类型（1:1, 1:N, N:M）。
 * 支持选中高亮、删除和编辑操作。
 */

import React, { memo, useCallback } from 'react';
import {
  BaseEdge,
  EdgeProps,
  EdgeLabelRenderer,
  getBezierPath,
  MarkerType,
} from 'reactflow';
import { Button, Popover, SpaceBetween } from '@cloudscape-design/components';
import type { RelationshipType } from '../../types';

// ============================================================================
// 类型定义
// ============================================================================

export interface RelationshipEdgeData {
  relationshipId: string;
  name: string;
  relationshipType: RelationshipType;
  fromField: string;
  toField: string;
  active: boolean;
  onEdit?: (relationshipId: string) => void;
  onDelete?: (relationshipId: string) => void;
}

// ============================================================================
// 关系类型配置
// ============================================================================

const relationshipConfig: Record<
  RelationshipType,
  {
    label: string;
    sourceMarker: MarkerType;
    targetMarker: MarkerType;
    sourceLabel: string;
    targetLabel: string;
    color: string;
  }
> = {
  one_to_one: {
    label: '1:1',
    sourceMarker: MarkerType.Arrow,
    targetMarker: MarkerType.Arrow,
    sourceLabel: '1',
    targetLabel: '1',
    color: '#4CAF50',
  },
  one_to_many: {
    label: '1:N',
    sourceMarker: MarkerType.Arrow,
    targetMarker: MarkerType.ArrowClosed,
    sourceLabel: '1',
    targetLabel: 'N',
    color: '#2196F3',
  },
  many_to_one: {
    label: 'N:1',
    sourceMarker: MarkerType.ArrowClosed,
    targetMarker: MarkerType.Arrow,
    sourceLabel: 'N',
    targetLabel: '1',
    color: '#2196F3',
  },
  many_to_many: {
    label: 'N:M',
    sourceMarker: MarkerType.ArrowClosed,
    targetMarker: MarkerType.ArrowClosed,
    sourceLabel: 'N',
    targetLabel: 'M',
    color: '#FF9800',
  },
};

// ============================================================================
// 关系边组件
// ============================================================================

export const RelationshipEdge: React.FC<EdgeProps<RelationshipEdgeData>> = memo(
  ({
    id,
    sourceX,
    sourceY,
    targetX,
    targetY,
    sourcePosition,
    targetPosition,
    data,
    selected,
    style = {},
  }) => {
    const config = relationshipConfig[data?.relationshipType || 'one_to_many'];

    const [edgePath, labelX, labelY] = getBezierPath({
      sourceX,
      sourceY,
      sourcePosition,
      targetX,
      targetY,
      targetPosition,
    });

    const handleEdit = useCallback(() => {
      data?.onEdit?.(data.relationshipId);
    }, [data]);

    const handleDelete = useCallback(() => {
      data?.onDelete?.(data.relationshipId);
    }, [data]);

    const edgeStyle = {
      stroke: selected ? '#0972d3' : config.color,
      strokeWidth: selected ? 3 : 2,
      strokeDasharray: data?.active === false ? '5,5' : undefined,
      opacity: data?.active === false ? 0.5 : 1,
      ...style,
    };

    return (
      <>
        <BaseEdge
          id={id}
          path={edgePath}
          style={edgeStyle}
          markerEnd={`url(#marker-${config.targetMarker})`}
          markerStart={`url(#marker-${config.sourceMarker})`}
        />

        <EdgeLabelRenderer>
          {/* 关系类型标签 - 使用高 z-index 确保浮层显示在表节点之上 */}
          <div
            style={{
              position: 'absolute',
              transform: `translate(-50%, -50%) translate(${labelX}px,${labelY}px)`,
              pointerEvents: 'all',
              zIndex: 1000,
            }}
            className="nodrag nopan"
          >
            <Popover
              dismissButton={false}
              position="top"
              size="large"
              triggerType="custom"
              content={
                <div style={{ minWidth: 180 }}>
                  {/* 关系信息 - 紧凑显示 */}
                  <div style={{ marginBottom: 8 }}>
                    <div style={{ fontWeight: 600, marginBottom: 4 }}>
                      {data?.name || '未命名关系'}
                    </div>
                    <div style={{ fontSize: 12, color: '#666' }}>
                      {data?.fromField} → {data?.toField} ({config.label})
                    </div>
                    {data?.active === false && (
                      <div style={{ fontSize: 12, color: '#d13212', marginTop: 4 }}>
                        此关系已禁用
                      </div>
                    )}
                  </div>
                  {/* 操作按钮 - 横向排列 */}
                  <div style={{ display: 'flex', gap: 12, borderTop: '1px solid #eee', paddingTop: 8 }}>
                    <Button variant="link" onClick={handleEdit}>
                      编辑
                    </Button>
                    <Button variant="link" onClick={handleDelete}>
                      删除
                    </Button>
                  </div>
                </div>
              }
            >
              <div
                style={{
                  background: selected ? '#0972d3' : config.color,
                  color: '#fff',
                  padding: '2px 8px',
                  borderRadius: 4,
                  fontSize: 11,
                  fontWeight: 600,
                  cursor: 'pointer',
                  boxShadow: '0 1px 3px rgba(0,0,0,0.2)',
                }}
              >
                {config.label}
              </div>
            </Popover>
          </div>

          {/* 源端基数标签 */}
          <div
            style={{
              position: 'absolute',
              transform: `translate(-50%, -50%) translate(${sourceX + 15}px,${sourceY - 15}px)`,
              fontSize: 10,
              fontWeight: 600,
              color: config.color,
              background: '#fff',
              padding: '0 2px',
            }}
          >
            {config.sourceLabel}
          </div>

          {/* 目标端基数标签 */}
          <div
            style={{
              position: 'absolute',
              transform: `translate(-50%, -50%) translate(${targetX - 15}px,${targetY - 15}px)`,
              fontSize: 10,
              fontWeight: 600,
              color: config.color,
              background: '#fff',
              padding: '0 2px',
            }}
          >
            {config.targetLabel}
          </div>
        </EdgeLabelRenderer>
      </>
    );
  }
);

RelationshipEdge.displayName = 'RelationshipEdge';

export default RelationshipEdge;
