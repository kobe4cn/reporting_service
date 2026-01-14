/**
 * 数据源列表页面
 * 管理数据源连接 - 支持多种数据源类型（数据库、文件、API、流等）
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
  Modal,
  FormField,
  Input,
  Spinner,
  Alert,
  StatusIndicator,
  Textarea,
} from '@cloudscape-design/components';
import {
  useDataSources,
  useCreateDataSource,
  useUpdateDataSource,
  useDeleteDataSource,
  useTestConnection,
  useTestNewConnection,
} from '@/hooks';
import type { DataSource, DataSourceType, ConnectionConfig, TestConnectionResult } from '@/types';
import DataSourceConnectorForm, {
  createDefaultDatabaseConfig,
  createDefaultFileConfig,
  createDefaultApiConfig,
  createDefaultWarehouseConfig,
  createDefaultStreamConfig,
  getSourceCategory,
} from '@/components/datasource/DataSourceConnectorForm';
import DataSourceTypeSelector from '@/components/datasource/DataSourceTypeSelector';

const PAGE_SIZE = 10;

// 根据数据源类型创建默认配置
function createDefaultConfig(sourceType: DataSourceType): ConnectionConfig {
  const category = getSourceCategory(sourceType);
  switch (category) {
    case 'database':
      return createDefaultDatabaseConfig();
    case 'warehouse':
      return createDefaultWarehouseConfig();
    case 'file':
      return createDefaultFileConfig();
    case 'api':
      return createDefaultApiConfig();
    case 'stream':
      return createDefaultStreamConfig();
    default:
      return createDefaultDatabaseConfig();
  }
}

export default function DataSourceListPage() {
  const [filterText, setFilterText] = useState('');
  const [currentPage, setCurrentPage] = useState(1);

  // 创建/编辑对话框状态
  const [showCreateModal, setShowCreateModal] = useState(false);
  const [editingSource, setEditingSource] = useState<DataSource | null>(null);

  // 表单状态
  const [formSourceType, setFormSourceType] = useState<DataSourceType | null>(null);
  const [formName, setFormName] = useState('');
  const [formDescription, setFormDescription] = useState('');
  const [formConnectionConfig, setFormConnectionConfig] = useState<ConnectionConfig | null>(null);

  // 删除确认
  const [deleteTarget, setDeleteTarget] = useState<DataSource | null>(null);

  // 测试连接结果
  const [testResult, setTestResult] = useState<TestConnectionResult | null>(null);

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
    setFormSourceType(null);
    setFormName('');
    setFormDescription('');
    setFormConnectionConfig(null);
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
    setFormSourceType(source.sourceType);
    setFormName(source.name);
    setFormDescription(source.description || '');
    setFormConnectionConfig(source.connectionConfig);
    setTestResult(null);
    setShowCreateModal(true);
  }, []);

  // 处理数据源类型变更
  const handleSourceTypeChange = useCallback((sourceType: DataSourceType) => {
    setFormSourceType(sourceType);
    setFormConnectionConfig(createDefaultConfig(sourceType));
    setTestResult(null);
  }, []);

  // 测试连接
  const handleTestConnection = useCallback(async () => {
    if (!formSourceType || !formConnectionConfig) return;

    try {
      setTestResult(null);
      const result = await testNewMutation.mutateAsync({
        sourceType: formSourceType,
        connectionConfig: formConnectionConfig,
      });
      setTestResult(result);
    } catch (err: any) {
      setTestResult({
        success: false,
        message: err.message || '连接失败',
      });
    }
  }, [formSourceType, formConnectionConfig, testNewMutation]);

  // 保存数据源
  const handleSave = useCallback(async () => {
    if (!formSourceType || !formName.trim() || !formConnectionConfig) return;

    const data = {
      name: formName,
      description: formDescription || undefined,
      sourceType: formSourceType,
      connectionConfig: formConnectionConfig,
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
    } catch (err: any) {
      setTestResult({
        success: false,
        message: err.message || '保存失败',
      });
    }
  }, [
    formSourceType,
    formName,
    formDescription,
    formConnectionConfig,
    editingSource,
    updateMutation,
    createMutation,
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
      console.error('Delete failed:', err);
    }
  }, [deleteTarget, deleteMutation, refetch]);

  // 测试已有数据源连接
  const handleTestExisting = useCallback(
    async (source: DataSource) => {
      try {
        await testMutation.mutateAsync(source.id);
        refetch();
      } catch (err) {
        console.error('Test connection failed:', err);
      }
    },
    [testMutation, refetch]
  );

  // 获取状态徽章 - 与后端 DataSourceStatus 枚举对应
  const getStatusBadge = (status: string) => {
    switch (status) {
      case 'connected':
      case 'active':
        return <StatusIndicator type="success">已连接</StatusIndicator>;
      case 'disconnected':
      case 'inactive':
        return <StatusIndicator type="stopped">未连接</StatusIndicator>;
      case 'error':
        return <StatusIndicator type="error">错误</StatusIndicator>;
      case 'pending':
        return <StatusIndicator type="pending">待验证</StatusIndicator>;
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
        <Box padding="s">加载中...</Box>
      </Box>
    );
  }

  // 错误状态
  if (error) {
    return (
      <Alert type="error" header="加载失败">
        {(error as Error).message || '无法加载数据源列表'}
        <Box padding={{ top: 's' }}>
          <Button onClick={() => refetch()}>重试</Button>
        </Box>
      </Alert>
    );
  }

  // 获取数据源类型显示名称
  const getSourceTypeName = (type: string) => {
    const typeNames: Record<string, string> = {
      postgresql: 'PostgreSQL',
      mysql: 'MySQL',
      sqlserver: 'SQL Server',
      oracle: 'Oracle',
      sqlite: 'SQLite',
      bigquery: 'BigQuery',
      snowflake: 'Snowflake',
      redshift: 'Redshift',
      databricks: 'Databricks',
      clickhouse: 'ClickHouse',
      csv: 'CSV',
      excel: 'Excel',
      json: 'JSON',
      parquet: 'Parquet',
      rest_api: 'REST API',
      graphql: 'GraphQL',
      kafka: 'Kafka',
      kinesis: 'Kinesis',
    };
    return typeNames[type] || type;
  };

  return (
    <SpaceBetween size="l">
      <Header
        variant="h1"
        description="管理数据源连接，支持数据库、文件、API、流数据等多种类型"
        actions={
          <Button variant="primary" onClick={handleOpenCreate}>
            添加数据源
          </Button>
        }
      >
        数据源管理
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
            cell: (item) => getSourceTypeName(item.sourceType),
          },
          {
            id: 'status',
            header: '状态',
            cell: (item) => getStatusBadge(item.status),
          },
          {
            id: 'description',
            header: '描述',
            cell: (item) => item.description || '-',
          },
          {
            id: 'lastSync',
            header: '最后同步',
            cell: (item) =>
              item.lastSyncAt
                ? new Date(item.lastSyncAt).toLocaleString('zh-CN')
                : '-',
          },
          {
            id: 'actions',
            header: '操作',
            cell: (item) => (
              <SpaceBetween direction="horizontal" size="xs">
                <Button
                  variant="inline-link"
                  onClick={() => handleTestExisting(item)}
                  loading={testMutation.isPending}
                >
                  测试
                </Button>
                <Button variant="inline-link" onClick={() => handleOpenEdit(item)}>
                  编辑
                </Button>
                <Button variant="inline-link" onClick={() => setDeleteTarget(item)}>
                  删除
                </Button>
              </SpaceBetween>
            ),
          },
        ]}
        items={dataSources}
        loading={isLoading}
        loadingText="加载数据源..."
        empty={
          <Box textAlign="center" color="inherit">
            <b>暂无数据源</b>
            <Box padding={{ bottom: 's' }} variant="p" color="inherit">
              点击"添加数据源"创建第一个数据源连接
            </Box>
            <Button onClick={handleOpenCreate}>添加数据源</Button>
          </Box>
        }
        filter={
          <TextFilter
            filteringText={filterText}
            onChange={({ detail }) => setFilterText(detail.filteringText)}
            filteringPlaceholder="搜索数据源..."
          />
        }
        pagination={
          pageCount > 1 && (
            <Pagination
              currentPageIndex={currentPage}
              pagesCount={pageCount}
              onChange={({ detail }) => setCurrentPage(detail.currentPageIndex)}
            />
          )
        }
      />

      {/* 创建/编辑数据源对话框 */}
      <Modal
        visible={showCreateModal}
        size="large"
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
                variant="primary"
                onClick={handleSave}
                loading={createMutation.isPending || updateMutation.isPending}
                disabled={!formSourceType || !formName.trim() || !formConnectionConfig}
              >
                {editingSource ? '保存' : '创建'}
              </Button>
            </SpaceBetween>
          </Box>
        }
      >
        <SpaceBetween size="l">
          {/* 错误提示 */}
          {testResult && !testResult.success && (
            <Alert type="error">{testResult.message}</Alert>
          )}

          {/* 步骤1: 选择数据源类型 */}
          {!editingSource && !formSourceType && (
            <DataSourceTypeSelector
              selectedType={formSourceType || undefined}
              onSelect={handleSourceTypeChange}
            />
          )}

          {/* 步骤2: 配置数据源 */}
          {formSourceType && formConnectionConfig && (
            <SpaceBetween size="l">
              {/* 基本信息 */}
              <SpaceBetween size="m">
                <FormField label="数据源名称" description="为数据源设置一个易于识别的名称">
                  <Input
                    value={formName}
                    onChange={({ detail }) => setFormName(detail.value)}
                    placeholder="例如：生产数据库、用户行为日志"
                  />
                </FormField>

                <FormField label="描述" description="可选，添加数据源的用途说明">
                  <Textarea
                    value={formDescription}
                    onChange={({ detail }) => setFormDescription(detail.value)}
                    placeholder="描述这个数据源的用途..."
                    rows={2}
                  />
                </FormField>
              </SpaceBetween>

              {/* 连接配置表单 - 根据类型动态显示 */}
              <DataSourceConnectorForm
                sourceType={formSourceType}
                config={formConnectionConfig}
                onChange={setFormConnectionConfig}
                onTest={handleTestConnection}
                testResult={testResult}
                isLoading={testNewMutation.isPending}
              />

              {/* 切换类型按钮 */}
              {!editingSource && (
                <Box>
                  <Button
                    variant="link"
                    onClick={() => {
                      setFormSourceType(null);
                      setFormConnectionConfig(null);
                      setFormName('');
                      setFormDescription('');
                      setTestResult(null);
                    }}
                  >
                    ← 返回选择其他类型
                  </Button>
                </Box>
              )}
            </SpaceBetween>
          )}
        </SpaceBetween>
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
