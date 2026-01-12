/**
 * ETL 服务
 * 处理 ETL 流程的 CRUD 和执行操作
 */

import { apiClient } from './api';
import type {
  ETLPipeline,
  ETLNode,
  ETLEdge,
  PipelineExecution,
  PipelineSchedule,
  ApiResponse,
  PageResponse,
} from '@/types';

// ============================================================================
// 类型定义
// ============================================================================

export interface CreatePipelineRequest {
  name: string;
  description?: string;
  nodes?: ETLNode[];
  edges?: ETLEdge[];
  tags?: string[];
}

export interface UpdatePipelineRequest {
  name?: string;
  description?: string;
  nodes?: ETLNode[];
  edges?: ETLEdge[];
  tags?: string[];
  status?: 'draft' | 'published' | 'archived';
}

export interface ListPipelinesParams {
  page?: number;
  pageSize?: number;
  search?: string;
  status?: 'draft' | 'published' | 'archived';
  tags?: string[];
  sortBy?: 'name' | 'createdAt' | 'updatedAt';
  sortOrder?: 'asc' | 'desc';
}

export interface ExecutePipelineRequest {
  variables?: Record<string, unknown>;
  dryRun?: boolean;
}

export interface ValidatePipelineResult {
  valid: boolean;
  errors: {
    nodeId?: string;
    field?: string;
    message: string;
    severity: 'error' | 'warning';
  }[];
  warnings: string[];
}

export interface PipelinePreviewResult {
  nodeId: string;
  nodeName: string;
  sampleData: Record<string, unknown>[];
  columns: { name: string; type: string }[];
  rowCount: number;
}

// ============================================================================
// API 方法
// ============================================================================

/**
 * 获取 ETL 流程列表
 */
export async function listPipelines(
  params?: ListPipelinesParams
): Promise<PageResponse<ETLPipeline>> {
  // apiClient.get 已经解包了 response.data，返回的是 PageResponse
  return apiClient.get<PageResponse<ETLPipeline>>('/etl/pipelines', { params });
}

/**
 * 获取单个 ETL 流程
 */
export async function getPipeline(id: string): Promise<ETLPipeline> {
  const response = await apiClient.get<ApiResponse<ETLPipeline>>(`/etl/pipelines/${id}`);
  return response.data;
}

/**
 * 创建 ETL 流程
 */
export async function createPipeline(
  data: CreatePipelineRequest
): Promise<ETLPipeline> {
  const response = await apiClient.post<ApiResponse<ETLPipeline>>('/etl/pipelines', data);
  return response.data;
}

/**
 * 更新 ETL 流程
 */
export async function updatePipeline(
  id: string,
  data: UpdatePipelineRequest
): Promise<ETLPipeline> {
  const response = await apiClient.put<ApiResponse<ETLPipeline>>(`/etl/pipelines/${id}`, data);
  return response.data;
}

/**
 * 删除 ETL 流程
 */
export async function deletePipeline(id: string): Promise<void> {
  await apiClient.delete(`/etl/pipelines/${id}`);
}

/**
 * 复制 ETL 流程
 */
export async function duplicatePipeline(
  id: string,
  newName?: string
): Promise<ETLPipeline> {
  const response = await apiClient.post<ApiResponse<ETLPipeline>>(
    `/etl/pipelines/${id}/duplicate`,
    { name: newName }
  );
  return response.data;
}

/**
 * 验证 ETL 流程
 */
export async function validatePipeline(
  id: string
): Promise<ValidatePipelineResult> {
  const response = await apiClient.post<ApiResponse<ValidatePipelineResult>>(
    `/etl/pipelines/${id}/validate`
  );
  return response.data;
}

/**
 * 验证流程配置（不保存）
 */
export async function validatePipelineConfig(
  nodes: ETLNode[],
  edges: ETLEdge[]
): Promise<ValidatePipelineResult> {
  const response = await apiClient.post<ApiResponse<ValidatePipelineResult>>(
    '/etl/pipelines/validate',
    { nodes, edges }
  );
  return response.data;
}

/**
 * 执行 ETL 流程
 */
export async function executePipeline(
  id: string,
  options?: ExecutePipelineRequest
): Promise<PipelineExecution> {
  const response = await apiClient.post<ApiResponse<PipelineExecution>>(
    `/etl/pipelines/${id}/execute`,
    options
  );
  return response.data;
}

/**
 * 停止 ETL 流程执行
 */
export async function stopPipelineExecution(
  pipelineId: string,
  executionId: string
): Promise<void> {
  await apiClient.post(`/etl/pipelines/${pipelineId}/executions/${executionId}/stop`);
}

/**
 * 获取流程执行历史
 */
export async function getPipelineExecutions(
  pipelineId: string,
  params?: { page?: number; pageSize?: number }
): Promise<PageResponse<PipelineExecution>> {
  return apiClient.get<PageResponse<PipelineExecution>>(
    `/etl/pipelines/${pipelineId}/executions`,
    { params }
  );
}

/**
 * 获取单次执行详情
 */
export async function getExecutionDetail(
  pipelineId: string,
  executionId: string
): Promise<PipelineExecution> {
  const response = await apiClient.get<ApiResponse<PipelineExecution>>(
    `/etl/pipelines/${pipelineId}/executions/${executionId}`
  );
  return response.data;
}

/**
 * 获取节点数据预览
 */
export async function previewNodeData(
  pipelineId: string,
  nodeId: string,
  limit?: number
): Promise<PipelinePreviewResult> {
  const response = await apiClient.post<ApiResponse<PipelinePreviewResult>>(
    `/etl/pipelines/${pipelineId}/nodes/${nodeId}/preview`,
    { limit: limit || 100 }
  );
  return response.data;
}

/**
 * 推断节点输出模式
 */
export async function inferNodeSchema(
  pipelineId: string,
  nodeId: string
): Promise<{ name: string; type: string; nullable: boolean }[]> {
  const response = await apiClient.post<ApiResponse<{ name: string; type: string; nullable: boolean }[]>>(
    `/etl/pipelines/${pipelineId}/nodes/${nodeId}/infer-schema`
  );
  return response.data;
}

/**
 * 更新流程调度配置
 */
export async function updatePipelineSchedule(
  id: string,
  schedule: PipelineSchedule
): Promise<ETLPipeline> {
  const response = await apiClient.put<ApiResponse<ETLPipeline>>(
    `/etl/pipelines/${id}/schedule`,
    schedule
  );
  return response.data;
}

/**
 * 发布流程
 */
export async function publishPipeline(id: string): Promise<ETLPipeline> {
  const response = await apiClient.post<ApiResponse<ETLPipeline>>(
    `/etl/pipelines/${id}/publish`
  );
  return response.data;
}

/**
 * 归档流程
 */
export async function archivePipeline(id: string): Promise<ETLPipeline> {
  const response = await apiClient.post<ApiResponse<ETLPipeline>>(
    `/etl/pipelines/${id}/archive`
  );
  return response.data;
}

/**
 * 导出流程为 JSON
 */
export async function exportPipeline(id: string): Promise<ETLPipeline> {
  const response = await apiClient.get<ApiResponse<ETLPipeline>>(
    `/etl/pipelines/${id}/export`
  );
  return response.data;
}

/**
 * 导入流程
 */
export async function importPipeline(
  data: ETLPipeline
): Promise<ETLPipeline> {
  const response = await apiClient.post<ApiResponse<ETLPipeline>>(
    '/etl/pipelines/import',
    data
  );
  return response.data;
}

// ============================================================================
// 导出服务对象
// ============================================================================

export const etlService = {
  // 流程 CRUD
  list: listPipelines,
  get: getPipeline,
  create: createPipeline,
  update: updatePipeline,
  delete: deletePipeline,
  duplicate: duplicatePipeline,

  // 验证
  validate: validatePipeline,
  validateConfig: validatePipelineConfig,

  // 执行
  execute: executePipeline,
  stop: stopPipelineExecution,
  getExecutions: getPipelineExecutions,
  getExecutionDetail: getExecutionDetail,

  // 节点操作
  previewNode: previewNodeData,
  inferSchema: inferNodeSchema,

  // 生命周期
  publish: publishPipeline,
  archive: archivePipeline,
  updateSchedule: updatePipelineSchedule,

  // 导入导出
  export: exportPipeline,
  import: importPipeline,
};

export default etlService;
