/**
 * Widget 调色板项组件
 * 可拖拽的 Widget 卡片
 */

import React from 'react';
import { useDraggable } from '@dnd-kit/core';
import { CSS } from '@dnd-kit/utilities';
import { Box } from '@cloudscape-design/components';
import { useUIStore } from '@/stores';
import type { WidgetDefinition } from './widgetDefinitions';

export interface WidgetPaletteItemProps {
  definition: WidgetDefinition;
  onClick?: () => void;
}

/**
 * Widget 调色板项组件
 */
export const WidgetPaletteItem: React.FC<WidgetPaletteItemProps> = ({
  definition,
  onClick,
}) => {
  const { resolvedTheme } = useUIStore();

  // dnd-kit draggable
  const {
    attributes,
    listeners,
    setNodeRef,
    transform,
    isDragging,
  } = useDraggable({
    id: `palette-${definition.type}-${definition.name}`,
    data: {
      type: 'palette-item',
      widgetType: definition.type,
      defaultSize: definition.defaultSize,
    },
  });

  const style: React.CSSProperties = {
    transform: CSS.Translate.toString(transform),
    opacity: isDragging ? 0.5 : 1,
    cursor: 'grab',
  };

  return (
    <div
      ref={setNodeRef}
      style={style}
      {...attributes}
      {...listeners}
      onClick={onClick}
    >
      <div
        style={{
          display: 'flex',
          alignItems: 'center',
          gap: 12,
          padding: '10px 12px',
          backgroundColor: resolvedTheme === 'dark' ? '#192534' : '#ffffff',
          border: `1px solid ${resolvedTheme === 'dark' ? '#354150' : '#e9ebed'}`,
          borderRadius: 8,
          transition: 'all 0.2s ease',
        }}
        onMouseEnter={(e) => {
          e.currentTarget.style.borderColor =
            resolvedTheme === 'dark' ? '#539fe5' : '#0972d3';
          e.currentTarget.style.boxShadow = '0 2px 8px rgba(0, 0, 0, 0.1)';
        }}
        onMouseLeave={(e) => {
          e.currentTarget.style.borderColor =
            resolvedTheme === 'dark' ? '#354150' : '#e9ebed';
          e.currentTarget.style.boxShadow = 'none';
        }}
      >
        {/* 图标 */}
        <div
          style={{
            fontSize: 24,
            width: 40,
            height: 40,
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'center',
            backgroundColor: resolvedTheme === 'dark' ? '#232f3e' : '#f9fafb',
            borderRadius: 8,
          }}
        >
          {definition.icon}
        </div>

        {/* 信息 */}
        <div style={{ flex: 1, minWidth: 0 }}>
          <Box
            fontSize="body-s"
            fontWeight="bold"
            color="text-body-secondary"
          >
            {definition.name}
          </Box>
          <Box
            fontSize="body-s"
            color="text-status-inactive"
            variant="small"
          >
            {definition.description}
          </Box>
        </div>
      </div>
    </div>
  );
};

export default WidgetPaletteItem;
