/**
 * 仪表板画布组件
 * 可拖拽区域，显示所有 Widget
 */

import React, { useMemo, useRef, useCallback } from 'react';
import { useDroppable } from '@dnd-kit/core';
import { useDashboardStore, useUIStore } from '@/stores';
import type { WidgetLayout } from '@/types';
import { WidgetWrapper } from './WidgetWrapper';
import {
  calculateCanvasHeight,
  generateGridLines,
  type GridConfig,
} from './gridUtils';

export interface DashboardCanvasProps {
  widgets: WidgetLayout[];
  gridConfig: GridConfig;
  isEditing: boolean;
  showGrid: boolean;
  zoom: number;
  onWidgetSelect: (widgetId: string, multiSelect?: boolean) => void;
  onWidgetConfigure: (widgetId: string) => void;
  onWidgetDelete: (widgetId: string) => void;
  onWidgetDuplicate: (widgetId: string) => void;
  onWidgetResize: (widgetId: string, size: { width: number; height: number }) => void;
  renderWidget: (widget: WidgetLayout) => React.ReactNode;
}

/**
 * 仪表板画布组件
 */
export const DashboardCanvas: React.FC<DashboardCanvasProps> = ({
  widgets,
  gridConfig,
  isEditing,
  showGrid,
  zoom,
  onWidgetSelect,
  onWidgetConfigure,
  onWidgetDelete,
  onWidgetDuplicate,
  onWidgetResize,
  renderWidget,
}) => {
  const { selection } = useDashboardStore();
  const { resolvedTheme } = useUIStore();
  const canvasRef = useRef<HTMLDivElement>(null);

  // droppable
  const { setNodeRef, isOver } = useDroppable({
    id: 'dashboard-canvas',
  });

  // 计算画布高度
  const canvasHeight = useMemo(
    () => calculateCanvasHeight(widgets, gridConfig),
    [widgets, gridConfig]
  );

  // 生成网格线
  const gridLines = useMemo(
    () => (showGrid ? generateGridLines(gridConfig, canvasHeight) : null),
    [showGrid, gridConfig, canvasHeight]
  );

  // 点击画布空白区域取消选择
  const handleCanvasClick = useCallback(
    (e: React.MouseEvent) => {
      if (e.target === canvasRef.current || e.target === e.currentTarget) {
        useDashboardStore.getState().clearSelection();
      }
    },
    []
  );

  return (
    <div
      ref={(node) => {
        setNodeRef(node);
        (canvasRef as React.MutableRefObject<HTMLDivElement | null>).current = node;
      }}
      onClick={handleCanvasClick}
      style={{
        position: 'relative',
        width: gridConfig.containerWidth,
        minHeight: canvasHeight,
        backgroundColor: resolvedTheme === 'dark' ? '#0f1b2a' : '#f9fafb',
        border: isOver
          ? `2px dashed ${resolvedTheme === 'dark' ? '#539fe5' : '#0972d3'}`
          : 'none',
        borderRadius: 8,
        transform: `scale(${zoom})`,
        transformOrigin: 'top left',
        transition: 'border-color 0.2s ease',
      }}
    >
      {/* 网格线 */}
      {gridLines && isEditing && (
        <svg
          style={{
            position: 'absolute',
            top: 0,
            left: 0,
            width: '100%',
            height: '100%',
            pointerEvents: 'none',
          }}
        >
          {/* 垂直线 */}
          {gridLines.vertical.map((x, i) => (
            <line
              key={`v-${i}`}
              x1={x}
              y1={0}
              x2={x}
              y2={canvasHeight}
              stroke={resolvedTheme === 'dark' ? '#232f3e' : '#f0f0f0'}
              strokeWidth={1}
            />
          ))}
          {/* 水平线 */}
          {gridLines.horizontal.map((y, i) => (
            <line
              key={`h-${i}`}
              x1={0}
              y1={y}
              x2={gridConfig.containerWidth}
              y2={y}
              stroke={resolvedTheme === 'dark' ? '#232f3e' : '#f0f0f0'}
              strokeWidth={1}
            />
          ))}
        </svg>
      )}

      {/* Widgets */}
      {widgets.map((widget) => (
        <WidgetWrapper
          key={widget.id}
          widget={widget}
          gridConfig={gridConfig}
          isSelected={selection.widgetIds.includes(widget.id)}
          isEditing={isEditing}
          onSelect={onWidgetSelect}
          onConfigure={onWidgetConfigure}
          onDelete={onWidgetDelete}
          onDuplicate={onWidgetDuplicate}
          onResize={onWidgetResize}
        >
          {renderWidget(widget)}
        </WidgetWrapper>
      ))}

      {/* 空状态提示 */}
      {widgets.length === 0 && (
        <div
          style={{
            position: 'absolute',
            top: '50%',
            left: '50%',
            transform: 'translate(-50%, -50%)',
            textAlign: 'center',
            color: resolvedTheme === 'dark' ? '#8d99a8' : '#5f6b7a',
          }}
        >
          <div style={{ fontSize: 48, marginBottom: 16 }}>📊</div>
          <div style={{ fontSize: 16, fontWeight: 500 }}>
            {isEditing ? '从左侧拖拽组件到这里' : '暂无内容'}
          </div>
          <div style={{ fontSize: 14, marginTop: 8 }}>
            {isEditing
              ? '或点击组件添加到仪表板'
              : '请编辑仪表板添加内容'}
          </div>
        </div>
      )}
    </div>
  );
};

export default DashboardCanvas;
