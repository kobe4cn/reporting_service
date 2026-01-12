/**
 * 仪表板列表页面
 * 显示所有仪表板，支持搜索、筛选和分页
 */

import React, { useState, useMemo, useCallback } from 'react';
import {
  Box,
  Button,
  Cards,
  Header,
  Pagination,
  SpaceBetween,
  TextFilter,
  Badge,
  Link,
  Spinner,
  Alert,
  ButtonDropdown,
  Modal,
  FormField,
  Input,
} from '@cloudscape-design/components';
import { useNavigate } from 'react-router-dom';
import {
  useDashboards,
  useDeleteDashboard,
  useDuplicateDashboard,
  useAddToFavorites,
  useRemoveFromFavorites,
} from '@/hooks';
import type { Dashboard } from '@/types';

// 每页显示数量
const PAGE_SIZE = 9;

export default function DashboardListPage() {
  const navigate = useNavigate();
  const [filterText, setFilterText] = useState('');
  const [currentPage, setCurrentPage] = useState(1);

  // 删除确认对话框
  const [deleteTarget, setDeleteTarget] = useState<Dashboard | null>(null);

  // 复制对话框
  const [duplicateTarget, setDuplicateTarget] = useState<Dashboard | null>(null);
  const [duplicateName, setDuplicateName] = useState('');

  // 获取仪表板列表
  const {
    data: dashboardsData,
    isLoading,
    error,
    refetch,
  } = useDashboards({
    page: currentPage,
    pageSize: PAGE_SIZE,
    search: filterText || undefined,
  });

  // Mutations
  const deleteMutation = useDeleteDashboard();
  const duplicateMutation = useDuplicateDashboard();
  const addFavoriteMutation = useAddToFavorites();
  const removeFavoriteMutation = useRemoveFromFavorites();

  // 处理删除
  const handleDelete = useCallback(async () => {
    if (!deleteTarget) return;

    try {
      await deleteMutation.mutateAsync(deleteTarget.id);
      setDeleteTarget(null);
      refetch();
    } catch (err) {
      console.error('删除仪表板失败:', err);
    }
  }, [deleteTarget, deleteMutation, refetch]);

  // 处理复制
  const handleDuplicate = useCallback(async () => {
    if (!duplicateTarget || !duplicateName.trim()) return;

    try {
      const newDashboard = await duplicateMutation.mutateAsync({
        id: duplicateTarget.id,
        data: { name: duplicateName },
      });
      setDuplicateTarget(null);
      setDuplicateName('');
      // 跳转到新仪表板编辑页面
      navigate(`/dashboards/${newDashboard.id}/edit`);
    } catch (err) {
      console.error('复制仪表板失败:', err);
    }
  }, [duplicateTarget, duplicateName, duplicateMutation, navigate]);

  // 处理收藏
  const handleToggleFavorite = useCallback(
    async (dashboard: Dashboard, isFavorite: boolean) => {
      try {
        if (isFavorite) {
          await removeFavoriteMutation.mutateAsync(dashboard.id);
        } else {
          await addFavoriteMutation.mutateAsync(dashboard.id);
        }
        refetch();
      } catch (err) {
        console.error('收藏操作失败:', err);
      }
    },
    [addFavoriteMutation, removeFavoriteMutation, refetch]
  );

  // 过滤后的数据
  const dashboards = dashboardsData?.items || [];
  const totalCount = dashboardsData?.total || 0;
  const pageCount = Math.ceil(totalCount / PAGE_SIZE);

  // 加载状态
  if (isLoading) {
    return (
      <Box textAlign="center" padding="xxl">
        <Spinner size="large" />
        <Box margin={{ top: 's' }}>加载仪表板列表...</Box>
      </Box>
    );
  }

  // 错误状态
  if (error) {
    return (
      <Alert type="error" header="加载失败">
        {error.message || '无法加载仪表板列表'}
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
        description="创建和管理交互式仪表板"
        actions={
          <Button variant="primary" onClick={() => navigate('/dashboards/new/edit')}>
            创建仪表板
          </Button>
        }
      >
        仪表板
      </Header>

      <Cards
        cardDefinition={{
          header: (item) => (
            <SpaceBetween direction="horizontal" size="xs" alignItems="center">
              <Link
                fontSize="heading-m"
                onFollow={(e) => {
                  e.preventDefault();
                  navigate(`/dashboards/${item.id}`);
                }}
              >
                {item.name}
              </Link>
              <Badge color={item.status === 'published' ? 'green' : 'grey'}>
                {item.status === 'published' ? '已发布' : '草稿'}
              </Badge>
            </SpaceBetween>
          ),
          sections: [
            {
              id: 'description',
              content: (item) => item.description || '暂无描述',
            },
            {
              id: 'metadata',
              content: (item) => (
                <Box color="text-body-secondary" fontSize="body-s">
                  {item.layout?.widgets?.length || 0} 个组件 ·
                  更新于 {new Date(item.updatedAt).toLocaleDateString()} ·
                  版本 {item.version}
                </Box>
              ),
            },
            {
              id: 'actions',
              content: (item) => (
                <SpaceBetween direction="horizontal" size="xs">
                  <Button
                    variant="link"
                    onClick={() => navigate(`/dashboards/${item.id}/edit`)}
                  >
                    编辑
                  </Button>
                  <ButtonDropdown
                    variant="icon"
                    items={[
                      { id: 'view', text: '查看' },
                      { id: 'duplicate', text: '复制' },
                      { id: 'favorite', text: '收藏' },
                      { id: 'delete', text: '删除' },
                    ]}
                    onItemClick={(e) => {
                      switch (e.detail.id) {
                        case 'view':
                          navigate(`/dashboards/${item.id}`);
                          break;
                        case 'duplicate':
                          setDuplicateTarget(item);
                          setDuplicateName(`${item.name} 副本`);
                          break;
                        case 'favorite':
                          handleToggleFavorite(item, false);
                          break;
                        case 'delete':
                          setDeleteTarget(item);
                          break;
                      }
                    }}
                    ariaLabel="更多操作"
                  />
                </SpaceBetween>
              ),
            },
          ],
        }}
        items={dashboards}
        cardsPerRow={[
          { cards: 1 },
          { minWidth: 500, cards: 2 },
          { minWidth: 900, cards: 3 },
        ]}
        filter={
          <TextFilter
            filteringText={filterText}
            filteringPlaceholder="搜索仪表板..."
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
              <Box fontSize="display-l">📊</Box>
              <b>暂无仪表板</b>
              <Box color="text-body-secondary">
                创建您的第一个仪表板开始使用
              </Box>
              <Button onClick={() => navigate('/dashboards/new/edit')}>
                创建仪表板
              </Button>
            </SpaceBetween>
          </Box>
        }
      />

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
        确定要删除仪表板 "{deleteTarget?.name}" 吗？此操作无法撤销。
      </Modal>

      {/* 复制对话框 */}
      <Modal
        visible={!!duplicateTarget}
        onDismiss={() => {
          setDuplicateTarget(null);
          setDuplicateName('');
        }}
        header="复制仪表板"
        footer={
          <SpaceBetween direction="horizontal" size="xs">
            <Button
              onClick={() => {
                setDuplicateTarget(null);
                setDuplicateName('');
              }}
            >
              取消
            </Button>
            <Button
              variant="primary"
              onClick={handleDuplicate}
              loading={duplicateMutation.isPending}
              disabled={!duplicateName.trim()}
            >
              复制
            </Button>
          </SpaceBetween>
        }
      >
        <FormField label="新仪表板名称">
          <Input
            value={duplicateName}
            onChange={(e) => setDuplicateName(e.detail.value)}
            placeholder="输入新仪表板名称"
          />
        </FormField>
      </Modal>
    </SpaceBetween>
  );
}
