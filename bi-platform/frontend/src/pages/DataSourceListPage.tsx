/**
 * 数据源列表页面
 * 管理数据源连接
 */

import React, { useState, useCallback } from 'react';
import {
  Box,
  Button,
  Header,
  SpaceBetween,
  Table,
  TextFilter,
  Pagination,
  Badge,
  Modal,
  FormField,
  Input,
  Select,
  Form,
  ColumnLayout,
  Spinner,
  Alert,
  StatusIndicator,
} from '@cloudscape-design/components';
import {
  useDataSources,
  useCreateDataSource,
  useUpdateDataSource,
  useDeleteDataSource,
  useTestConnection,
  useTestNewConnection,
} from '@/hooks';
import type { DataSource, DataSourceType } from '@/types';

// 数据源类型选项
const DATA_SOURCE_TYPES: Array<{ value: DataSourceType; label: string }> = [
  { value: 'postgresql', label: 'PostgreSQL' },
  { value: 'mysql', label: 'MySQL' },
  { value: 'clickhouse', label: 'ClickHouse' },
  { value: 'bigquery', label: 'Google BigQuery' },
  { value: 'snowflake', label: 'Snowflake' },
  { value: 'redshift', label: 'Amazon Redshift' },
  { value: 'csv', label: 'CSV File' },
  { value: 'rest_api', label: 'REST API' },
];

// 默认端口
const DEFAULT_PORTS: Partial<Record<DataSourceType, number>> = {
  postgresql: 5432,
  mysql: 3306,
  clickhouse: 8123,
  bigquery: 443,
  snowflake: 443,
  redshift: 5439,
};

const PAGE_SIZE = 10;

export default function DataSourceListPage() {
  const [filterText, setFilterText] = useState('');
  const [currentPage, setCurrentPage] = useState(1);

  // 创建/编辑对话框状态
  const [showCreateModal, setShowCreateModal] = useState(false);
  const [editingSource, setEditingSource] = useState<DataSource | null>(null);

  // 表单状态
  const [formType, setFormType] = useState<{ value: DataSourceType; label: string } | null>(null);
  const [formName, setFormName] = useState('');
  const [formHost, setFormHost] = useState('');
  const [formPort, setFormPort] = useState('');
  const [formUsername, setFormUsername] = useState('');
  const [formPassword, setFormPassword] = useState('');
  const [formDatabase, setFormDatabase] = useState('');

  // 删除确认
  const [deleteTarget, setDeleteTarget] = useState<DataSource | null>(null);

  // 测试连接结果
  const [testResult, setTestResult] = useState<{ success: boolean; message: string } | null>(null);

  // API Hooks
  const {
    data: dataSourcesData,
    isLoading,
    error,
    refetch,
  } = useDataSources({
    page: currentPage,
    pageSize: PAGE_SIZE,
    search: filterText || undefined,
  });

  const createMutation = useCreateDataSource();
  const updateMutation = useUpdateDataSource();
  const deleteMutation = useDeleteDataSource();
  const testMutation = useTestConnection();
  const testNewMutation = useTestNewConnection();

  // 重置表单
  const resetForm = useCallback(() => {
    setFormType(null);
    setFormName('');
    setFormHost('');
    setFormPort('');
    setFormUsername('');
    setFormPassword('');
    setFormDatabase('');
    setTestResult(null);
  }, []);

  // 打开创建对话框
  const handleOpenCreate = useCallback(() => {
    resetForm();
    setEditingSource(null);
    setShowCreateModal(true);
  }, [resetForm]);

  // 打开编辑对话框
  const handleOpenEdit = useCallback((source: DataSource) => {
    setEditingSource(source);
    setFormType(DATA_SOURCE_TYPES.find((t) => t.value === source.sourceType) || null);
    setFormName(source.name);
    const config = source.connectionConfig as { host?: string; port?: number; username?: string; database?: string } | undefined;
    setFormHost(config?.host || '');
    setFormPort(String(config?.port || ''));
    setFormUsername(config?.username || '');
    setFormPassword('');
    setFormDatabase(config?.database || '');
    setTestResult(null);
    setShowCreateModal(true);
  }, []);

  // 测试连接
  const handleTestConnection = useCallback(async () => {
    if (!formType) return;

    try {
      setTestResult(null);
      const result = await testNewMutation.mutateAsync({
        sourceType: formType.value,
        connectionConfig: {
          type: 'database',
          host: formHost,
          port: parseInt(formPort) || DEFAULT_PORTS[formType.value] || 5432,
          username: formUsername,
          password: formPassword,
          database: formDatabase,
        },
      });
      setTestResult({ success: result.success, message: result.message || '连接成功' });
    } catch (err: any) {
      setTestResult({ success: false, message: err.message || '连接失败' });
    }
  }, [formType, formHost, formPort, formUsername, formPassword, formDatabase, testNewMutation]);

  // 保存数据源
  const handleSave = useCallback(async () => {
    if (!formType || !formName.trim()) return;

    const data = {
      name: formName,
      sourceType: formType.value,
      connectionConfig: {
        type: 'database' as const,
        host: formHost,
        port: parseInt(formPort) || DEFAULT_PORTS[formType.value] || 5432,
        username: formUsername,
        password: formPassword || undefined,
        database: formDatabase,
      },
    };

    try {
      if (editingSource) {
        await updateMutation.mutateAsync({ id: editingSource.id, data });
      } else {
        await createMutation.mutateAsync(data);
      }
      setShowCreateModal(false);
      resetForm();
      refetch();
    } catch (err) {
      console.error('保存数据源失败:', err);
    }
  }, [
    editingSource,
    formType,
    formName,
    formHost,
    formPort,
    formUsername,
    formPassword,
    formDatabase,
    createMutation,
    updateMutation,
    resetForm,
    refetch,
  ]);

  // 删除数据源
  const handleDelete = useCallback(async () => {
    if (!deleteTarget) return;

    try {
      await deleteMutation.mutateAsync(deleteTarget.id);
      setDeleteTarget(null);
      refetch();
    } catch (err) {
      console.error('删除数据源失败:', err);
    }
  }, [deleteTarget, deleteMutation, refetch]);

  // 测试已有数据源连接
  const handleTestExisting = useCallback(
    async (source: DataSource) => {
      try {
        await testMutation.mutateAsync(source.id);
        refetch();
      } catch (err) {
        console.error('测试连接失败:', err);
      }
    },
    [testMutation, refetch]
  );

  // 获取状态徽章
  const getStatusBadge = (status: string) => {
    switch (status) {
      case 'active':
        return <StatusIndicator type="success">已连接</StatusIndicator>;
      case 'inactive':
        return <StatusIndicator type="stopped">未连接</StatusIndicator>;
      case 'error':
        return <StatusIndicator type="error">错误</StatusIndicator>;
      default:
        return <StatusIndicator type="pending">未知</StatusIndicator>;
    }
  };

  const dataSources = dataSourcesData?.items || [];
  const totalCount = dataSourcesData?.total || 0;
  const pageCount = Math.ceil(totalCount / PAGE_SIZE);

  // 加载状态
  if (isLoading) {
    return (
      <Box textAlign="center" padding="xxl">
        <Spinner size="large" />
        <Box margin={{ top: 's' }}>加载数据源列表...</Box>
      </Box>
    );
  }

  // 错误状态
  if (error) {
    return (
      <Alert type="error" header="加载失败">
        {error.message || '无法加载数据源列表'}
        <Box margin={{ top: 's' }}>
          <Button onClick={() => refetch()}>重试</Button>
        </Box>
      </Alert>
    );
  }

  return (
    <SpaceBetween size="l">
      <Header
        variant="h1"
        description="连接和管理您的数据源"
        actions={
          <Button variant="primary" onClick={handleOpenCreate}>
            添加数据源
          </Button>
        }
      >
        数据源
      </Header>

      <Table
        columnDefinitions={[
          {
            id: 'name',
            header: '名称',
            cell: (item) => item.name,
            sortingField: 'name',
          },
          {
            id: 'type',
            header: '类型',
            cell: (item) => (
              <Badge>
                {DATA_SOURCE_TYPES.find((t) => t.value === item.sourceType)?.label || item.sourceType}
              </Badge>
            ),
            sortingField: 'sourceType',
          },
          {
            id: 'host',
            header: '主机',
            cell: (item) => (item.connectionConfig as { host?: string } | undefined)?.host || '-',
          },
          {
            id: 'status',
            header: '状态',
            cell: (item) => getStatusBadge(item.status),
          },
          {
            id: 'lastSync',
            header: '最后同步',
            cell: (item) =>
              item.lastSyncAt
                ? new Date(item.lastSyncAt).toLocaleString()
                : '-',
          },
          {
            id: 'actions',
            header: '操作',
            cell: (item) => (
              <SpaceBetween direction="horizontal" size="xs">
                <Button variant="link" onClick={() => handleOpenEdit(item)}>
                  编辑
                </Button>
                <Button
                  variant="link"
                  onClick={() => handleTestExisting(item)}
                  loading={testMutation.isPending}
                >
                  测试
                </Button>
                <Button variant="link" onClick={() => setDeleteTarget(item)}>
                  删除
                </Button>
              </SpaceBetween>
            ),
          },
        ]}
        items={dataSources}
        filter={
          <TextFilter
            filteringText={filterText}
            filteringPlaceholder="搜索数据源..."
            onChange={({ detail }) => {
              setFilterText(detail.filteringText);
              setCurrentPage(1);
            }}
          />
        }
        pagination={
          <Pagination
            currentPageIndex={currentPage}
            pagesCount={pageCount || 1}
            onChange={({ detail }) => setCurrentPage(detail.currentPageIndex)}
          />
        }
        empty={
          <Box textAlign="center" color="inherit" padding="l">
            <SpaceBetween size="m">
              <Box fontSize="display-l">🔌</Box>
              <b>暂无数据源</b>
              <Box color="text-body-secondary">
                连接您的第一个数据源开始使用
              </Box>
              <Button onClick={handleOpenCreate}>添加数据源</Button>
            </SpaceBetween>
          </Box>
        }
      />

      {/* 创建/编辑对话框 */}
      <Modal
        visible={showCreateModal}
        onDismiss={() => {
          setShowCreateModal(false);
          resetForm();
        }}
        header={editingSource ? '编辑数据源' : '添加数据源'}
        footer={
          <Box float="right">
            <SpaceBetween direction="horizontal" size="xs">
              <Button
                variant="link"
                onClick={() => {
                  setShowCreateModal(false);
                  resetForm();
                }}
              >
                取消
              </Button>
              <Button
                onClick={handleTestConnection}
                loading={testNewMutation.isPending}
                disabled={!formType}
              >
                测试连接
              </Button>
              <Button
                variant="primary"
                onClick={handleSave}
                loading={createMutation.isPending || updateMutation.isPending}
                disabled={!formType || !formName.trim()}
              >
                {editingSource ? '保存' : '创建'}
              </Button>
            </SpaceBetween>
          </Box>
        }
      >
        <Form>
          <SpaceBetween size="l">
            {testResult && (
              <Alert type={testResult.success ? 'success' : 'error'}>
                {testResult.message}
              </Alert>
            )}

            <FormField label="数据源类型" description="选择要连接的数据库类型">
              <Select
                selectedOption={formType}
                onChange={({ detail }) => {
                  const option = detail.selectedOption as { value: DataSourceType; label: string };
                  setFormType(option);
                  setFormPort(String(DEFAULT_PORTS[option.value]));
                }}
                options={DATA_SOURCE_TYPES}
                placeholder="选择数据源类型"
              />
            </FormField>

            <FormField label="名称" description="为数据源设置一个易于识别的名称">
              <Input
                value={formName}
                onChange={({ detail }) => setFormName(detail.value)}
                placeholder="输入数据源名称"
              />
            </FormField>

            <ColumnLayout columns={2}>
              <FormField label="主机">
                <Input
                  value={formHost}
                  onChange={({ detail }) => setFormHost(detail.value)}
                  placeholder="主机名或 IP 地址"
                />
              </FormField>
              <FormField label="端口">
                <Input
                  value={formPort}
                  onChange={({ detail }) => setFormPort(detail.value)}
                  placeholder="端口号"
                  type="number"
                />
              </FormField>
            </ColumnLayout>

            <ColumnLayout columns={2}>
              <FormField label="用户名">
                <Input
                  value={formUsername}
                  onChange={({ detail }) => setFormUsername(detail.value)}
                  placeholder="数据库用户名"
                />
              </FormField>
              <FormField label="密码">
                <Input
                  value={formPassword}
                  onChange={({ detail }) => setFormPassword(detail.value)}
                  type="password"
                  placeholder={editingSource ? '留空保持不变' : '数据库密码'}
                />
              </FormField>
            </ColumnLayout>

            <FormField label="数据库名">
              <Input
                value={formDatabase}
                onChange={({ detail }) => setFormDatabase(detail.value)}
                placeholder="数据库名称"
              />
            </FormField>
          </SpaceBetween>
        </Form>
      </Modal>

      {/* 删除确认对话框 */}
      <Modal
        visible={!!deleteTarget}
        onDismiss={() => setDeleteTarget(null)}
        header="确认删除"
        footer={
          <SpaceBetween direction="horizontal" size="xs">
            <Button onClick={() => setDeleteTarget(null)}>取消</Button>
            <Button
              variant="primary"
              onClick={handleDelete}
              loading={deleteMutation.isPending}
            >
              删除
            </Button>
          </SpaceBetween>
        }
      >
        确定要删除数据源 "{deleteTarget?.name}" 吗？相关的数据集可能会受到影响。
      </Modal>
    </SpaceBetween>
  );
}
