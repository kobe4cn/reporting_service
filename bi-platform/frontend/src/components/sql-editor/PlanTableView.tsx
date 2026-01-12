/**
 * 执行计划表格视图组件
 *
 * 以表格形式展示执行计划节点的详细信息。支持排序、筛选、
 * 成本排名等功能，便于快速定位性能瓶颈。
 */

import React, { useMemo, useState, useCallback } from 'react';
import {
  Table,
  Box,
  SpaceBetween,
  Button,
  ButtonDropdown,
  Header,
  Pagination,
  TextFilter,
  Badge,
  ProgressBar,
  Popover,
  Select,
  Container,
  ColumnLayout,
  KeyValuePairs,
} from '@cloudscape-design/components';
import type { TableProps } from '@cloudscape-design/components';
import type { ExecutionPlanNode, ExecutionPlan, ExecutionPlanNodeType } from '../../types';
import { getNodeTypeLabel, isBottleneckNode, hasRowEstimationError } from '../../types';

// ============================================================================
// 类型定义
// ============================================================================

interface PlanTableViewProps {
  /** 执行计划数据 */
  plan: ExecutionPlan;
  /** 选中的节点 ID */
  selectedNodeId?: string;
  /** 节点选中回调 */
  onNodeSelect?: (node: ExecutionPlanNode) => void;
  /** 容器高度 */
  height?: string;
}

interface FlattenedNode {
  node: ExecutionPlanNode;
  depth: number;
  path: string;
  costPercentage: number;
  isBottleneck: boolean;
  hasEstimationError: boolean;
}

type SortingColumn = 'path' | 'nodeType' | 'totalCost' | 'planRows' | 'actualRows' | 'costPercentage';
type SortingDirection = 'ascending' | 'descending';

// ============================================================================
// 辅助函数
// ============================================================================

/**
 * 将树形结构展平为列表
 */
function flattenPlanTree(
  node: ExecutionPlanNode,
  totalCost: number,
  depth: number = 0,
  pathPrefix: string = ''
): FlattenedNode[] {
  const path = pathPrefix ? `${pathPrefix} > ${getNodeTypeLabel(node.nodeType)}` : getNodeTypeLabel(node.nodeType);
  const costPercentage = totalCost > 0 ? (node.totalCost / totalCost) * 100 : 0;

  const current: FlattenedNode = {
    node,
    depth,
    path,
    costPercentage,
    isBottleneck: isBottleneckNode(node, totalCost),
    hasEstimationError: hasRowEstimationError(node),
  };

  const children = node.children.flatMap((child) =>
    flattenPlanTree(child, totalCost, depth + 1, path)
  );

  return [current, ...children];
}

/**
 * 格式化成本数值
 */
function formatCost(cost: number): string {
  if (cost >= 1000000) {
    return `${(cost / 1000000).toFixed(2)}M`;
  }
  if (cost >= 1000) {
    return `${(cost / 1000).toFixed(2)}K`;
  }
  return cost.toFixed(2);
}

/**
 * 格式化行数
 */
function formatRows(rows: number): string {
  if (rows >= 1000000) {
    return `${(rows / 1000000).toFixed(1)}M`;
  }
  if (rows >= 1000) {
    return `${(rows / 1000).toFixed(1)}K`;
  }
  return rows.toString();
}

/**
 * 格式化时间（毫秒）
 */
function formatTime(ms: number): string {
  if (ms >= 1000) {
    return `${(ms / 1000).toFixed(2)}s`;
  }
  return `${ms.toFixed(2)}ms`;
}

// ============================================================================
// 节点类型选项
// ============================================================================

const NODE_TYPE_OPTIONS: Array<{ value: ExecutionPlanNodeType | 'all'; label: string }> = [
  { value: 'all', label: '所有类型' },
  { value: 'SeqScan', label: '顺序扫描' },
  { value: 'IndexScan', label: '索引扫描' },
  { value: 'IndexOnlyScan', label: '仅索引扫描' },
  { value: 'NestedLoop', label: '嵌套循环连接' },
  { value: 'HashJoin', label: '哈希连接' },
  { value: 'MergeJoin', label: '归并连接' },
  { value: 'Sort', label: '排序' },
  { value: 'Hash', label: '哈希' },
  { value: 'Aggregate', label: '聚合' },
  { value: 'HashAggregate', label: '哈希聚合' },
  { value: 'Limit', label: '限制' },
];

// ============================================================================
// 主组件
// ============================================================================

export const PlanTableView: React.FC<PlanTableViewProps> = ({
  plan,
  selectedNodeId,
  onNodeSelect,
  height: _height,
}) => {
  // 状态
  const [filterText, setFilterText] = useState('');
  const [filterNodeType, setFilterNodeType] = useState<ExecutionPlanNodeType | 'all'>('all');
  const [showOnlyBottlenecks, setShowOnlyBottlenecks] = useState(false);
  const [currentPage, setCurrentPage] = useState(1);
  const [sortingColumn, setSortingColumn] = useState<SortingColumn>('costPercentage');
  const [sortingDirection, setSortingDirection] = useState<SortingDirection>('descending');
  const [pageSize] = useState(20);

  // 展平节点数据
  const flattenedNodes = useMemo(() => {
    return flattenPlanTree(plan.rootNode, plan.totalCost);
  }, [plan]);

  // 筛选和排序后的数据
  const filteredAndSortedNodes = useMemo(() => {
    let result = [...flattenedNodes];

    // 文本筛选
    if (filterText) {
      const lowerFilter = filterText.toLowerCase();
      result = result.filter(item =>
        item.path.toLowerCase().includes(lowerFilter) ||
        item.node.relationName?.toLowerCase().includes(lowerFilter) ||
        item.node.indexName?.toLowerCase().includes(lowerFilter) ||
        item.node.filter?.toLowerCase().includes(lowerFilter)
      );
    }

    // 节点类型筛选
    if (filterNodeType !== 'all') {
      result = result.filter(item => item.node.nodeType === filterNodeType);
    }

    // 仅显示瓶颈
    if (showOnlyBottlenecks) {
      result = result.filter(item => item.isBottleneck);
    }

    // 排序
    result.sort((a, b) => {
      let comparison = 0;

      switch (sortingColumn) {
        case 'path':
          comparison = a.path.localeCompare(b.path);
          break;
        case 'nodeType':
          comparison = getNodeTypeLabel(a.node.nodeType).localeCompare(getNodeTypeLabel(b.node.nodeType));
          break;
        case 'totalCost':
          comparison = a.node.totalCost - b.node.totalCost;
          break;
        case 'planRows':
          comparison = a.node.planRows - b.node.planRows;
          break;
        case 'actualRows':
          comparison = (a.node.actualRows ?? 0) - (b.node.actualRows ?? 0);
          break;
        case 'costPercentage':
          comparison = a.costPercentage - b.costPercentage;
          break;
      }

      return sortingDirection === 'ascending' ? comparison : -comparison;
    });

    return result;
  }, [flattenedNodes, filterText, filterNodeType, showOnlyBottlenecks, sortingColumn, sortingDirection]);

  // 分页数据
  const paginatedNodes = useMemo(() => {
    const startIndex = (currentPage - 1) * pageSize;
    return filteredAndSortedNodes.slice(startIndex, startIndex + pageSize);
  }, [filteredAndSortedNodes, currentPage, pageSize]);

  // 统计数据
  const stats = useMemo(() => {
    return {
      total: flattenedNodes.length,
      filtered: filteredAndSortedNodes.length,
      bottlenecks: flattenedNodes.filter(n => n.isBottleneck).length,
      seqScans: flattenedNodes.filter(n => n.node.nodeType === 'SeqScan').length,
      estimationErrors: flattenedNodes.filter(n => n.hasEstimationError).length,
    };
  }, [flattenedNodes, filteredAndSortedNodes]);

  // 处理排序变化
  const handleSortChange = useCallback((event: { detail: TableProps.SortingState<FlattenedNode> }) => {
    const { sortingColumn: column, isDescending } = event.detail;
    if (column?.sortingField) {
      setSortingColumn(column.sortingField as SortingColumn);
      setSortingDirection(isDescending ? 'descending' : 'ascending');
    }
  }, []);

  // 表格列定义
  const columnDefinitions: TableProps.ColumnDefinition<FlattenedNode>[] = [
    {
      id: 'path',
      header: '执行路径',
      cell: item => (
        <Box>
          <SpaceBetween direction="horizontal" size="xs">
            {/* 缩进指示 */}
            <span style={{ color: '#8c8c8c', minWidth: 24 }}>
              {'  '.repeat(item.depth)}
              {item.depth > 0 && '└'}
            </span>
            <span>{getNodeTypeLabel(item.node.nodeType)}</span>
            {item.isBottleneck && <Badge color="red">瓶颈</Badge>}
            {item.hasEstimationError && <Badge color="severity-high">估算偏差</Badge>}
            {item.node.nodeType === 'SeqScan' && <Badge color="severity-medium">顺序扫描</Badge>}
          </SpaceBetween>
          {item.node.relationName && (
            <Box variant="small" color="text-body-secondary">
              {item.node.relationName}
              {item.node.alias && item.node.alias !== item.node.relationName && ` (${item.node.alias})`}
            </Box>
          )}
        </Box>
      ),
      sortingField: 'path',
      minWidth: 300,
    },
    {
      id: 'nodeType',
      header: '节点类型',
      cell: item => getNodeTypeLabel(item.node.nodeType),
      sortingField: 'nodeType',
      width: 120,
    },
    {
      id: 'totalCost',
      header: '总成本',
      cell: item => (
        <Popover
          content={
            <SpaceBetween size="xs">
              <div>启动成本: {formatCost(item.node.startupCost)}</div>
              <div>总成本: {formatCost(item.node.totalCost)}</div>
            </SpaceBetween>
          }
        >
          <span style={{ cursor: 'help' }}>{formatCost(item.node.totalCost)}</span>
        </Popover>
      ),
      sortingField: 'totalCost',
      width: 100,
    },
    {
      id: 'costPercentage',
      header: '成本占比',
      cell: item => (
        <Box>
          <ProgressBar
            value={item.costPercentage}
            variant={item.isBottleneck ? 'key-value' : 'standalone'}
          />
          <Box variant="small" textAlign="center">
            {item.costPercentage.toFixed(1)}%
          </Box>
        </Box>
      ),
      sortingField: 'costPercentage',
      width: 150,
    },
    {
      id: 'planRows',
      header: '预估行数',
      cell: item => formatRows(item.node.planRows),
      sortingField: 'planRows',
      width: 100,
    },
    {
      id: 'actualRows',
      header: '实际行数',
      cell: item => (
        item.node.actualRows !== undefined ? (
          <span
            style={{
              color: item.hasEstimationError ? '#cf1322' : undefined,
              fontWeight: item.hasEstimationError ? 'bold' : undefined,
            }}
          >
            {formatRows(item.node.actualRows)}
          </span>
        ) : (
          <span style={{ color: '#8c8c8c' }}>-</span>
        )
      ),
      sortingField: 'actualRows',
      width: 100,
    },
    {
      id: 'time',
      header: '执行时间',
      cell: item => (
        item.node.actualTotalTime !== undefined ? (
          formatTime(item.node.actualTotalTime)
        ) : (
          <span style={{ color: '#8c8c8c' }}>-</span>
        )
      ),
      width: 100,
    },
    {
      id: 'conditions',
      header: '条件',
      cell: item => (
        <SpaceBetween size="xxs">
          {item.node.indexCondition && (
            <Popover content={item.node.indexCondition}>
              <Box variant="small" color="text-status-info">索引条件</Box>
            </Popover>
          )}
          {item.node.filter && (
            <Popover content={item.node.filter}>
              <Box variant="small" color="text-status-warning">过滤条件</Box>
            </Popover>
          )}
          {item.node.joinCondition && (
            <Popover content={item.node.joinCondition}>
              <Box variant="small" color="text-status-success">连接条件</Box>
            </Popover>
          )}
          {!item.node.indexCondition && !item.node.filter && !item.node.joinCondition && (
            <span style={{ color: '#8c8c8c' }}>-</span>
          )}
        </SpaceBetween>
      ),
      width: 100,
    },
  ];

  return (
    <Container
      header={
        <Header
          variant="h3"
          description={`显示 ${stats.filtered} / ${stats.total} 个节点`}
          counter={`(${stats.bottlenecks} 个瓶颈)`}
          actions={
            <SpaceBetween direction="horizontal" size="xs">
              <Button
                variant={showOnlyBottlenecks ? 'primary' : 'normal'}
                onClick={() => setShowOnlyBottlenecks(!showOnlyBottlenecks)}
              >
                {showOnlyBottlenecks ? '显示全部' : '仅显示瓶颈'}
              </Button>
              <ButtonDropdown
                items={[
                  { id: 'csv', text: '导出 CSV' },
                  { id: 'json', text: '导出 JSON' },
                ]}
                onItemClick={({ detail }) => {
                  // 导出功能实现
                  console.log('Export:', detail.id);
                }}
              >
                导出
              </ButtonDropdown>
            </SpaceBetween>
          }
        >
          执行计划详情
        </Header>
      }
    >
      {/* 统计概览 */}
      <Box margin={{ bottom: 'm' }}>
        <ColumnLayout columns={5} variant="text-grid">
          <KeyValuePairs
            columns={1}
            items={[{ label: '总节点数', value: stats.total.toString() }]}
          />
          <KeyValuePairs
            columns={1}
            items={[{ label: '瓶颈节点', value: <Badge color="red">{stats.bottlenecks}</Badge> }]}
          />
          <KeyValuePairs
            columns={1}
            items={[{ label: '顺序扫描', value: <Badge color="severity-medium">{stats.seqScans}</Badge> }]}
          />
          <KeyValuePairs
            columns={1}
            items={[{ label: '估算偏差', value: <Badge color="severity-high">{stats.estimationErrors}</Badge> }]}
          />
          <KeyValuePairs
            columns={1}
            items={[{
              label: '总成本',
              value: formatCost(plan.totalCost),
            }]}
          />
        </ColumnLayout>
      </Box>

      {/* 筛选控件 */}
      <Box margin={{ bottom: 's' }}>
        <SpaceBetween direction="horizontal" size="s">
          <TextFilter
            filteringText={filterText}
            filteringPlaceholder="搜索节点..."
            onChange={({ detail }) => {
              setFilterText(detail.filteringText);
              setCurrentPage(1);
            }}
          />
          <Select
            selectedOption={
              NODE_TYPE_OPTIONS.find(opt => opt.value === filterNodeType) || NODE_TYPE_OPTIONS[0]
            }
            options={NODE_TYPE_OPTIONS}
            onChange={({ detail }) => {
              setFilterNodeType(detail.selectedOption.value as ExecutionPlanNodeType | 'all');
              setCurrentPage(1);
            }}
          />
        </SpaceBetween>
      </Box>

      {/* 数据表格 */}
      <Table
        columnDefinitions={columnDefinitions}
        items={paginatedNodes}
        sortingColumn={columnDefinitions.find(col => col.sortingField === sortingColumn)}
        sortingDescending={sortingDirection === 'descending'}
        onSortingChange={handleSortChange}
        selectionType="single"
        selectedItems={paginatedNodes.filter(item => item.node.id === selectedNodeId)}
        onSelectionChange={({ detail }) => {
          if (detail.selectedItems.length > 0 && onNodeSelect) {
            onNodeSelect(detail.selectedItems[0].node);
          }
        }}
        trackBy={item => item.node.id}
        variant="embedded"
        stripedRows
        stickyHeader
        wrapLines
        empty={
          <Box textAlign="center" padding="l">
            <Box variant="p" color="text-body-secondary">
              {filterText || filterNodeType !== 'all' || showOnlyBottlenecks
                ? '没有匹配的节点'
                : '暂无执行计划数据'}
            </Box>
          </Box>
        }
        pagination={
          <Pagination
            currentPageIndex={currentPage}
            pagesCount={Math.ceil(filteredAndSortedNodes.length / pageSize)}
            onChange={({ detail }) => setCurrentPage(detail.currentPageIndex)}
          />
        }
      />
    </Container>
  );
};

export default PlanTableView;
