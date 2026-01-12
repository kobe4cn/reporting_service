/**
 * 执行计划可视化主组件
 *
 * 整合树形视图和表格视图，提供完整的执行计划分析界面。
 * 支持视图切换、节点详情查看、性能分析和优化建议展示。
 */

import React, { useState, useCallback, useMemo } from 'react';
import {
  Box,
  Container,
  Header,
  SpaceBetween,
  Grid,
  ColumnLayout,
  KeyValuePairs,
  Alert,
  Badge,
  Button,
  Modal,
  ExpandableSection,
  StatusIndicator,
  Spinner,
} from '@cloudscape-design/components';
import type { ExecutionPlan, ExecutionPlanNode, ExecutionPlanSummary, ExecutionPlanWarning, ExecutionPlanSuggestion } from '../../types';
import { getNodeTypeLabel, isBottleneckNode, hasRowEstimationError } from '../../types';
import { PlanTreeView } from './PlanTreeView';
import { PlanTableView } from './PlanTableView';
import { PlanNode } from './PlanNode';

// ============================================================================
// 类型定义
// ============================================================================

interface ExecutionPlanViewerProps {
  /** 执行计划数据 */
  plan: ExecutionPlan | null;
  /** 是否正在加载 */
  loading?: boolean;
  /** 加载错误 */
  error?: string | null;
  /** 高度 */
  height?: string;
  /** 是否显示 SQL 源码 */
  showSql?: boolean;
  /** 是否显示原始计划数据 */
  showRawPlan?: boolean;
  /** 获取执行计划回调（用于刷新） */
  onRefresh?: () => void;
}

type ViewMode = 'tree' | 'table' | 'split';

// ============================================================================
// 辅助函数
// ============================================================================

/**
 * 分析执行计划，生成统计摘要
 */
function analyzePlan(plan: ExecutionPlan): ExecutionPlanSummary {
  const nodeTypeDistribution: Record<string, number> = {};
  const costliestNodes: ExecutionPlanSummary['costliestNodes'] = [];
  const sequentialScans: ExecutionPlanSummary['sequentialScans'] = [];
  const bottleneckNodes: string[] = [];
  let totalNodes = 0;
  let totalEstimatedRows = 0;
  let totalActualRows = 0;
  let hasActualRows = false;

  // 遍历所有节点收集统计信息
  const traverseNode = (node: ExecutionPlanNode) => {
    totalNodes++;
    totalEstimatedRows += node.planRows;

    if (node.actualRows !== undefined) {
      hasActualRows = true;
      totalActualRows += node.actualRows;
    }

    // 统计节点类型分布
    nodeTypeDistribution[node.nodeType] = (nodeTypeDistribution[node.nodeType] || 0) + 1;

    // 记录高成本节点
    const costPercentage = plan.totalCost > 0 ? (node.totalCost / plan.totalCost) * 100 : 0;
    costliestNodes.push({
      nodeId: node.id,
      nodeType: node.nodeType,
      operation: node.operation,
      totalCost: node.totalCost,
      costPercentage,
    });

    // 记录顺序扫描
    if (node.nodeType === 'SeqScan' && node.relationName) {
      sequentialScans.push({
        nodeId: node.id,
        relationName: node.relationName,
        planRows: node.planRows,
        totalCost: node.totalCost,
      });
    }

    // 识别瓶颈节点（成本占比超过 30%）
    if (isBottleneckNode(node, plan.totalCost)) {
      bottleneckNodes.push(node.id);
    }

    // 递归处理子节点
    node.children.forEach(traverseNode);
  };

  traverseNode(plan.rootNode);

  // 按成本排序
  costliestNodes.sort((a, b) => b.totalCost - a.totalCost);

  // 计算估算准确度
  let estimationAccuracy: number | undefined;
  if (hasActualRows && totalEstimatedRows > 0) {
    estimationAccuracy = totalActualRows / totalEstimatedRows;
  }

  return {
    totalNodes,
    nodeTypeDistribution: nodeTypeDistribution as Record<any, number>,
    costliestNodes: costliestNodes.slice(0, 10), // 只保留前 10 个
    sequentialScans,
    bottleneckNodes,
    totalEstimatedRows,
    totalActualRows: hasActualRows ? totalActualRows : undefined,
    estimationAccuracy,
  };
}

/**
 * 生成性能警告
 */
function generateWarnings(plan: ExecutionPlan, summary: ExecutionPlanSummary): ExecutionPlanWarning[] {
  const warnings: ExecutionPlanWarning[] = [];

  // 检查顺序扫描
  if (summary.sequentialScans.length > 0) {
    summary.sequentialScans.forEach(scan => {
      // 大表顺序扫描警告
      if (scan.planRows > 10000) {
        warnings.push({
          level: scan.planRows > 100000 ? 'critical' : 'warning',
          nodeId: scan.nodeId,
          type: 'sequential_scan',
          title: `大表顺序扫描: ${scan.relationName}`,
          description: `表 ${scan.relationName} 正在执行顺序扫描，预估扫描 ${scan.planRows} 行。建议添加适当的索引以提高查询性能。`,
        });
      }
    });
  }

  // 检查高成本节点
  summary.costliestNodes.forEach(node => {
    if (node.costPercentage > 50) {
      warnings.push({
        level: 'critical',
        nodeId: node.nodeId,
        type: 'high_cost',
        title: `高成本操作: ${getNodeTypeLabel(node.nodeType)}`,
        description: `该节点占用了 ${node.costPercentage.toFixed(1)}% 的执行成本，是主要的性能瓶颈。`,
      });
    }
  });

  // 检查行数估算偏差
  const checkEstimationErrors = (node: ExecutionPlanNode) => {
    if (hasRowEstimationError(node)) {
      const ratio = node.actualRows! / node.planRows;
      warnings.push({
        level: ratio > 100 ? 'critical' : 'warning',
        nodeId: node.id,
        type: 'row_estimation_error',
        title: `行数估算偏差: ${getNodeTypeLabel(node.nodeType)}`,
        description: `预估行数 ${node.planRows}，实际行数 ${node.actualRows}，偏差 ${ratio.toFixed(1)} 倍。建议更新表统计信息。`,
      });
    }
    node.children.forEach(checkEstimationErrors);
  };
  checkEstimationErrors(plan.rootNode);

  // 检查磁盘排序
  const checkDiskSort = (node: ExecutionPlanNode) => {
    if (node.sortSpaceType === 'Disk') {
      warnings.push({
        level: 'warning',
        nodeId: node.id,
        type: 'disk_sort',
        title: '磁盘排序',
        description: `排序操作使用了磁盘空间 (${node.sortSpaceUsed} KB)，内存不足以完成排序。考虑增加 work_mem 配置或优化查询。`,
      });
    }
    node.children.forEach(checkDiskSort);
  };
  checkDiskSort(plan.rootNode);

  return warnings;
}

/**
 * 生成优化建议
 */
function generateSuggestions(_plan: ExecutionPlan, summary: ExecutionPlanSummary, warnings: ExecutionPlanWarning[]): ExecutionPlanSuggestion[] {
  const suggestions: ExecutionPlanSuggestion[] = [];

  // 针对顺序扫描建议创建索引
  summary.sequentialScans.forEach(scan => {
    if (scan.planRows > 1000) {
      suggestions.push({
        priority: scan.planRows > 10000 ? 'high' : 'medium',
        nodeId: scan.nodeId,
        type: 'create_index',
        title: `为表 ${scan.relationName} 创建索引`,
        description: `表 ${scan.relationName} 正在执行顺序扫描。根据查询条件，建议创建适当的索引以提高性能。`,
        suggestedSql: `-- 请根据实际查询条件选择合适的列\nCREATE INDEX idx_${scan.relationName.toLowerCase()}_xxx ON ${scan.relationName} (column_name);`,
      });
    }
  });

  // 针对行数估算偏差建议更新统计信息
  const hasEstimationErrors = warnings.some(w => w.type === 'row_estimation_error');
  if (hasEstimationErrors) {
    suggestions.push({
      priority: 'high',
      type: 'adjust_statistics',
      title: '更新表统计信息',
      description: '检测到行数估算偏差较大，可能是表统计信息过时。建议运行 ANALYZE 命令更新统计信息。',
      suggestedSql: '-- 更新所有相关表的统计信息\nANALYZE table_name;',
    });
  }

  // 针对磁盘排序建议增加内存
  const hasDiskSort = warnings.some(w => w.type === 'disk_sort');
  if (hasDiskSort) {
    suggestions.push({
      priority: 'medium',
      type: 'increase_work_mem',
      title: '增加工作内存配置',
      description: '排序操作使用了磁盘空间，建议增加 work_mem 配置以提高排序性能。',
      suggestedSql: '-- 临时增加工作内存\nSET work_mem = \'256MB\';',
    });
  }

  return suggestions;
}

/**
 * 格式化时间
 */
function formatTime(ms: number): string {
  if (ms >= 1000) {
    return `${(ms / 1000).toFixed(2)} 秒`;
  }
  return `${ms.toFixed(2)} 毫秒`;
}

/**
 * 格式化成本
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

// ============================================================================
// 子组件
// ============================================================================

/**
 * 执行计划概览面板
 */
const PlanOverview: React.FC<{ plan: ExecutionPlan; summary: ExecutionPlanSummary }> = ({
  plan,
  summary,
}) => {
  return (
    <Container
      header={<Header variant="h3">执行计划概览</Header>}
    >
      <ColumnLayout columns={4} variant="text-grid">
        <KeyValuePairs
          columns={1}
          items={[
            { label: '总节点数', value: summary.totalNodes.toString() },
            { label: '总成本', value: formatCost(plan.totalCost) },
          ]}
        />
        <KeyValuePairs
          columns={1}
          items={[
            {
              label: '瓶颈节点',
              value: (
                <Badge color={summary.bottleneckNodes.length > 0 ? 'red' : 'green'}>
                  {summary.bottleneckNodes.length}
                </Badge>
              ),
            },
            {
              label: '顺序扫描',
              value: (
                <Badge color={summary.sequentialScans.length > 0 ? 'severity-medium' : 'green'}>
                  {summary.sequentialScans.length}
                </Badge>
              ),
            },
          ]}
        />
        <KeyValuePairs
          columns={1}
          items={[
            { label: '计划时间', value: plan.planningTime ? formatTime(plan.planningTime) : '-' },
            { label: '执行时间', value: plan.executionTime ? formatTime(plan.executionTime) : '-' },
          ]}
        />
        <KeyValuePairs
          columns={1}
          items={[
            { label: '预估行数', value: summary.totalEstimatedRows.toLocaleString() },
            {
              label: '估算准确度',
              value: summary.estimationAccuracy
                ? `${(summary.estimationAccuracy * 100).toFixed(1)}%`
                : '-',
            },
          ]}
        />
      </ColumnLayout>
    </Container>
  );
};

/**
 * 性能警告面板
 */
const WarningsPanel: React.FC<{ warnings: ExecutionPlanWarning[] }> = ({ warnings }) => {
  if (warnings.length === 0) {
    return (
      <Container header={<Header variant="h3">性能分析</Header>}>
        <StatusIndicator type="success">未检测到明显的性能问题</StatusIndicator>
      </Container>
    );
  }

  const criticalCount = warnings.filter(w => w.level === 'critical').length;
  const warningCount = warnings.filter(w => w.level === 'warning').length;

  return (
    <Container
      header={
        <Header
          variant="h3"
          counter={`(${warnings.length})`}
          description={`${criticalCount} 个严重问题，${warningCount} 个警告`}
        >
          性能警告
        </Header>
      }
    >
      <SpaceBetween size="s">
        {warnings.map((warning, index) => (
          <Alert
            key={index}
            type={warning.level === 'critical' ? 'error' : warning.level === 'warning' ? 'warning' : 'info'}
            header={warning.title}
          >
            {warning.description}
          </Alert>
        ))}
      </SpaceBetween>
    </Container>
  );
};

/**
 * 优化建议面板
 */
const SuggestionsPanel: React.FC<{ suggestions: ExecutionPlanSuggestion[] }> = ({ suggestions }) => {
  const [expandedIndex, setExpandedIndex] = useState<number | null>(null);

  if (suggestions.length === 0) {
    return null;
  }

  return (
    <Container
      header={
        <Header variant="h3" counter={`(${suggestions.length})`}>
          优化建议
        </Header>
      }
    >
      <SpaceBetween size="s">
        {suggestions.map((suggestion, index) => (
          <ExpandableSection
            key={index}
            variant="container"
            headerText={
              <SpaceBetween direction="horizontal" size="xs">
                <Badge
                  color={
                    suggestion.priority === 'high'
                      ? 'red'
                      : suggestion.priority === 'medium'
                      ? 'severity-medium'
                      : 'blue'
                  }
                >
                  {suggestion.priority === 'high' ? '高' : suggestion.priority === 'medium' ? '中' : '低'}
                </Badge>
                <span>{suggestion.title}</span>
              </SpaceBetween>
            }
            expanded={expandedIndex === index}
            onChange={({ detail }) => setExpandedIndex(detail.expanded ? index : null)}
          >
            <SpaceBetween size="s">
              <Box>{suggestion.description}</Box>
              {suggestion.suggestedSql && (
                <Box>
                  <Box variant="strong" margin={{ bottom: 'xs' }}>建议 SQL:</Box>
                  <Box variant="code">
                    <pre style={{ margin: 0, whiteSpace: 'pre-wrap' }}>{suggestion.suggestedSql}</pre>
                  </Box>
                </Box>
              )}
            </SpaceBetween>
          </ExpandableSection>
        ))}
      </SpaceBetween>
    </Container>
  );
};

/**
 * 节点详情面板
 */
const NodeDetailPanel: React.FC<{
  node: ExecutionPlanNode | null;
  totalCost: number;
  onClose: () => void;
}> = ({ node, totalCost, onClose }) => {
  if (!node) {
    return (
      <Box padding="l" textAlign="center" color="text-body-secondary">
        点击节点查看详细信息
      </Box>
    );
  }

  return (
    <SpaceBetween size="m">
      <Box>
        <SpaceBetween direction="horizontal" size="s">
          <Header variant="h3">节点详情</Header>
          <Button variant="icon" iconName="close" onClick={onClose} ariaLabel="关闭" />
        </SpaceBetween>
      </Box>
      <PlanNode node={node} totalCost={totalCost} showDetails compact={false} />
    </SpaceBetween>
  );
};

// ============================================================================
// 主组件
// ============================================================================

export const ExecutionPlanViewer: React.FC<ExecutionPlanViewerProps> = ({
  plan,
  loading = false,
  error = null,
  height = '100%',
  showSql = true,
  showRawPlan = false,
  onRefresh,
}) => {
  // 视图模式
  const [viewMode, setViewMode] = useState<ViewMode>('tree');
  // 选中的节点
  const [selectedNode, setSelectedNode] = useState<ExecutionPlanNode | null>(null);
  // 是否显示原始计划 Modal
  const [showRawModal, setShowRawModal] = useState(false);

  // 分析执行计划
  const analysis = useMemo(() => {
    if (!plan) return null;

    const summary = analyzePlan(plan);
    const warnings = generateWarnings(plan, summary);
    const suggestions = generateSuggestions(plan, summary, warnings);

    return { summary, warnings, suggestions };
  }, [plan]);

  // 处理节点选中
  const handleNodeSelect = useCallback((node: ExecutionPlanNode) => {
    setSelectedNode(node);
  }, []);

  // 加载状态
  if (loading) {
    return (
      <Container>
        <Box textAlign="center" padding="l">
          <Spinner size="large" />
          <Box variant="p" margin={{ top: 's' }}>
            正在获取执行计划...
          </Box>
        </Box>
      </Container>
    );
  }

  // 错误状态
  if (error) {
    return (
      <Container>
        <Alert type="error" header="获取执行计划失败">
          {error}
          {onRefresh && (
            <Box margin={{ top: 's' }}>
              <Button onClick={onRefresh}>重试</Button>
            </Box>
          )}
        </Alert>
      </Container>
    );
  }

  // 无数据状态
  if (!plan || !analysis) {
    return (
      <Container>
        <Box textAlign="center" padding="l" color="text-body-secondary">
          <Box variant="h3">暂无执行计划</Box>
          <Box variant="p" margin={{ top: 's' }}>
            执行 EXPLAIN 或 EXPLAIN ANALYZE 命令查看查询执行计划
          </Box>
        </Box>
      </Container>
    );
  }

  return (
    <div style={{ height }}>
      <SpaceBetween size="m">
        {/* 工具栏 */}
        <Container
          header={
            <Header
              variant="h2"
              description={plan.isAnalyzed ? '包含实际执行统计' : '仅包含估算数据'}
              actions={
                <SpaceBetween direction="horizontal" size="xs">
                  <Button
                    variant={viewMode === 'tree' ? 'primary' : 'normal'}
                    onClick={() => setViewMode('tree')}
                    iconName="view-vertical"
                  >
                    树形视图
                  </Button>
                  <Button
                    variant={viewMode === 'table' ? 'primary' : 'normal'}
                    onClick={() => setViewMode('table')}
                    iconName="view-full"
                  >
                    表格视图
                  </Button>
                  <Button
                    variant={viewMode === 'split' ? 'primary' : 'normal'}
                    onClick={() => setViewMode('split')}
                    iconName="view-horizontal"
                  >
                    分屏视图
                  </Button>
                  {showRawPlan && (
                    <Button onClick={() => setShowRawModal(true)} iconName="script">
                      原始计划
                    </Button>
                  )}
                  {onRefresh && (
                    <Button onClick={onRefresh} iconName="refresh">
                      刷新
                    </Button>
                  )}
                </SpaceBetween>
              }
            >
              SQL 执行计划分析
              {plan.isAnalyzed && <Badge color="green">ANALYZE</Badge>}
            </Header>
          }
        >
          {/* SQL 语句展示 */}
          {showSql && plan.sql && (
            <ExpandableSection headerText="原始 SQL" variant="footer">
              <Box variant="code">
                <pre style={{ margin: 0, whiteSpace: 'pre-wrap', maxHeight: 200, overflow: 'auto' }}>
                  {plan.sql}
                </pre>
              </Box>
            </ExpandableSection>
          )}
        </Container>

        {/* 概览面板 */}
        <PlanOverview plan={plan} summary={analysis.summary} />

        {/* 警告和建议 */}
        <Grid gridDefinition={[{ colspan: 6 }, { colspan: 6 }]}>
          <WarningsPanel warnings={analysis.warnings} />
          <SuggestionsPanel suggestions={analysis.suggestions} />
        </Grid>

        {/* 主视图区域 */}
        {viewMode === 'tree' && (
          <Grid gridDefinition={[{ colspan: selectedNode ? 8 : 12 }, ...(selectedNode ? [{ colspan: 4 }] : [])]}>
            <PlanTreeView
              plan={plan}
              selectedNodeId={selectedNode?.id}
              onNodeSelect={handleNodeSelect}
              height="500px"
            />
            {selectedNode && (
              <NodeDetailPanel
                node={selectedNode}
                totalCost={plan.totalCost}
                onClose={() => setSelectedNode(null)}
              />
            )}
          </Grid>
        )}

        {viewMode === 'table' && (
          <Grid gridDefinition={[{ colspan: selectedNode ? 8 : 12 }, ...(selectedNode ? [{ colspan: 4 }] : [])]}>
            <PlanTableView
              plan={plan}
              selectedNodeId={selectedNode?.id}
              onNodeSelect={handleNodeSelect}
            />
            {selectedNode && (
              <NodeDetailPanel
                node={selectedNode}
                totalCost={plan.totalCost}
                onClose={() => setSelectedNode(null)}
              />
            )}
          </Grid>
        )}

        {viewMode === 'split' && (
          <SpaceBetween size="m">
            <PlanTreeView
              plan={plan}
              selectedNodeId={selectedNode?.id}
              onNodeSelect={handleNodeSelect}
              height="350px"
            />
            <PlanTableView
              plan={plan}
              selectedNodeId={selectedNode?.id}
              onNodeSelect={handleNodeSelect}
            />
          </SpaceBetween>
        )}
      </SpaceBetween>

      {/* 原始计划 Modal */}
      <Modal
        visible={showRawModal}
        onDismiss={() => setShowRawModal(false)}
        header="原始执行计划"
        size="large"
      >
        <Box variant="code">
          <pre style={{ margin: 0, whiteSpace: 'pre-wrap', maxHeight: 500, overflow: 'auto' }}>
            {JSON.stringify(plan.rawPlan || plan, null, 2)}
          </pre>
        </Box>
      </Modal>
    </div>
  );
};

export default ExecutionPlanViewer;
