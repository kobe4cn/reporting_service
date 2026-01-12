/**
 * 仪表板编辑器主组件
 * 集成拖拽画布、Widget 调色板、配置面板
 */

import React, { useState, useCallback, useMemo } from 'react';
import {
  DndContext,
  DragOverlay,
  closestCenter,
  KeyboardSensor,
  PointerSensor,
  useSensor,
  useSensors,
  type DragStartEvent,
  type DragEndEvent,
} from '@dnd-kit/core';
import {
  Button,
  SpaceBetween,
  Toggle,
  Box,
  ButtonDropdown,
} from '@cloudscape-design/components';
import type { Dashboard, WidgetLayout, Size, WidgetType, Position } from '@/types';
import { createDefaultWidget } from '@/types/widget';
import { useDashboardStore, useUIStore } from '@/stores';
import { DashboardCanvas } from './DashboardCanvas';
import { type GridConfig, findAvailablePosition } from './gridUtils';
import { WidgetPalette } from '../palette';
import { Widget, WidgetConfigPanel } from '../widget';
import { DashboardFilters } from '../filter';
import { getDefaultSize } from '../palette/widgetDefinitions';

export interface DashboardEditorProps {
  dashboard: Dashboard;
  onSave?: (dashboard: Dashboard) => void;
  onPreview?: () => void;
  onClose?: () => void;
}

// 默认网格配置
const DEFAULT_GRID_CONFIG: GridConfig = {
  columns: 12,
  rowHeight: 60,
  gap: 16,
  containerWidth: 1200,
  margin: [16, 16],
  containerPadding: [16, 16],
};

/**
 * 仪表板编辑器主组件
 */
export const DashboardEditor: React.FC<DashboardEditorProps> = ({
  dashboard,
  onSave,
  onPreview,
  onClose,
}) => {
  const { resolvedTheme } = useUIStore();
  const {
    dashboard: storeDashboard,
    selection,
    addWidget: storeAddWidget,
    updateWidget,
    removeWidget,
    duplicateWidget,
    selectWidget,
    clearSelection,
    undo,
    redo,
    canUndo,
    canRedo,
  } = useDashboardStore();

  // 从 store 或 props 获取 widgets
  const widgets = storeDashboard?.layout.widgets ?? dashboard.layout.widgets;

  // 本地状态
  const [showGrid, setShowGrid] = useState(true);
  const [zoom, setZoom] = useState(1);
  const [configWidgetId, setConfigWidgetId] = useState<string | null>(null);
  const [isDragging, setIsDragging] = useState(false);
  const [activeId, setActiveId] = useState<string | null>(null);

  // dnd-kit 传感器
  const sensors = useSensors(
    useSensor(PointerSensor, {
      activationConstraint: {
        distance: 8,
      },
    }),
    useSensor(KeyboardSensor)
  );

  // 计算网格配置
  const gridConfig = useMemo(() => ({
    ...DEFAULT_GRID_CONFIG,
    // 可以根据容器宽度动态调整
  }), []);

  // 处理拖拽开始
  const handleDragStart = useCallback((event: DragStartEvent) => {
    setIsDragging(true);
    setActiveId(String(event.active.id));
  }, []);

  // 处理拖拽结束
  const handleDragEnd = useCallback(
    (event: DragEndEvent) => {
      setIsDragging(false);
      setActiveId(null);

      const { active, over } = event;

      if (!over) return;

      // 从调色板拖拽新 Widget
      if (String(active.id).startsWith('palette-')) {
        const data = active.data.current;
        if (data?.type === 'palette-item') {
          const widgetType = data.widgetType as WidgetType;
          const defaultSize = data.defaultSize || getDefaultSize(widgetType);

          // 查找可用位置
          const position = findAvailablePosition(defaultSize, widgets, gridConfig);

          // 添加新 Widget
          const newWidget = createDefaultWidget(widgetType, position, defaultSize);
          storeAddWidget(newWidget);
        }
      }
      // 画布内 Widget 移动
      else {
        const widgetId = String(active.id);
        const widget = widgets.find((w) => w.id === widgetId);

        if (widget && over.id === 'dashboard-canvas') {
          // 计算新位置（基于拖拽偏移）
          const delta = event.delta;
          const cellSize = gridConfig.rowHeight + (gridConfig.gap ?? 0);
          const newX = Math.max(0, widget.position.x + Math.round(delta.x / cellSize));
          const newY = Math.max(0, widget.position.y + Math.round(delta.y / cellSize));

          updateWidget(widgetId, {
            position: {
              x: Math.min(newX, gridConfig.columns - widget.size.width),
              y: newY,
            },
          });
        }
      }
    },
    [widgets, gridConfig, storeAddWidget, updateWidget]
  );

  // 处理 Widget 选择
  const handleWidgetSelect = useCallback(
    (widgetId: string, multiSelect?: boolean) => {
      selectWidget(widgetId, multiSelect);
    },
    [selectWidget]
  );

  // 处理 Widget 配置
  const handleWidgetConfigure = useCallback((widgetId: string) => {
    setConfigWidgetId(widgetId);
  }, []);

  // 处理 Widget 删除
  const handleWidgetDelete = useCallback(
    (widgetId: string) => {
      removeWidget(widgetId);
    },
    [removeWidget]
  );

  // 处理 Widget 复制
  const handleWidgetDuplicate = useCallback(
    (widgetId: string) => {
      duplicateWidget(widgetId);
    },
    [duplicateWidget]
  );

  // 处理 Widget 缩放
  const handleWidgetResize = useCallback(
    (widgetId: string, size: Size) => {
      updateWidget(widgetId, { size });
    },
    [updateWidget]
  );

  // 处理保存
  const handleSave = useCallback(() => {
    const updatedDashboard: Dashboard = {
      ...dashboard,
      layout: {
        ...dashboard.layout,
        widgets,
      },
      updatedAt: new Date().toISOString(),
    };
    onSave?.(updatedDashboard);
  }, [dashboard, widgets, onSave]);

  // 渲染 Widget 内容
  const renderWidget = useCallback(
    (widget: WidgetLayout) => {
      const gap = gridConfig.gap ?? 0;
      const pixelSize = {
        width:
          widget.size.width * gridConfig.rowHeight +
          (widget.size.width - 1) * gap,
        height:
          widget.size.height * gridConfig.rowHeight +
          (widget.size.height - 1) * gap,
      };

      return (
        <Widget
          widget={widget}
          width={pixelSize.width}
          height={pixelSize.height}
          isEditing={true}
          isSelected={selection.widgetIds.includes(widget.id)}
          onConfigure={() => handleWidgetConfigure(widget.id)}
          onDelete={() => handleWidgetDelete(widget.id)}
          onDuplicate={() => handleWidgetDuplicate(widget.id)}
        />
      );
    },
    [gridConfig, selection, handleWidgetConfigure, handleWidgetDelete, handleWidgetDuplicate]
  );

  // 获取正在配置的 Widget
  const configWidget = configWidgetId
    ? widgets.find((w) => w.id === configWidgetId)
    : null;

  return (
    <DndContext
      sensors={sensors}
      collisionDetection={closestCenter}
      onDragStart={handleDragStart}
      onDragEnd={handleDragEnd}
    >
      <div
        style={{
          display: 'flex',
          height: '100%',
          backgroundColor: resolvedTheme === 'dark' ? '#0f1b2a' : '#f9fafb',
        }}
      >
        {/* 左侧调色板 */}
        <div
          style={{
            width: 280,
            borderRight: `1px solid ${resolvedTheme === 'dark' ? '#354150' : '#e9ebed'}`,
            overflow: 'hidden',
          }}
        >
          <WidgetPalette
            onWidgetClick={(definition) => {
              // 点击添加到画布
              const position = findAvailablePosition(
                definition.defaultSize,
                widgets,
                gridConfig
              );
              const newWidget = createDefaultWidget(
                definition.type,
                position,
                definition.defaultSize
              );
              storeAddWidget(newWidget);
            }}
          />
        </div>

        {/* 中间画布区域 */}
        <div style={{ flex: 1, display: 'flex', flexDirection: 'column' }}>
          {/* 工具栏 */}
          <div
            style={{
              padding: '8px 16px',
              borderBottom: `1px solid ${resolvedTheme === 'dark' ? '#354150' : '#e9ebed'}`,
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'space-between',
              backgroundColor: resolvedTheme === 'dark' ? '#0f1b2a' : '#ffffff',
            }}
          >
            <SpaceBetween direction="horizontal" size="s">
              <Box fontSize="heading-m" fontWeight="bold">
                {dashboard.name}
              </Box>
            </SpaceBetween>

            <SpaceBetween direction="horizontal" size="s">
              {/* 撤销/重做 */}
              <Button
                variant="icon"
                iconName="undo"
                onClick={undo}
                disabled={!canUndo()}
                ariaLabel="撤销"
              />
              <Button
                variant="icon"
                iconName="redo"
                onClick={redo}
                disabled={!canRedo()}
                ariaLabel="重做"
              />

              {/* 显示网格 */}
              <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                <Box fontSize="body-s">网格</Box>
                <Toggle checked={showGrid} onChange={(e) => setShowGrid(e.detail.checked)} />
              </div>

              {/* 缩放 */}
              <ButtonDropdown
                items={[
                  { id: '50', text: '50%' },
                  { id: '75', text: '75%' },
                  { id: '100', text: '100%' },
                  { id: '125', text: '125%' },
                  { id: '150', text: '150%' },
                ]}
                onItemClick={(e) => setZoom(parseInt(e.detail.id) / 100)}
              >
                {Math.round(zoom * 100)}%
              </ButtonDropdown>

              {/* 预览 */}
              <Button onClick={onPreview}>预览</Button>

              {/* 保存 */}
              <Button variant="primary" onClick={handleSave}>
                保存
              </Button>
            </SpaceBetween>
          </div>

          {/* 筛选器栏 */}
          {dashboard.filters?.filters && dashboard.filters.filters.length > 0 && (
            <DashboardFilters filters={dashboard.filters.filters.map((f) => ({
              id: f.id,
              field: f.fieldId,
              label: f.name,
              type: f.filterType === 'multi_select' ? 'multiselect'
                : f.filterType === 'date_range' ? 'dateRange'
                : f.filterType === 'dropdown' ? 'select'
                : 'search',
              placeholder: undefined,
            }))} />
          )}

          {/* 画布 */}
          <div
            style={{
              flex: 1,
              overflow: 'auto',
              padding: 16,
            }}
          >
            <DashboardCanvas
              widgets={widgets}
              gridConfig={gridConfig}
              isEditing={true}
              showGrid={showGrid}
              zoom={zoom}
              onWidgetSelect={handleWidgetSelect}
              onWidgetConfigure={handleWidgetConfigure}
              onWidgetDelete={handleWidgetDelete}
              onWidgetDuplicate={handleWidgetDuplicate}
              onWidgetResize={handleWidgetResize}
              renderWidget={renderWidget}
            />
          </div>
        </div>

        {/* 右侧配置面板 */}
        {configWidget && (
          <div
            style={{
              width: 320,
              borderLeft: `1px solid ${resolvedTheme === 'dark' ? '#354150' : '#e9ebed'}`,
              overflow: 'hidden',
            }}
          >
            <WidgetConfigPanel
              widget={configWidget}
              onClose={() => setConfigWidgetId(null)}
            />
          </div>
        )}
      </div>

      {/* 拖拽预览 */}
      <DragOverlay>
        {activeId && isDragging && (
          <div
            style={{
              padding: '8px 16px',
              backgroundColor: resolvedTheme === 'dark' ? '#192534' : '#ffffff',
              border: `2px dashed ${resolvedTheme === 'dark' ? '#539fe5' : '#0972d3'}`,
              borderRadius: 8,
              opacity: 0.8,
            }}
          >
            拖拽中...
          </div>
        )}
      </DragOverlay>
    </DndContext>
  );
};

export default DashboardEditor;
