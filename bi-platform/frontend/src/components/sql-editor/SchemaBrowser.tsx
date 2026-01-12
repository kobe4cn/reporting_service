/**
 * Schema 浏览器组件
 *
 * 树形展示数据库结构，支持搜索和快速插入表/列名。
 */

import React, { useState, useCallback, useMemo } from 'react';
import {
  Box,
  Input,
  SpaceBetween,
  Spinner,
  Icon,
  Button,
  Popover,
  Badge,
} from '@cloudscape-design/components';
import type { SchemaMetadata, TableMetadata, ColumnMetadata } from '../../types';

// ============================================================================
// 类型定义
// ============================================================================

interface SchemaBrowserProps {
  /** 数据源 ID */
  dataSourceId?: string;
  /** Schema 列表 */
  schemas: SchemaMetadata[];
  /** 表列表 (按 schema 分组) */
  tables: Map<string, TableMetadata[]>;
  /** 列列表 (按 schema.table 分组) */
  columns: Map<string, ColumnMetadata[]>;
  /** 是否加载中 */
  loading?: boolean;
  /** 表格点击回调 */
  onTableClick?: (schema: string, table: string) => void;
  /** 列点击回调 */
  onColumnClick?: (schema: string, table: string, column: string) => void;
  /** 插入文本回调 (用于插入到 SQL 编辑器) */
  onInsert?: (text: string) => void;
  /** 刷新回调 */
  onRefresh?: () => void;
}

interface TreeNode {
  id: string;
  label: string;
  type: 'schema' | 'table' | 'column';
  icon: string;
  children?: TreeNode[];
  metadata?: any;
}

// ============================================================================
// 图标映射
// ============================================================================

const getColumnTypeIcon = (dataType: string): string => {
  const type = dataType.toLowerCase();
  if (type.includes('int') || type.includes('number') || type.includes('decimal') || type.includes('float') || type.includes('double')) {
    return 'status-positive'; // 数值类型
  }
  if (type.includes('char') || type.includes('text') || type.includes('string')) {
    return 'file'; // 文本类型
  }
  if (type.includes('date') || type.includes('time') || type.includes('timestamp')) {
    return 'calendar'; // 日期类型
  }
  if (type.includes('bool')) {
    return 'check'; // 布尔类型
  }
  if (type.includes('json') || type.includes('array') || type.includes('object')) {
    return 'script'; // 复杂类型
  }
  return 'status-info'; // 其他类型
};

// ============================================================================
// Schema 浏览器组件
// ============================================================================

export const SchemaBrowser: React.FC<SchemaBrowserProps> = ({
  dataSourceId,
  schemas,
  tables,
  columns,
  loading = false,
  onTableClick,
  onColumnClick,
  onInsert,
  onRefresh,
}) => {
  const [searchText, setSearchText] = useState('');
  const [expandedNodes, setExpandedNodes] = useState<Set<string>>(new Set());

  // ============================================================================
  // 构建树形结构
  // ============================================================================

  const treeData = useMemo(() => {
    const nodes: TreeNode[] = [];

    schemas.forEach(schema => {
      // 跳过系统 schema（如 pg_catalog, information_schema 等）
      if (schema.name.startsWith('pg_') || schema.name === 'information_schema') return;

      const schemaNode: TreeNode = {
        id: `schema:${schema.name}`,
        label: schema.name,
        type: 'schema',
        icon: 'folder',
        children: [],
      };

      const schemaTables = tables.get(schema.name) || [];
      schemaTables.forEach(table => {
        const tableNode: TreeNode = {
          id: `table:${schema.name}.${table.name}`,
          label: table.name,
          type: 'table',
          icon: table.type === 'view' || table.type === 'materialized_view' ? 'view-horizontal' : 'menu',
          metadata: table,
          children: [],
        };

        const tableColumns = columns.get(`${schema.name}.${table.name}`) || [];
        tableColumns.forEach(col => {
          tableNode.children!.push({
            id: `column:${schema.name}.${table.name}.${col.name}`,
            label: col.name,
            type: 'column',
            icon: getColumnTypeIcon(col.dataType),
            metadata: col,
          });
        });

        schemaNode.children!.push(tableNode);
      });

      nodes.push(schemaNode);
    });

    return nodes;
  }, [schemas, tables, columns]);

  // ============================================================================
  // 搜索过滤
  // ============================================================================

  const filteredTree = useMemo(() => {
    if (!searchText.trim()) return treeData;

    const searchLower = searchText.toLowerCase();

    const filterNode = (node: TreeNode): TreeNode | null => {
      // 检查当前节点是否匹配
      const matches = node.label.toLowerCase().includes(searchLower);

      // 递归过滤子节点
      const filteredChildren = node.children
        ?.map(child => filterNode(child))
        .filter((child): child is TreeNode => child !== null);

      // 如果当前节点匹配或有匹配的子节点，保留该节点
      if (matches || (filteredChildren && filteredChildren.length > 0)) {
        return {
          ...node,
          children: filteredChildren || node.children,
        };
      }

      return null;
    };

    return treeData
      .map(node => filterNode(node))
      .filter((node): node is TreeNode => node !== null);
  }, [treeData, searchText]);

  // ============================================================================
  // 展开/折叠
  // ============================================================================

  const toggleNode = useCallback((nodeId: string) => {
    setExpandedNodes(prev => {
      const next = new Set(prev);
      if (next.has(nodeId)) {
        next.delete(nodeId);
      } else {
        next.add(nodeId);
      }
      return next;
    });
  }, []);

  const expandAll = useCallback(() => {
    const allIds = new Set<string>();
    const collectIds = (nodes: TreeNode[]) => {
      nodes.forEach(node => {
        if (node.children && node.children.length > 0) {
          allIds.add(node.id);
          collectIds(node.children);
        }
      });
    };
    collectIds(treeData);
    setExpandedNodes(allIds);
  }, [treeData]);

  const collapseAll = useCallback(() => {
    setExpandedNodes(new Set());
  }, []);

  // ============================================================================
  // 渲染树节点
  // ============================================================================

  const renderTreeNode = (node: TreeNode, level: number = 0) => {
    const isExpanded = expandedNodes.has(node.id);
    const hasChildren = node.children && node.children.length > 0;
    const paddingLeft = level * 16;

    return (
      <div key={node.id}>
        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            padding: '4px 8px',
            paddingLeft: `${paddingLeft + 8}px`,
            cursor: 'pointer',
            borderRadius: '4px',
          }}
          className="schema-browser-node"
          onClick={() => {
            if (hasChildren) {
              toggleNode(node.id);
            }
            // 触发点击回调
            if (node.type === 'table') {
              const [schema, table] = node.id.replace('table:', '').split('.');
              onTableClick?.(schema, table);
            } else if (node.type === 'column') {
              const parts = node.id.replace('column:', '').split('.');
              onColumnClick?.(parts[0], parts[1], parts[2]);
            }
          }}
          onDoubleClick={() => {
            // 双击插入
            if (node.type === 'table') {
              const [schema, table] = node.id.replace('table:', '').split('.');
              onInsert?.(`"${schema}"."${table}"`);
            } else if (node.type === 'column') {
              onInsert?.(node.label);
            }
          }}
        >
          {/* 展开/折叠图标 */}
          <span style={{ width: '16px', marginRight: '4px' }}>
            {hasChildren && (
              <Icon name={isExpanded ? 'caret-down-filled' : 'caret-right-filled'} size="small" />
            )}
          </span>

          {/* 节点图标 */}
          <Icon name={node.icon as any} size="small" />

          {/* 标签 */}
          <span style={{ marginLeft: '8px', flex: 1 }}>{node.label}</span>

          {/* 类型标签 */}
          {node.type === 'column' && node.metadata && (
            <span style={{ fontSize: '11px', color: '#888', marginLeft: '8px' }}>
              {node.metadata.data_type}
            </span>
          )}

          {/* 行数 */}
          {node.type === 'table' && node.metadata?.row_count !== undefined && (
            <Badge color="grey">{formatRowCount(node.metadata.row_count)}</Badge>
          )}

          {/* 插入按钮 */}
          {onInsert && (node.type === 'table' || node.type === 'column') && (
            <Button
              variant="inline-icon"
              iconName="add-plus"
              onClick={(e) => {
                e.stopPropagation();
                if (node.type === 'table') {
                  const [schema, table] = node.id.replace('table:', '').split('.');
                  onInsert(`"${schema}"."${table}"`);
                } else if (node.type === 'column') {
                  onInsert(node.label);
                }
              }}
            />
          )}
        </div>

        {/* 子节点 */}
        {hasChildren && isExpanded && (
          <div>
            {node.children!.map(child => renderTreeNode(child, level + 1))}
          </div>
        )}
      </div>
    );
  };

  // ============================================================================
  // 格式化行数
  // ============================================================================

  const formatRowCount = (count: number): string => {
    if (count >= 1000000000) return `${(count / 1000000000).toFixed(1)}B`;
    if (count >= 1000000) return `${(count / 1000000).toFixed(1)}M`;
    if (count >= 1000) return `${(count / 1000).toFixed(1)}K`;
    return count.toString();
  };

  // ============================================================================
  // 渲染
  // ============================================================================

  return (
    <div style={{ height: '100%', display: 'flex', flexDirection: 'column' }}>
      {/* 工具栏 */}
      <Box padding="xs">
        <SpaceBetween size="xs">
          <Input
            value={searchText}
            onChange={({ detail }) => setSearchText(detail.value)}
            placeholder="搜索表或列..."
            type="search"
          />

          <SpaceBetween direction="horizontal" size="xs">
            <Button variant="inline-link" onClick={expandAll} iconName="treeview-expand">
              展开
            </Button>
            <Button variant="inline-link" onClick={collapseAll} iconName="treeview-collapse">
              折叠
            </Button>
            {onRefresh && (
              <Button variant="inline-link" onClick={onRefresh} iconName="refresh">
                刷新
              </Button>
            )}
          </SpaceBetween>
        </SpaceBetween>
      </Box>

      {/* 树形列表 */}
      <div style={{ flex: 1, overflow: 'auto' }}>
        {loading ? (
          <Box textAlign="center" padding="l">
            <Spinner />
          </Box>
        ) : filteredTree.length === 0 ? (
          <Box textAlign="center" padding="l" color="text-status-inactive">
            {searchText ? '未找到匹配项' : '暂无数据'}
          </Box>
        ) : (
          filteredTree.map(node => renderTreeNode(node))
        )}
      </div>

      {/* 样式 */}
      <style>{`
        .schema-browser-node:hover {
          background-color: rgba(0, 0, 0, 0.05);
        }
        .schema-browser-node:active {
          background-color: rgba(0, 0, 0, 0.1);
        }
      `}</style>
    </div>
  );
};

export default SchemaBrowser;
