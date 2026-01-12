/**
 * 查询执行 Hooks
 */

import { useMutation, useQuery } from '@tanstack/react-query';
import { queryService, type QueryExecutionOptions } from '@/services';
import { useQueryStore, showSuccessNotification, showErrorNotification } from '@/stores';
import type { QueryRequest } from '@/types';

// Query Keys
export const queryKeys = {
  all: ['queries'] as const,
  history: () => [...queryKeys.all, 'history'] as const,
  saved: () => [...queryKeys.all, 'saved'] as const,
  savedDetail: (id: string) => [...queryKeys.saved(), id] as const,
  suggestions: (datasetId: string) => [...queryKeys.all, 'suggestions', datasetId] as const,
  autocomplete: (datasetId: string, partial: string) =>
    [...queryKeys.all, 'autocomplete', datasetId, partial] as const,
};

/**
 * 执行查询
 */
export function useExecuteQuery() {
  const { startExecution, completeExecution, failExecution } = useQueryStore();

  return useMutation({
    mutationFn: ({
      query,
      options,
    }: {
      query: QueryRequest;
      options?: QueryExecutionOptions;
    }) => {
      const executionId = startExecution(query);
      return queryService.execute(query, options).then((result) => ({
        executionId,
        result,
      }));
    },
    onSuccess: ({ executionId, result }) => {
      completeExecution(executionId, result);
    },
    onError: (error: Error, { query }) => {
      // 需要从 store 获取最近的执行 ID
      const { executions } = useQueryStore.getState();
      const latestExecution = executions.find(
        (e) => e.query === query && e.status === 'running'
      );
      if (latestExecution) {
        failExecution(latestExecution.id, error.message);
      }
      showErrorNotification('查询执行失败', error.message);
    },
  });
}

/**
 * 执行 SQL 查询
 */
export function useExecuteSQL() {
  const { startExecution, completeExecution, failExecution } = useQueryStore();

  return useMutation({
    mutationFn: ({
      datasetId,
      sql,
      options,
    }: {
      datasetId: string;
      sql: string;
      options?: QueryExecutionOptions;
    }) => {
      // 记录 SQL 执行开始
      const executionId = startExecution({ datasetId, sql } as unknown as QueryRequest);
      return queryService.executeSQL(datasetId, sql, options).then((result) => ({
        executionId,
        result,
      }));
    },
    onSuccess: ({ executionId, result }) => {
      completeExecution(executionId, result);
    },
    onError: (error: Error) => {
      showErrorNotification('SQL 执行失败', error.message);
    },
  });
}

/**
 * 解释查询计划
 */
export function useExplainQuery() {
  return useMutation({
    mutationFn: (query: QueryRequest) => queryService.explain(query),
  });
}

/**
 * 验证查询
 */
export function useValidateQuery() {
  return useMutation({
    mutationFn: (query: QueryRequest) => queryService.validate(query),
  });
}

/**
 * 取消查询
 */
export function useCancelQuery() {
  const { cancelExecution } = useQueryStore();

  return useMutation({
    mutationFn: (queryId: string) => queryService.cancel(queryId),
    onSuccess: (_, queryId) => {
      cancelExecution(queryId);
      showSuccessNotification('查询已取消');
    },
    onError: (error: Error) => {
      showErrorNotification('取消失败', error.message);
    },
  });
}

/**
 * 获取查询状态
 */
export function useQueryStatus(queryId: string, enabled = true) {
  return useQuery({
    queryKey: [...queryKeys.all, 'status', queryId],
    queryFn: () => queryService.getStatus(queryId),
    enabled: enabled && !!queryId,
    refetchInterval: (query) => {
      const data = query.state.data;
      if (data?.status === 'completed' || data?.status === 'failed') {
        return false;
      }
      return 1000; // 每秒轮询
    },
  });
}

// ============ 异步查询 ============

/**
 * 提交异步查询
 */
export function useSubmitAsyncQuery() {
  return useMutation({
    mutationFn: ({
      query,
      options,
    }: {
      query: QueryRequest;
      options?: QueryExecutionOptions;
    }) => queryService.submitAsync(query, options),
    onSuccess: () => {
      showSuccessNotification('异步查询已提交');
    },
    onError: (error: Error) => {
      showErrorNotification('提交失败', error.message);
    },
  });
}

/**
 * 获取异步查询结果
 */
export function useAsyncQueryResult(queryId: string, enabled = true) {
  return useQuery({
    queryKey: [...queryKeys.all, 'async', queryId, 'result'],
    queryFn: () => queryService.getAsyncResult(queryId),
    enabled: enabled && !!queryId,
    retry: false,
  });
}

// ============ 查询历史 ============

/**
 * 获取查询历史
 */
export function useQueryHistory(params?: {
  page?: number;
  pageSize?: number;
  datasetId?: string;
  status?: 'success' | 'failed' | 'cancelled';
}) {
  return useQuery({
    queryKey: [...queryKeys.history(), params],
    queryFn: () => queryService.getHistory(params),
  });
}

/**
 * 重新执行历史查询
 */
export function useRerunHistoryQuery() {
  const { startExecution, completeExecution, failExecution } = useQueryStore();

  return useMutation({
    mutationFn: (historyId: string) => queryService.rerunHistory(historyId),
    onSuccess: (result) => {
      showSuccessNotification('查询重新执行成功');
    },
    onError: (error: Error) => {
      showErrorNotification('执行失败', error.message);
    },
  });
}

/**
 * 清除查询历史
 */
export function useClearQueryHistory() {
  const { clearHistory } = useQueryStore();

  return useMutation({
    mutationFn: (params?: { beforeDate?: string; status?: 'success' | 'failed' | 'cancelled' }) =>
      queryService.clearHistory(params),
    onSuccess: () => {
      clearHistory();
      showSuccessNotification('历史记录已清除');
    },
    onError: (error: Error) => {
      showErrorNotification('清除失败', error.message);
    },
  });
}

// ============ 保存的查询 ============

/**
 * 获取保存的查询列表
 */
export function useSavedQueries(params?: {
  page?: number;
  pageSize?: number;
  search?: string;
  tags?: string[];
}) {
  return useQuery({
    queryKey: [...queryKeys.saved(), params],
    queryFn: () => queryService.getSavedQueries(params),
  });
}

/**
 * 获取保存的查询详情
 */
export function useSavedQuery(id: string, enabled = true) {
  return useQuery({
    queryKey: queryKeys.savedDetail(id),
    queryFn: () => queryService.getSavedQueryById(id),
    enabled: enabled && !!id,
  });
}

/**
 * 保存查询
 */
export function useSaveQuery() {
  return useMutation({
    mutationFn: (data: {
      name: string;
      description?: string;
      query: QueryRequest;
      isPublic?: boolean;
      tags?: string[];
    }) => queryService.saveQuery(data),
    onSuccess: () => {
      showSuccessNotification('查询已保存');
    },
    onError: (error: Error) => {
      showErrorNotification('保存失败', error.message);
    },
  });
}

/**
 * 更新保存的查询
 */
export function useUpdateSavedQuery() {
  return useMutation({
    mutationFn: ({
      id,
      data,
    }: {
      id: string;
      data: Partial<{
        name: string;
        description: string;
        query: QueryRequest;
        isPublic: boolean;
        tags: string[];
      }>;
    }) => queryService.updateSavedQuery(id, data),
    onSuccess: () => {
      showSuccessNotification('查询已更新');
    },
    onError: (error: Error) => {
      showErrorNotification('更新失败', error.message);
    },
  });
}

/**
 * 删除保存的查询
 */
export function useDeleteSavedQuery() {
  return useMutation({
    mutationFn: (id: string) => queryService.deleteSavedQuery(id),
    onSuccess: () => {
      showSuccessNotification('查询已删除');
    },
    onError: (error: Error) => {
      showErrorNotification('删除失败', error.message);
    },
  });
}

/**
 * 执行保存的查询
 */
export function useExecuteSavedQuery() {
  const { setCurrentResult, setCurrentStatus, setCurrentError } = useQueryStore();

  return useMutation({
    mutationFn: ({
      id,
      params,
    }: {
      id: string;
      params?: Record<string, unknown>;
    }) => queryService.executeSavedQuery(id, params),
    onMutate: () => {
      setCurrentStatus('running');
    },
    onSuccess: (result) => {
      setCurrentResult(result);
      setCurrentStatus('success');
    },
    onError: (error: Error) => {
      setCurrentError(error.message);
      setCurrentStatus('error');
      showErrorNotification('执行失败', error.message);
    },
  });
}

// ============ 查询建议 ============

/**
 * 获取字段自动补全
 */
export function useQueryAutocomplete(
  datasetId: string,
  partial: string,
  context?: 'field' | 'function' | 'operator'
) {
  return useQuery({
    queryKey: queryKeys.autocomplete(datasetId, partial),
    queryFn: () => queryService.getAutocomplete(datasetId, partial, context),
    enabled: !!datasetId && partial.length >= 1,
    staleTime: 30 * 1000, // 30 秒
  });
}

/**
 * 获取查询建议
 */
export function useQuerySuggestions(datasetId: string) {
  return useQuery({
    queryKey: queryKeys.suggestions(datasetId),
    queryFn: () => queryService.getSuggestions(datasetId),
    enabled: !!datasetId,
    staleTime: 5 * 60 * 1000, // 5 分钟
  });
}
