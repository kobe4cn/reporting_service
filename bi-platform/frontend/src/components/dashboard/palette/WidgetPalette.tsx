/**
 * Widget 调色板组件
 * 侧边栏显示可用的 Widget 列表
 */

import React, { useMemo, useState } from 'react';
import {
  SpaceBetween,
  ExpandableSection,
  TextFilter,
  Box,
} from '@cloudscape-design/components';
import { useUIStore } from '@/stores';
import { WidgetPaletteItem } from './WidgetPaletteItem';
import {
  WIDGET_DEFINITIONS,
  WIDGET_CATEGORIES,
  getWidgetsByCategory,
  type WidgetDefinition,
  type WidgetCategory,
} from './widgetDefinitions';

export interface WidgetPaletteProps {
  onWidgetClick?: (definition: WidgetDefinition) => void;
}

/**
 * Widget 调色板组件
 */
export const WidgetPalette: React.FC<WidgetPaletteProps> = ({
  onWidgetClick,
}) => {
  const { resolvedTheme } = useUIStore();
  const [filterText, setFilterText] = useState('');
  const [expandedCategories, setExpandedCategories] = useState<Set<WidgetCategory>>(
    new Set(['chart', 'data'])
  );

  // 过滤后的 Widget
  const filteredWidgets = useMemo(() => {
    if (!filterText) return WIDGET_DEFINITIONS;

    const lowerFilter = filterText.toLowerCase();
    return WIDGET_DEFINITIONS.filter(
      (w) =>
        w.name.toLowerCase().includes(lowerFilter) ||
        w.description.toLowerCase().includes(lowerFilter)
    );
  }, [filterText]);

  // 按类别分组
  const groupedWidgets = useMemo(() => {
    const grouped = new Map<WidgetCategory, WidgetDefinition[]>();

    for (const widget of filteredWidgets) {
      const existing = grouped.get(widget.category) ?? [];
      existing.push(widget);
      grouped.set(widget.category, existing);
    }

    return grouped;
  }, [filteredWidgets]);

  // 排序后的类别
  const sortedCategories = useMemo(() => {
    return Array.from(groupedWidgets.keys()).sort(
      (a, b) => WIDGET_CATEGORIES[a].order - WIDGET_CATEGORIES[b].order
    );
  }, [groupedWidgets]);

  // 切换类别展开状态
  const toggleCategory = (category: WidgetCategory) => {
    setExpandedCategories((prev) => {
      const next = new Set(prev);
      if (next.has(category)) {
        next.delete(category);
      } else {
        next.add(category);
      }
      return next;
    });
  };

  return (
    <div
      style={{
        height: '100%',
        display: 'flex',
        flexDirection: 'column',
        backgroundColor: resolvedTheme === 'dark' ? '#0f1b2a' : '#ffffff',
      }}
    >
      {/* 标题 */}
      <div
        style={{
          padding: '16px',
          borderBottom: `1px solid ${resolvedTheme === 'dark' ? '#354150' : '#e9ebed'}`,
        }}
      >
        <Box fontSize="heading-s" fontWeight="bold">
          组件
        </Box>
        <Box fontSize="body-s" color="text-status-inactive" margin={{ top: 'xxs' }}>
          拖拽组件到画布
        </Box>
      </div>

      {/* 搜索 */}
      <div style={{ padding: '12px 16px' }}>
        <TextFilter
          filteringText={filterText}
          filteringPlaceholder="搜索组件..."
          onChange={(e) => setFilterText(e.detail.filteringText)}
        />
      </div>

      {/* 组件列表 */}
      <div
        style={{
          flex: 1,
          overflow: 'auto',
          padding: '0 16px 16px',
        }}
      >
        <SpaceBetween size="s">
          {sortedCategories.map((category) => {
            const widgets = groupedWidgets.get(category) ?? [];
            if (widgets.length === 0) return null;

            return (
              <ExpandableSection
                key={category}
                headerText={WIDGET_CATEGORIES[category].name}
                expanded={expandedCategories.has(category)}
                onChange={() => toggleCategory(category)}
                variant="footer"
              >
                <SpaceBetween size="xs">
                  {widgets.map((widget, index) => (
                    <WidgetPaletteItem
                      key={`${widget.type}-${widget.name}-${index}`}
                      definition={widget}
                      onClick={() => onWidgetClick?.(widget)}
                    />
                  ))}
                </SpaceBetween>
              </ExpandableSection>
            );
          })}
        </SpaceBetween>

        {/* 空状态 */}
        {filteredWidgets.length === 0 && (
          <Box
            textAlign="center"
            color="text-status-inactive"
            padding={{ top: 'l' }}
          >
            没有找到匹配的组件
          </Box>
        )}
      </div>
    </div>
  );
};

export default WidgetPalette;
