/**
 * 透视表组件
 * 用于多维数据分析和交叉表格展示
 */

import React, { useMemo, useState, useCallback } from 'react';
import {
  Table,
  Box,
  SpaceBetween,
  Icon,
  Badge,
} from '@cloudscape-design/components';

export interface PivotField {
  id: string;
  name: string;
  type: 'dimension' | 'measure';
}

export interface PivotConfig {
  rows: string[];      // 行维度字段 ID
  columns: string[];   // 列维度字段 ID
  values: Array<{      // 度量字段配置
    fieldId: string;
    aggregation: 'sum' | 'avg' | 'count' | 'min' | 'max';
  }>;
}

export interface PivotDataRow {
  [key: string]: any;
}

export interface PivotTableProps {
  data: PivotDataRow[];
  fields: PivotField[];
  config: PivotConfig;
  title?: string;
  loading?: boolean;
  showTotals?: boolean;
  showSubtotals?: boolean;
  collapsible?: boolean;
  onCellClick?: (cell: { row: PivotDataRow; column: string; value: any }) => void;
  onDrill?: (dimension: string, value: any) => void;
}

interface PivotNode {
  key: string;
  value: any;
  label: string;
  children?: PivotNode[];
  depth: number;
  data?: any;
  isTotal?: boolean;
}

// 聚合函数
const aggregations: Record<string, (values: number[]) => number> = {
  sum: (values) => values.reduce((a, b) => a + b, 0),
  avg: (values) => values.length > 0 ? values.reduce((a, b) => a + b, 0) / values.length : 0,
  count: (values) => values.length,
  min: (values) => values.length > 0 ? Math.min(...values) : 0,
  max: (values) => values.length > 0 ? Math.max(...values) : 0,
};

// 格式化数值
function formatValue(value: number, aggregation: string): string {
  if (aggregation === 'count') {
    return value.toLocaleString();
  }
  if (Number.isInteger(value)) {
    return value.toLocaleString();
  }
  return value.toLocaleString(undefined, { minimumFractionDigits: 2, maximumFractionDigits: 2 });
}

// 构建透视树
function buildPivotTree(
  data: PivotDataRow[],
  dimensions: string[],
  depth: number = 0,
  parentKey: string = ''
): PivotNode[] {
  if (depth >= dimensions.length || data.length === 0) {
    return [];
  }

  const dimension = dimensions[depth];
  const groups = new Map<any, PivotDataRow[]>();

  data.forEach(row => {
    const value = row[dimension];
    if (!groups.has(value)) {
      groups.set(value, []);
    }
    groups.get(value)!.push(row);
  });

  const nodes: PivotNode[] = [];

  groups.forEach((groupData, value) => {
    const key = parentKey ? `${parentKey}|${value}` : String(value);
    const node: PivotNode = {
      key,
      value,
      label: String(value),
      depth,
      data: groupData,
      children: buildPivotTree(groupData, dimensions, depth + 1, key),
    };
    nodes.push(node);
  });

  return nodes;
}

// 扁平化透视树为表格行
function flattenPivotTree(
  nodes: PivotNode[],
  rowDimensions: string[],
  colDimensions: string[],
  values: PivotConfig['values'],
  showSubtotals: boolean
): any[] {
  const rows: any[] = [];

  function traverse(node: PivotNode, rowValues: Record<string, any>) {
    const newRowValues = {
      ...rowValues,
      [rowDimensions[node.depth]]: node.value,
    };

    if (node.depth === rowDimensions.length - 1 || !node.children?.length) {
      // 叶子节点或最后一级
      const row: any = {
        _key: node.key,
        _rowValues: newRowValues,
        _data: node.data,
      };

      // 计算每个度量值
      if (node.data) {
        values.forEach(({ fieldId, aggregation }) => {
          const numValues = node.data
            .map((d: any) => parseFloat(d[fieldId]))
            .filter((v: number) => !isNaN(v));
          row[fieldId] = aggregations[aggregation](numValues);
        });
      }

      rows.push(row);
    }

    if (node.children?.length) {
      node.children.forEach(child => traverse(child, newRowValues));

      // 添加小计行
      if (showSubtotals && node.depth < rowDimensions.length - 1) {
        const subtotalRow: any = {
          _key: `${node.key}_subtotal`,
          _rowValues: { ...newRowValues, _subtotal: true },
          _isSubtotal: true,
          _data: node.data,
        };

        values.forEach(({ fieldId, aggregation }) => {
          const numValues = node.data
            .map((d: any) => parseFloat(d[fieldId]))
            .filter((v: number) => !isNaN(v));
          subtotalRow[fieldId] = aggregations[aggregation](numValues);
        });

        rows.push(subtotalRow);
      }
    }
  }

  nodes.forEach(node => traverse(node, {}));
  return rows;
}

export function PivotTable({
  data,
  fields,
  config,
  title,
  loading = false,
  showTotals = true,
  showSubtotals = false,
  collapsible = true,
  onCellClick,
  onDrill,
}: PivotTableProps) {
  const [collapsedKeys, setCollapsedKeys] = useState<Set<string>>(new Set());

  // 获取字段名称映射
  const fieldNameMap = useMemo(() => {
    const map: Record<string, string> = {};
    fields.forEach(f => {
      map[f.id] = f.name;
    });
    return map;
  }, [fields]);

  // 构建透视数据
  const pivotData = useMemo(() => {
    if (!data.length || !config.rows.length) return [];

    const tree = buildPivotTree(data, config.rows);
    return flattenPivotTree(tree, config.rows, config.columns, config.values, showSubtotals);
  }, [data, config, showSubtotals]);

  // 计算总计
  const totalRow = useMemo(() => {
    if (!showTotals || !pivotData.length) return null;

    const total: any = {
      _key: '_total',
      _isTotal: true,
      _rowValues: { _total: true },
    };

    config.values.forEach(({ fieldId, aggregation }) => {
      const allValues = data
        .map(d => parseFloat(d[fieldId]))
        .filter(v => !isNaN(v));
      total[fieldId] = aggregations[aggregation](allValues);
    });

    return total;
  }, [data, config.values, showTotals, pivotData.length]);

  // 切换折叠状态
  const toggleCollapse = useCallback((key: string) => {
    setCollapsedKeys(prev => {
      const next = new Set(prev);
      if (next.has(key)) {
        next.delete(key);
      } else {
        next.add(key);
      }
      return next;
    });
  }, []);

  // 构建表格列定义
  const columnDefinitions = useMemo(() => {
    const columns: any[] = [];

    // 行维度列
    config.rows.forEach((rowField, index) => {
      columns.push({
        id: rowField,
        header: fieldNameMap[rowField] || rowField,
        cell: (item: any) => {
          if (item._isTotal) {
            return index === 0 ? <Badge color="blue">总计</Badge> : '';
          }
          if (item._isSubtotal) {
            return index === config.rows.length - 1
              ? <Badge color="grey">小计</Badge>
              : item._rowValues[rowField];
          }

          const value = item._rowValues[rowField];
          const hasChildren = item._data?.length > 1 && index < config.rows.length - 1;

          return (
            <SpaceBetween direction="horizontal" size="xxs">
              {collapsible && hasChildren && (
                <span
                  onClick={(e) => {
                    e.stopPropagation();
                    toggleCollapse(item._key);
                  }}
                  style={{ cursor: 'pointer', display: 'inline-flex', alignItems: 'center' }}
                >
                  <Icon
                    name={collapsedKeys.has(item._key) ? 'caret-right-filled' : 'caret-down-filled'}
                    size="small"
                  />
                </span>
              )}
              {onDrill ? (
                <span
                  onClick={() => onDrill(rowField, value)}
                  style={{ cursor: 'pointer', color: '#0073bb' }}
                >
                  {value}
                </span>
              ) : (
                value
              )}
            </SpaceBetween>
          );
        },
        width: 150,
      });
    });

    // 度量值列
    config.values.forEach(({ fieldId, aggregation }) => {
      const fieldName = fieldNameMap[fieldId] || fieldId;
      const aggLabel = {
        sum: '求和',
        avg: '平均',
        count: '计数',
        min: '最小',
        max: '最大',
      }[aggregation];

      columns.push({
        id: `${fieldId}_${aggregation}`,
        header: `${fieldName} (${aggLabel})`,
        cell: (item: any) => {
          const value = item[fieldId];
          if (value === undefined) return '-';

          const formatted = formatValue(value, aggregation);
          const isClickable = !!onCellClick;

          return (
            <div
              onClick={isClickable ? () => onCellClick({
                row: item._data?.[0] || {},
                column: fieldId,
                value,
              }) : undefined}
              style={{
                textAlign: 'right',
                cursor: isClickable ? 'pointer' : 'default',
                fontWeight: item._isTotal || item._isSubtotal ? 600 : 400,
                backgroundColor: item._isTotal ? '#e6f7ff' : item._isSubtotal ? '#f5f5f5' : 'transparent',
              }}
            >
              {formatted}
            </div>
          );
        },
        width: 120,
      });
    });

    return columns;
  }, [config, fieldNameMap, collapsible, collapsedKeys, toggleCollapse, onDrill, onCellClick]);

  // 过滤折叠的行
  const visibleRows = useMemo(() => {
    if (!collapsible) return pivotData;

    return pivotData.filter(row => {
      const key = row._key as string;
      // 检查是否有父节点被折叠
      for (const collapsedKey of collapsedKeys) {
        if (key.startsWith(collapsedKey) && key !== collapsedKey) {
          return false;
        }
      }
      return true;
    });
  }, [pivotData, collapsedKeys, collapsible]);

  // 添加总计行
  const allRows = useMemo(() => {
    const rows = [...visibleRows];
    if (totalRow) {
      rows.push(totalRow);
    }
    return rows;
  }, [visibleRows, totalRow]);

  return (
    <Box>
      {title && (
        <Box fontSize="heading-m" fontWeight="bold" margin={{ bottom: 's' }}>
          {title}
        </Box>
      )}
      <Table
        columnDefinitions={columnDefinitions}
        items={allRows}
        loading={loading}
        loadingText="加载中..."
        trackBy="_key"
        stripedRows
        wrapLines
        variant="embedded"
        empty={
          <Box textAlign="center" padding="l">
            暂无数据
          </Box>
        }
      />
    </Box>
  );
}
