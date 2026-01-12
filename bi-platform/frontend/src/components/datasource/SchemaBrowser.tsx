/**
 * 数据源 Schema 浏览器组件
 * 树形结构展示数据源的表和字段，支持搜索过滤和展开折叠
 */

import React, { useState, useCallback, useMemo } from 'react';
import {
  Box,
  Input,
  SpaceBetween,
  Spinner,
  Icon,
  Button,
  Badge,
  Container,
  Header,
  StatusIndicator,
} from '@cloudscape-design/components';
import type {
  TableSchema,
  ColumnSchema,
  DataSourceSchema,
} from '@/types';

// ============================================================================
// 类型定义
// ============================================================================

export interface SchemaBrowserProps {
  /** 数据源 ID */
  dataSourceId: string;
  /** Schema 数据 */
  schema?: DataSourceSchema;
  /** 是否加载中 */
  loading?: boolean;
  /** 加载错误信息 */
  error?: string;
  /** 表选择回调 */
  onTableSelect?: (table: TableSchema) => void;
  /** 字段选择回调 */
  onFieldSelect?: (table: TableSchema, field: ColumnSchema) => void;
  /** 刷新回调 */
  onRefresh?: () => void;
  /** 是否显示行数 */
  showRowCount?: boolean;
  /** 是否显示表大小 */
  showTableSize?: boolean;
}

interface TreeNode {
  id: string;
  label: string;
  type: 'schema' | 'table' | 'view' | 'column';
  icon: string;
  children?: TreeNode[];
  metadata?: TableSchema | ColumnSchema;
  badge?: string;
  badgeColor?: 'blue' | 'grey' | 'green' | 'red';
}

// ============================================================================
// 工具函数
// ============================================================================

/**
 * 根据数据类型获取对应的图标
 */
function getColumnTypeIcon(dataType: string): string {
  const type = dataType.toLowerCase();

  // 数值类型
  if (
    type.includes('int') ||
    type.includes('number') ||
    type.includes('decimal') ||
    type.includes('float') ||
    type.includes('double') ||
    type.includes('numeric')
  ) {
    return 'status-positive';
  }

  // 文本类型
  if (
    type.includes('char') ||
    type.includes('text') ||
    type.includes('string') ||
    type.includes('varchar')
  ) {
    return 'file';
  }

  // 日期时间类型
  if (
    type.includes('date') ||
    type.includes('time') ||
    type.includes('timestamp')
  ) {
    return 'calendar';
  }

  // 布尔类型
  if (type.includes('bool')) {
    return 'check';
  }

  // 复杂类型
  if (
    type.includes('json') ||
    type.includes('array') ||
    type.includes('object') ||
    type.includes('struct')
  ) {
    return 'script';
  }

  // 二进制类型
  if (type.includes('binary') || type.includes('blob') || type.includes('bytes')) {
    return 'file-open';
  }

  // UUID 类型
  if (type.includes('uuid')) {
    return 'key';
  }

  return 'status-info';
}

/**
 * 格式化行数显示
 */
function formatRowCount(count: number): string {
  if (count >= 1000000000) return `${(count / 1000000000).toFixed(1)}B`;
  if (count >= 1000000) return `${(count / 1000000).toFixed(1)}M`;
  if (count >= 1000) return `${(count / 1000).toFixed(1)}K`;
  return count.toString();
}

/**
 * 格式化表大小显示
 */
function formatTableSize(bytes: number): string {
  if (bytes >= 1099511627776) return `${(bytes / 1099511627776).toFixed(1)} TB`;
  if (bytes >= 1073741824) return `${(bytes / 1073741824).toFixed(1)} GB`;
  if (bytes >= 1048576) return `${(bytes / 1048576).toFixed(1)} MB`;
  if (bytes >= 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${bytes} B`;
}

/**
 * 获取表类型的显示图标
 */
function getTableTypeIcon(type: TableSchema['type']): string {
  switch (type) {
    case 'view':
      return 'view-horizontal';
    case 'materialized_view':
      return 'view-full';
    default:
      return 'menu';
  }
}

/**
 * 获取表类型的显示标签
 */
function getTableTypeLabel(type: TableSchema['type']): string {
  switch (type) {
    case 'view':
      return '视图';
    case 'materialized_view':
      return '物化视图';
    default:
      return '表';
  }
}

// ============================================================================
// 组件实现
// ============================================================================

export default function SchemaBrowser({
  dataSourceId,
  schema,
  loading = false,
  error,
  onTableSelect,
  onFieldSelect,
  onRefresh,
  showRowCount = true,
  showTableSize = false,
}: SchemaBrowserProps) {
  const [searchText, setSearchText] = useState('');
  const [expandedNodes, setExpandedNodes] = useState<Set<string>>(new Set());
  const [selectedNodeId, setSelectedNodeId] = useState<string | null>(null);

  // ============================================================================
  // 构建树形结构
  // ============================================================================

  const treeData = useMemo(() => {
    if (!schema) return [];

    const nodes: TreeNode[] = [];

    // 按 schema 分组表
    const schemaGroups = new Map<string, TableSchema[]>();

    // 合并 tables 和 views
    const allTables = [...(schema.tables || []), ...(schema.views || [])];

    allTables.forEach((table) => {
      const schemaName = table.schema || 'public';
      if (!schemaGroups.has(schemaName)) {
        schemaGroups.set(schemaName, []);
      }
      schemaGroups.get(schemaName)!.push(table);
    });

    // 如果只有一个 schema，直接展示表
    if (schemaGroups.size === 1) {
      const tables = Array.from(schemaGroups.values())[0];
      tables.forEach((table) => {
        const tableNode: TreeNode = {
          id: `table:${table.schema || 'public'}.${table.name}`,
          label: table.name,
          type: table.type === 'view' || table.type === 'materialized_view' ? 'view' : 'table',
          icon: getTableTypeIcon(table.type),
          metadata: table,
          children: [],
        };

        // 添加列节点
        table.columns.forEach((column) => {
          const columnNode: TreeNode = {
            id: `column:${table.schema || 'public'}.${table.name}.${column.name}`,
            label: column.name,
            type: 'column',
            icon: getColumnTypeIcon(column.dataType),
            metadata: column,
          };

          // 主键标记
          if (column.isPrimaryKey) {
            columnNode.badge = 'PK';
            columnNode.badgeColor = 'blue';
          } else if (column.isForeignKey) {
            columnNode.badge = 'FK';
            columnNode.badgeColor = 'green';
          }

          tableNode.children!.push(columnNode);
        });

        nodes.push(tableNode);
      });
    } else {
      // 多个 schema，按 schema 分组
      schemaGroups.forEach((tables, schemaName) => {
        const schemaNode: TreeNode = {
          id: `schema:${schemaName}`,
          label: schemaName,
          type: 'schema',
          icon: 'folder',
          children: [],
        };

        tables.forEach((table) => {
          const tableNode: TreeNode = {
            id: `table:${schemaName}.${table.name}`,
            label: table.name,
            type: table.type === 'view' || table.type === 'materialized_view' ? 'view' : 'table',
            icon: getTableTypeIcon(table.type),
            metadata: table,
            children: [],
          };

          table.columns.forEach((column) => {
            const columnNode: TreeNode = {
              id: `column:${schemaName}.${table.name}.${column.name}`,
              label: column.name,
              type: 'column',
              icon: getColumnTypeIcon(column.dataType),
              metadata: column,
            };

            if (column.isPrimaryKey) {
              columnNode.badge = 'PK';
              columnNode.badgeColor = 'blue';
            } else if (column.isForeignKey) {
              columnNode.badge = 'FK';
              columnNode.badgeColor = 'green';
            }

            tableNode.children!.push(columnNode);
          });

          schemaNode.children!.push(tableNode);
        });

        nodes.push(schemaNode);
      });
    }

    return nodes;
  }, [schema]);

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
        ?.map((child) => filterNode(child))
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
      .map((node) => filterNode(node))
      .filter((node): node is TreeNode => node !== null);
  }, [treeData, searchText]);

  // ============================================================================
  // 展开/折叠
  // ============================================================================

  const toggleNode = useCallback((nodeId: string) => {
    setExpandedNodes((prev) => {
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
      nodes.forEach((node) => {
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
  // 节点点击处理
  // ============================================================================

  const handleNodeClick = useCallback(
    (node: TreeNode) => {
      setSelectedNodeId(node.id);

      if (node.type === 'table' || node.type === 'view') {
        onTableSelect?.(node.metadata as TableSchema);
      } else if (node.type === 'column') {
        // 查找父表
        const parts = node.id.replace('column:', '').split('.');
        const tableName = parts.length === 3 ? parts[1] : parts[0];
        const schemaName = parts.length === 3 ? parts[0] : 'public';

        const allTables = [...(schema?.tables || []), ...(schema?.views || [])];
        const parentTable = allTables.find(
          (t) => t.name === tableName && (t.schema || 'public') === schemaName
        );

        if (parentTable) {
          onFieldSelect?.(parentTable, node.metadata as ColumnSchema);
        }
      }
    },
    [schema, onTableSelect, onFieldSelect]
  );

  // ============================================================================
  // 渲染树节点
  // ============================================================================

  const renderTreeNode = (node: TreeNode, level: number = 0) => {
    const isExpanded = expandedNodes.has(node.id);
    const hasChildren = node.children && node.children.length > 0;
    const paddingLeft = level * 16;
    const isSelected = selectedNodeId === node.id;

    // 获取表的额外信息
    const tableMetadata = node.metadata as TableSchema | undefined;
    const columnMetadata = node.metadata as ColumnSchema | undefined;

    return (
      <div key={node.id}>
        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            padding: '6px 8px',
            paddingLeft: `${paddingLeft + 8}px`,
            cursor: 'pointer',
            borderRadius: '4px',
            backgroundColor: isSelected ? 'rgba(0, 114, 211, 0.1)' : 'transparent',
          }}
          className="schema-browser-node"
          onClick={() => {
            if (hasChildren) {
              toggleNode(node.id);
            }
            handleNodeClick(node);
          }}
        >
          {/* 展开/折叠图标 */}
          <span style={{ width: '16px', marginRight: '4px', flexShrink: 0 }}>
            {hasChildren && (
              <Icon
                name={isExpanded ? 'caret-down-filled' : 'caret-right-filled'}
                size="small"
              />
            )}
          </span>

          {/* 节点图标 */}
          <Icon name={node.icon as any} size="small" />

          {/* 标签 */}
          <span
            style={{
              marginLeft: '8px',
              flex: 1,
              overflow: 'hidden',
              textOverflow: 'ellipsis',
              whiteSpace: 'nowrap',
            }}
          >
            {node.label}
          </span>

          {/* 列类型和可空标记 */}
          {node.type === 'column' && columnMetadata && (
            <SpaceBetween direction="horizontal" size="xxs">
              {columnMetadata.nullable && (
                <span style={{ fontSize: '10px', color: '#888' }}>NULL</span>
              )}
              <span style={{ fontSize: '11px', color: '#666' }}>
                {columnMetadata.dataType}
              </span>
            </SpaceBetween>
          )}

          {/* 主键/外键标记 */}
          {node.badge && (
            <Badge color={node.badgeColor || 'grey'}>{node.badge}</Badge>
          )}

          {/* 表的行数 */}
          {(node.type === 'table' || node.type === 'view') &&
            showRowCount &&
            tableMetadata?.rowCount !== undefined && (
              <Badge color="grey">{formatRowCount(tableMetadata.rowCount)} 行</Badge>
            )}

          {/* 表大小 */}
          {(node.type === 'table' || node.type === 'view') &&
            showTableSize &&
            tableMetadata?.sizeBytes !== undefined && (
              <Badge color="grey">{formatTableSize(tableMetadata.sizeBytes)}</Badge>
            )}

          {/* 视图标记 */}
          {node.type === 'view' && (
            <Badge color="blue">{getTableTypeLabel(tableMetadata?.type || 'view')}</Badge>
          )}
        </div>

        {/* 子节点 */}
        {hasChildren && isExpanded && (
          <div>{node.children!.map((child) => renderTreeNode(child, level + 1))}</div>
        )}
      </div>
    );
  };

  // ============================================================================
  // 统计信息
  // ============================================================================

  const stats = useMemo(() => {
    if (!schema) return { tables: 0, views: 0, columns: 0 };

    const tables = schema.tables?.length || 0;
    const views = schema.views?.length || 0;
    const columns =
      (schema.tables?.reduce((sum, t) => sum + t.columns.length, 0) || 0) +
      (schema.views?.reduce((sum, t) => sum + t.columns.length, 0) || 0);

    return { tables, views, columns };
  }, [schema]);

  // ============================================================================
  // 渲染
  // ============================================================================

  return (
    <Container
      header={
        <Header
          variant="h3"
          counter={`(${stats.tables} 表, ${stats.views} 视图)`}
          actions={
            <SpaceBetween direction="horizontal" size="xs">
              <Button
                variant="inline-icon"
                iconName="treeview-expand"
                onClick={expandAll}
                ariaLabel="展开全部"
              />
              <Button
                variant="inline-icon"
                iconName="treeview-collapse"
                onClick={collapseAll}
                ariaLabel="折叠全部"
              />
              {onRefresh && (
                <Button
                  variant="inline-icon"
                  iconName="refresh"
                  onClick={onRefresh}
                  loading={loading}
                  ariaLabel="刷新"
                />
              )}
            </SpaceBetween>
          }
        >
          Schema 浏览器
        </Header>
      }
    >
      <SpaceBetween size="m">
        {/* 搜索框 */}
        <Input
          value={searchText}
          onChange={({ detail }) => setSearchText(detail.value)}
          placeholder="搜索表或字段..."
          type="search"
        />

        {/* 错误提示 */}
        {error && (
          <Box color="text-status-error">
            <StatusIndicator type="error">{error}</StatusIndicator>
          </Box>
        )}

        {/* 树形列表 */}
        <div
          style={{
            maxHeight: '500px',
            overflow: 'auto',
            border: '1px solid #d5dbdb',
            borderRadius: '8px',
            padding: '8px',
          }}
        >
          {loading ? (
            <Box textAlign="center" padding="l">
              <Spinner />
              <Box color="text-body-secondary" padding={{ top: 's' }}>
                加载 Schema 中...
              </Box>
            </Box>
          ) : filteredTree.length === 0 ? (
            <Box textAlign="center" padding="l" color="text-status-inactive">
              {searchText ? '未找到匹配的表或字段' : '暂无 Schema 数据'}
            </Box>
          ) : (
            filteredTree.map((node) => renderTreeNode(node))
          )}
        </div>

        {/* 图例说明 */}
        <Box fontSize="body-s" color="text-body-secondary">
          <SpaceBetween direction="horizontal" size="m">
            <span>
              <Badge color="blue">PK</Badge> 主键
            </span>
            <span>
              <Badge color="green">FK</Badge> 外键
            </span>
            <span>
              <Icon name="menu" size="small" /> 表
            </span>
            <span>
              <Icon name="view-horizontal" size="small" /> 视图
            </span>
          </SpaceBetween>
        </Box>
      </SpaceBetween>

      {/* 悬停样式 */}
      <style>{`
        .schema-browser-node:hover {
          background-color: rgba(0, 0, 0, 0.05) !important;
        }
      `}</style>
    </Container>
  );
}

export { SchemaBrowser };
