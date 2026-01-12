/**
 * 表节点组件
 *
 * 在 ER 图中展示数据表，包括字段列表、主键/外键标识、数据类型等。
 * 可拖拽定位，支持字段连接点用于创建关系。
 */

import React, { memo, useCallback } from 'react';
import { Handle, Position, NodeProps } from 'reactflow';
import { Box, Icon, Badge, SpaceBetween, Popover } from '@cloudscape-design/components';
import type { DatasetTableConfig as TableConfig, FieldConfig, DataType } from '../../types';

// ============================================================================
// 类型定义
// ============================================================================

export interface TableNodeData {
  table: TableConfig;
  primaryKeys: string[];
  foreignKeys: Map<string, { targetTable: string; targetField: string }>;
  isSelected: boolean;
  onFieldClick?: (fieldId: string) => void;
  onTableDoubleClick?: (tableId: string) => void;
}

// ============================================================================
// 数据类型图标映射
// ============================================================================

const getDataTypeIcon = (dataType: DataType): string => {
  switch (dataType) {
    case 'string':
      return 'file';
    case 'integer':
    case 'float':
    case 'decimal':
      return 'status-positive';
    case 'boolean':
      return 'check';
    case 'date':
    case 'datetime':
    case 'time':
      return 'calendar';
    case 'json':
    case 'array':
      return 'script';
    default:
      return 'status-info';
  }
};

const getDataTypeColor = (dataType: DataType): string => {
  switch (dataType) {
    case 'string':
      return '#2196F3';
    case 'integer':
    case 'float':
    case 'decimal':
      return '#4CAF50';
    case 'boolean':
      return '#9C27B0';
    case 'date':
    case 'datetime':
    case 'time':
      return '#FF9800';
    case 'json':
    case 'array':
      return '#795548';
    default:
      return '#607D8B';
  }
};

// ============================================================================
// 字段行组件
// ============================================================================

interface FieldRowProps {
  field: FieldConfig;
  isPrimaryKey: boolean;
  foreignKeyInfo?: { targetTable: string; targetField: string };
  onClick?: () => void;
}

const FieldRow: React.FC<FieldRowProps> = memo(({
  field,
  isPrimaryKey,
  foreignKeyInfo,
  onClick,
}) => {
  return (
    <div
      style={{
        display: 'flex',
        alignItems: 'center',
        padding: '4px 8px',
        borderBottom: '1px solid #e0e0e0',
        cursor: 'pointer',
        position: 'relative',
      }}
      className="er-field-row"
      onClick={onClick}
    >
      {/* 左侧连接点 */}
      <Handle
        type="target"
        position={Position.Left}
        id={`${field.id}-left`}
        style={{
          width: 8,
          height: 8,
          background: getDataTypeColor(field.dataType),
          border: 'none',
        }}
      />

      {/* 主键/外键标识 */}
      <span style={{ width: 20, marginRight: 4 }}>
        {isPrimaryKey && (
          <Popover
            content="主键"
            dismissButton={false}
            position="right"
            size="small"
            triggerType="custom"
          >
            <Icon name="key" size="small" variant="warning" />
          </Popover>
        )}
        {foreignKeyInfo && (
          <Popover
            content={`外键 → ${foreignKeyInfo.targetTable}.${foreignKeyInfo.targetField}`}
            dismissButton={false}
            position="right"
            size="small"
            triggerType="custom"
          >
            <Icon name="share" size="small" variant="link" />
          </Popover>
        )}
      </span>

      {/* 数据类型图标 */}
      <Icon name={getDataTypeIcon(field.dataType) as any} size="small" />

      {/* 字段名称 */}
      <span style={{ marginLeft: 8, flex: 1, fontSize: 12 }}>
        {field.displayName || field.name}
      </span>

      {/* 数据类型标签 */}
      <span
        style={{
          fontSize: 10,
          color: getDataTypeColor(field.dataType),
          marginLeft: 4,
        }}
      >
        {field.dataType}
      </span>

      {/* 字段类型标识 */}
      {field.fieldType === 'measure' && (
        <Badge color="blue">度量</Badge>
      )}

      {/* 右侧连接点 */}
      <Handle
        type="source"
        position={Position.Right}
        id={`${field.id}-right`}
        style={{
          width: 8,
          height: 8,
          background: getDataTypeColor(field.dataType),
          border: 'none',
        }}
      />
    </div>
  );
});

FieldRow.displayName = 'FieldRow';

// ============================================================================
// 表节点组件
// ============================================================================

export const TableNode: React.FC<NodeProps<TableNodeData>> = memo(({ data, selected }) => {
  const { table, primaryKeys, foreignKeys, onFieldClick, onTableDoubleClick } = data;

  const handleDoubleClick = useCallback(() => {
    onTableDoubleClick?.(table.id);
  }, [table.id, onTableDoubleClick]);

  return (
    <div
      style={{
        background: '#fff',
        borderRadius: 8,
        boxShadow: selected
          ? '0 0 0 2px #0972d3, 0 4px 12px rgba(0,0,0,0.15)'
          : '0 2px 8px rgba(0,0,0,0.1)',
        minWidth: 200,
        maxWidth: 300,
        overflow: 'hidden',
      }}
      onDoubleClick={handleDoubleClick}
    >
      {/* 表头 */}
      <div
        style={{
          background: '#0972d3',
          color: '#fff',
          padding: '8px 12px',
          display: 'flex',
          alignItems: 'center',
          gap: 8,
        }}
      >
        <Icon name="menu" size="small" variant="inverted" />
        <SpaceBetween direction="vertical" size="xxxs">
          <span style={{ fontWeight: 600, fontSize: 14 }}>
            {table.alias || table.name}
          </span>
          {table.alias && (
            <span style={{ fontSize: 11, opacity: 0.8 }}>
              {table.sourceTable}
            </span>
          )}
        </SpaceBetween>
        {table.description && (
          <Popover
            content={table.description}
            dismissButton={false}
            position="top"
            size="small"
            triggerType="custom"
          >
            <Icon name="status-info" size="small" variant="inverted" />
          </Popover>
        )}
      </div>

      {/* 字段列表 */}
      <div style={{ maxHeight: 300, overflowY: 'auto' }}>
        {table.fields.map((field) => (
          <FieldRow
            key={field.id}
            field={field}
            isPrimaryKey={primaryKeys.includes(field.id)}
            foreignKeyInfo={foreignKeys.get(field.id)}
            onClick={() => onFieldClick?.(field.id)}
          />
        ))}
      </div>

      {/* 统计信息 */}
      <div
        style={{
          background: '#f5f5f5',
          padding: '4px 12px',
          fontSize: 11,
          color: '#666',
          display: 'flex',
          justifyContent: 'space-between',
        }}
      >
        <span>{table.fields.length} 字段</span>
        <span>
          {table.fields.filter((f) => f.fieldType === 'dimension').length} 维度 |{' '}
          {table.fields.filter((f) => f.fieldType === 'measure').length} 度量
        </span>
      </div>

      {/* 样式 */}
      <style>{`
        .er-field-row:hover {
          background-color: #f5f9fc;
        }
      `}</style>
    </div>
  );
});

TableNode.displayName = 'TableNode';

export default TableNode;
