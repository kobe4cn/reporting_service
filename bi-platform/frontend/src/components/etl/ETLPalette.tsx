/**
 * ETL 节点调色板组件
 *
 * 以可折叠分组的方式展示所有可用的 ETL 节点类型，
 * 支持搜索过滤和拖拽到画布功能。
 */

import React, { useMemo, useState, useCallback } from 'react';
import {
  SpaceBetween,
  ExpandableSection,
  TextFilter,
  Box,
  Icon,
} from '@cloudscape-design/components';
import { ETL_NODE_DEFINITIONS, type ETLNodeDefinition } from '@/types';
import { useUIStore } from '@/stores';

/** 节点类别配置 */
type NodeCategory = 'source' | 'transform' | 'output';

interface CategoryConfig {
  name: string;
  description: string;
  order: number;
}

const NODE_CATEGORIES: Record<NodeCategory, CategoryConfig> = {
  source: {
    name: '数据源',
    description: '从外部系统读取数据',
    order: 1,
  },
  transform: {
    name: '转换',
    description: '数据清洗、转换和处理',
    order: 2,
  },
  output: {
    name: '输出',
    description: '将数据写入目标系统',
    order: 3,
  },
};

/** 图标名称到 Cloudscape Icon 名称的映射 */
const ICON_MAP: Record<string, string> = {
  database: 'share',
  edit: 'edit',
  filter: 'filter',
  calculator: 'settings',
  merge: 'download',
  cluster: 'group-active',
  'sort-ascending': 'caret-up-filled',
  copy: 'copy',
  search: 'search',
  function: 'script',
  code: 'script',
  branches: 'folder',
  export: 'upload',
};

export interface ETLPaletteProps {
  /** 节点拖拽开始时的回调 */
  onDragStart?: (event: React.DragEvent, definition: ETLNodeDefinition) => void;
  /** 点击节点时的回调 */
  onNodeClick?: (definition: ETLNodeDefinition) => void;
}

/**
 * ETL 节点调色板项组件
 */
interface ETLPaletteItemProps {
  definition: ETLNodeDefinition;
  onDragStart?: (event: React.DragEvent) => void;
  onClick?: () => void;
}

const ETLPaletteItem: React.FC<ETLPaletteItemProps> = ({
  definition,
  onDragStart,
  onClick,
}) => {
  const { resolvedTheme } = useUIStore();
  const isDark = resolvedTheme === 'dark';

  const handleDragStart = useCallback(
    (event: React.DragEvent) => {
      // 设置拖拽数据，包含节点定义的完整信息
      event.dataTransfer.setData(
        'application/json',
        JSON.stringify({
          type: 'etl-node',
          nodeType: definition.type,
          definition,
        })
      );
      event.dataTransfer.effectAllowed = 'copy';
      onDragStart?.(event);
    },
    [definition, onDragStart]
  );

  return (
    <div
      draggable
      onDragStart={handleDragStart}
      onClick={onClick}
      style={{
        display: 'flex',
        alignItems: 'center',
        gap: 12,
        padding: '10px 12px',
        backgroundColor: isDark ? '#192534' : '#ffffff',
        border: `1px solid ${isDark ? '#354150' : '#e9ebed'}`,
        borderRadius: 8,
        cursor: 'grab',
        transition: 'all 0.2s ease',
        userSelect: 'none',
      }}
      onMouseEnter={(e) => {
        e.currentTarget.style.borderColor = definition.color;
        e.currentTarget.style.boxShadow = `0 2px 8px ${definition.color}33`;
      }}
      onMouseLeave={(e) => {
        e.currentTarget.style.borderColor = isDark ? '#354150' : '#e9ebed';
        e.currentTarget.style.boxShadow = 'none';
      }}
    >
      {/* 节点图标 */}
      <div
        style={{
          width: 40,
          height: 40,
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'center',
          backgroundColor: `${definition.color}20`,
          borderRadius: 8,
          color: definition.color,
        }}
      >
        <Icon
          name={ICON_MAP[definition.icon] as any || 'settings'}
          size="medium"
        />
      </div>

      {/* 节点信息 */}
      <div style={{ flex: 1, minWidth: 0 }}>
        <Box fontSize="body-s" fontWeight="bold" color="text-body-secondary">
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

      {/* 拖拽提示图标 */}
      <div
        style={{
          opacity: 0.4,
          display: 'flex',
          alignItems: 'center',
        }}
      >
        <Icon name="drag-indicator" size="small" />
      </div>
    </div>
  );
};

/**
 * ETL 节点调色板组件
 *
 * 展示所有可用的 ETL 节点，按类别分组，支持搜索过滤和拖拽。
 */
export const ETLPalette: React.FC<ETLPaletteProps> = ({
  onDragStart,
  onNodeClick,
}) => {
  const { resolvedTheme } = useUIStore();
  const isDark = resolvedTheme === 'dark';

  const [filterText, setFilterText] = useState('');
  const [expandedCategories, setExpandedCategories] = useState<Set<NodeCategory>>(
    new Set(['source', 'transform', 'output'])
  );

  // 根据搜索文本过滤节点
  const filteredNodes = useMemo(() => {
    if (!filterText.trim()) return ETL_NODE_DEFINITIONS;

    const lowerFilter = filterText.toLowerCase().trim();
    return ETL_NODE_DEFINITIONS.filter(
      (node) =>
        node.name.toLowerCase().includes(lowerFilter) ||
        node.description.toLowerCase().includes(lowerFilter) ||
        node.type.toLowerCase().includes(lowerFilter)
    );
  }, [filterText]);

  // 按类别分组节点
  const groupedNodes = useMemo(() => {
    const grouped = new Map<NodeCategory, ETLNodeDefinition[]>();

    for (const node of filteredNodes) {
      const category = node.category;
      const existing = grouped.get(category) ?? [];
      existing.push(node);
      grouped.set(category, existing);
    }

    return grouped;
  }, [filteredNodes]);

  // 按配置顺序排序类别
  const sortedCategories = useMemo(() => {
    return Array.from(groupedNodes.keys()).sort(
      (a, b) => NODE_CATEGORIES[a].order - NODE_CATEGORIES[b].order
    );
  }, [groupedNodes]);

  // 切换类别展开/折叠状态
  const toggleCategory = useCallback((category: NodeCategory) => {
    setExpandedCategories((prev) => {
      const next = new Set(prev);
      if (next.has(category)) {
        next.delete(category);
      } else {
        next.add(category);
      }
      return next;
    });
  }, []);

  // 处理节点拖拽开始
  const handleNodeDragStart = useCallback(
    (event: React.DragEvent, definition: ETLNodeDefinition) => {
      onDragStart?.(event, definition);
    },
    [onDragStart]
  );

  return (
    <div
      style={{
        height: '100%',
        display: 'flex',
        flexDirection: 'column',
        backgroundColor: isDark ? '#0f1b2a' : '#ffffff',
      }}
    >
      {/* 标题区域 */}
      <div
        style={{
          padding: '16px',
          borderBottom: `1px solid ${isDark ? '#354150' : '#e9ebed'}`,
        }}
      >
        <Box fontSize="heading-s" fontWeight="bold">
          节点
        </Box>
        <Box
          fontSize="body-s"
          color="text-status-inactive"
          margin={{ top: 'xxs' }}
        >
          拖拽节点到画布构建数据流
        </Box>
      </div>

      {/* 搜索过滤 */}
      <div style={{ padding: '12px 16px' }}>
        <TextFilter
          filteringText={filterText}
          filteringPlaceholder="搜索节点..."
          onChange={(e) => setFilterText(e.detail.filteringText)}
        />
      </div>

      {/* 节点列表 */}
      <div
        style={{
          flex: 1,
          overflow: 'auto',
          padding: '0 16px 16px',
        }}
      >
        <SpaceBetween size="s">
          {sortedCategories.map((category) => {
            const nodes = groupedNodes.get(category) ?? [];
            if (nodes.length === 0) return null;

            const categoryConfig = NODE_CATEGORIES[category];

            return (
              <ExpandableSection
                key={category}
                headerText={`${categoryConfig.name} (${nodes.length})`}
                headerDescription={categoryConfig.description}
                expanded={expandedCategories.has(category)}
                onChange={() => toggleCategory(category)}
                variant="footer"
              >
                <SpaceBetween size="xs">
                  {nodes.map((node) => (
                    <ETLPaletteItem
                      key={`${node.type}-${node.name}`}
                      definition={node}
                      onDragStart={(e) => handleNodeDragStart(e, node)}
                      onClick={() => onNodeClick?.(node)}
                    />
                  ))}
                </SpaceBetween>
              </ExpandableSection>
            );
          })}
        </SpaceBetween>

        {/* 空状态：没有匹配的节点 */}
        {filteredNodes.length === 0 && (
          <Box
            textAlign="center"
            color="text-status-inactive"
            padding={{ top: 'l' }}
          >
            <SpaceBetween size="xs" direction="vertical" alignItems="center">
              <Icon name="search" size="big" />
              <div>没有找到匹配的节点</div>
              <Box fontSize="body-s">
                尝试使用其他关键词搜索
              </Box>
            </SpaceBetween>
          </Box>
        )}
      </div>
    </div>
  );
};

export default ETLPalette;
