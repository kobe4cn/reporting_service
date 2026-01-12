/**
 * 数据集变更 Hooks
 */

import { useMutation, useQueryClient } from '@tanstack/react-query';
import { datasetService } from '@/services';
import { datasetKeys } from './useDatasets';
import {
  useDatasetStore,
  showSuccessNotification,
  showErrorNotification,
} from '@/stores';
import type {
  CreateDatasetRequest,
  UpdateDatasetRequest,
  AddFieldRequest,
  UpdateFieldRequest,
  AddRelationshipRequest,
  AddCalculatedFieldRequest,
  ValidateExpressionRequest,
} from '@/types';

/**
 * 创建数据集
 */
export function useCreateDataset() {
  const queryClient = useQueryClient();
  const { addDataset } = useDatasetStore();

  return useMutation({
    mutationFn: (data: CreateDatasetRequest) => datasetService.create(data),
    onSuccess: (dataset) => {
      addDataset(dataset);
      queryClient.invalidateQueries({ queryKey: datasetKeys.lists() });
      showSuccessNotification('数据集已创建', dataset.name);
    },
    onError: (error: Error) => {
      showErrorNotification('创建失败', error.message);
    },
  });
}

/**
 * 更新数据集
 */
export function useUpdateDataset() {
  const queryClient = useQueryClient();
  const { updateDataset } = useDatasetStore();

  return useMutation({
    mutationFn: ({ id, data }: { id: string; data: UpdateDatasetRequest }) =>
      datasetService.update(id, data),
    onSuccess: (dataset) => {
      updateDataset(dataset.id, dataset);
      queryClient.setQueryData(datasetKeys.detail(dataset.id), dataset);
      queryClient.invalidateQueries({ queryKey: datasetKeys.lists() });
      showSuccessNotification('数据集已更新');
    },
    onError: (error: Error) => {
      showErrorNotification('更新失败', error.message);
    },
  });
}

/**
 * 删除数据集
 */
export function useDeleteDataset() {
  const queryClient = useQueryClient();
  const { removeDataset } = useDatasetStore();

  return useMutation({
    mutationFn: (id: string) => datasetService.delete(id),
    onSuccess: (_, id) => {
      removeDataset(id);
      queryClient.removeQueries({ queryKey: datasetKeys.detail(id) });
      queryClient.invalidateQueries({ queryKey: datasetKeys.lists() });
      showSuccessNotification('数据集已删除');
    },
    onError: (error: Error) => {
      showErrorNotification('删除失败', error.message);
    },
  });
}

/**
 * 发布数据集
 */
export function usePublishDataset() {
  const queryClient = useQueryClient();
  const { updateDataset } = useDatasetStore();

  return useMutation({
    mutationFn: (id: string) => datasetService.publish(id),
    onSuccess: (dataset) => {
      updateDataset(dataset.id, dataset);
      queryClient.setQueryData(datasetKeys.detail(dataset.id), dataset);
      queryClient.invalidateQueries({ queryKey: datasetKeys.lists() });
      showSuccessNotification('数据集已发布');
    },
    onError: (error: Error) => {
      showErrorNotification('发布失败', error.message);
    },
  });
}

// ============ 字段操作 ============

/**
 * 添加字段
 */
export function useAddField() {
  const queryClient = useQueryClient();
  const { addField, endFieldEdit } = useDatasetStore();

  return useMutation({
    mutationFn: ({ datasetId, data }: { datasetId: string; data: AddFieldRequest }) =>
      datasetService.addField(datasetId, data),
    onSuccess: (field, { datasetId }) => {
      addField(field);
      queryClient.invalidateQueries({ queryKey: datasetKeys.fields(datasetId) });
      endFieldEdit();
      showSuccessNotification('字段已添加', field.name);
    },
    onError: (error: Error) => {
      showErrorNotification('添加字段失败', error.message);
    },
  });
}

/**
 * 更新字段
 */
export function useUpdateField() {
  const queryClient = useQueryClient();
  const { updateField, endFieldEdit } = useDatasetStore();

  return useMutation({
    mutationFn: ({
      datasetId,
      fieldId,
      data,
    }: {
      datasetId: string;
      fieldId: string;
      data: UpdateFieldRequest;
    }) => datasetService.updateField(datasetId, fieldId, data),
    onSuccess: (field, { datasetId }) => {
      updateField(field.id, field);
      queryClient.invalidateQueries({ queryKey: datasetKeys.fields(datasetId) });
      endFieldEdit();
      showSuccessNotification('字段已更新');
    },
    onError: (error: Error) => {
      showErrorNotification('更新字段失败', error.message);
    },
  });
}

/**
 * 删除字段
 */
export function useDeleteField() {
  const queryClient = useQueryClient();
  const { removeField } = useDatasetStore();

  return useMutation({
    mutationFn: ({ datasetId, fieldId }: { datasetId: string; fieldId: string }) =>
      datasetService.deleteField(datasetId, fieldId),
    onSuccess: (_, { datasetId, fieldId }) => {
      removeField(fieldId);
      queryClient.invalidateQueries({ queryKey: datasetKeys.fields(datasetId) });
      showSuccessNotification('字段已删除');
    },
    onError: (error: Error) => {
      showErrorNotification('删除字段失败', error.message);
    },
  });
}

// ============ 关系操作 ============

/**
 * 添加关系
 */
export function useAddRelationship() {
  const queryClient = useQueryClient();
  const { addRelationship, endRelationshipEdit } = useDatasetStore();

  return useMutation({
    mutationFn: ({
      datasetId,
      data,
    }: {
      datasetId: string;
      data: AddRelationshipRequest;
    }) => datasetService.addRelationship(datasetId, data),
    onSuccess: (relationship, { datasetId }) => {
      addRelationship(relationship);
      queryClient.invalidateQueries({ queryKey: datasetKeys.relationships(datasetId) });
      endRelationshipEdit();
      showSuccessNotification('关系已添加');
    },
    onError: (error: Error) => {
      showErrorNotification('添加关系失败', error.message);
    },
  });
}

/**
 * 更新关系
 */
export function useUpdateRelationship() {
  const queryClient = useQueryClient();
  const { updateRelationship, endRelationshipEdit } = useDatasetStore();

  return useMutation({
    mutationFn: ({
      datasetId,
      relId,
      data,
    }: {
      datasetId: string;
      relId: string;
      data: Partial<AddRelationshipRequest>;
    }) => datasetService.updateRelationship(datasetId, relId, data),
    onSuccess: (relationship, { datasetId }) => {
      updateRelationship(relationship.id, relationship);
      queryClient.invalidateQueries({ queryKey: datasetKeys.relationships(datasetId) });
      endRelationshipEdit();
      showSuccessNotification('关系已更新');
    },
    onError: (error: Error) => {
      showErrorNotification('更新关系失败', error.message);
    },
  });
}

/**
 * 删除关系
 */
export function useDeleteRelationship() {
  const queryClient = useQueryClient();
  const { removeRelationship } = useDatasetStore();

  return useMutation({
    mutationFn: ({ datasetId, relId }: { datasetId: string; relId: string }) =>
      datasetService.deleteRelationship(datasetId, relId),
    onSuccess: (_, { datasetId, relId }) => {
      removeRelationship(relId);
      queryClient.invalidateQueries({ queryKey: datasetKeys.relationships(datasetId) });
      showSuccessNotification('关系已删除');
    },
    onError: (error: Error) => {
      showErrorNotification('删除关系失败', error.message);
    },
  });
}

// ============ 计算字段操作 ============

/**
 * 添加计算字段
 */
export function useAddCalculatedField() {
  const queryClient = useQueryClient();
  const { addCalculatedField, endCalculatedFieldEdit } = useDatasetStore();

  return useMutation({
    mutationFn: ({
      datasetId,
      data,
    }: {
      datasetId: string;
      data: AddCalculatedFieldRequest;
    }) => datasetService.addCalculatedField(datasetId, data),
    onSuccess: (field, { datasetId }) => {
      addCalculatedField(field);
      queryClient.invalidateQueries({
        queryKey: datasetKeys.calculatedFields(datasetId),
      });
      endCalculatedFieldEdit();
      showSuccessNotification('计算字段已添加', field.name);
    },
    onError: (error: Error) => {
      showErrorNotification('添加计算字段失败', error.message);
    },
  });
}

/**
 * 更新计算字段
 */
export function useUpdateCalculatedField() {
  const queryClient = useQueryClient();
  const { updateCalculatedField, endCalculatedFieldEdit } = useDatasetStore();

  return useMutation({
    mutationFn: ({
      datasetId,
      fieldId,
      data,
    }: {
      datasetId: string;
      fieldId: string;
      data: Partial<AddCalculatedFieldRequest>;
    }) => datasetService.updateCalculatedField(datasetId, fieldId, data),
    onSuccess: (field, { datasetId }) => {
      updateCalculatedField(field.id, field);
      queryClient.invalidateQueries({
        queryKey: datasetKeys.calculatedFields(datasetId),
      });
      endCalculatedFieldEdit();
      showSuccessNotification('计算字段已更新');
    },
    onError: (error: Error) => {
      showErrorNotification('更新计算字段失败', error.message);
    },
  });
}

/**
 * 删除计算字段
 */
export function useDeleteCalculatedField() {
  const queryClient = useQueryClient();
  const { removeCalculatedField } = useDatasetStore();

  return useMutation({
    mutationFn: ({ datasetId, fieldId }: { datasetId: string; fieldId: string }) =>
      datasetService.deleteCalculatedField(datasetId, fieldId),
    onSuccess: (_, { datasetId, fieldId }) => {
      removeCalculatedField(fieldId);
      queryClient.invalidateQueries({
        queryKey: datasetKeys.calculatedFields(datasetId),
      });
      showSuccessNotification('计算字段已删除');
    },
    onError: (error: Error) => {
      showErrorNotification('删除计算字段失败', error.message);
    },
  });
}

/**
 * 验证表达式
 */
export function useValidateExpression() {
  return useMutation({
    mutationFn: (data: ValidateExpressionRequest) =>
      datasetService.validateExpression(data),
  });
}

// ============ 其他操作 ============

/**
 * 分析数据集
 */
export function useAnalyzeDataset() {
  return useMutation({
    mutationFn: (id: string) => datasetService.analyze(id),
    onSuccess: () => {
      showSuccessNotification('分析完成');
    },
    onError: (error: Error) => {
      showErrorNotification('分析失败', error.message);
    },
  });
}

/**
 * 验证数据模型
 */
export function useValidateDataset() {
  const { setValidationResult } = useDatasetStore();

  return useMutation({
    mutationFn: (id: string) => datasetService.validate(id),
    onSuccess: (result) => {
      setValidationResult(result);
      if (result.valid) {
        showSuccessNotification('数据模型验证通过');
      } else {
        showErrorNotification('数据模型验证失败', `${result.errors.length} 个错误`);
      }
    },
    onError: (error: Error) => {
      showErrorNotification('验证失败', error.message);
    },
  });
}

/**
 * 刷新数据集
 */
export function useRefreshDataset() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (id: string) => datasetService.refresh(id),
    onSuccess: (result, id) => {
      queryClient.invalidateQueries({ queryKey: datasetKeys.detail(id) });
      showSuccessNotification(
        '数据集已刷新',
        `${result.rowCount} 行, 耗时 ${result.durationMs}ms`
      );
    },
    onError: (error: Error) => {
      showErrorNotification('刷新失败', error.message);
    },
  });
}
