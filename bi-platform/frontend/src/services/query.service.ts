/**
 * 查询服务 API
 * 对接后端: /api/v1/query/*
 */

import { apiClient } from './api';
import type {
  QueryRequest,
  QueryResult,
  QueryExplainResult,
} from '@/types';

const BASE_PATH = '/query';

// 查询执行选项
export interface QueryExecutionOptions {
  timeout?: number;
  maxRows?: number;
  useCache?: boolean;
  cacheTimeout?: number;
}

// 查询历史记录
export interface QueryHistory {
  id: string;
  query: QueryRequest;
  executedAt: string;
  executionTime: number;
  rowCount: number;
  status: 'success' | 'failed' | 'cancelled';
  error?: string;
}

// 保存的查询
export interface SavedQuery {
  id: string;
  name: string;
  description?: string;
  query: QueryRequest;
  createdAt: string;
  updatedAt: string;
  createdBy: string;
  isPublic: boolean;
  tags?: string[];
}

export const queryService = {
  /**
   * 执行查询
   * POST /api/v1/query/execute
   */
  execute: (query: QueryRequest, options?: QueryExecutionOptions): Promise<QueryResult> =>
    apiClient.post<QueryResult>(`${BASE_PATH}/execute`, {
      query,
      ...options,
    }),

  /**
   * 执行 SQL 查询
   * POST /api/v1/query/sql
   */
  executeSQL: (
    datasetId: string,
    sql: string,
    options?: QueryExecutionOptions
  ): Promise<QueryResult> =>
    apiClient.post<QueryResult>(`${BASE_PATH}/sql`, {
      datasetId,
      sql,
      ...options,
    }),

  /**
   * 解释查询计划
   * POST /api/v1/query/explain
   */
  explain: (query: QueryRequest): Promise<QueryExplainResult> =>
    apiClient.post<QueryExplainResult>(`${BASE_PATH}/explain`, query),

  /**
   * 验证查询
   * POST /api/v1/query/validate
   */
  validate: (query: QueryRequest): Promise<{
    valid: boolean;
    errors: string[];
    warnings: string[];
  }> =>
    apiClient.post(`${BASE_PATH}/validate`, query),

  /**
   * 取消查询
   * POST /api/v1/query/cancel/:queryId
   */
  cancel: (queryId: string): Promise<void> =>
    apiClient.post(`${BASE_PATH}/cancel/${queryId}`),

  /**
   * 获取查询状态
   * GET /api/v1/query/status/:queryId
   */
  getStatus: (queryId: string): Promise<{
    queryId: string;
    status: 'pending' | 'running' | 'completed' | 'failed' | 'cancelled';
    progress?: number;
    message?: string;
    startedAt?: string;
    completedAt?: string;
  }> =>
    apiClient.get(`${BASE_PATH}/status/${queryId}`),

  // ============ 异步查询 ============

  /**
   * 提交异步查询
   * POST /api/v1/query/async
   */
  submitAsync: (query: QueryRequest, options?: QueryExecutionOptions): Promise<{
    queryId: string;
    status: 'pending';
    estimatedTime?: number;
  }> =>
    apiClient.post(`${BASE_PATH}/async`, {
      query,
      ...options,
    }),

  /**
   * 获取异步查询结果
   * GET /api/v1/query/async/:queryId/result
   */
  getAsyncResult: (queryId: string): Promise<QueryResult> =>
    apiClient.get<QueryResult>(`${BASE_PATH}/async/${queryId}/result`),

  /**
   * 流式获取查询结果
   * 返回 EventSource URL
   */
  getStreamUrl: (queryId: string): string =>
    `${apiClient.defaults.baseURL}${BASE_PATH}/stream/${queryId}`,

  // ============ 查询历史 ============

  /**
   * 获取查询历史
   * GET /api/v1/query/history
   */
  getHistory: (params?: {
    page?: number;
    pageSize?: number;
    datasetId?: string;
    status?: 'success' | 'failed' | 'cancelled';
    startDate?: string;
    endDate?: string;
  }): Promise<{
    items: QueryHistory[];
    total: number;
    page: number;
    pageSize: number;
  }> =>
    apiClient.get(`${BASE_PATH}/history`, { params }),

  /**
   * 获取查询历史详情
   * GET /api/v1/query/history/:id
   */
  getHistoryById: (id: string): Promise<QueryHistory & { result?: QueryResult }> =>
    apiClient.get(`${BASE_PATH}/history/${id}`),

  /**
   * 重新执行历史查询
   * POST /api/v1/query/history/:id/rerun
   */
  rerunHistory: (id: string): Promise<QueryResult> =>
    apiClient.post<QueryResult>(`${BASE_PATH}/history/${id}/rerun`),

  /**
   * 清除查询历史
   * DELETE /api/v1/query/history
   */
  clearHistory: (params?: {
    beforeDate?: string;
    status?: 'success' | 'failed' | 'cancelled';
  }): Promise<{ deletedCount: number }> =>
    apiClient.delete(`${BASE_PATH}/history`, { params }),

  // ============ 保存的查询 ============

  /**
   * 获取保存的查询列表
   * GET /api/v1/query/saved
   */
  getSavedQueries: (params?: {
    page?: number;
    pageSize?: number;
    search?: string;
    tags?: string[];
    isPublic?: boolean;
  }): Promise<{
    items: SavedQuery[];
    total: number;
    page: number;
    pageSize: number;
  }> =>
    apiClient.get(`${BASE_PATH}/saved`, { params }),

  /**
   * 获取保存的查询详情
   * GET /api/v1/query/saved/:id
   */
  getSavedQueryById: (id: string): Promise<SavedQuery> =>
    apiClient.get<SavedQuery>(`${BASE_PATH}/saved/${id}`),

  /**
   * 保存查询
   * POST /api/v1/query/saved
   */
  saveQuery: (data: {
    name: string;
    description?: string;
    query: QueryRequest;
    isPublic?: boolean;
    tags?: string[];
  }): Promise<SavedQuery> =>
    apiClient.post<SavedQuery>(`${BASE_PATH}/saved`, data),

  /**
   * 更新保存的查询
   * PUT /api/v1/query/saved/:id
   */
  updateSavedQuery: (id: string, data: Partial<{
    name: string;
    description: string;
    query: QueryRequest;
    isPublic: boolean;
    tags: string[];
  }>): Promise<SavedQuery> =>
    apiClient.put<SavedQuery>(`${BASE_PATH}/saved/${id}`, data),

  /**
   * 删除保存的查询
   * DELETE /api/v1/query/saved/:id
   */
  deleteSavedQuery: (id: string): Promise<void> =>
    apiClient.delete(`${BASE_PATH}/saved/${id}`),

  /**
   * 执行保存的查询
   * POST /api/v1/query/saved/:id/execute
   */
  executeSavedQuery: (
    id: string,
    paramOverrides?: Record<string, unknown>
  ): Promise<QueryResult> =>
    apiClient.post<QueryResult>(`${BASE_PATH}/saved/${id}/execute`, {
      params: paramOverrides,
    }),

  // ============ 查询建议 ============

  /**
   * 获取字段自动补全
   * POST /api/v1/query/autocomplete
   */
  getAutocomplete: (
    datasetId: string,
    partial: string,
    context?: 'field' | 'function' | 'operator'
  ): Promise<Array<{
    label: string;
    value: string;
    type: 'field' | 'function' | 'operator' | 'keyword';
    description?: string;
  }>> =>
    apiClient.post(`${BASE_PATH}/autocomplete`, {
      datasetId,
      partial,
      context,
    }),

  /**
   * 获取查询建议
   * POST /api/v1/query/suggestions
   */
  getSuggestions: (datasetId: string): Promise<Array<{
    name: string;
    description: string;
    query: Partial<QueryRequest>;
    category: string;
  }>> =>
    apiClient.post(`${BASE_PATH}/suggestions`, { datasetId }),
};
