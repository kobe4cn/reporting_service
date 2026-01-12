/**
 * 查询性能分析面板
 * 展示查询执行时间、资源消耗和执行计划
 */

import React, { useState, useMemo } from 'react';
import {
  Container,
  Header,
  SpaceBetween,
  Table,
  Box,
  Badge,
  Button,
  Tabs,
  ColumnLayout,
  StatusIndicator,
  Modal,
  ExpandableSection,
  ProgressBar,
  Select,
  DateRangePicker,
} from '@cloudscape-design/components';

// 查询执行记录
export interface QueryExecution {
  id: string;
  query: string;
  queryHash: string;
  startTime: string;
  endTime?: string;
  durationMs: number;
  status: 'running' | 'completed' | 'failed' | 'cancelled';
  rowsScanned: number;
  rowsReturned: number;
  bytesProcessed: number;
  cacheHit: boolean;
  dataSource: string;
  userId?: string;
  errorMessage?: string;
}

// 查询执行计划节点
export interface QueryPlanNode {
  id: string;
  operation: string;
  table?: string;
  cost: number;
  rows: number;
  actualRows?: number;
  actualTimeMs?: number;
  children?: QueryPlanNode[];
}

// 查询统计摘要
export interface QueryStats {
  totalQueries: number;
  avgDurationMs: number;
  p50DurationMs: number;
  p95DurationMs: number;
  p99DurationMs: number;
  cacheHitRate: number;
  errorRate: number;
  slowQueryCount: number;
}

export interface QueryPerformancePanelProps {
  /** 查询执行历史 */
  executions: QueryExecution[];
  /** 统计摘要 */
  stats?: QueryStats;
  /** 是否加载中 */
  loading?: boolean;
  /** 查看执行计划回调 */
  onViewPlan?: (queryId: string) => Promise<QueryPlanNode>;
  /** 取消查询回调 */
  onCancelQuery?: (queryId: string) => void;
  /** 刷新回调 */
  onRefresh?: () => void;
  /** 时间范围变更 */
  onDateRangeChange?: (start: string, end: string) => void;
}

export function QueryPerformancePanel({
  executions,
  stats,
  loading = false,
  onViewPlan,
  onCancelQuery,
  onRefresh,
  onDateRangeChange,
}: QueryPerformancePanelProps) {
  const [selectedQuery, setSelectedQuery] = useState<QueryExecution | null>(null);
  const [showPlanModal, setShowPlanModal] = useState(false);
  const [queryPlan, setQueryPlan] = useState<QueryPlanNode | null>(null);
  const [loadingPlan, setLoadingPlan] = useState(false);
  const [statusFilter, setStatusFilter] = useState<string | null>(null);

  // 格式化持续时间
  const formatDuration = (ms: number) => {
    if (ms < 1000) return `${ms}ms`;
    if (ms < 60000) return `${(ms / 1000).toFixed(2)}s`;
    return `${(ms / 60000).toFixed(2)}m`;
  };

  // 格式化大小
  const formatBytes = (bytes: number) => {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
    return `${(bytes / (1024 * 1024 * 1024)).toFixed(1)} GB`;
  };

  // 状态渲染
  const renderStatus = (status: QueryExecution['status']) => {
    switch (status) {
      case 'running':
        return <StatusIndicator type="loading">执行中</StatusIndicator>;
      case 'completed':
        return <StatusIndicator type="success">完成</StatusIndicator>;
      case 'failed':
        return <StatusIndicator type="error">失败</StatusIndicator>;
      case 'cancelled':
        return <StatusIndicator type="stopped">已取消</StatusIndicator>;
      default:
        return null;
    }
  };

  // 持续时间颜色
  const getDurationColor = (ms: number) => {
    if (ms < 100) return 'text-status-success';
    if (ms < 1000) return 'text-status-info';
    if (ms < 5000) return 'text-status-warning';
    return 'text-status-error';
  };

  // 过滤执行记录
  const filteredExecutions = useMemo(() => {
    if (!statusFilter) return executions;
    return executions.filter(e => e.status === statusFilter);
  }, [executions, statusFilter]);

  // 查看执行计划
  const handleViewPlan = async (query: QueryExecution) => {
    if (!onViewPlan) return;

    setSelectedQuery(query);
    setShowPlanModal(true);
    setLoadingPlan(true);

    try {
      const plan = await onViewPlan(query.id);
      setQueryPlan(plan);
    } catch (error) {
      console.error('获取执行计划失败:', error);
    } finally {
      setLoadingPlan(false);
    }
  };

  // 渲染执行计划树
  const renderPlanTree = (node: QueryPlanNode, depth = 0): React.ReactNode => {
    return (
      <Box key={node.id} padding={{ left: depth > 0 ? 'l' : 'n' }}>
        <SpaceBetween size="xxs">
          <Box fontWeight="bold">{node.operation}</Box>
          {node.table && <Box color="text-body-secondary">表: {node.table}</Box>}
          <SpaceBetween direction="horizontal" size="s">
            <Box fontSize="body-s">估计行数: {node.rows.toLocaleString()}</Box>
            {node.actualRows !== undefined && (
              <Box fontSize="body-s">实际行数: {node.actualRows.toLocaleString()}</Box>
            )}
            {node.actualTimeMs !== undefined && (
              <Box fontSize="body-s" color={getDurationColor(node.actualTimeMs)}>
                耗时: {formatDuration(node.actualTimeMs)}
              </Box>
            )}
          </SpaceBetween>
          {node.children?.map(child => renderPlanTree(child, depth + 1))}
        </SpaceBetween>
      </Box>
    );
  };

  // 状态选项
  const statusOptions = [
    { value: '', label: '全部状态' },
    { value: 'running', label: '执行中' },
    { value: 'completed', label: '已完成' },
    { value: 'failed', label: '失败' },
    { value: 'cancelled', label: '已取消' },
  ];

  return (
    <SpaceBetween size="l">
      {/* 统计摘要 */}
      {stats && (
        <Container header={<Header variant="h2">查询统计</Header>}>
          <ColumnLayout columns={4} variant="text-grid">
            <div>
              <Box variant="awsui-key-label">总查询数</Box>
              <Box fontSize="display-l">{stats.totalQueries.toLocaleString()}</Box>
            </div>
            <div>
              <Box variant="awsui-key-label">平均执行时间</Box>
              <Box fontSize="display-l" color={getDurationColor(stats.avgDurationMs)}>
                {formatDuration(stats.avgDurationMs)}
              </Box>
            </div>
            <div>
              <Box variant="awsui-key-label">缓存命中率</Box>
              <Box fontSize="display-l" color={stats.cacheHitRate >= 80 ? 'text-status-success' : 'text-status-warning'}>
                {stats.cacheHitRate.toFixed(1)}%
              </Box>
            </div>
            <div>
              <Box variant="awsui-key-label">慢查询数</Box>
              <Box fontSize="display-l" color={stats.slowQueryCount > 0 ? 'text-status-warning' : 'text-status-success'}>
                {stats.slowQueryCount}
              </Box>
            </div>
          </ColumnLayout>

          <Box padding={{ top: 'l' }}>
            <Header variant="h3">响应时间分布</Header>
            <ColumnLayout columns={3}>
              <div>
                <Box variant="awsui-key-label">P50</Box>
                <Box>{formatDuration(stats.p50DurationMs)}</Box>
              </div>
              <div>
                <Box variant="awsui-key-label">P95</Box>
                <Box color={getDurationColor(stats.p95DurationMs)}>
                  {formatDuration(stats.p95DurationMs)}
                </Box>
              </div>
              <div>
                <Box variant="awsui-key-label">P99</Box>
                <Box color={getDurationColor(stats.p99DurationMs)}>
                  {formatDuration(stats.p99DurationMs)}
                </Box>
              </div>
            </ColumnLayout>
          </Box>
        </Container>
      )}

      {/* 查询历史 */}
      <Container
        header={
          <Header
            variant="h2"
            actions={
              <SpaceBetween direction="horizontal" size="xs">
                <Select
                  selectedOption={statusOptions.find(o => o.value === statusFilter) || statusOptions[0]}
                  onChange={({ detail }) => setStatusFilter(detail.selectedOption.value || null)}
                  options={statusOptions}
                />
                <Button iconName="refresh" onClick={onRefresh}>
                  刷新
                </Button>
              </SpaceBetween>
            }
            counter={`(${filteredExecutions.length})`}
          >
            查询历史
          </Header>
        }
      >
        <Table
          items={filteredExecutions}
          loading={loading}
          columnDefinitions={[
            {
              id: 'query',
              header: '查询',
              cell: (item) => (
                <code style={{ fontSize: '12px' }}>
                  {item.query.length > 80 ? item.query.slice(0, 80) + '...' : item.query}
                </code>
              ),
              width: 300,
            },
            {
              id: 'status',
              header: '状态',
              cell: (item) => renderStatus(item.status),
            },
            {
              id: 'duration',
              header: '耗时',
              cell: (item) => (
                <Box color={getDurationColor(item.durationMs)}>
                  {formatDuration(item.durationMs)}
                </Box>
              ),
            },
            {
              id: 'rows',
              header: '行数',
              cell: (item) => (
                <Box>
                  {item.rowsReturned.toLocaleString()} / {item.rowsScanned.toLocaleString()}
                </Box>
              ),
            },
            {
              id: 'bytes',
              header: '数据量',
              cell: (item) => formatBytes(item.bytesProcessed),
            },
            {
              id: 'cache',
              header: '缓存',
              cell: (item) => (
                <Badge color={item.cacheHit ? 'green' : 'grey'}>
                  {item.cacheHit ? '命中' : '未命中'}
                </Badge>
              ),
            },
            {
              id: 'dataSource',
              header: '数据源',
              cell: (item) => item.dataSource,
            },
            {
              id: 'startTime',
              header: '开始时间',
              cell: (item) => new Date(item.startTime).toLocaleString(),
            },
            {
              id: 'actions',
              header: '操作',
              cell: (item) => (
                <SpaceBetween direction="horizontal" size="xs">
                  <Button variant="link" onClick={() => handleViewPlan(item)}>
                    查看计划
                  </Button>
                  {item.status === 'running' && (
                    <Button variant="link" onClick={() => onCancelQuery?.(item.id)}>
                      取消
                    </Button>
                  )}
                </SpaceBetween>
              ),
            },
          ]}
          sortingDisabled={false}
        />
      </Container>

      {/* 执行计划模态框 */}
      <Modal
        visible={showPlanModal}
        onDismiss={() => {
          setShowPlanModal(false);
          setQueryPlan(null);
        }}
        header="查询执行计划"
        size="large"
      >
        {loadingPlan ? (
          <Box textAlign="center" padding="l">
            <StatusIndicator type="loading">加载执行计划...</StatusIndicator>
          </Box>
        ) : queryPlan ? (
          <SpaceBetween size="l">
            <ExpandableSection headerText="原始查询" defaultExpanded={false}>
              <pre style={{
                background: '#f4f4f4',
                padding: '12px',
                borderRadius: '4px',
                overflow: 'auto',
                fontSize: '12px',
              }}>
                {selectedQuery?.query}
              </pre>
            </ExpandableSection>

            <ExpandableSection headerText="执行计划" defaultExpanded>
              <Box padding="s">
                {renderPlanTree(queryPlan)}
              </Box>
            </ExpandableSection>

            {selectedQuery && (
              <ExpandableSection headerText="执行统计" defaultExpanded>
                <ColumnLayout columns={3} variant="text-grid">
                  <div>
                    <Box variant="awsui-key-label">总耗时</Box>
                    <Box>{formatDuration(selectedQuery.durationMs)}</Box>
                  </div>
                  <div>
                    <Box variant="awsui-key-label">扫描行数</Box>
                    <Box>{selectedQuery.rowsScanned.toLocaleString()}</Box>
                  </div>
                  <div>
                    <Box variant="awsui-key-label">返回行数</Box>
                    <Box>{selectedQuery.rowsReturned.toLocaleString()}</Box>
                  </div>
                  <div>
                    <Box variant="awsui-key-label">处理数据量</Box>
                    <Box>{formatBytes(selectedQuery.bytesProcessed)}</Box>
                  </div>
                  <div>
                    <Box variant="awsui-key-label">缓存命中</Box>
                    <Box>{selectedQuery.cacheHit ? '是' : '否'}</Box>
                  </div>
                  <div>
                    <Box variant="awsui-key-label">数据源</Box>
                    <Box>{selectedQuery.dataSource}</Box>
                  </div>
                </ColumnLayout>
              </ExpandableSection>
            )}
          </SpaceBetween>
        ) : (
          <Box textAlign="center" color="text-body-secondary" padding="l">
            无执行计划数据
          </Box>
        )}
      </Modal>
    </SpaceBetween>
  );
}

/**
 * 慢查询分析组件
 */
export interface SlowQueryAnalysisProps {
  queries: QueryExecution[];
  thresholdMs?: number;
}

export function SlowQueryAnalysis({
  queries,
  thresholdMs = 5000,
}: SlowQueryAnalysisProps) {
  const slowQueries = useMemo(
    () => queries.filter(q => q.durationMs >= thresholdMs).sort((a, b) => b.durationMs - a.durationMs),
    [queries, thresholdMs]
  );

  return (
    <Container
      header={
        <Header variant="h2" counter={`(${slowQueries.length})`}>
          慢查询分析 ({`>${thresholdMs}ms`})
        </Header>
      }
    >
      {slowQueries.length === 0 ? (
        <Box textAlign="center" color="text-status-success" padding="l">
          没有慢查询
        </Box>
      ) : (
        <Table
          items={slowQueries.slice(0, 20)}
          columnDefinitions={[
            {
              id: 'query',
              header: '查询',
              cell: (item) => (
                <code style={{ fontSize: '12px' }}>
                  {item.query.length > 100 ? item.query.slice(0, 100) + '...' : item.query}
                </code>
              ),
            },
            {
              id: 'duration',
              header: '耗时',
              cell: (item) => (
                <Box color="text-status-error" fontWeight="bold">
                  {(item.durationMs / 1000).toFixed(2)}s
                </Box>
              ),
            },
            {
              id: 'rows',
              header: '扫描/返回行数',
              cell: (item) => `${item.rowsScanned.toLocaleString()} / ${item.rowsReturned.toLocaleString()}`,
            },
            {
              id: 'time',
              header: '执行时间',
              cell: (item) => new Date(item.startTime).toLocaleString(),
            },
          ]}
        />
      )}
    </Container>
  );
}
