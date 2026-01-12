/**
 * 查询执行状态管理
 */

import { create } from 'zustand';
import type { QueryRequest, QueryResult } from '@/types';

// 查询执行状态
export type QueryStatus = 'idle' | 'pending' | 'running' | 'success' | 'error' | 'cancelled';

// 查询执行记录
export interface QueryExecution {
  id: string;
  query: QueryRequest;
  status: QueryStatus;
  result: QueryResult | null;
  error: string | null;
  startedAt: string;
  completedAt: string | null;
  duration: number | null;
}

// Store 状态
export interface QueryState {
  // 当前查询
  currentQuery: QueryRequest | null;
  currentResult: QueryResult | null;
  currentStatus: QueryStatus;
  currentError: string | null;

  // 查询历史
  executions: QueryExecution[];
  maxHistorySize: number;

  // 查询编辑器状态
  editorValue: string;
  selectedDatasetId: string | null;

  // 自动执行
  autoExecute: boolean;
  autoExecuteDelay: number;

  // 结果显示
  resultView: 'table' | 'chart' | 'json';
  resultPageSize: number;
  resultPage: number;

  // Actions
  setCurrentQuery: (query: QueryRequest | null) => void;
  setCurrentResult: (result: QueryResult | null) => void;
  setCurrentStatus: (status: QueryStatus) => void;
  setCurrentError: (error: string | null) => void;

  // 执行查询
  startExecution: (query: QueryRequest) => string;
  completeExecution: (id: string, result: QueryResult) => void;
  failExecution: (id: string, error: string) => void;
  cancelExecution: (id: string) => void;

  // 历史操作
  addToHistory: (execution: QueryExecution) => void;
  clearHistory: () => void;
  removeFromHistory: (id: string) => void;
  rerunFromHistory: (id: string) => QueryRequest | null;

  // 编辑器状态
  setEditorValue: (value: string) => void;
  setSelectedDatasetId: (id: string | null) => void;

  // 设置
  setAutoExecute: (enabled: boolean) => void;
  setAutoExecuteDelay: (delay: number) => void;
  setResultView: (view: QueryState['resultView']) => void;
  setResultPageSize: (size: number) => void;
  setResultPage: (page: number) => void;

  // 重置
  reset: () => void;
}

// 生成查询 ID
const generateQueryId = () => `query_${Date.now()}_${Math.random().toString(36).substr(2, 9)}`;

export const useQueryStore = create<QueryState>((set, get) => ({
  // 初始状态
  currentQuery: null,
  currentResult: null,
  currentStatus: 'idle',
  currentError: null,
  executions: [],
  maxHistorySize: 100,
  editorValue: '',
  selectedDatasetId: null,
  autoExecute: false,
  autoExecuteDelay: 1000,
  resultView: 'table',
  resultPageSize: 50,
  resultPage: 1,

  // 当前查询状态
  setCurrentQuery: (query) => set({ currentQuery: query }),

  setCurrentResult: (result) => set({ currentResult: result }),

  setCurrentStatus: (status) => set({ currentStatus: status }),

  setCurrentError: (error) => set({ currentError: error }),

  // 执行查询
  startExecution: (query) => {
    const id = generateQueryId();
    const execution: QueryExecution = {
      id,
      query,
      status: 'running',
      result: null,
      error: null,
      startedAt: new Date().toISOString(),
      completedAt: null,
      duration: null,
    };

    set((state) => ({
      currentQuery: query,
      currentStatus: 'running',
      currentError: null,
      currentResult: null,
      executions: [execution, ...state.executions].slice(0, state.maxHistorySize),
    }));

    return id;
  },

  completeExecution: (id, result) => {
    const now = new Date().toISOString();

    set((state) => {
      const executions = state.executions.map((exec) => {
        if (exec.id === id) {
          const startTime = new Date(exec.startedAt).getTime();
          const endTime = new Date(now).getTime();
          return {
            ...exec,
            status: 'success' as QueryStatus,
            result,
            completedAt: now,
            duration: endTime - startTime,
          };
        }
        return exec;
      });

      return {
        currentStatus: 'success',
        currentResult: result,
        executions,
        resultPage: 1,
      };
    });
  },

  failExecution: (id, error) => {
    const now = new Date().toISOString();

    set((state) => {
      const executions = state.executions.map((exec) => {
        if (exec.id === id) {
          const startTime = new Date(exec.startedAt).getTime();
          const endTime = new Date(now).getTime();
          return {
            ...exec,
            status: 'error' as QueryStatus,
            error,
            completedAt: now,
            duration: endTime - startTime,
          };
        }
        return exec;
      });

      return {
        currentStatus: 'error',
        currentError: error,
        executions,
      };
    });
  },

  cancelExecution: (id) => {
    const now = new Date().toISOString();

    set((state) => {
      const executions = state.executions.map((exec) => {
        if (exec.id === id && exec.status === 'running') {
          const startTime = new Date(exec.startedAt).getTime();
          const endTime = new Date(now).getTime();
          return {
            ...exec,
            status: 'cancelled' as QueryStatus,
            completedAt: now,
            duration: endTime - startTime,
          };
        }
        return exec;
      });

      return {
        currentStatus: 'cancelled',
        executions,
      };
    });
  },

  // 历史操作
  addToHistory: (execution) =>
    set((state) => ({
      executions: [execution, ...state.executions].slice(0, state.maxHistorySize),
    })),

  clearHistory: () => set({ executions: [] }),

  removeFromHistory: (id) =>
    set((state) => ({
      executions: state.executions.filter((exec) => exec.id !== id),
    })),

  rerunFromHistory: (id) => {
    const { executions } = get();
    const execution = executions.find((exec) => exec.id === id);
    return execution?.query ?? null;
  },

  // 编辑器状态
  setEditorValue: (value) => set({ editorValue: value }),

  setSelectedDatasetId: (id) =>
    set({
      selectedDatasetId: id,
      currentResult: null,
      currentStatus: 'idle',
    }),

  // 设置
  setAutoExecute: (enabled) => set({ autoExecute: enabled }),

  setAutoExecuteDelay: (delay) =>
    set({ autoExecuteDelay: Math.max(500, Math.min(5000, delay)) }),

  setResultView: (view) => set({ resultView: view }),

  setResultPageSize: (size) =>
    set({ resultPageSize: Math.max(10, Math.min(1000, size)), resultPage: 1 }),

  setResultPage: (page) => set({ resultPage: Math.max(1, page) }),

  // 重置
  reset: () =>
    set({
      currentQuery: null,
      currentResult: null,
      currentStatus: 'idle',
      currentError: null,
      editorValue: '',
      selectedDatasetId: null,
      resultPage: 1,
    }),
}));

// Selectors
export const selectRecentExecutions = (state: QueryState, limit: number = 10): QueryExecution[] =>
  state.executions.slice(0, limit);

export const selectSuccessfulExecutions = (state: QueryState): QueryExecution[] =>
  state.executions.filter((exec) => exec.status === 'success');

export const selectExecutionById = (state: QueryState, id: string): QueryExecution | undefined =>
  state.executions.find((exec) => exec.id === id);

export const selectIsQueryRunning = (state: QueryState): boolean =>
  state.currentStatus === 'running';
