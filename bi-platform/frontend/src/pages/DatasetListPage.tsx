/**
 * 数据集列表页面
 *
 * 展示数据集列表，支持搜索、筛选、分页和 CRUD 操作
 */

import { useState, useEffect, useCallback } from 'react';
import {
  Box,
  Button,
  Flashbar,
  Header,
  Modal,
  SpaceBetween,
  Table,
  TextFilter,
  Pagination,
  Badge,
  Link,
  Spinner,
} from '@cloudscape-design/components';
import { datasetService } from '@/services/dataset.service';
import type { Dataset, DatasetStatus } from '@/types';

export default function DatasetListPage() {
  const [datasets, setDatasets] = useState<Dataset[]>([]);
  const [loading, setLoading] = useState(true);
  const [filterText, setFilterText] = useState('');
  const [currentPage, setCurrentPage] = useState(1);
  const [totalPages, setTotalPages] = useState(1);
  const [total, setTotal] = useState(0);
  const pageSize = 10;

  // 删除确认对话框状态
  const [deleteModalVisible, setDeleteModalVisible] = useState(false);
  const [datasetToDelete, setDatasetToDelete] = useState<Dataset | null>(null);
  const [deleting, setDeleting] = useState(false);

  // 通知消息
  const [notifications, setNotifications] = useState<Array<{
    type: 'success' | 'error' | 'warning' | 'info';
    content: string;
    dismissible: boolean;
    id: string;
    onDismiss: () => void;
  }>>([]);

  // 加载数据集列表
  const loadDatasets = useCallback(async () => {
    try {
      setLoading(true);
      const response = await datasetService.list({
        page: currentPage,
        pageSize,
        search: filterText || undefined,
      });
      setDatasets(response.items);
      setTotal(response.total);
      setTotalPages(response.totalPages);
    } catch (error) {
      console.error('Failed to load datasets:', error);
    } finally {
      setLoading(false);
    }
  }, [currentPage, filterText]);

  useEffect(() => {
    loadDatasets();
  }, [loadDatasets]);

  // 处理刷新数据集
  const handleRefresh = async (datasetId: string) => {
    try {
      await datasetService.refresh(datasetId);
      loadDatasets(); // 重新加载列表
    } catch (error) {
      console.error('Failed to refresh dataset:', error);
    }
  };

  // 打开删除确认对话框
  const handleDeleteClick = (dataset: Dataset) => {
    setDatasetToDelete(dataset);
    setDeleteModalVisible(true);
  };

  // 确认删除数据集
  const handleConfirmDelete = async () => {
    if (!datasetToDelete) return;

    try {
      setDeleting(true);
      await datasetService.delete(datasetToDelete.id);

      // 显示成功通知
      const notificationId = `delete-success-${Date.now()}`;
      setNotifications([{
        type: 'success',
        content: `数据集「${datasetToDelete.name}」已删除`,
        dismissible: true,
        id: notificationId,
        onDismiss: () => setNotifications((prev) => prev.filter((n) => n.id !== notificationId)),
      }]);

      // 关闭对话框并刷新列表
      setDeleteModalVisible(false);
      setDatasetToDelete(null);
      loadDatasets();
    } catch (error: any) {
      console.error('Failed to delete dataset:', error);

      // 显示错误通知
      const notificationId = `delete-error-${Date.now()}`;
      setNotifications([{
        type: 'error',
        content: error.message || '删除数据集失败',
        dismissible: true,
        id: notificationId,
        onDismiss: () => setNotifications((prev) => prev.filter((n) => n.id !== notificationId)),
      }]);
    } finally {
      setDeleting(false);
    }
  };

  // 取消删除
  const handleCancelDelete = () => {
    setDeleteModalVisible(false);
    setDatasetToDelete(null);
  };

  const getStatusBadge = (status: DatasetStatus) => {
    const colors: Record<string, 'green' | 'blue' | 'red' | 'grey'> = {
      ready: 'green',
      published: 'green',
      building: 'blue',
      error: 'red',
      draft: 'grey',
      archived: 'grey',
    };
    const labels: Record<string, string> = {
      ready: '就绪',
      published: '已发布',
      building: '构建中',
      error: '错误',
      draft: '草稿',
      archived: '已归档',
    };
    return <Badge color={colors[status] || 'grey'}>{labels[status] || status}</Badge>;
  };

  // 计算数据集的维度和度量数量
  const getFieldCounts = (dataset: Dataset) => {
    let dimensions = 0;
    let measures = 0;

    if (dataset.schemaConfig?.tables) {
      for (const table of dataset.schemaConfig.tables) {
        for (const field of table.fields || []) {
          if (field.fieldType === 'dimension') dimensions++;
          else if (field.fieldType === 'measure') measures++;
        }
      }
    }

    // 加上计算字段
    if (dataset.schemaConfig?.calculatedFields) {
      for (const field of dataset.schemaConfig.calculatedFields) {
        if (field.fieldType === 'dimension') dimensions++;
        else if (field.fieldType === 'measure') measures++;
      }
    }

    return { dimensions, measures };
  };

  return (
    <SpaceBetween size="l">
      {/* 通知消息 */}
      <Flashbar items={notifications} />

      <Header
        variant="h1"
        description="创建和管理语义数据模型"
        actions={
          <Button variant="primary" href="/datasets/new">
            创建数据集
          </Button>
        }
      >
        数据集
      </Header>

      <Table
        loading={loading}
        loadingText="加载数据集中..."
        columnDefinitions={[
          {
            id: 'name',
            header: '名称',
            cell: (item) => <Link href={`/datasets/${item.id}`}>{item.name}</Link>,
            sortingField: 'name',
          },
          {
            id: 'description',
            header: '描述',
            cell: (item) => item.description || '-',
          },
          {
            id: 'dataSource',
            header: '数据源',
            cell: (item) => item.datasourceId || '-',
          },
          {
            id: 'fields',
            header: '字段',
            cell: (item) => {
              const { dimensions, measures } = getFieldCounts(item);
              return (
                <Box>
                  {dimensions} 维度, {measures} 度量
                </Box>
              );
            },
          },
          {
            id: 'status',
            header: '状态',
            cell: (item) => getStatusBadge(item.status),
          },
          {
            id: 'lastRefresh',
            header: '最后刷新',
            cell: (item) => item.updatedAt ? new Date(item.updatedAt).toLocaleString() : '-',
          },
          {
            id: 'actions',
            header: '操作',
            cell: (item) => (
              <SpaceBetween direction="horizontal" size="xs">
                <Button variant="link" href={`/datasets/${item.id}/edit`}>
                  编辑
                </Button>
                <Button variant="link" onClick={() => handleRefresh(item.id)}>
                  刷新
                </Button>
                <Button variant="link" onClick={() => handleDeleteClick(item)}>
                  删除
                </Button>
              </SpaceBetween>
            ),
          },
        ]}
        items={datasets}
        filter={
          <TextFilter
            filteringText={filterText}
            filteringPlaceholder="搜索数据集"
            onChange={({ detail }) => {
              setFilterText(detail.filteringText);
              setCurrentPage(1);
            }}
          />
        }
        pagination={
          <Pagination
            currentPageIndex={currentPage}
            pagesCount={totalPages}
            onChange={({ detail }) => setCurrentPage(detail.currentPageIndex)}
          />
        }
        empty={
          <Box textAlign="center" color="inherit" padding="l">
            <SpaceBetween size="m">
              <b>暂无数据集</b>
              <Box color="text-body-secondary">
                创建您的第一个数据集来开始分析
              </Box>
              <Button href="/datasets/new">创建数据集</Button>
            </SpaceBetween>
          </Box>
        }
      />

      {/* 删除确认对话框 */}
      <Modal
        visible={deleteModalVisible}
        onDismiss={handleCancelDelete}
        header="确认删除数据集"
        footer={
          <Box float="right">
            <SpaceBetween direction="horizontal" size="xs">
              <Button variant="link" onClick={handleCancelDelete} disabled={deleting}>
                取消
              </Button>
              <Button variant="primary" onClick={handleConfirmDelete} loading={deleting}>
                删除
              </Button>
            </SpaceBetween>
          </Box>
        }
      >
        <SpaceBetween size="m">
          <Box>
            确定要删除数据集「<strong>{datasetToDelete?.name}</strong>」吗？
          </Box>
          <Box color="text-status-warning">
            此操作不可撤销，删除后所有关联的数据模型配置将永久丢失。
          </Box>
        </SpaceBetween>
      </Modal>
    </SpaceBetween>
  );
}
