/**
 * 仪表板变更 Hooks
 */

import { useMutation, useQueryClient } from '@tanstack/react-query';
import { dashboardService } from '@/services';
import { dashboardKeys } from './useDashboards';
import { useDashboardStore, showSuccessNotification, showErrorNotification } from '@/stores';
import type {
  CreateDashboardRequest,
  UpdateDashboardRequest,
  AddWidgetRequest,
  UpdateWidgetRequest,
  UpdateWidgetPositionsRequest,
  DuplicateDashboardRequest,
  PublishDashboardRequest,
  DashboardShareSettings,
  DashboardExportOptions,
} from '@/types';

/**
 * 创建仪表板
 */
export function useCreateDashboard() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (data: CreateDashboardRequest) => dashboardService.create(data),
    onSuccess: (dashboard) => {
      queryClient.invalidateQueries({ queryKey: dashboardKeys.lists() });
      showSuccessNotification('仪表板已创建', dashboard.name);
    },
    onError: (error: Error) => {
      showErrorNotification('创建失败', error.message);
    },
  });
}

/**
 * 更新仪表板
 */
export function useUpdateDashboard() {
  const queryClient = useQueryClient();
  const { markSaved } = useDashboardStore();

  return useMutation({
    mutationFn: ({ id, data }: { id: string; data: UpdateDashboardRequest }) =>
      dashboardService.update(id, data),
    onSuccess: (dashboard) => {
      queryClient.setQueryData(dashboardKeys.detail(dashboard.id), dashboard);
      queryClient.invalidateQueries({ queryKey: dashboardKeys.lists() });
      markSaved();
      showSuccessNotification('仪表板已保存');
    },
    onError: (error: Error) => {
      showErrorNotification('保存失败', error.message);
    },
  });
}

/**
 * 删除仪表板
 */
export function useDeleteDashboard() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (id: string) => dashboardService.delete(id),
    onSuccess: (_, id) => {
      queryClient.removeQueries({ queryKey: dashboardKeys.detail(id) });
      queryClient.invalidateQueries({ queryKey: dashboardKeys.lists() });
      showSuccessNotification('仪表板已删除');
    },
    onError: (error: Error) => {
      showErrorNotification('删除失败', error.message);
    },
  });
}

/**
 * 复制仪表板
 */
export function useDuplicateDashboard() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({ id, data }: { id: string; data: DuplicateDashboardRequest }) =>
      dashboardService.duplicate(id, data),
    onSuccess: (dashboard) => {
      queryClient.invalidateQueries({ queryKey: dashboardKeys.lists() });
      showSuccessNotification('仪表板已复制', dashboard.name);
    },
    onError: (error: Error) => {
      showErrorNotification('复制失败', error.message);
    },
  });
}

/**
 * 发布仪表板
 */
export function usePublishDashboard() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({ id, data }: { id: string; data?: PublishDashboardRequest }) =>
      dashboardService.publish(id, data),
    onSuccess: (dashboard) => {
      queryClient.setQueryData(dashboardKeys.detail(dashboard.id), dashboard);
      queryClient.invalidateQueries({ queryKey: dashboardKeys.lists() });
      showSuccessNotification('仪表板已发布');
    },
    onError: (error: Error) => {
      showErrorNotification('发布失败', error.message);
    },
  });
}

/**
 * 取消发布仪表板
 */
export function useUnpublishDashboard() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (id: string) => dashboardService.unpublish(id),
    onSuccess: (dashboard) => {
      queryClient.setQueryData(dashboardKeys.detail(dashboard.id), dashboard);
      queryClient.invalidateQueries({ queryKey: dashboardKeys.lists() });
      showSuccessNotification('已取消发布');
    },
    onError: (error: Error) => {
      showErrorNotification('操作失败', error.message);
    },
  });
}

// ============ Widget 操作 ============

/**
 * 添加 Widget
 */
export function useAddWidget() {
  const queryClient = useQueryClient();
  const { addWidget } = useDashboardStore();

  return useMutation({
    mutationFn: ({ dashboardId, data }: { dashboardId: string; data: AddWidgetRequest }) =>
      dashboardService.addWidget(dashboardId, data),
    onSuccess: (widget, { dashboardId }) => {
      addWidget(widget);
      queryClient.invalidateQueries({ queryKey: dashboardKeys.widgets(dashboardId) });
    },
    onError: (error: Error) => {
      showErrorNotification('添加组件失败', error.message);
    },
  });
}

/**
 * 更新 Widget
 */
export function useUpdateWidget() {
  const queryClient = useQueryClient();
  const { updateWidget } = useDashboardStore();

  return useMutation({
    mutationFn: ({
      dashboardId,
      widgetId,
      data,
    }: {
      dashboardId: string;
      widgetId: string;
      data: UpdateWidgetRequest;
    }) => dashboardService.updateWidget(dashboardId, widgetId, data),
    onSuccess: (widget, { dashboardId }) => {
      updateWidget(widget.id, widget);
      queryClient.invalidateQueries({ queryKey: dashboardKeys.widgets(dashboardId) });
    },
    onError: (error: Error) => {
      showErrorNotification('更新组件失败', error.message);
    },
  });
}

/**
 * 删除 Widget
 */
export function useDeleteWidget() {
  const queryClient = useQueryClient();
  const { removeWidget } = useDashboardStore();

  return useMutation({
    mutationFn: ({
      dashboardId,
      widgetId,
    }: {
      dashboardId: string;
      widgetId: string;
    }) => dashboardService.deleteWidget(dashboardId, widgetId),
    onSuccess: (_, { dashboardId, widgetId }) => {
      removeWidget(widgetId);
      queryClient.invalidateQueries({ queryKey: dashboardKeys.widgets(dashboardId) });
    },
    onError: (error: Error) => {
      showErrorNotification('删除组件失败', error.message);
    },
  });
}

/**
 * 批量更新 Widget 位置
 */
export function useUpdateWidgetPositions() {
  const queryClient = useQueryClient();
  const { batchUpdateWidgets } = useDashboardStore();

  return useMutation({
    mutationFn: ({
      dashboardId,
      data,
    }: {
      dashboardId: string;
      data: UpdateWidgetPositionsRequest;
    }) => dashboardService.updateWidgetPositions(dashboardId, data),
    onSuccess: (widgets, { dashboardId }) => {
      batchUpdateWidgets(
        widgets.map((w) => ({ id: w.id, position: w.position, size: w.size }))
      );
      queryClient.invalidateQueries({ queryKey: dashboardKeys.widgets(dashboardId) });
    },
    onError: (error: Error) => {
      showErrorNotification('更新布局失败', error.message);
    },
  });
}

// ============ 分享操作 ============

/**
 * 更新分享设置
 */
export function useUpdateShareSettings() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({
      dashboardId,
      data,
    }: {
      dashboardId: string;
      data: Partial<DashboardShareSettings>;
    }) => dashboardService.updateShareSettings(dashboardId, data),
    onSuccess: (settings, { dashboardId }) => {
      queryClient.setQueryData(dashboardKeys.share(dashboardId), settings);
      showSuccessNotification('分享设置已更新');
    },
    onError: (error: Error) => {
      showErrorNotification('更新失败', error.message);
    },
  });
}

/**
 * 生成公开链接
 */
export function useGeneratePublicLink() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({
      dashboardId,
      expiresIn,
    }: {
      dashboardId: string;
      expiresIn?: number;
    }) => dashboardService.generatePublicLink(dashboardId, expiresIn),
    onSuccess: (_, { dashboardId }) => {
      queryClient.invalidateQueries({ queryKey: dashboardKeys.share(dashboardId) });
      showSuccessNotification('公开链接已生成');
    },
    onError: (error: Error) => {
      showErrorNotification('生成失败', error.message);
    },
  });
}

// ============ 收藏操作 ============

/**
 * 添加收藏
 */
export function useAddToFavorites() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (dashboardId: string) => dashboardService.addToFavorites(dashboardId),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: dashboardKeys.favorites() });
      showSuccessNotification('已添加到收藏');
    },
    onError: (error: Error) => {
      showErrorNotification('收藏失败', error.message);
    },
  });
}

/**
 * 取消收藏
 */
export function useRemoveFromFavorites() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (dashboardId: string) => dashboardService.removeFromFavorites(dashboardId),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: dashboardKeys.favorites() });
      showSuccessNotification('已取消收藏');
    },
    onError: (error: Error) => {
      showErrorNotification('操作失败', error.message);
    },
  });
}

// ============ 导出操作 ============

/**
 * 导出仪表板
 */
export function useExportDashboard() {
  return useMutation({
    mutationFn: ({
      dashboardId,
      options,
    }: {
      dashboardId: string;
      options: DashboardExportOptions;
    }) => dashboardService.export(dashboardId, options),
    onSuccess: (blob, { options }) => {
      // 创建下载链接
      const url = window.URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = `dashboard.${options.format}`;
      document.body.appendChild(a);
      a.click();
      window.URL.revokeObjectURL(url);
      document.body.removeChild(a);
      showSuccessNotification('导出成功');
    },
    onError: (error: Error) => {
      showErrorNotification('导出失败', error.message);
    },
  });
}

/**
 * 刷新仪表板数据
 */
export function useRefreshDashboard() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (dashboardId: string) => dashboardService.refresh(dashboardId),
    onSuccess: (_, dashboardId) => {
      queryClient.invalidateQueries({ queryKey: dashboardKeys.widgets(dashboardId) });
      showSuccessNotification('数据已刷新');
    },
    onError: (error: Error) => {
      showErrorNotification('刷新失败', error.message);
    },
  });
}

/**
 * 回滚到指定版本
 */
export function useRollbackDashboard() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({ dashboardId, version }: { dashboardId: string; version: number }) =>
      dashboardService.rollbackToVersion(dashboardId, version),
    onSuccess: (dashboard) => {
      queryClient.setQueryData(dashboardKeys.detail(dashboard.id), dashboard);
      queryClient.invalidateQueries({ queryKey: dashboardKeys.versions(dashboard.id) });
      showSuccessNotification('已回滚到指定版本');
    },
    onError: (error: Error) => {
      showErrorNotification('回滚失败', error.message);
    },
  });
}
