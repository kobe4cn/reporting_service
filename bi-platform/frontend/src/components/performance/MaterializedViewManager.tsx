/**
 * 物化视图管理组件
 * 创建、编辑、删除和监控物化视图
 */

import React, { useState, useMemo } from 'react';
import {
  Container,
  Header,
  Table,
  Button,
  SpaceBetween,
  Modal,
  FormField,
  Input,
  Select,
  Textarea,
  Box,
  Badge,
  StatusIndicator,
  ColumnLayout,
  Alert,
  Toggle,
  Tabs,
  ProgressBar,
  Icon,
} from '@cloudscape-design/components';

// 物化视图定义
export interface MaterializedView {
  id: string;
  name: string;
  description?: string;
  sourceQuery: string;
  refreshStrategy: 'manual' | 'scheduled' | 'incremental';
  scheduleInterval?: string;
  lastRefreshTime?: string;
  nextRefreshTime?: string;
  status: 'active' | 'refreshing' | 'stale' | 'error';
  rowCount?: number;
  sizeBytes?: number;
  avgQueryTimeMs?: number;
  createdAt: string;
  updatedAt: string;
}

export interface MaterializedViewManagerProps {
  views: MaterializedView[];
  loading?: boolean;
  onCreateView?: (view: Omit<MaterializedView, 'id' | 'createdAt' | 'updatedAt' | 'status'>) => Promise<void>;
  onUpdateView?: (id: string, view: Partial<MaterializedView>) => Promise<void>;
  onDeleteView?: (id: string) => Promise<void>;
  onRefreshView?: (id: string) => Promise<void>;
  onPreviewQuery?: (query: string) => Promise<{ columns: string[]; rows: unknown[][] }>;
}

export function MaterializedViewManager({
  views,
  loading = false,
  onCreateView,
  onUpdateView,
  onDeleteView,
  onRefreshView,
  onPreviewQuery,
}: MaterializedViewManagerProps) {
  const [selectedView, setSelectedView] = useState<MaterializedView | null>(null);
  const [showCreateModal, setShowCreateModal] = useState(false);
  const [showDeleteModal, setShowDeleteModal] = useState(false);
  const [newView, setNewView] = useState<Partial<MaterializedView>>({
    refreshStrategy: 'scheduled',
  });
  const [isCreating, setIsCreating] = useState(false);

  // 状态徽章渲染
  const renderStatus = (status: MaterializedView['status']) => {
    switch (status) {
      case 'active':
        return <StatusIndicator type="success">活跃</StatusIndicator>;
      case 'refreshing':
        return <StatusIndicator type="loading">刷新中</StatusIndicator>;
      case 'stale':
        return <StatusIndicator type="warning">过期</StatusIndicator>;
      case 'error':
        return <StatusIndicator type="error">错误</StatusIndicator>;
      default:
        return <StatusIndicator type="stopped">{status}</StatusIndicator>;
    }
  };

  // 格式化大小
  const formatSize = (bytes?: number) => {
    if (!bytes) return '--';
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
    return `${(bytes / (1024 * 1024 * 1024)).toFixed(1)} GB`;
  };

  // 表格列定义
  const columnDefinitions = useMemo(() => [
    {
      id: 'name',
      header: '视图名称',
      cell: (item: MaterializedView) => (
        <Box fontWeight="bold">{item.name}</Box>
      ),
      sortingField: 'name',
    },
    {
      id: 'status',
      header: '状态',
      cell: (item: MaterializedView) => renderStatus(item.status),
    },
    {
      id: 'refreshStrategy',
      header: '刷新策略',
      cell: (item: MaterializedView) => (
        <Badge color={
          item.refreshStrategy === 'incremental' ? 'green' :
          item.refreshStrategy === 'scheduled' ? 'blue' : 'grey'
        }>
          {item.refreshStrategy === 'manual' ? '手动' :
           item.refreshStrategy === 'scheduled' ? '定时' : '增量'}
        </Badge>
      ),
    },
    {
      id: 'lastRefresh',
      header: '上次刷新',
      cell: (item: MaterializedView) =>
        item.lastRefreshTime ? new Date(item.lastRefreshTime).toLocaleString() : '--',
    },
    {
      id: 'rowCount',
      header: '行数',
      cell: (item: MaterializedView) =>
        item.rowCount?.toLocaleString() ?? '--',
    },
    {
      id: 'size',
      header: '大小',
      cell: (item: MaterializedView) => formatSize(item.sizeBytes),
    },
    {
      id: 'queryTime',
      header: '平均查询时间',
      cell: (item: MaterializedView) =>
        item.avgQueryTimeMs ? `${item.avgQueryTimeMs}ms` : '--',
    },
    {
      id: 'actions',
      header: '操作',
      cell: (item: MaterializedView) => (
        <SpaceBetween direction="horizontal" size="xs">
          <Button
            variant="icon"
            iconName="refresh"
            onClick={() => onRefreshView?.(item.id)}
            disabled={item.status === 'refreshing'}
          />
          <Button
            variant="icon"
            iconName="edit"
            onClick={() => setSelectedView(item)}
          />
          <Button
            variant="icon"
            iconName="remove"
            onClick={() => {
              setSelectedView(item);
              setShowDeleteModal(true);
            }}
          />
        </SpaceBetween>
      ),
    },
  ], [onRefreshView]);

  // 创建物化视图
  const handleCreate = async () => {
    if (!onCreateView || !newView.name || !newView.sourceQuery) return;

    setIsCreating(true);
    try {
      await onCreateView(newView as Omit<MaterializedView, 'id' | 'createdAt' | 'updatedAt' | 'status'>);
      setShowCreateModal(false);
      setNewView({ refreshStrategy: 'scheduled' });
    } finally {
      setIsCreating(false);
    }
  };

  // 删除物化视图
  const handleDelete = async () => {
    if (!onDeleteView || !selectedView) return;

    await onDeleteView(selectedView.id);
    setShowDeleteModal(false);
    setSelectedView(null);
  };

  // 刷新策略选项
  const refreshStrategyOptions = [
    { value: 'manual', label: '手动刷新', description: '仅在手动触发时刷新' },
    { value: 'scheduled', label: '定时刷新', description: '按设定的时间间隔自动刷新' },
    { value: 'incremental', label: '增量刷新', description: '仅刷新变更的数据' },
  ];

  return (
    <>
      <Container
        header={
          <Header
            variant="h2"
            actions={
              <Button variant="primary" onClick={() => setShowCreateModal(true)}>
                创建物化视图
              </Button>
            }
            counter={`(${views.length})`}
          >
            物化视图管理
          </Header>
        }
      >
        <Table
          items={views}
          columnDefinitions={columnDefinitions}
          loading={loading}
          loadingText="加载中..."
          empty={
            <Box textAlign="center" color="inherit">
              <b>暂无物化视图</b>
              <Box padding={{ bottom: 's' }} variant="p" color="inherit">
                创建物化视图以加速常用查询
              </Box>
            </Box>
          }
          sortingDisabled={false}
          selectionType="single"
          selectedItems={selectedView ? [selectedView] : []}
          onSelectionChange={({ detail }) =>
            setSelectedView(detail.selectedItems[0] ?? null)
          }
        />
      </Container>

      {/* 创建物化视图模态框 */}
      <Modal
        visible={showCreateModal}
        onDismiss={() => setShowCreateModal(false)}
        header="创建物化视图"
        size="large"
        footer={
          <Box float="right">
            <SpaceBetween direction="horizontal" size="xs">
              <Button onClick={() => setShowCreateModal(false)}>取消</Button>
              <Button
                variant="primary"
                onClick={handleCreate}
                loading={isCreating}
                disabled={!newView.name || !newView.sourceQuery}
              >
                创建
              </Button>
            </SpaceBetween>
          </Box>
        }
      >
        <SpaceBetween size="l">
          <ColumnLayout columns={2}>
            <FormField label="视图名称" constraintText="唯一标识符">
              <Input
                value={newView.name || ''}
                onChange={({ detail }) =>
                  setNewView({ ...newView, name: detail.value })
                }
                placeholder="mv_sales_daily"
              />
            </FormField>

            <FormField label="刷新策略">
              <Select
                selectedOption={refreshStrategyOptions.find(
                  o => o.value === newView.refreshStrategy
                ) || null}
                onChange={({ detail }) =>
                  setNewView({
                    ...newView,
                    refreshStrategy: detail.selectedOption?.value as MaterializedView['refreshStrategy'],
                  })
                }
                options={refreshStrategyOptions}
              />
            </FormField>
          </ColumnLayout>

          {newView.refreshStrategy === 'scheduled' && (
            <FormField label="刷新间隔" description="Cron 表达式或简单间隔">
              <Input
                value={newView.scheduleInterval || ''}
                onChange={({ detail }) =>
                  setNewView({ ...newView, scheduleInterval: detail.value })
                }
                placeholder="0 */4 * * * (每4小时)"
              />
            </FormField>
          )}

          <FormField label="描述">
            <Input
              value={newView.description || ''}
              onChange={({ detail }) =>
                setNewView({ ...newView, description: detail.value })
              }
              placeholder="此物化视图用于..."
            />
          </FormField>

          <FormField label="源查询" description="定义物化视图数据的 SQL 查询">
            <Textarea
              value={newView.sourceQuery || ''}
              onChange={({ detail }) =>
                setNewView({ ...newView, sourceQuery: detail.value })
              }
              rows={8}
              placeholder={`SELECT
  date_trunc('day', created_at) as date,
  product_category,
  SUM(amount) as total_sales,
  COUNT(*) as order_count
FROM orders
GROUP BY 1, 2`}
            />
          </FormField>
        </SpaceBetween>
      </Modal>

      {/* 删除确认模态框 */}
      <Modal
        visible={showDeleteModal}
        onDismiss={() => setShowDeleteModal(false)}
        header="确认删除"
        footer={
          <Box float="right">
            <SpaceBetween direction="horizontal" size="xs">
              <Button onClick={() => setShowDeleteModal(false)}>取消</Button>
              <Button variant="primary" onClick={handleDelete}>
                删除
              </Button>
            </SpaceBetween>
          </Box>
        }
      >
        <Box>
          确定要删除物化视图 <b>{selectedView?.name}</b> 吗？此操作不可撤销。
        </Box>
      </Modal>
    </>
  );
}

/**
 * 物化视图详情面板
 */
export interface MaterializedViewDetailProps {
  view: MaterializedView;
  onRefresh?: () => void;
  onEdit?: () => void;
}

export function MaterializedViewDetail({
  view,
  onRefresh,
  onEdit,
}: MaterializedViewDetailProps) {
  return (
    <Container
      header={
        <Header
          variant="h2"
          actions={
            <SpaceBetween direction="horizontal" size="xs">
              <Button onClick={onRefresh} disabled={view.status === 'refreshing'}>
                刷新
              </Button>
              <Button onClick={onEdit}>编辑</Button>
            </SpaceBetween>
          }
        >
          {view.name}
        </Header>
      }
    >
      <Tabs
        tabs={[
          {
            id: 'overview',
            label: '概览',
            content: (
              <ColumnLayout columns={3} variant="text-grid">
                <div>
                  <Box variant="awsui-key-label">状态</Box>
                  <Box>{view.status}</Box>
                </div>
                <div>
                  <Box variant="awsui-key-label">刷新策略</Box>
                  <Box>{view.refreshStrategy}</Box>
                </div>
                <div>
                  <Box variant="awsui-key-label">行数</Box>
                  <Box>{view.rowCount?.toLocaleString() ?? '--'}</Box>
                </div>
                <div>
                  <Box variant="awsui-key-label">上次刷新</Box>
                  <Box>
                    {view.lastRefreshTime
                      ? new Date(view.lastRefreshTime).toLocaleString()
                      : '--'}
                  </Box>
                </div>
                <div>
                  <Box variant="awsui-key-label">下次刷新</Box>
                  <Box>
                    {view.nextRefreshTime
                      ? new Date(view.nextRefreshTime).toLocaleString()
                      : '--'}
                  </Box>
                </div>
                <div>
                  <Box variant="awsui-key-label">平均查询时间</Box>
                  <Box>{view.avgQueryTimeMs ? `${view.avgQueryTimeMs}ms` : '--'}</Box>
                </div>
              </ColumnLayout>
            ),
          },
          {
            id: 'query',
            label: '源查询',
            content: (
              <Box>
                <pre style={{
                  background: '#f4f4f4',
                  padding: '12px',
                  borderRadius: '4px',
                  overflow: 'auto',
                }}>
                  {view.sourceQuery}
                </pre>
              </Box>
            ),
          },
        ]}
      />
    </Container>
  );
}
