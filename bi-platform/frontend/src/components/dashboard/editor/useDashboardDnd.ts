/**
 * 仪表板拖拽 Hook
 * 基于 dnd-kit 实现拖拽功能
 */

import { useCallback, useMemo, useState } from 'react';
import {
  DndContext,
  DragOverlay,
  useSensor,
  useSensors,
  PointerSensor,
  KeyboardSensor,
  type DragStartEvent,
  type DragMoveEvent,
  type DragEndEvent,
  type DragCancelEvent,
  closestCenter,
  pointerWithin,
  rectIntersection,
  type CollisionDetection,
} from '@dnd-kit/core';
import {
  restrictToParentElement,
  restrictToWindowEdges,
} from '@dnd-kit/modifiers';

import { useDashboardStore } from '@/stores';
import type { WidgetLayout, Position, Size } from '@/types';
import {
  findAvailablePosition,
  clampToGrid,
  checkCollision,
  type GridConfig,
} from './gridUtils';

// 拖拽项类型
export type DragItemType = 'widget' | 'palette-item';

// 拖拽数据
export interface DragData {
  type: DragItemType;
  widgetId?: string;
  widgetType?: string;
  defaultSize?: Size;
}

// Hook 返回值
export interface UseDashboardDndReturn {
  // 状态
  activeId: string | null;
  activeDragData: DragData | null;
  isDragging: boolean;

  // 传感器
  sensors: ReturnType<typeof useSensors>;

  // 事件处理
  handleDragStart: (event: DragStartEvent) => void;
  handleDragMove: (event: DragMoveEvent) => void;
  handleDragEnd: (event: DragEndEvent) => void;
  handleDragCancel: (event: DragCancelEvent) => void;

  // 碰撞检测
  collisionDetection: CollisionDetection;

  // 修饰符
  modifiers: Array<typeof restrictToParentElement>;
}

/**
 * 仪表板拖拽 Hook
 */
export function useDashboardDnd(gridConfig: GridConfig): UseDashboardDndReturn {
  const {
    dashboard,
    addWidget,
    moveWidget,
    startDrag,
    updateDrag,
    endDrag,
    saveToHistory,
  } = useDashboardStore();

  const [activeId, setActiveId] = useState<string | null>(null);
  const [activeDragData, setActiveDragData] = useState<DragData | null>(null);

  // 配置传感器
  const sensors = useSensors(
    useSensor(PointerSensor, {
      activationConstraint: {
        distance: 8, // 最小拖拽距离
      },
    }),
    useSensor(KeyboardSensor)
  );

  // 拖拽开始
  const handleDragStart = useCallback(
    (event: DragStartEvent) => {
      const { active } = event;
      const data = active.data.current as DragData | undefined;

      if (!data) return;

      setActiveId(active.id as string);
      setActiveDragData(data);
      startDrag(
        data.type === 'widget' ? 'move' : 'add',
        data.type === 'widget' ? data.widgetId : undefined
      );
    },
    [startDrag]
  );

  // 拖拽移动
  const handleDragMove = useCallback(
    (event: DragMoveEvent) => {
      const { delta } = event;

      if (activeDragData) {
        updateDrag({ x: delta.x, y: delta.y });
      }
    },
    [activeDragData, updateDrag]
  );

  // 拖拽结束
  const handleDragEnd = useCallback(
    (event: DragEndEvent) => {
      const { active, over, delta } = event;
      const data = active.data.current as DragData | undefined;

      if (!data || !dashboard) {
        endDrag();
        setActiveId(null);
        setActiveDragData(null);
        return;
      }

      // 如果拖拽到画布上
      if (over?.id === 'dashboard-canvas' || over?.id.toString().startsWith('drop-zone')) {
        if (data.type === 'palette-item' && data.widgetType) {
          // 从调色板添加新 Widget
          const defaultSize = data.defaultSize ?? { width: 6, height: 4 };
          const position = findAvailablePosition(
            defaultSize,
            dashboard.layout.widgets,
            gridConfig
          );

          const newWidget: WidgetLayout = {
            id: `widget_${Date.now()}_${Math.random().toString(36).substr(2, 9)}`,
            type: data.widgetType as WidgetLayout['type'],
            widgetType: data.widgetType as WidgetLayout['widgetType'],
            position,
            size: defaultSize,
            config: getDefaultWidgetConfig(data.widgetType),
          };

          saveToHistory();
          addWidget(newWidget);
        } else if (data.type === 'widget' && data.widgetId) {
          // 移动现有 Widget
          const widget = dashboard.layout.widgets.find(
            (w) => w.id === data.widgetId
          );
          if (widget) {
            // 基于像素偏移计算新的网格位置
            const columnWidth =
              (gridConfig.containerWidth -
                gridConfig.containerPadding[0] * 2 -
                gridConfig.margin[0] * (gridConfig.columns - 1)) /
              gridConfig.columns;
            const cellWidth = columnWidth + gridConfig.margin[0];
            const cellHeight = gridConfig.rowHeight + gridConfig.margin[1];

            const deltaGridX = Math.round(delta.x / cellWidth);
            const deltaGridY = Math.round(delta.y / cellHeight);

            const newPosition = clampToGrid(
              {
                x: widget.position.x + deltaGridX,
                y: widget.position.y + deltaGridY,
              },
              widget.size,
              gridConfig
            );

            // 检查碰撞
            const testWidget: WidgetLayout = {
              ...widget,
              position: newPosition,
            };

            if (
              !checkCollision(
                testWidget,
                dashboard.layout.widgets,
                widget.id
              )
            ) {
              saveToHistory();
              moveWidget(widget.id, newPosition);
            }
          }
        }
      }

      endDrag();
      setActiveId(null);
      setActiveDragData(null);
    },
    [
      dashboard,
      gridConfig,
      addWidget,
      moveWidget,
      saveToHistory,
      endDrag,
    ]
  );

  // 拖拽取消
  const handleDragCancel = useCallback(() => {
    endDrag();
    setActiveId(null);
    setActiveDragData(null);
  }, [endDrag]);

  // 碰撞检测策略
  const collisionDetection: CollisionDetection = useCallback((args) => {
    // 优先使用指针在内部的检测
    const pointerCollisions = pointerWithin(args);
    if (pointerCollisions.length > 0) {
      return pointerCollisions;
    }

    // 回退到矩形相交检测
    return rectIntersection(args);
  }, []);

  // 修饰符
  const modifiers = useMemo(
    () => [restrictToWindowEdges],
    []
  );

  return {
    activeId,
    activeDragData,
    isDragging: activeId !== null,
    sensors,
    handleDragStart,
    handleDragMove,
    handleDragEnd,
    handleDragCancel,
    collisionDetection,
    modifiers,
  };
}

/**
 * 获取默认 Widget 配置
 */
function getDefaultWidgetConfig(widgetType: string): WidgetLayout['config'] {
  switch (widgetType) {
    case 'chart':
      return {
        type: 'chart',
        datasetId: '',
        chartConfig: {
          type: 'bar',
          dimensions: [],
          measures: [],
        },
      };
    case 'table':
      return {
        type: 'table',
        datasetId: '',
        columns: [],
        pageSize: 10,
      };
    case 'kpi':
      return {
        type: 'kpi',
        datasetId: '',
        measureFieldId: '',
        aggregation: 'sum',
      };
    case 'filter':
      return {
        type: 'filter',
        filterType: 'dropdown',
        datasetId: '',
        fieldId: '',
      };
    case 'text':
      return {
        type: 'text',
        content: '双击编辑文本',
        format: 'markdown',
      };
    case 'image':
      return {
        type: 'image',
        src: '',
        fit: 'contain',
      };
    case 'container':
      return {
        type: 'container',
        layout: 'horizontal',
        children: [],
      };
    default:
      return {
        type: 'text',
        content: '',
        format: 'plain',
      };
  }
}

export default useDashboardDnd;
