/**
 * 流作业服务 API
 * 对接后端: /api/v1/stream-jobs/*
 */

import { apiClient } from './api';
import type { PageResponse } from '@/types';
import type {
  StreamJob,
  StreamJobListParams,
  CreateStreamJobRequest,
  UpdateStreamJobRequest,
  StreamJobOperationResult,
  TestSourceConnectionRequest,
  TestSourceConnectionResult,
  TestSinkConnectionRequest,
  TestSinkConnectionResult,
  ValidateProcessorRequest,
  ValidateProcessorResult,
  StreamJobMetrics,
  StreamJobCheckpoint,
  StreamJobError,
} from '@/types/streaming';

const BASE_PATH = '/stream-jobs';

export const streamJobService = {
  // ============ 流作业 CRUD ============

  /**
   * 获取流作业列表
   * GET /api/v1/stream-jobs
   */
  list: (params?: StreamJobListParams): Promise<PageResponse<StreamJob>> =>
    apiClient.get<PageResponse<StreamJob>>(BASE_PATH, { params }),

  /**
   * 获取流作业详情
   * GET /api/v1/stream-jobs/:id
   */
  getById: (id: string): Promise<StreamJob> =>
    apiClient.get<StreamJob>(`${BASE_PATH}/${id}`),

  /**
   * 创建流作业
   * POST /api/v1/stream-jobs
   */
  create: (data: CreateStreamJobRequest): Promise<StreamJob> =>
    apiClient.post<StreamJob>(BASE_PATH, data),

  /**
   * 更新流作业
   * PUT /api/v1/stream-jobs/:id
   */
  update: (id: string, data: UpdateStreamJobRequest): Promise<StreamJob> =>
    apiClient.put<StreamJob>(`${BASE_PATH}/${id}`, data),

  /**
   * 删除流作业
   * DELETE /api/v1/stream-jobs/:id
   */
  delete: (id: string): Promise<{ message: string; id: string }> =>
    apiClient.delete(`${BASE_PATH}/${id}`),

  /**
   * 复制流作业
   * POST /api/v1/stream-jobs/:id/duplicate
   */
  duplicate: (id: string, name?: string): Promise<StreamJob> =>
    apiClient.post<StreamJob>(`${BASE_PATH}/${id}/duplicate`, { name }),

  // ============ 流作业操作 ============

  /**
   * 启动流作业
   * POST /api/v1/stream-jobs/:id/start
   */
  start: (id: string): Promise<StreamJobOperationResult> =>
    apiClient.post<StreamJobOperationResult>(`${BASE_PATH}/${id}/start`),

  /**
   * 停止流作业
   * POST /api/v1/stream-jobs/:id/stop
   */
  stop: (id: string): Promise<StreamJobOperationResult> =>
    apiClient.post<StreamJobOperationResult>(`${BASE_PATH}/${id}/stop`),

  /**
   * 暂停流作业
   * POST /api/v1/stream-jobs/:id/pause
   */
  pause: (id: string): Promise<StreamJobOperationResult> =>
    apiClient.post<StreamJobOperationResult>(`${BASE_PATH}/${id}/pause`),

  /**
   * 恢复流作业
   * POST /api/v1/stream-jobs/:id/resume
   */
  resume: (id: string): Promise<StreamJobOperationResult> =>
    apiClient.post<StreamJobOperationResult>(`${BASE_PATH}/${id}/resume`),

  /**
   * 重启流作业
   * POST /api/v1/stream-jobs/:id/restart
   */
  restart: (id: string): Promise<StreamJobOperationResult> =>
    apiClient.post<StreamJobOperationResult>(`${BASE_PATH}/${id}/restart`),

  // ============ 监控与指标 ============

  /**
   * 获取流作业指标
   * GET /api/v1/stream-jobs/:id/metrics
   */
  getMetrics: (id: string): Promise<StreamJobMetrics> =>
    apiClient.get<StreamJobMetrics>(`${BASE_PATH}/${id}/metrics`),

  /**
   * 获取流作业指标历史
   * GET /api/v1/stream-jobs/:id/metrics/history
   */
  getMetricsHistory: (
    id: string,
    params?: {
      start?: string;
      end?: string;
      interval?: 'minute' | 'hour' | 'day';
    }
  ): Promise<Array<StreamJobMetrics & { timestamp: string }>> =>
    apiClient.get(`${BASE_PATH}/${id}/metrics/history`, { params }),

  /**
   * 获取流作业错误日志
   * GET /api/v1/stream-jobs/:id/errors
   */
  getErrors: (
    id: string,
    params?: {
      page?: number;
      pageSize?: number;
      start?: string;
      end?: string;
    }
  ): Promise<PageResponse<StreamJobError>> =>
    apiClient.get(`${BASE_PATH}/${id}/errors`, { params }),

  // ============ 检查点管理 ============

  /**
   * 获取检查点列表
   * GET /api/v1/stream-jobs/:id/checkpoints
   */
  getCheckpoints: (
    id: string,
    params?: { limit?: number }
  ): Promise<StreamJobCheckpoint[]> =>
    apiClient.get(`${BASE_PATH}/${id}/checkpoints`, { params }),

  /**
   * 触发检查点
   * POST /api/v1/stream-jobs/:id/checkpoints
   */
  triggerCheckpoint: (id: string): Promise<StreamJobCheckpoint> =>
    apiClient.post<StreamJobCheckpoint>(`${BASE_PATH}/${id}/checkpoints`),

  /**
   * 从检查点恢复
   * POST /api/v1/stream-jobs/:id/restore
   */
  restoreFromCheckpoint: (
    id: string,
    checkpointId: string
  ): Promise<StreamJobOperationResult> =>
    apiClient.post<StreamJobOperationResult>(`${BASE_PATH}/${id}/restore`, {
      checkpointId,
    }),

  // ============ 测试与验证 ============

  /**
   * 测试源连接
   * POST /api/v1/stream-jobs/test-source
   */
  testSourceConnection: (
    data: TestSourceConnectionRequest
  ): Promise<TestSourceConnectionResult> =>
    apiClient.post<TestSourceConnectionResult>(`${BASE_PATH}/test-source`, data),

  /**
   * 测试目标连接
   * POST /api/v1/stream-jobs/test-sink
   */
  testSinkConnection: (
    data: TestSinkConnectionRequest
  ): Promise<TestSinkConnectionResult> =>
    apiClient.post<TestSinkConnectionResult>(`${BASE_PATH}/test-sink`, data),

  /**
   * 验证处理器配置
   * POST /api/v1/stream-jobs/validate-processor
   */
  validateProcessor: (
    data: ValidateProcessorRequest
  ): Promise<ValidateProcessorResult> =>
    apiClient.post<ValidateProcessorResult>(
      `${BASE_PATH}/validate-processor`,
      data
    ),

  /**
   * 预览数据处理结果
   * POST /api/v1/stream-jobs/:id/preview
   */
  previewProcessing: (
    id: string,
    sampleData: unknown[]
  ): Promise<{
    input: unknown[];
    output: unknown[];
    errors?: string[];
  }> =>
    apiClient.post(`${BASE_PATH}/${id}/preview`, { sampleData }),

  /**
   * 从源获取样例数据
   * POST /api/v1/stream-jobs/sample-source
   */
  getSampleFromSource: (
    source: TestSourceConnectionRequest['source'],
    limit?: number
  ): Promise<{
    success: boolean;
    data: unknown[];
    schema?: Record<string, string>;
  }> =>
    apiClient.post(`${BASE_PATH}/sample-source`, { source, limit: limit ?? 10 }),

  // ============ 批量操作 ============

  /**
   * 批量启动流作业
   * POST /api/v1/stream-jobs/batch/start
   */
  batchStart: (ids: string[]): Promise<{
    succeeded: string[];
    failed: Array<{ id: string; error: string }>;
  }> => apiClient.post(`${BASE_PATH}/batch/start`, { ids }),

  /**
   * 批量停止流作业
   * POST /api/v1/stream-jobs/batch/stop
   */
  batchStop: (ids: string[]): Promise<{
    succeeded: string[];
    failed: Array<{ id: string; error: string }>;
  }> => apiClient.post(`${BASE_PATH}/batch/stop`, { ids }),

  /**
   * 批量删除流作业
   * POST /api/v1/stream-jobs/batch/delete
   */
  batchDelete: (ids: string[]): Promise<{
    succeeded: string[];
    failed: Array<{ id: string; error: string }>;
  }> => apiClient.post(`${BASE_PATH}/batch/delete`, { ids }),

  // ============ 标签管理 ============

  /**
   * 获取所有标签
   * GET /api/v1/stream-jobs/tags
   */
  getAllTags: (): Promise<string[]> =>
    apiClient.get<string[]>(`${BASE_PATH}/tags`),

  /**
   * 更新作业标签
   * PUT /api/v1/stream-jobs/:id/tags
   */
  updateTags: (id: string, tags: string[]): Promise<StreamJob> =>
    apiClient.put<StreamJob>(`${BASE_PATH}/${id}/tags`, { tags }),

  // ============ 导入导出 ============

  /**
   * 导出流作业配置
   * GET /api/v1/stream-jobs/:id/export
   */
  exportJob: (id: string): Promise<Blob> =>
    apiClient.get(`${BASE_PATH}/${id}/export`, {
      responseType: 'blob',
    }),

  /**
   * 导入流作业配置
   * POST /api/v1/stream-jobs/import
   */
  importJob: (file: File): Promise<StreamJob> => {
    const formData = new FormData();
    formData.append('file', file);
    return apiClient.post<StreamJob>(`${BASE_PATH}/import`, formData, {
      headers: { 'Content-Type': 'multipart/form-data' },
    });
  },
};
