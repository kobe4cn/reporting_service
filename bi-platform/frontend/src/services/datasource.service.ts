/**
 * 数据源服务 API
 * 对接后端: /api/v1/datasources/*
 */

import { apiClient } from './api';
import type {
  PageRequest,
  PageResponse,
  DataSource,
  DataSourceType,
  ConnectionStatus,
  CreateDataSourceRequest,
  UpdateDataSourceRequest,
  TestConnectionRequest,
  TestConnectionResult,
  SyncMetadataResult,
  DataSourceSchema,
} from '@/types';

const BASE_PATH = '/datasources';

// 数据源列表查询参数
export interface DataSourceListParams extends PageRequest {
  sourceType?: DataSourceType;
  status?: ConnectionStatus;
  search?: string;
}

export const dataSourceService = {
  /**
   * 获取数据源列表
   * GET /api/v1/datasources
   */
  list: (params?: DataSourceListParams): Promise<PageResponse<DataSource>> =>
    apiClient.get<PageResponse<DataSource>>(BASE_PATH, { params }),

  /**
   * 获取数据源详情
   * GET /api/v1/datasources/:id
   */
  getById: (id: string): Promise<DataSource> =>
    apiClient.get<DataSource>(`${BASE_PATH}/${id}`),

  /**
   * 创建数据源
   * POST /api/v1/datasources
   */
  create: (data: CreateDataSourceRequest): Promise<DataSource> =>
    apiClient.post<DataSource>(BASE_PATH, data),

  /**
   * 更新数据源
   * PUT /api/v1/datasources/:id
   */
  update: (id: string, data: UpdateDataSourceRequest): Promise<DataSource> =>
    apiClient.put<DataSource>(`${BASE_PATH}/${id}`, data),

  /**
   * 删除数据源
   * DELETE /api/v1/datasources/:id
   */
  delete: (id: string): Promise<{ message: string; id: string }> =>
    apiClient.delete(`${BASE_PATH}/${id}`),

  /**
   * 测试数据源连接
   * POST /api/v1/datasources/:id/test
   */
  testConnection: (id: string): Promise<TestConnectionResult> =>
    apiClient.post<TestConnectionResult>(`${BASE_PATH}/${id}/test`),

  /**
   * 测试新数据源连接（不需要先创建）
   * POST /api/v1/datasources/test
   */
  testNewConnection: (data: TestConnectionRequest): Promise<TestConnectionResult> =>
    apiClient.post<TestConnectionResult>(`${BASE_PATH}/test`, data),

  /**
   * 同步元数据
   * POST /api/v1/datasources/:id/sync
   */
  syncMetadata: (id: string): Promise<SyncMetadataResult> =>
    apiClient.post<SyncMetadataResult>(`${BASE_PATH}/${id}/sync`),

  /**
   * 获取数据源 Schema
   * GET /api/v1/datasources/:id/schema
   */
  getSchema: (id: string): Promise<DataSourceSchema> =>
    apiClient.get<DataSourceSchema>(`${BASE_PATH}/${id}/schema`),

  /**
   * 预览数据
   * GET /api/v1/datasources/:id/preview
   */
  previewData: (id: string, table: string, limit: number = 100): Promise<{
    columns: string[];
    rows: unknown[][];
    rowCount: number;
  }> =>
    apiClient.get(`${BASE_PATH}/${id}/preview`, { params: { table, limit } }),

  /**
   * 获取表列表
   * GET /api/v1/datasources/:id/tables
   */
  getTables: (id: string): Promise<string[]> =>
    apiClient.get<string[]>(`${BASE_PATH}/${id}/tables`),

  /**
   * 获取表的列信息
   * GET /api/v1/datasources/:id/tables/:tableName/columns
   */
  getColumns: (id: string, tableName: string): Promise<{
    name: string;
    dataType: string;
    nullable: boolean;
  }[]> =>
    apiClient.get(`${BASE_PATH}/${id}/tables/${encodeURIComponent(tableName)}/columns`),

  /**
   * 执行健康检查
   * POST /api/v1/datasources/:id/health-check
   */
  healthCheck: (id: string): Promise<{
    healthy: boolean;
    latencyMs: number;
    message?: string;
  }> =>
    apiClient.post(`${BASE_PATH}/${id}/health-check`),
};
