/**
 * 仪表板编辑器页面
 * 集成拖拽式仪表板编辑器
 */

import React, { useEffect, useCallback, useState } from 'react';
import { useParams, useNavigate } from 'react-router-dom';
import {
  AppLayout,
  Box,
  Button,
  SpaceBetween,
  Spinner,
  Alert,
  Modal,
  FormField,
  Input,
} from '@cloudscape-design/components';
import {
  useDashboard,
  useCreateDashboard,
  useUpdateDashboard,
} from '@/hooks';
import { useDashboardStore, useUIStore } from '@/stores';
import { DashboardEditor } from '@/components/dashboard';
import type { Dashboard } from '@/types';
import { createEmptyDashboard } from '@/types';

/**
 * 仪表板编辑器页面
 */
export default function DashboardEditorPage() {
  const { id } = useParams<{ id: string }>();
  const navigate = useNavigate();
  const isNew = id === 'new';

  const { resolvedTheme } = useUIStore();
  const { setDashboard, resetToOriginal } = useDashboardStore();

  // 获取仪表板数据
  const {
    data: dashboardData,
    isLoading,
    error,
  } = useDashboard(id ?? '', !isNew && !!id);

  // 创建/更新 mutations
  const createMutation = useCreateDashboard();
  const updateMutation = useUpdateDashboard();

  // 新建仪表板对话框状态
  const [showNewDialog, setShowNewDialog] = useState(false);
  const [newDashboardName, setNewDashboardName] = useState('');

  // 初始化 Store
  useEffect(() => {
    if (dashboardData) {
      // 将仪表板加载到 store
      setDashboard(dashboardData);
    } else if (isNew) {
      // 新建时设置空仪表板
      setDashboard(null);
    }

    return () => {
      // 离开页面时清理
      resetToOriginal();
    };
  }, [dashboardData, isNew, setDashboard, resetToOriginal]);

  // 新建仪表板显示对话框
  useEffect(() => {
    if (isNew) {
      setShowNewDialog(true);
    }
  }, [isNew]);

  // 处理创建新仪表板
  const handleCreateDashboard = useCallback(async () => {
    if (!newDashboardName.trim()) return;

    try {
      const newDashboard = await createMutation.mutateAsync({
        name: newDashboardName,
        description: '',
      });
      setShowNewDialog(false);
      // 导航到新创建的仪表板
      navigate(`/dashboards/${newDashboard.id}/edit`, { replace: true });
    } catch (err) {
      console.error('创建仪表板失败:', err);
    }
  }, [newDashboardName, createMutation, navigate]);

  // 处理保存
  const handleSave = useCallback(
    async (updatedDashboard: Dashboard) => {
      try {
        if (isNew) {
          await createMutation.mutateAsync({
            name: updatedDashboard.name,
            description: updatedDashboard.description,
          });
        } else {
          await updateMutation.mutateAsync({
            id: updatedDashboard.id,
            data: {
              name: updatedDashboard.name,
              description: updatedDashboard.description,
              layout: updatedDashboard.layout,
              filters: updatedDashboard.filters,
              theme: updatedDashboard.theme,
            },
          });
        }
      } catch (err) {
        console.error('保存仪表板失败:', err);
      }
    },
    [isNew, createMutation, updateMutation]
  );

  // 处理预览
  const handlePreview = useCallback(() => {
    if (id && id !== 'new') {
      window.open(`/dashboards/${id}`, '_blank');
    }
  }, [id]);

  // 处理关闭
  const handleClose = useCallback(() => {
    navigate('/dashboards');
  }, [navigate]);

  // 加载中状态
  if (isLoading && !isNew) {
    return (
      <AppLayout
        content={
          <Box textAlign="center" padding="xxl">
            <Spinner size="large" />
            <Box margin={{ top: 's' }}>加载仪表板...</Box>
          </Box>
        }
        navigationHide
        toolsHide
      />
    );
  }

  // 错误状态
  if (error && !isNew) {
    return (
      <AppLayout
        content={
          <Alert type="error" header="加载失败">
            {error.message || '无法加载仪表板数据'}
            <Box margin={{ top: 's' }}>
              <Button onClick={() => navigate('/dashboards')}>返回列表</Button>
            </Box>
          </Alert>
        }
        navigationHide
        toolsHide
      />
    );
  }

  // 新建仪表板对话框
  if (showNewDialog) {
    return (
      <Modal
        visible={showNewDialog}
        onDismiss={() => navigate('/dashboards')}
        header="创建新仪表板"
        footer={
          <SpaceBetween direction="horizontal" size="xs">
            <Button onClick={() => navigate('/dashboards')}>取消</Button>
            <Button
              variant="primary"
              onClick={handleCreateDashboard}
              loading={createMutation.isPending}
              disabled={!newDashboardName.trim()}
            >
              创建
            </Button>
          </SpaceBetween>
        }
      >
        <FormField label="仪表板名称" description="输入一个描述性的名称">
          <Input
            value={newDashboardName}
            onChange={(e) => setNewDashboardName(e.detail.value)}
            placeholder="例如：销售概览"
            autoFocus
          />
        </FormField>
      </Modal>
    );
  }

  // 渲染编辑器
  const currentDashboard: Dashboard = dashboardData || {
    ...createEmptyDashboard(newDashboardName || '新仪表板'),
    id: '',
    tenantId: '',
    createdBy: '',
    createdAt: new Date().toISOString(),
    updatedAt: new Date().toISOString(),
  };

  return (
    <div
      style={{
        height: '100vh',
        width: '100vw',
        overflow: 'hidden',
        backgroundColor: resolvedTheme === 'dark' ? '#0f1b2a' : '#f9fafb',
      }}
    >
      <DashboardEditor
        dashboard={currentDashboard}
        onSave={handleSave}
        onPreview={handlePreview}
        onClose={handleClose}
      />
    </div>
  );
}
