/**
 * 数据集服务 API
 * 对接后端: /api/v1/datasets/*
 */

import { apiClient } from './api';
import type {
  PageRequest,
  PageResponse,
  Dataset,
  DatasetStatus,
  CreateDatasetRequest,
  UpdateDatasetRequest,
  AddFieldRequest,
  UpdateFieldRequest,
  AddRelationshipRequest,
  AddCalculatedFieldRequest,
  ValidateExpressionRequest,
  ValidateExpressionResult,
  DataPreviewRequest,
  DataPreviewResult,
  FieldStatistics,
  DatasetAnalysis,
  FieldConfig,
  RelationshipConfig,
  CalculatedField,
} from '@/types';

const BASE_PATH = '/datasets';

// 数据集列表查询参数
export interface DatasetListParams extends PageRequest {
  datasourceId?: string;
  status?: DatasetStatus;
  search?: string;
}

export const datasetService = {
  /**
   * 获取数据集列表
   * GET /api/v1/datasets
   */
  list: (params?: DatasetListParams): Promise<PageResponse<Dataset>> =>
    apiClient.get<PageResponse<Dataset>>(BASE_PATH, { params }),

  /**
   * 获取数据集详情
   * GET /api/v1/datasets/:id
   */
  getById: (id: string): Promise<Dataset> =>
    apiClient.get<Dataset>(`${BASE_PATH}/${id}`),

  /**
   * 创建数据集
   * POST /api/v1/datasets
   */
  create: (data: CreateDatasetRequest): Promise<Dataset> =>
    apiClient.post<Dataset>(BASE_PATH, data),

  /**
   * 更新数据集
   * PUT /api/v1/datasets/:id
   */
  update: (id: string, data: UpdateDatasetRequest): Promise<Dataset> =>
    apiClient.put<Dataset>(`${BASE_PATH}/${id}`, data),

  /**
   * 删除数据集
   * DELETE /api/v1/datasets/:id
   */
  delete: (id: string): Promise<{ message: string; id: string }> =>
    apiClient.delete(`${BASE_PATH}/${id}`),

  /**
   * 发布数据集
   * POST /api/v1/datasets/:id/publish
   */
  publish: (id: string, changeSummary?: string): Promise<Dataset> =>
    apiClient.post<Dataset>(`${BASE_PATH}/${id}/publish`, { changeSummary }),

  /**
   * 取消发布数据集
   * POST /api/v1/datasets/:id/unpublish
   */
  unpublish: (id: string): Promise<Dataset> =>
    apiClient.post<Dataset>(`${BASE_PATH}/${id}/unpublish`),

  /**
   * 发布前验证
   * POST /api/v1/datasets/:id/validate-publish
   */
  validatePublish: (id: string): Promise<{
    valid: boolean;
    errors: { field: string; message: string }[];
  }> =>
    apiClient.post(`${BASE_PATH}/${id}/validate-publish`),

  /**
   * 获取版本列表
   * GET /api/v1/datasets/:id/versions
   */
  getVersions: (id: string): Promise<{
    items: {
      id: string;
      datasetId: string;
      version: number;
      schemaSnapshot: Record<string, unknown>;
      changeSummary: string | null;
      createdBy: string | null;
      createdAt: string;
    }[];
    total: number;
  }> =>
    apiClient.get(`${BASE_PATH}/${id}/versions`),

  /**
   * 获取特定版本
   * GET /api/v1/datasets/:id/versions/:version
   */
  getVersion: (id: string, version: number): Promise<{
    id: string;
    datasetId: string;
    version: number;
    schemaSnapshot: Record<string, unknown>;
    changeSummary: string | null;
    createdBy: string | null;
    createdAt: string;
  }> =>
    apiClient.get(`${BASE_PATH}/${id}/versions/${version}`),

  /**
   * 恢复到指定版本
   * POST /api/v1/datasets/:id/versions/:version/restore
   */
  restoreVersion: (id: string, version: number): Promise<Dataset> =>
    apiClient.post<Dataset>(`${BASE_PATH}/${id}/versions/${version}/restore`),

  // ============ 字段管理 ============

  /**
   * 获取字段列表
   * GET /api/v1/datasets/:id/fields
   */
  getFields: (id: string): Promise<FieldConfig[]> =>
    apiClient.get<FieldConfig[]>(`${BASE_PATH}/${id}/fields`),

  /**
   * 添加字段
   * POST /api/v1/datasets/:id/fields
   */
  addField: (id: string, data: AddFieldRequest): Promise<FieldConfig> =>
    apiClient.post<FieldConfig>(`${BASE_PATH}/${id}/fields`, data),

  /**
   * 更新字段
   * PUT /api/v1/datasets/:id/fields/:fieldId
   */
  updateField: (id: string, fieldId: string, data: UpdateFieldRequest): Promise<FieldConfig> =>
    apiClient.put<FieldConfig>(`${BASE_PATH}/${id}/fields/${fieldId}`, data),

  /**
   * 删除字段
   * DELETE /api/v1/datasets/:id/fields/:fieldId
   */
  deleteField: (id: string, fieldId: string): Promise<void> =>
    apiClient.delete(`${BASE_PATH}/${id}/fields/${fieldId}`),

  // ============ 关系管理 ============

  /**
   * 获取关系列表
   * GET /api/v1/datasets/:id/relationships
   */
  getRelationships: (id: string): Promise<RelationshipConfig[]> =>
    apiClient.get<RelationshipConfig[]>(`${BASE_PATH}/${id}/relationships`),

  /**
   * 添加关系
   * POST /api/v1/datasets/:id/relationships
   */
  addRelationship: (id: string, data: AddRelationshipRequest): Promise<RelationshipConfig> =>
    apiClient.post<RelationshipConfig>(`${BASE_PATH}/${id}/relationships`, data),

  /**
   * 更新关系
   * PUT /api/v1/datasets/:id/relationships/:relId
   */
  updateRelationship: (
    id: string,
    relId: string,
    data: Partial<AddRelationshipRequest>
  ): Promise<RelationshipConfig> =>
    apiClient.put<RelationshipConfig>(`${BASE_PATH}/${id}/relationships/${relId}`, data),

  /**
   * 删除关系
   * DELETE /api/v1/datasets/:id/relationships/:relId
   */
  deleteRelationship: (id: string, relId: string): Promise<void> =>
    apiClient.delete(`${BASE_PATH}/${id}/relationships/${relId}`),

  // ============ 计算字段管理 ============

  /**
   * 获取计算字段列表
   * GET /api/v1/datasets/:id/calculated-fields
   */
  getCalculatedFields: (id: string): Promise<CalculatedField[]> =>
    apiClient.get<CalculatedField[]>(`${BASE_PATH}/${id}/calculated-fields`),

  /**
   * 添加计算字段
   * POST /api/v1/datasets/:id/calculated-fields
   */
  addCalculatedField: (id: string, data: AddCalculatedFieldRequest): Promise<CalculatedField> =>
    apiClient.post<CalculatedField>(`${BASE_PATH}/${id}/calculated-fields`, data),

  /**
   * 更新计算字段
   * PUT /api/v1/datasets/:id/calculated-fields/:fieldId
   */
  updateCalculatedField: (
    id: string,
    fieldId: string,
    data: Partial<AddCalculatedFieldRequest>
  ): Promise<CalculatedField> =>
    apiClient.put<CalculatedField>(`${BASE_PATH}/${id}/calculated-fields/${fieldId}`, data),

  /**
   * 删除计算字段
   * DELETE /api/v1/datasets/:id/calculated-fields/:fieldId
   */
  deleteCalculatedField: (id: string, fieldId: string): Promise<void> =>
    apiClient.delete(`${BASE_PATH}/${id}/calculated-fields/${fieldId}`),

  /**
   * 验证表达式
   * POST /api/v1/datasets/:id/calculated-fields/validate
   */
  validateExpression: (data: ValidateExpressionRequest): Promise<ValidateExpressionResult> =>
    apiClient.post<ValidateExpressionResult>(
      `${BASE_PATH}/${data.datasetId}/calculated-fields/validate`,
      { expression: data.expression }
    ),

  /**
   * 预览计算字段表达式结果
   * POST /api/v1/datasets/:id/calculated-fields/preview
   * @param datasetId 数据集 ID
   * @param expression 计算表达式
   * @param limit 返回行数限制
   * @param groupBy 分组字段列表（用于聚合查询）
   * @param orderBy 排序配置列表
   */
  previewCalculatedField: (
    datasetId: string,
    expression: string,
    limit?: number,
    groupBy?: string[],
    orderBy?: Array<{ field: string; direction: 'asc' | 'desc' }>
  ): Promise<{ columns: string[]; rows: unknown[][] }> =>
    apiClient.post<{ columns: string[]; rows: unknown[][] }>(
      `${BASE_PATH}/${datasetId}/calculated-fields/preview`,
      { expression, limit: limit ?? 10, groupBy: groupBy ?? [], orderBy: orderBy ?? [] }
    ),

  // ============ 数据预览与分析 ============

  /**
   * 预览数据
   * GET /api/v1/datasets/:id/preview
   */
  preview: (data: DataPreviewRequest): Promise<DataPreviewResult> =>
    apiClient.get<DataPreviewResult>(`${BASE_PATH}/${data.datasetId}/preview`, {
      params: {
        fields: data.fields?.join(','),
        limit: data.limit,
      },
    }),

  /**
   * 获取字段统计
   * GET /api/v1/datasets/:id/fields/:fieldId/statistics
   */
  getFieldStatistics: (id: string, fieldId: string): Promise<FieldStatistics> =>
    apiClient.get<FieldStatistics>(`${BASE_PATH}/${id}/fields/${fieldId}/statistics`),

  /**
   * 分析数据集
   * POST /api/v1/datasets/:id/analyze
   */
  analyze: (id: string): Promise<DatasetAnalysis> =>
    apiClient.post<DatasetAnalysis>(`${BASE_PATH}/${id}/analyze`),

  /**
   * 验证数据模型
   * POST /api/v1/datasets/:id/validate
   */
  validate: (id: string): Promise<{
    valid: boolean;
    errors: string[];
    warnings: string[];
  }> =>
    apiClient.post(`${BASE_PATH}/${id}/validate`),

  /**
   * 刷新数据集
   * POST /api/v1/datasets/:id/refresh
   */
  refresh: (id: string): Promise<{
    status: string;
    rowCount: number;
    durationMs: number;
  }> =>
    apiClient.post(`${BASE_PATH}/${id}/refresh`),
};
