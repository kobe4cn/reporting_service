/**
 * 数据源变更 Hooks
 */

import { useMutation, useQueryClient } from '@tanstack/react-query';
import { dataSourceService } from '@/services';
import { dataSourceKeys } from './useDataSources';
import {
  useDataSourceStore,
  showSuccessNotification,
  showErrorNotification,
} from '@/stores';
import type {
  CreateDataSourceRequest,
  UpdateDataSourceRequest,
  TestConnectionRequest,
} from '@/types';

/**
 * 创建数据源
 */
export function useCreateDataSource() {
  const queryClient = useQueryClient();
  const { addDataSource, closeForm } = useDataSourceStore();

  return useMutation({
    mutationFn: (data: CreateDataSourceRequest) => dataSourceService.create(data),
    onSuccess: (dataSource) => {
      addDataSource(dataSource);
      queryClient.invalidateQueries({ queryKey: dataSourceKeys.lists() });
      closeForm();
      showSuccessNotification('数据源已创建', dataSource.name);
    },
    onError: (error: Error) => {
      showErrorNotification('创建失败', error.message);
    },
  });
}

/**
 * 更新数据源
 */
export function useUpdateDataSource() {
  const queryClient = useQueryClient();
  const { updateDataSource, closeForm } = useDataSourceStore();

  return useMutation({
    mutationFn: ({ id, data }: { id: string; data: UpdateDataSourceRequest }) =>
      dataSourceService.update(id, data),
    onSuccess: (dataSource) => {
      updateDataSource(dataSource.id, dataSource);
      queryClient.setQueryData(dataSourceKeys.detail(dataSource.id), dataSource);
      queryClient.invalidateQueries({ queryKey: dataSourceKeys.lists() });
      closeForm();
      showSuccessNotification('数据源已更新');
    },
    onError: (error: Error) => {
      showErrorNotification('更新失败', error.message);
    },
  });
}

/**
 * 删除数据源
 */
export function useDeleteDataSource() {
  const queryClient = useQueryClient();
  const { removeDataSource } = useDataSourceStore();

  return useMutation({
    mutationFn: (id: string) => dataSourceService.delete(id),
    onSuccess: (_, id) => {
      removeDataSource(id);
      queryClient.removeQueries({ queryKey: dataSourceKeys.detail(id) });
      queryClient.invalidateQueries({ queryKey: dataSourceKeys.lists() });
      showSuccessNotification('数据源已删除');
    },
    onError: (error: Error) => {
      showErrorNotification('删除失败', error.message);
    },
  });
}

/**
 * 测试数据源连接
 */
export function useTestConnection() {
  const { setConnectionTest } = useDataSourceStore();

  return useMutation({
    mutationFn: (id: string) => dataSourceService.testConnection(id),
    onMutate: () => {
      setConnectionTest({ testing: true, success: null, message: null });
    },
    onSuccess: (result) => {
      setConnectionTest({
        testing: false,
        success: result.success,
        message: result.message,
        latencyMs: result.latencyMs,
      });
      if (result.success) {
        showSuccessNotification('连接成功', `延迟: ${result.latencyMs}ms`);
      } else {
        showErrorNotification('连接失败', result.message);
      }
    },
    onError: (error: Error) => {
      setConnectionTest({
        testing: false,
        success: false,
        message: error.message,
      });
      showErrorNotification('连接测试失败', error.message);
    },
  });
}

/**
 * 测试新数据源连接 (无需先创建)
 */
export function useTestNewConnection() {
  const { setConnectionTest } = useDataSourceStore();

  return useMutation({
    mutationFn: (data: TestConnectionRequest) => dataSourceService.testNewConnection(data),
    onMutate: () => {
      setConnectionTest({ testing: true, success: null, message: null });
    },
    onSuccess: (result) => {
      setConnectionTest({
        testing: false,
        success: result.success,
        message: result.message,
        latencyMs: result.latencyMs,
      });
      if (result.success) {
        showSuccessNotification('连接成功', `延迟: ${result.latencyMs}ms`);
      } else {
        showErrorNotification('连接失败', result.message);
      }
    },
    onError: (error: Error) => {
      setConnectionTest({
        testing: false,
        success: false,
        message: error.message,
      });
      showErrorNotification('连接测试失败', error.message);
    },
  });
}

/**
 * 同步元数据
 */
export function useSyncMetadata() {
  const queryClient = useQueryClient();
  const { setSyncStatus } = useDataSourceStore();

  return useMutation({
    mutationFn: (id: string) => dataSourceService.syncMetadata(id),
    onMutate: () => {
      setSyncStatus({ syncing: true, progress: 0, message: '正在同步...' });
    },
    onSuccess: (result, id) => {
      setSyncStatus({
        syncing: false,
        progress: 100,
        message: `同步完成: ${result.tablesSynced} 个表`,
      });
      queryClient.invalidateQueries({ queryKey: dataSourceKeys.schema(id) });
      queryClient.invalidateQueries({ queryKey: dataSourceKeys.tables(id) });
      showSuccessNotification(
        '元数据同步完成',
        `${result.tablesSynced} 个表, ${result.columnsSynced} 个列`
      );
    },
    onError: (error: Error) => {
      setSyncStatus({ syncing: false, progress: 0, message: error.message });
      showErrorNotification('同步失败', error.message);
    },
  });
}

/**
 * 健康检查
 */
export function useHealthCheck() {
  const { updateDataSource } = useDataSourceStore();

  return useMutation({
    mutationFn: (id: string) => dataSourceService.healthCheck(id),
    onSuccess: (result, id) => {
      updateDataSource(id, {
        status: result.healthy ? 'connected' : 'error',
      });
      if (!result.healthy) {
        showErrorNotification('健康检查失败', result.message);
      }
    },
    onError: (error: Error, id) => {
      updateDataSource(id, { status: 'error' });
      showErrorNotification('健康检查失败', error.message);
    },
  });
}
