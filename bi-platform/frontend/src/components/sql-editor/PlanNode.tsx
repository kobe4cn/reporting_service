/**
 * 执行计划节点组件
 *
 * 用于在树形视图和详情面板中展示单个执行计划节点的信息。
 * 支持显示节点类型、成本估算、行数统计，并根据性能状况高亮显示瓶颈节点。
 */

import React, { useMemo } from 'react';
import {
  Box,
  SpaceBetween,
  Badge,
  Icon,
  Popover,
  ProgressBar,
  ColumnLayout,
  KeyValuePairs,
} from '@cloudscape-design/components';
import type {
  ExecutionPlanNode as ExecutionPlanNodeType,
  ExecutionPlanNodeType as NodeType,
} from '../../types';
import { getNodeTypeLabel, isBottleneckNode, hasRowEstimationError } from '../../types';

// ============================================================================
// 类型定义
// ============================================================================

interface PlanNodeProps {
  /** 执行计划节点数据 */
  node: ExecutionPlanNodeType;
  /** 执行计划总成本（用于计算占比） */
  totalCost: number;
  /** 是否为选中状态 */
  isSelected?: boolean;
  /** 是否显示详细信息 */
  showDetails?: boolean;
  /** 节点点击回调 */
  onClick?: (node: ExecutionPlanNodeType) => void;
  /** 紧凑模式（用于树形视图） */
  compact?: boolean;
}

// ============================================================================
// 节点样式配置
// ============================================================================

/**
 * 根据节点类型获取显示样式
 */
function getNodeStyle(nodeType: NodeType): {
  backgroundColor: string;
  borderColor: string;
  icon: string;
} {
  const styles: Record<string, { backgroundColor: string; borderColor: string; icon: string }> = {
    // 扫描操作 - 蓝色系
    SeqScan: { backgroundColor: '#fff7e6', borderColor: '#fa8c16', icon: 'file' },
    IndexScan: { backgroundColor: '#e6f7ff', borderColor: '#1890ff', icon: 'search' },
    IndexOnlyScan: { backgroundColor: '#e6fffb', borderColor: '#13c2c2', icon: 'search' },
    BitmapIndexScan: { backgroundColor: '#f0f5ff', borderColor: '#2f54eb', icon: 'filter' },
    BitmapHeapScan: { backgroundColor: '#f0f5ff', borderColor: '#2f54eb', icon: 'folder' },
    // 连接操作 - 绿色系
    NestedLoop: { backgroundColor: '#f6ffed', borderColor: '#52c41a', icon: 'share' },
    HashJoin: { backgroundColor: '#f6ffed', borderColor: '#389e0d', icon: 'share' },
    MergeJoin: { backgroundColor: '#f6ffed', borderColor: '#237804', icon: 'share' },
    // 排序和哈希 - 紫色系
    Sort: { backgroundColor: '#f9f0ff', borderColor: '#722ed1', icon: 'arrow-left' },
    Hash: { backgroundColor: '#f9f0ff', borderColor: '#9254de', icon: 'key' },
    Materialize: { backgroundColor: '#f9f0ff', borderColor: '#b37feb', icon: 'copy' },
    // 聚合操作 - 青色系
    Aggregate: { backgroundColor: '#e6fffb', borderColor: '#08979c', icon: 'add-plus' },
    GroupAggregate: { backgroundColor: '#e6fffb', borderColor: '#006d75', icon: 'group' },
    HashAggregate: { backgroundColor: '#e6fffb', borderColor: '#00474f', icon: 'add-plus' },
    // 结果控制 - 灰色系
    Limit: { backgroundColor: '#fafafa', borderColor: '#8c8c8c', icon: 'redo' },
    Offset: { backgroundColor: '#fafafa', borderColor: '#8c8c8c', icon: 'redo' },
    Unique: { backgroundColor: '#fafafa', borderColor: '#595959', icon: 'check' },
    // 其他操作
    Result: { backgroundColor: '#f5f5f5', borderColor: '#d9d9d9', icon: 'status-positive' },
    Append: { backgroundColor: '#fff1f0', borderColor: '#cf1322', icon: 'add-plus' },
    Subquery: { backgroundColor: '#fffbe6', borderColor: '#d4b106', icon: 'script' },
    CTE: { backgroundColor: '#fffbe6', borderColor: '#ad8b00', icon: 'script' },
    WindowAgg: { backgroundColor: '#e6fffb', borderColor: '#36cfc9', icon: 'view-horizontal' },
    SetOp: { backgroundColor: '#fff0f6', borderColor: '#c41d7f', icon: 'share' },
  };

  return styles[nodeType] || { backgroundColor: '#f5f5f5', borderColor: '#d9d9d9', icon: 'status-info' };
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

/**
 * 格式化内存大小（KB）
 */
function formatMemory(kb: number): string {
  if (kb >= 1024 * 1024) {
    return `${(kb / (1024 * 1024)).toFixed(2)} GB`;
  }
  if (kb >= 1024) {
    return `${(kb / 1024).toFixed(2)} MB`;
  }
  return `${kb.toFixed(0)} KB`;
}

// ============================================================================
// 紧凑节点组件（用于树形视图）
// ============================================================================

const CompactPlanNode: React.FC<{
  node: ExecutionPlanNodeType;
  totalCost: number;
  isSelected?: boolean;
  onClick?: (node: ExecutionPlanNodeType) => void;
}> = ({ node, totalCost, isSelected, onClick }) => {
  const style = getNodeStyle(node.nodeType);
  const isBottleneck = isBottleneckNode(node, totalCost);
  const hasEstimationError = hasRowEstimationError(node);
  const costPercentage = totalCost > 0 ? (node.totalCost / totalCost) * 100 : 0;

  return (
    <div
      onClick={() => onClick?.(node)}
      style={{
        padding: '8px 12px',
        backgroundColor: isBottleneck ? '#fff2e8' : style.backgroundColor,
        border: `2px solid ${isBottleneck ? '#fa541c' : style.borderColor}`,
        borderRadius: '6px',
        cursor: onClick ? 'pointer' : 'default',
        boxShadow: isSelected ? '0 0 0 2px #1890ff' : undefined,
        minWidth: '180px',
        maxWidth: '280px',
      }}
    >
      <SpaceBetween size="xxs">
        {/* 节点类型标题 */}
        <Box>
          <SpaceBetween direction="horizontal" size="xs">
            <Icon name={style.icon as any} />
            <Box variant="strong" fontSize="body-s">
              {getNodeTypeLabel(node.nodeType)}
            </Box>
            {isBottleneck && (
              <Badge color="red">瓶颈</Badge>
            )}
            {hasEstimationError && (
              <Badge color="severity-high">估算偏差</Badge>
            )}
          </SpaceBetween>
        </Box>

        {/* 操作描述（表名/索引名） */}
        {(node.relationName || node.indexName) && (
          <Box variant="small" color="text-body-secondary">
            {node.relationName || node.indexName}
            {node.alias && node.alias !== node.relationName && ` (${node.alias})`}
          </Box>
        )}

        {/* 成本和行数 */}
        <Box>
          <SpaceBetween direction="horizontal" size="xs">
            <Popover
              content={
                <SpaceBetween size="xs">
                  <div>启动成本: {formatCost(node.startupCost)}</div>
                  <div>总成本: {formatCost(node.totalCost)}</div>
                  <div>占比: {costPercentage.toFixed(1)}%</div>
                </SpaceBetween>
              }
              position="top"
            >
              <Box variant="small">
                成本: <strong>{formatCost(node.totalCost)}</strong>
              </Box>
            </Popover>
            <Box variant="small" color="text-status-inactive">|</Box>
            <Popover
              content={
                <SpaceBetween size="xs">
                  <div>预估行数: {formatRows(node.planRows)}</div>
                  {node.actualRows !== undefined && (
                    <div>实际行数: {formatRows(node.actualRows)}</div>
                  )}
                  {node.actualLoops !== undefined && node.actualLoops > 1 && (
                    <div>循环次数: {node.actualLoops}</div>
                  )}
                </SpaceBetween>
              }
              position="top"
            >
              <Box variant="small">
                行数: <strong>{formatRows(node.planRows)}</strong>
                {node.actualRows !== undefined && (
                  <span style={{ color: '#8c8c8c' }}> / {formatRows(node.actualRows)}</span>
                )}
              </Box>
            </Popover>
          </SpaceBetween>
        </Box>

        {/* 成本占比条 */}
        <ProgressBar
          value={costPercentage}
          variant={isBottleneck ? 'key-value' : 'standalone'}
          additionalInfo={`${costPercentage.toFixed(1)}%`}
        />

        {/* 执行时间（如有） */}
        {node.actualTotalTime !== undefined && (
          <Box variant="small" color="text-status-info">
            耗时: {formatTime(node.actualTotalTime)}
          </Box>
        )}
      </SpaceBetween>
    </div>
  );
};

// ============================================================================
// 详细节点组件
// ============================================================================

const DetailedPlanNode: React.FC<{
  node: ExecutionPlanNodeType;
  totalCost: number;
}> = ({ node, totalCost }) => {
  const style = getNodeStyle(node.nodeType);
  const isBottleneck = isBottleneckNode(node, totalCost);
  const hasEstimationError = hasRowEstimationError(node);
  const costPercentage = totalCost > 0 ? (node.totalCost / totalCost) * 100 : 0;

  // 基本信息
  const basicInfo = useMemo(() => {
    const items: Array<{ label: string; value: React.ReactNode }> = [
      { label: '节点类型', value: getNodeTypeLabel(node.nodeType) },
      { label: '操作', value: node.operation },
    ];

    if (node.relationName) {
      items.push({ label: '表名', value: node.relationName });
    }
    if (node.schemaName) {
      items.push({ label: '模式', value: node.schemaName });
    }
    if (node.alias && node.alias !== node.relationName) {
      items.push({ label: '别名', value: node.alias });
    }
    if (node.indexName) {
      items.push({ label: '索引', value: node.indexName });
    }

    return items;
  }, [node]);

  // 成本信息
  const costInfo = useMemo(() => [
    { label: '启动成本', value: formatCost(node.startupCost) },
    { label: '总成本', value: formatCost(node.totalCost) },
    { label: '成本占比', value: `${costPercentage.toFixed(2)}%` },
    { label: '预估行数', value: formatRows(node.planRows) },
    { label: '预估行宽', value: `${node.planWidth} bytes` },
  ], [node, costPercentage]);

  // 实际执行信息（如有）
  const actualInfo = useMemo(() => {
    if (node.actualRows === undefined) return null;

    const items: Array<{ label: string; value: string }> = [
      { label: '实际行数', value: formatRows(node.actualRows) },
    ];

    if (node.actualLoops !== undefined) {
      items.push({ label: '循环次数', value: node.actualLoops.toString() });
    }
    if (node.actualStartupTime !== undefined) {
      items.push({ label: '启动时间', value: formatTime(node.actualStartupTime) });
    }
    if (node.actualTotalTime !== undefined) {
      items.push({ label: '总耗时', value: formatTime(node.actualTotalTime) });
    }

    return items;
  }, [node]);

  // I/O 统计信息（如有）
  const ioInfo = useMemo(() => {
    const items: Array<{ label: string; value: string }> = [];

    if (node.sharedHitBlocks !== undefined) {
      items.push({ label: '共享块命中', value: formatRows(node.sharedHitBlocks) });
    }
    if (node.sharedReadBlocks !== undefined) {
      items.push({ label: '共享块读取', value: formatRows(node.sharedReadBlocks) });
    }
    if (node.tempReadBlocks !== undefined) {
      items.push({ label: '临时块读取', value: formatRows(node.tempReadBlocks) });
    }
    if (node.tempWrittenBlocks !== undefined) {
      items.push({ label: '临时块写入', value: formatRows(node.tempWrittenBlocks) });
    }

    return items.length > 0 ? items : null;
  }, [node]);

  // 内存信息（如有）
  const memoryInfo = useMemo(() => {
    const items: Array<{ label: string; value: string }> = [];

    if (node.sortSpaceUsed !== undefined) {
      items.push({
        label: '排序空间',
        value: `${formatMemory(node.sortSpaceUsed)} (${node.sortSpaceType || 'Memory'})`,
      });
    }
    if (node.hashBuckets !== undefined) {
      items.push({ label: '哈希桶数', value: formatRows(node.hashBuckets) });
    }
    if (node.hashBatches !== undefined) {
      items.push({ label: '哈希批次', value: node.hashBatches.toString() });
    }
    if (node.peakMemoryUsage !== undefined) {
      items.push({ label: '峰值内存', value: formatMemory(node.peakMemoryUsage) });
    }

    return items.length > 0 ? items : null;
  }, [node]);

  return (
    <div
      style={{
        padding: '16px',
        backgroundColor: isBottleneck ? '#fff2e8' : style.backgroundColor,
        border: `2px solid ${isBottleneck ? '#fa541c' : style.borderColor}`,
        borderRadius: '8px',
      }}
    >
      <SpaceBetween size="m">
        {/* 标题栏 */}
        <Box>
          <SpaceBetween direction="horizontal" size="s">
            <Icon name={style.icon as any} size="medium" />
            <Box variant="h3">{getNodeTypeLabel(node.nodeType)}</Box>
            {isBottleneck && <Badge color="red">性能瓶颈</Badge>}
            {hasEstimationError && <Badge color="severity-high">行数估算偏差</Badge>}
            {node.nodeType === 'SeqScan' && <Badge color="severity-medium">顺序扫描</Badge>}
          </SpaceBetween>
        </Box>

        {/* 成本占比进度条 */}
        <Box>
          <Box variant="small" color="text-body-secondary">执行成本占比</Box>
          <ProgressBar
            value={costPercentage}
            variant="key-value"
            label="成本占比"
            description={`${formatCost(node.totalCost)} / ${formatCost(totalCost)}`}
          />
        </Box>

        {/* 条件信息 */}
        {(node.filter || node.indexCondition || node.joinCondition) && (
          <Box>
            <Box variant="strong" fontSize="body-s">条件</Box>
            <SpaceBetween size="xs">
              {node.indexCondition && (
                <Box variant="code" fontSize="body-s">
                  索引条件: {node.indexCondition}
                </Box>
              )}
              {node.filter && (
                <Box variant="code" fontSize="body-s">
                  过滤条件: {node.filter}
                </Box>
              )}
              {node.joinCondition && (
                <Box variant="code" fontSize="body-s">
                  连接条件: {node.joinCondition}
                </Box>
              )}
            </SpaceBetween>
          </Box>
        )}

        {/* 排序/分组键 */}
        {(node.sortKey?.length || node.groupKey?.length) && (
          <Box>
            {node.sortKey?.length && (
              <Box variant="small">
                <strong>排序键:</strong> {node.sortKey.join(', ')}
              </Box>
            )}
            {node.groupKey?.length && (
              <Box variant="small">
                <strong>分组键:</strong> {node.groupKey.join(', ')}
              </Box>
            )}
          </Box>
        )}

        {/* 详细统计信息 */}
        <ColumnLayout columns={2} variant="text-grid">
          {/* 基本信息 */}
          <Box>
            <Box variant="strong" fontSize="body-s" margin={{ bottom: 'xs' }}>基本信息</Box>
            <KeyValuePairs
              columns={1}
              items={basicInfo}
            />
          </Box>

          {/* 成本估算 */}
          <Box>
            <Box variant="strong" fontSize="body-s" margin={{ bottom: 'xs' }}>成本估算</Box>
            <KeyValuePairs
              columns={1}
              items={costInfo}
            />
          </Box>
        </ColumnLayout>

        {/* 实际执行统计 */}
        {actualInfo && (
          <Box>
            <Box variant="strong" fontSize="body-s" margin={{ bottom: 'xs' }}>实际执行统计</Box>
            <ColumnLayout columns={2} variant="text-grid">
              <KeyValuePairs
                columns={2}
                items={actualInfo}
              />
            </ColumnLayout>
          </Box>
        )}

        {/* I/O 统计 */}
        {ioInfo && (
          <Box>
            <Box variant="strong" fontSize="body-s" margin={{ bottom: 'xs' }}>I/O 统计</Box>
            <KeyValuePairs
              columns={2}
              items={ioInfo}
            />
          </Box>
        )}

        {/* 内存统计 */}
        {memoryInfo && (
          <Box>
            <Box variant="strong" fontSize="body-s" margin={{ bottom: 'xs' }}>内存使用</Box>
            <KeyValuePairs
              columns={2}
              items={memoryInfo}
            />
          </Box>
        )}
      </SpaceBetween>
    </div>
  );
};

// ============================================================================
// 主组件
// ============================================================================

export const PlanNode: React.FC<PlanNodeProps> = ({
  node,
  totalCost,
  isSelected,
  showDetails: _showDetails = false,
  onClick,
  compact = true,
}) => {
  if (compact) {
    return (
      <CompactPlanNode
        node={node}
        totalCost={totalCost}
        isSelected={isSelected}
        onClick={onClick}
      />
    );
  }

  return (
    <DetailedPlanNode
      node={node}
      totalCost={totalCost}
    />
  );
};

export default PlanNode;
