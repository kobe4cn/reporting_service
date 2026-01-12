/**
 * 数据源状态管理
 */

import { create } from 'zustand';
import type { DataSource, DataSourceSchema } from '@/types';

// 连接测试状态
export interface ConnectionTestState {
  testing: boolean;
  success: boolean | null;
  message: string | null;
  latencyMs: number | null;
}

// Store 状态
export interface DataSourceState {
  // 数据源列表
  dataSources: DataSource[];
  isLoading: boolean;
  error: string | null;

  // 当前选中的数据源
  selectedDataSource: DataSource | null;
  selectedSchema: DataSourceSchema | null;

  // 连接测试状态
  connectionTest: ConnectionTestState;

  // 元数据同步状态
  syncStatus: {
    syncing: boolean;
    progress: number;
    message: string | null;
  };

  // 创建/编辑表单
  formData: Partial<DataSource> | null;
  formMode: 'create' | 'edit' | null;
  formErrors: Record<string, string>;

  // Actions
  setDataSources: (dataSources: DataSource[]) => void;
  addDataSource: (dataSource: DataSource) => void;
  updateDataSource: (id: string, updates: Partial<DataSource>) => void;
  removeDataSource: (id: string) => void;
  setSelectedDataSource: (dataSource: DataSource | null) => void;
  setSelectedSchema: (schema: DataSourceSchema | null) => void;
  setLoading: (loading: boolean) => void;
  setError: (error: string | null) => void;

  // 连接测试
  setConnectionTest: (state: Partial<ConnectionTestState>) => void;
  resetConnectionTest: () => void;

  // 同步状态
  setSyncStatus: (status: Partial<DataSourceState['syncStatus']>) => void;

  // 表单操作
  openCreateForm: () => void;
  openEditForm: (dataSource: DataSource) => void;
  closeForm: () => void;
  setFormData: (data: Partial<DataSource>) => void;
  setFormErrors: (errors: Record<string, string>) => void;
  clearFormErrors: () => void;
}

export const useDataSourceStore = create<DataSourceState>((set) => ({
  // 初始状态
  dataSources: [],
  isLoading: false,
  error: null,
  selectedDataSource: null,
  selectedSchema: null,
  connectionTest: {
    testing: false,
    success: null,
    message: null,
    latencyMs: null,
  },
  syncStatus: {
    syncing: false,
    progress: 0,
    message: null,
  },
  formData: null,
  formMode: null,
  formErrors: {},

  // 数据源列表操作
  setDataSources: (dataSources) => set({ dataSources }),

  addDataSource: (dataSource) =>
    set((state) => ({
      dataSources: [...state.dataSources, dataSource],
    })),

  updateDataSource: (id, updates) =>
    set((state) => ({
      dataSources: state.dataSources.map((ds) =>
        ds.id === id ? { ...ds, ...updates } : ds
      ),
      selectedDataSource:
        state.selectedDataSource?.id === id
          ? { ...state.selectedDataSource, ...updates }
          : state.selectedDataSource,
    })),

  removeDataSource: (id) =>
    set((state) => ({
      dataSources: state.dataSources.filter((ds) => ds.id !== id),
      selectedDataSource:
        state.selectedDataSource?.id === id ? null : state.selectedDataSource,
    })),

  setSelectedDataSource: (dataSource) => set({ selectedDataSource: dataSource }),

  setSelectedSchema: (schema) => set({ selectedSchema: schema }),

  setLoading: (loading) => set({ isLoading: loading }),

  setError: (error) => set({ error }),

  // 连接测试
  setConnectionTest: (testState) =>
    set((state) => ({
      connectionTest: { ...state.connectionTest, ...testState },
    })),

  resetConnectionTest: () =>
    set({
      connectionTest: {
        testing: false,
        success: null,
        message: null,
        latencyMs: null,
      },
    }),

  // 同步状态
  setSyncStatus: (status) =>
    set((state) => ({
      syncStatus: { ...state.syncStatus, ...status },
    })),

  // 表单操作
  openCreateForm: () =>
    set({
      formMode: 'create',
      formData: {
        name: '',
        description: '',
        sourceType: 'postgresql',
        config: {},
      },
      formErrors: {},
    }),

  openEditForm: (dataSource) =>
    set({
      formMode: 'edit',
      formData: { ...dataSource },
      formErrors: {},
    }),

  closeForm: () =>
    set({
      formMode: null,
      formData: null,
      formErrors: {},
    }),

  setFormData: (data) =>
    set((state) => ({
      formData: state.formData ? { ...state.formData, ...data } : data,
    })),

  setFormErrors: (errors) => set({ formErrors: errors }),

  clearFormErrors: () => set({ formErrors: {} }),
}));

// Selectors
export const selectDataSourceById = (state: DataSourceState, id: string): DataSource | undefined =>
  state.dataSources.find((ds) => ds.id === id);

export const selectDataSourcesByType = (
  state: DataSourceState,
  type: string
): DataSource[] => state.dataSources.filter((ds) => ds.sourceType === type);

export const selectActiveDataSources = (state: DataSourceState): DataSource[] =>
  state.dataSources.filter((ds) => ds.status === 'connected');
