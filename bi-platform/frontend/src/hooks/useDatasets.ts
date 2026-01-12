/**
 * 数据集查询 Hooks
 */

import { useQuery } from '@tanstack/react-query';
import { datasetService, type DatasetListParams } from '@/services';

// Query Keys
export const datasetKeys = {
  all: ['datasets'] as const,
  lists: () => [...datasetKeys.all, 'list'] as const,
  list: (params?: DatasetListParams) => [...datasetKeys.lists(), params] as const,
  details: () => [...datasetKeys.all, 'detail'] as const,
  detail: (id: string) => [...datasetKeys.details(), id] as const,
  fields: (id: string) => [...datasetKeys.detail(id), 'fields'] as const,
  relationships: (id: string) => [...datasetKeys.detail(id), 'relationships'] as const,
  calculatedFields: (id: string) => [...datasetKeys.detail(id), 'calculatedFields'] as const,
  versions: (id: string) => [...datasetKeys.detail(id), 'versions'] as const,
  preview: (id: string, fields?: string[], limit?: number) =>
    [...datasetKeys.detail(id), 'preview', { fields, limit }] as const,
  fieldStatistics: (id: string, fieldId: string) =>
    [...datasetKeys.fields(id), fieldId, 'statistics'] as const,
};

/**
 * 获取数据集列表
 */
export function useDatasets(params?: DatasetListParams) {
  return useQuery({
    queryKey: datasetKeys.list(params),
    queryFn: () => datasetService.list(params),
  });
}

/**
 * 获取数据集详情
 */
export function useDataset(id: string, enabled = true) {
  return useQuery({
    queryKey: datasetKeys.detail(id),
    queryFn: () => datasetService.getById(id),
    enabled: enabled && !!id,
  });
}

/**
 * 获取字段列表
 */
export function useDatasetFields(id: string, enabled = true) {
  return useQuery({
    queryKey: datasetKeys.fields(id),
    queryFn: () => datasetService.getFields(id),
    enabled: enabled && !!id,
  });
}

/**
 * 获取关系列表
 */
export function useDatasetRelationships(id: string, enabled = true) {
  return useQuery({
    queryKey: datasetKeys.relationships(id),
    queryFn: () => datasetService.getRelationships(id),
    enabled: enabled && !!id,
  });
}

/**
 * 获取计算字段列表
 */
export function useDatasetCalculatedFields(id: string, enabled = true) {
  return useQuery({
    queryKey: datasetKeys.calculatedFields(id),
    queryFn: () => datasetService.getCalculatedFields(id),
    enabled: enabled && !!id,
  });
}

/**
 * 获取版本列表
 */
export function useDatasetVersions(id: string, enabled = true) {
  return useQuery({
    queryKey: datasetKeys.versions(id),
    queryFn: () => datasetService.getVersions(id),
    enabled: enabled && !!id,
  });
}

/**
 * 预览数据
 */
export function useDatasetPreview(
  id: string,
  fields?: string[],
  limit = 100,
  enabled = true
) {
  return useQuery({
    queryKey: datasetKeys.preview(id, fields, limit),
    queryFn: () =>
      datasetService.preview({
        datasetId: id,
        fields,
        limit,
      }),
    enabled: enabled && !!id,
    staleTime: 60 * 1000, // 1 分钟
  });
}

/**
 * 获取字段统计信息
 */
export function useFieldStatistics(id: string, fieldId: string, enabled = true) {
  return useQuery({
    queryKey: datasetKeys.fieldStatistics(id, fieldId),
    queryFn: () => datasetService.getFieldStatistics(id, fieldId),
    enabled: enabled && !!id && !!fieldId,
    staleTime: 5 * 60 * 1000, // 5 分钟
  });
}
