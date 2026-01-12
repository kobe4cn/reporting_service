/**
 * Widget 包装器组件
 * 提供拖拽、选择、缩放功能
 */

import React, { useCallback, useRef, useState } from 'react';
import { useDraggable } from '@dnd-kit/core';
import { CSS } from '@dnd-kit/utilities';
import { Icon, ButtonDropdown } from '@cloudscape-design/components';
import { useDashboardStore, useUIStore } from '@/stores';
import type { WidgetLayout, Position, Size } from '@/types';
import { gridToPixel, type GridConfig } from './gridUtils';

export interface WidgetWrapperProps {
  widget: WidgetLayout;
  gridConfig: GridConfig;
  isSelected: boolean;
  isEditing: boolean;
  children: React.ReactNode;
  onSelect: (widgetId: string, multiSelect?: boolean) => void;
  onConfigure: (widgetId: string) => void;
  onDelete: (widgetId: string) => void;
  onDuplicate: (widgetId: string) => void;
  onResize?: (widgetId: string, size: Size) => void;
}

/**
 * Widget 包装器组件
 */
export const WidgetWrapper: React.FC<WidgetWrapperProps> = ({
  widget,
  gridConfig,
  isSelected,
  isEditing,
  children,
  onSelect,
  onConfigure,
  onDelete,
  onDuplicate,
  onResize,
}) => {
  const { resolvedTheme } = useUIStore();
  const containerRef = useRef<HTMLDivElement>(null);
  const [isResizing, setIsResizing] = useState(false);
  const [resizeStart, setResizeStart] = useState<{
    size: Size;
    mouseX: number;
    mouseY: number;
  } | null>(null);

  // dnd-kit draggable
  const {
    attributes,
    listeners,
    setNodeRef,
    transform,
    isDragging,
  } = useDraggable({
    id: widget.id,
    data: {
      type: 'widget',
      widgetId: widget.id,
    },
    disabled: !isEditing || widget.locked,
  });

  // 计算像素位置和尺寸
  const { x, y, width, height } = gridToPixel(
    widget.position,
    widget.size,
    gridConfig
  );

  // 拖拽样式
  const style: React.CSSProperties = {
    position: 'absolute',
    left: x,
    top: y,
    width,
    height,
    transform: CSS.Translate.toString(transform),
    zIndex: isDragging ? 1000 : widget.zIndex ?? 1,
    opacity: isDragging ? 0.8 : 1,
    transition: isDragging ? 'none' : 'box-shadow 0.2s ease',
    cursor: isEditing && !widget.locked ? 'move' : 'default',
  };

  // 选择处理
  const handleClick = useCallback(
    (e: React.MouseEvent) => {
      e.stopPropagation();
      if (isEditing) {
        onSelect(widget.id, e.shiftKey || e.metaKey);
      }
    },
    [isEditing, onSelect, widget.id]
  );

  // 双击配置
  const handleDoubleClick = useCallback(
    (e: React.MouseEvent) => {
      e.stopPropagation();
      if (isEditing) {
        onConfigure(widget.id);
      }
    },
    [isEditing, onConfigure, widget.id]
  );

  // 开始缩放
  const handleResizeStart = useCallback(
    (e: React.MouseEvent) => {
      e.preventDefault();
      e.stopPropagation();
      setIsResizing(true);
      setResizeStart({
        size: { ...widget.size },
        mouseX: e.clientX,
        mouseY: e.clientY,
      });

      // 添加全局事件监听
      const handleMouseMove = (e: MouseEvent) => {
        if (!resizeStart) return;

        const columnWidth =
          (gridConfig.containerWidth -
            gridConfig.containerPadding[0] * 2 -
            gridConfig.margin[0] * (gridConfig.columns - 1)) /
          gridConfig.columns;
        const cellWidth = columnWidth + gridConfig.margin[0];
        const cellHeight = gridConfig.rowHeight + gridConfig.margin[1];

        const deltaX = e.clientX - resizeStart.mouseX;
        const deltaY = e.clientY - resizeStart.mouseY;

        const newWidth = Math.max(
          2,
          resizeStart.size.width + Math.round(deltaX / cellWidth)
        );
        const newHeight = Math.max(
          2,
          resizeStart.size.height + Math.round(deltaY / cellHeight)
        );

        onResize?.(widget.id, { width: newWidth, height: newHeight });
      };

      const handleMouseUp = () => {
        setIsResizing(false);
        setResizeStart(null);
        document.removeEventListener('mousemove', handleMouseMove);
        document.removeEventListener('mouseup', handleMouseUp);
      };

      document.addEventListener('mousemove', handleMouseMove);
      document.addEventListener('mouseup', handleMouseUp);
    },
    [widget, gridConfig, onResize, resizeStart]
  );

  // 菜单项
  const menuItems = [
    { id: 'configure', text: '配置', iconName: 'settings' },
    { id: 'duplicate', text: '复制', iconName: 'copy' },
    { id: 'divider', text: '-' },
    { id: 'delete', text: '删除', iconName: 'remove' },
  ];

  const handleMenuClick = useCallback(
    (itemId: string) => {
      switch (itemId) {
        case 'configure':
          onConfigure(widget.id);
          break;
        case 'duplicate':
          onDuplicate(widget.id);
          break;
        case 'delete':
          onDelete(widget.id);
          break;
      }
    },
    [widget.id, onConfigure, onDuplicate, onDelete]
  );

  return (
    <div
      ref={setNodeRef}
      style={style}
      onClick={handleClick}
      onDoubleClick={handleDoubleClick}
      {...(isEditing ? { ...attributes, ...listeners } : {})}
    >
      <div
        ref={containerRef}
        style={{
          width: '100%',
          height: '100%',
          backgroundColor: resolvedTheme === 'dark' ? '#192534' : '#ffffff',
          borderRadius: 8,
          border: `2px solid ${
            isSelected
              ? '#0972d3'
              : resolvedTheme === 'dark'
              ? '#354150'
              : '#e9ebed'
          }`,
          boxShadow: isSelected
            ? '0 0 0 2px rgba(9, 114, 211, 0.2)'
            : isDragging
            ? '0 4px 12px rgba(0, 0, 0, 0.15)'
            : 'none',
          overflow: 'hidden',
          display: 'flex',
          flexDirection: 'column',
        }}
      >
        {/* 工具栏 */}
        {isEditing && isSelected && (
          <div
            style={{
              position: 'absolute',
              top: -32,
              right: 0,
              display: 'flex',
              gap: 4,
              padding: 4,
              backgroundColor: resolvedTheme === 'dark' ? '#192534' : '#ffffff',
              borderRadius: 4,
              boxShadow: '0 2px 8px rgba(0, 0, 0, 0.15)',
              zIndex: 10,
            }}
            onClick={(e) => e.stopPropagation()}
          >
            <ButtonDropdown
              items={[
                { id: 'configure', text: '配置' },
                { id: 'duplicate', text: '复制' },
                { id: 'delete', text: '删除' },
              ]}
              onItemClick={(e) => handleMenuClick(e.detail.id)}
              variant="icon"
            >
              <Icon name="ellipsis" />
            </ButtonDropdown>
          </div>
        )}

        {/* 锁定标识 */}
        {widget.locked && (
          <div
            style={{
              position: 'absolute',
              top: 4,
              left: 4,
              zIndex: 10,
              color: resolvedTheme === 'dark' ? '#8d99a8' : '#5f6b7a',
            }}
          >
            <Icon name="lock-private" size="small" />
          </div>
        )}

        {/* 内容区域 */}
        <div
          style={{
            flex: 1,
            overflow: 'hidden',
            padding: 12,
          }}
        >
          {children}
        </div>

        {/* 缩放手柄 */}
        {isEditing && isSelected && !widget.locked && (
          <div
            onMouseDown={handleResizeStart}
            style={{
              position: 'absolute',
              bottom: 0,
              right: 0,
              width: 16,
              height: 16,
              cursor: 'se-resize',
              background: `linear-gradient(135deg, transparent 50%, ${
                resolvedTheme === 'dark' ? '#539fe5' : '#0972d3'
              } 50%)`,
              borderRadius: '0 0 6px 0',
            }}
          />
        )}
      </div>
    </div>
  );
};

export default WidgetWrapper;
