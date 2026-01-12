/**
 * 数据集状态管理
 */

import { create } from 'zustand';
import type {
  Dataset,
  FieldConfig,
  RelationshipConfig,
  CalculatedField,
} from '@/types';

// 字段编辑状态
export interface FieldEditState {
  isEditing: boolean;
  fieldId: string | null;
  fieldData: Partial<FieldConfig> | null;
}

// 关系编辑状态
export interface RelationshipEditState {
  isEditing: boolean;
  relationshipId: string | null;
  relationshipData: Partial<RelationshipConfig> | null;
}

// Store 状态
export interface DatasetState {
  // 数据集列表
  datasets: Dataset[];
  isLoading: boolean;
  error: string | null;

  // 当前选中的数据集
  selectedDataset: Dataset | null;

  // 字段列表
  fields: FieldConfig[];
  fieldsLoading: boolean;

  // 关系列表
  relationships: RelationshipConfig[];
  relationshipsLoading: boolean;

  // 计算字段列表
  calculatedFields: CalculatedField[];
  calculatedFieldsLoading: boolean;

  // 编辑状态
  fieldEdit: FieldEditState;
  relationshipEdit: RelationshipEditState;
  calculatedFieldEdit: {
    isEditing: boolean;
    fieldId: string | null;
    fieldData: Partial<CalculatedField> | null;
  };

  // 数据预览
  previewData: {
    loading: boolean;
    columns: string[];
    rows: unknown[][];
    total: number;
  };

  // 验证结果
  validationResult: {
    valid: boolean;
    errors: string[];
    warnings: string[];
  } | null;

  // Actions
  setDatasets: (datasets: Dataset[]) => void;
  addDataset: (dataset: Dataset) => void;
  updateDataset: (id: string, updates: Partial<Dataset>) => void;
  removeDataset: (id: string) => void;
  setSelectedDataset: (dataset: Dataset | null) => void;
  setLoading: (loading: boolean) => void;
  setError: (error: string | null) => void;

  // 字段操作
  setFields: (fields: FieldConfig[]) => void;
  addField: (field: FieldConfig) => void;
  updateField: (fieldId: string, updates: Partial<FieldConfig>) => void;
  removeField: (fieldId: string) => void;
  setFieldsLoading: (loading: boolean) => void;

  // 关系操作
  setRelationships: (relationships: RelationshipConfig[]) => void;
  addRelationship: (relationship: RelationshipConfig) => void;
  updateRelationship: (relId: string, updates: Partial<RelationshipConfig>) => void;
  removeRelationship: (relId: string) => void;
  setRelationshipsLoading: (loading: boolean) => void;

  // 计算字段操作
  setCalculatedFields: (fields: CalculatedField[]) => void;
  addCalculatedField: (field: CalculatedField) => void;
  updateCalculatedField: (fieldId: string, updates: Partial<CalculatedField>) => void;
  removeCalculatedField: (fieldId: string) => void;
  setCalculatedFieldsLoading: (loading: boolean) => void;

  // 编辑状态操作
  startFieldEdit: (fieldId?: string, data?: Partial<FieldConfig>) => void;
  endFieldEdit: () => void;
  startRelationshipEdit: (relId?: string, data?: Partial<RelationshipConfig>) => void;
  endRelationshipEdit: () => void;
  startCalculatedFieldEdit: (fieldId?: string, data?: Partial<CalculatedField>) => void;
  endCalculatedFieldEdit: () => void;

  // 预览数据
  setPreviewData: (data: DatasetState['previewData']) => void;
  clearPreviewData: () => void;

  // 验证结果
  setValidationResult: (result: DatasetState['validationResult']) => void;
  clearValidationResult: () => void;
}

export const useDatasetStore = create<DatasetState>((set, get) => ({
  // 初始状态
  datasets: [],
  isLoading: false,
  error: null,
  selectedDataset: null,
  fields: [],
  fieldsLoading: false,
  relationships: [],
  relationshipsLoading: false,
  calculatedFields: [],
  calculatedFieldsLoading: false,
  fieldEdit: { isEditing: false, fieldId: null, fieldData: null },
  relationshipEdit: { isEditing: false, relationshipId: null, relationshipData: null },
  calculatedFieldEdit: { isEditing: false, fieldId: null, fieldData: null },
  previewData: { loading: false, columns: [], rows: [], total: 0 },
  validationResult: null,

  // 数据集列表操作
  setDatasets: (datasets) => set({ datasets }),

  addDataset: (dataset) =>
    set((state) => ({ datasets: [...state.datasets, dataset] })),

  updateDataset: (id, updates) =>
    set((state) => ({
      datasets: state.datasets.map((ds) =>
        ds.id === id ? { ...ds, ...updates } : ds
      ),
      selectedDataset:
        state.selectedDataset?.id === id
          ? { ...state.selectedDataset, ...updates }
          : state.selectedDataset,
    })),

  removeDataset: (id) =>
    set((state) => ({
      datasets: state.datasets.filter((ds) => ds.id !== id),
      selectedDataset: state.selectedDataset?.id === id ? null : state.selectedDataset,
    })),

  setSelectedDataset: (dataset) =>
    set({
      selectedDataset: dataset,
      fields: [],
      relationships: [],
      calculatedFields: [],
      previewData: { loading: false, columns: [], rows: [], total: 0 },
      validationResult: null,
    }),

  setLoading: (loading) => set({ isLoading: loading }),

  setError: (error) => set({ error }),

  // 字段操作
  setFields: (fields) => set({ fields }),

  addField: (field) =>
    set((state) => ({ fields: [...state.fields, field] })),

  updateField: (fieldId, updates) =>
    set((state) => ({
      fields: state.fields.map((f) =>
        f.id === fieldId ? { ...f, ...updates } : f
      ),
    })),

  removeField: (fieldId) =>
    set((state) => ({
      fields: state.fields.filter((f) => f.id !== fieldId),
    })),

  setFieldsLoading: (loading) => set({ fieldsLoading: loading }),

  // 关系操作
  setRelationships: (relationships) => set({ relationships }),

  addRelationship: (relationship) =>
    set((state) => ({ relationships: [...state.relationships, relationship] })),

  updateRelationship: (relId, updates) =>
    set((state) => ({
      relationships: state.relationships.map((r) =>
        r.id === relId ? { ...r, ...updates } : r
      ),
    })),

  removeRelationship: (relId) =>
    set((state) => ({
      relationships: state.relationships.filter((r) => r.id !== relId),
    })),

  setRelationshipsLoading: (loading) => set({ relationshipsLoading: loading }),

  // 计算字段操作
  setCalculatedFields: (fields) => set({ calculatedFields: fields }),

  addCalculatedField: (field) =>
    set((state) => ({ calculatedFields: [...state.calculatedFields, field] })),

  updateCalculatedField: (fieldId, updates) =>
    set((state) => ({
      calculatedFields: state.calculatedFields.map((f) =>
        f.id === fieldId ? { ...f, ...updates } : f
      ),
    })),

  removeCalculatedField: (fieldId) =>
    set((state) => ({
      calculatedFields: state.calculatedFields.filter((f) => f.id !== fieldId),
    })),

  setCalculatedFieldsLoading: (loading) => set({ calculatedFieldsLoading: loading }),

  // 编辑状态操作
  startFieldEdit: (fieldId, data) =>
    set({
      fieldEdit: {
        isEditing: true,
        fieldId: fieldId ?? null,
        fieldData: data ?? null,
      },
    }),

  endFieldEdit: () =>
    set({
      fieldEdit: { isEditing: false, fieldId: null, fieldData: null },
    }),

  startRelationshipEdit: (relId, data) =>
    set({
      relationshipEdit: {
        isEditing: true,
        relationshipId: relId ?? null,
        relationshipData: data ?? null,
      },
    }),

  endRelationshipEdit: () =>
    set({
      relationshipEdit: {
        isEditing: false,
        relationshipId: null,
        relationshipData: null,
      },
    }),

  startCalculatedFieldEdit: (fieldId, data) =>
    set({
      calculatedFieldEdit: {
        isEditing: true,
        fieldId: fieldId ?? null,
        fieldData: data ?? null,
      },
    }),

  endCalculatedFieldEdit: () =>
    set({
      calculatedFieldEdit: { isEditing: false, fieldId: null, fieldData: null },
    }),

  // 预览数据
  setPreviewData: (data) => set({ previewData: data }),

  clearPreviewData: () =>
    set({ previewData: { loading: false, columns: [], rows: [], total: 0 } }),

  // 验证结果
  setValidationResult: (result) => set({ validationResult: result }),

  clearValidationResult: () => set({ validationResult: null }),
}));

// Selectors
export const selectDatasetById = (state: DatasetState, id: string): Dataset | undefined =>
  state.datasets.find((ds) => ds.id === id);

export const selectFieldsByType = (
  state: DatasetState,
  type: 'dimension' | 'measure'
): FieldConfig[] => state.fields.filter((f) => f.fieldType === type);

export const selectAllFields = (state: DatasetState): (FieldConfig | CalculatedField)[] => [
  ...state.fields,
  ...state.calculatedFields,
];
