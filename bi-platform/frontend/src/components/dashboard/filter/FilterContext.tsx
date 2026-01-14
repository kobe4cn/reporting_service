/**
 * 过滤器上下文传递组件
 * 管理仪表板级别的过滤器状态，实现跨组件的过滤器同步
 */

import React, {
  createContext,
  useContext,
  useReducer,
  useCallback,
  useMemo,
  useEffect,
  ReactNode,
} from 'react';
import type { FilterValue, DashboardFilter } from '../../../types';

// 过滤器变更来源
export type FilterChangeSource =
  | 'user'           // 用户手动操作
  | 'cascade'        // 级联更新
  | 'linkage'        // 图表联动
  | 'bookmark'       // 书签恢复
  | 'url'            // URL 参数
  | 'default'        // 默认值
  | 'reset';         // 重置操作

// 过滤器变更事件
export interface FilterChangeEvent {
  filterId: string;
  value: FilterValue;
  previousValue?: FilterValue;
  source: FilterChangeSource;
  timestamp: number;
}

// 过滤器状态
export interface FilterState {
  /** 当前过滤器值 */
  values: Record<string, FilterValue>;
  /** 过滤器定义 */
  definitions: DashboardFilter[];
  /** 过滤器依赖关系 */
  dependencies: Record<string, string[]>;
  /** 变更历史（用于撤销） */
  history: FilterChangeEvent[];
  /** 是否正在加载 */
  loading: boolean;
  /** 错误信息 */
  error: string | null;
}

// 过滤器动作
type FilterAction =
  | { type: 'SET_VALUE'; filterId: string; value: FilterValue; source: FilterChangeSource }
  | { type: 'SET_VALUES'; values: Record<string, FilterValue>; source: FilterChangeSource }
  | { type: 'RESET_FILTER'; filterId: string }
  | { type: 'RESET_ALL' }
  | { type: 'SET_DEFINITIONS'; definitions: DashboardFilter[] }
  | { type: 'SET_DEPENDENCIES'; dependencies: Record<string, string[]> }
  | { type: 'SET_LOADING'; loading: boolean }
  | { type: 'SET_ERROR'; error: string | null }
  | { type: 'UNDO' };

// Reducer
function filterReducer(state: FilterState, action: FilterAction): FilterState {
  switch (action.type) {
    case 'SET_VALUE': {
      const previousValue = state.values[action.filterId];
      const event: FilterChangeEvent = {
        filterId: action.filterId,
        value: action.value,
        previousValue,
        source: action.source,
        timestamp: Date.now(),
      };

      return {
        ...state,
        values: {
          ...state.values,
          [action.filterId]: action.value,
        },
        history: [...state.history.slice(-49), event], // 保留最近 50 条历史
      };
    }

    case 'SET_VALUES': {
      const events: FilterChangeEvent[] = Object.entries(action.values).map(
        ([filterId, value]) => ({
          filterId,
          value,
          previousValue: state.values[filterId],
          source: action.source,
          timestamp: Date.now(),
        })
      );

      return {
        ...state,
        values: {
          ...state.values,
          ...action.values,
        },
        history: [...state.history.slice(-49 + events.length), ...events],
      };
    }

    case 'RESET_FILTER': {
      const { [action.filterId]: _, ...restValues } = state.values;
      return {
        ...state,
        values: restValues,
        history: [
          ...state.history,
          {
            filterId: action.filterId,
            value: {} as FilterValue,
            previousValue: state.values[action.filterId],
            source: 'reset',
            timestamp: Date.now(),
          },
        ],
      };
    }

    case 'RESET_ALL':
      return {
        ...state,
        values: {},
        history: [],
      };

    case 'SET_DEFINITIONS':
      return {
        ...state,
        definitions: action.definitions,
      };

    case 'SET_DEPENDENCIES':
      return {
        ...state,
        dependencies: action.dependencies,
      };

    case 'SET_LOADING':
      return {
        ...state,
        loading: action.loading,
      };

    case 'SET_ERROR':
      return {
        ...state,
        error: action.error,
      };

    case 'UNDO': {
      if (state.history.length === 0) return state;

      const lastEvent = state.history[state.history.length - 1];
      const newHistory = state.history.slice(0, -1);

      if (lastEvent.previousValue) {
        return {
          ...state,
          values: {
            ...state.values,
            [lastEvent.filterId]: lastEvent.previousValue,
          },
          history: newHistory,
        };
      } else {
        const { [lastEvent.filterId]: _, ...restValues } = state.values;
        return {
          ...state,
          values: restValues,
          history: newHistory,
        };
      }
    }

    default:
      return state;
  }
}

// 上下文值类型
interface FilterContextValue {
  /** 当前状态 */
  state: FilterState;
  /** 设置单个过滤器值 */
  setFilterValue: (filterId: string, value: FilterValue, source?: FilterChangeSource) => void;
  /** 批量设置过滤器值 */
  setFilterValues: (values: Record<string, FilterValue>, source?: FilterChangeSource) => void;
  /** 获取过滤器值 */
  getFilterValue: (filterId: string) => FilterValue | undefined;
  /** 重置单个过滤器 */
  resetFilter: (filterId: string) => void;
  /** 重置所有过滤器 */
  resetAll: () => void;
  /** 撤销上一次变更 */
  undo: () => void;
  /** 检查过滤器是否有值 */
  hasValue: (filterId: string) => boolean;
  /** 获取过滤器定义 */
  getDefinition: (filterId: string) => DashboardFilter | undefined;
  /** 获取依赖此过滤器的过滤器列表 */
  getDependents: (filterId: string) => string[];
  /** 订阅过滤器变更 */
  subscribe: (callback: (event: FilterChangeEvent) => void) => () => void;
}

// 创建上下文
const FilterContext = createContext<FilterContextValue | null>(null);

// 提供者属性
export interface FilterProviderProps {
  children: ReactNode;
  /** 初始过滤器值 */
  initialValues?: Record<string, FilterValue>;
  /** 过滤器定义 */
  definitions?: DashboardFilter[];
  /** 过滤器依赖关系 */
  dependencies?: Record<string, string[]>;
  /** 过滤器变更回调 */
  onChange?: (values: Record<string, FilterValue>, event: FilterChangeEvent) => void;
  /** 是否同步到 URL */
  syncToUrl?: boolean;
}

/**
 * 过滤器上下文提供者
 */
export function FilterProvider({
  children,
  initialValues = {},
  definitions = [],
  dependencies = {},
  onChange,
  syncToUrl = false,
}: FilterProviderProps) {
  const [state, dispatch] = useReducer(filterReducer, {
    values: initialValues,
    definitions,
    dependencies,
    history: [],
    loading: false,
    error: null,
  });

  // 订阅者列表
  const subscribersRef = React.useRef<Set<(event: FilterChangeEvent) => void>>(new Set());

  // 更新定义
  useEffect(() => {
    dispatch({ type: 'SET_DEFINITIONS', definitions });
  }, [definitions]);

  // 更新依赖关系
  useEffect(() => {
    dispatch({ type: 'SET_DEPENDENCIES', dependencies });
  }, [dependencies]);

  // 通知订阅者
  const notifySubscribers = useCallback((event: FilterChangeEvent) => {
    subscribersRef.current.forEach(callback => callback(event));
  }, []);

  // 处理级联更新
  const handleCascade = useCallback(
    (filterId: string, value: FilterValue) => {
      const dependents = dependencies[filterId] || [];
      if (dependents.length > 0) {
        // 清除依赖此过滤器的过滤器值
        const clearedValues: Record<string, FilterValue> = {};
        dependents.forEach(depId => {
          clearedValues[depId] = {} as FilterValue;
        });
        dispatch({ type: 'SET_VALUES', values: clearedValues, source: 'cascade' });
      }
    },
    [dependencies]
  );

  // 设置单个过滤器值
  const setFilterValue = useCallback(
    (filterId: string, value: FilterValue, source: FilterChangeSource = 'user') => {
      dispatch({ type: 'SET_VALUE', filterId, value, source });

      // 处理级联
      if (source === 'user' || source === 'linkage') {
        handleCascade(filterId, value);
      }

      // 通知订阅者
      const event: FilterChangeEvent = {
        filterId,
        value,
        previousValue: state.values[filterId],
        source,
        timestamp: Date.now(),
      };
      notifySubscribers(event);

      // 调用 onChange 回调
      if (onChange) {
        onChange({ ...state.values, [filterId]: value }, event);
      }
    },
    [state.values, handleCascade, notifySubscribers, onChange]
  );

  // 批量设置过滤器值
  const setFilterValues = useCallback(
    (values: Record<string, FilterValue>, source: FilterChangeSource = 'user') => {
      dispatch({ type: 'SET_VALUES', values, source });

      // 处理每个过滤器的级联
      if (source === 'user' || source === 'bookmark') {
        Object.entries(values).forEach(([filterId, value]) => {
          handleCascade(filterId, value);
        });
      }

      // 通知订阅者
      Object.entries(values).forEach(([filterId, value]) => {
        const event: FilterChangeEvent = {
          filterId,
          value,
          previousValue: state.values[filterId],
          source,
          timestamp: Date.now(),
        };
        notifySubscribers(event);
      });

      // 调用 onChange 回调
      if (onChange) {
        const event: FilterChangeEvent = {
          filterId: Object.keys(values)[0],
          value: Object.values(values)[0],
          source,
          timestamp: Date.now(),
        };
        onChange({ ...state.values, ...values }, event);
      }
    },
    [state.values, handleCascade, notifySubscribers, onChange]
  );

  // 获取过滤器值
  const getFilterValue = useCallback(
    (filterId: string) => state.values[filterId],
    [state.values]
  );

  // 重置单个过滤器
  const resetFilter = useCallback((filterId: string) => {
    dispatch({ type: 'RESET_FILTER', filterId });
    handleCascade(filterId, {} as FilterValue);
  }, [handleCascade]);

  // 重置所有过滤器
  const resetAll = useCallback(() => {
    dispatch({ type: 'RESET_ALL' });
    if (onChange) {
      onChange({}, {
        filterId: '__all__',
        value: {} as FilterValue,
        source: 'reset',
        timestamp: Date.now(),
      });
    }
  }, [onChange]);

  // 撤销
  const undo = useCallback(() => {
    dispatch({ type: 'UNDO' });
  }, []);

  // 检查是否有值
  const hasValue = useCallback(
    (filterId: string) => {
      const value = state.values[filterId];
      if (!value) return false;
      return !!(
        value.selected ||
        (value.selectedMultiple && value.selectedMultiple.length > 0) ||
        value.dateRange ||
        value.searchText ||
        value.rangeValue
      );
    },
    [state.values]
  );

  // 获取过滤器定义
  const getDefinition = useCallback(
    (filterId: string) => state.definitions.find(d => d.id === filterId),
    [state.definitions]
  );

  // 获取依赖项
  const getDependents = useCallback(
    (filterId: string) => {
      const dependents: string[] = [];
      Object.entries(state.dependencies).forEach(([depId, deps]) => {
        if (deps.includes(filterId)) {
          dependents.push(depId);
        }
      });
      return dependents;
    },
    [state.dependencies]
  );

  // 订阅
  const subscribe = useCallback(
    (callback: (event: FilterChangeEvent) => void) => {
      subscribersRef.current.add(callback);
      return () => {
        subscribersRef.current.delete(callback);
      };
    },
    []
  );

  // URL 同步
  useEffect(() => {
    if (!syncToUrl) return;

    // 从 URL 读取初始值
    const params = new URLSearchParams(window.location.search);
    const urlValues: Record<string, FilterValue> = {};

    params.forEach((value, key) => {
      if (key.startsWith('filter_')) {
        const filterId = key.replace('filter_', '');
        try {
          urlValues[filterId] = JSON.parse(value);
        } catch {
          urlValues[filterId] = { selected: value };
        }
      }
    });

    if (Object.keys(urlValues).length > 0) {
      dispatch({ type: 'SET_VALUES', values: urlValues, source: 'url' });
    }
  }, [syncToUrl]);

  // 更新 URL
  useEffect(() => {
    if (!syncToUrl) return;

    const params = new URLSearchParams(window.location.search);

    // 清除旧的过滤器参数
    Array.from(params.keys()).forEach(key => {
      if (key.startsWith('filter_')) {
        params.delete(key);
      }
    });

    // 添加新的过滤器参数
    Object.entries(state.values).forEach(([filterId, value]) => {
      if (value && Object.keys(value).length > 0) {
        params.set(`filter_${filterId}`, JSON.stringify(value));
      }
    });

    const newUrl = `${window.location.pathname}?${params.toString()}`;
    window.history.replaceState({}, '', newUrl);
  }, [state.values, syncToUrl]);

  // 上下文值
  const contextValue = useMemo<FilterContextValue>(
    () => ({
      state,
      setFilterValue,
      setFilterValues,
      getFilterValue,
      resetFilter,
      resetAll,
      undo,
      hasValue,
      getDefinition,
      getDependents,
      subscribe,
    }),
    [
      state,
      setFilterValue,
      setFilterValues,
      getFilterValue,
      resetFilter,
      resetAll,
      undo,
      hasValue,
      getDefinition,
      getDependents,
      subscribe,
    ]
  );

  return (
    <FilterContext.Provider value={contextValue}>
      {children}
    </FilterContext.Provider>
  );
}

/**
 * 使用过滤器上下文的 Hook
 */
export function useFilterContext(): FilterContextValue {
  const context = useContext(FilterContext);
  if (!context) {
    throw new Error('useFilterContext must be used within a FilterProvider');
  }
  return context;
}

/**
 * 使用单个过滤器的 Hook
 */
export function useFilter(filterId: string) {
  const { state, setFilterValue, resetFilter, hasValue, getDefinition } = useFilterContext();

  const value = state.values[filterId];
  const definition = getDefinition(filterId);

  const setValue = useCallback(
    (newValue: FilterValue, source?: FilterChangeSource) => {
      setFilterValue(filterId, newValue, source);
    },
    [filterId, setFilterValue]
  );

  const reset = useCallback(() => {
    resetFilter(filterId);
  }, [filterId, resetFilter]);

  return {
    value,
    setValue,
    reset,
    hasValue: hasValue(filterId),
    definition,
    loading: state.loading,
  };
}

/**
 * 订阅过滤器变更的 Hook
 */
export function useFilterSubscription(
  callback: (event: FilterChangeEvent) => void,
  filterIds?: string[]
) {
  const { subscribe } = useFilterContext();

  useEffect(() => {
    const handler = (event: FilterChangeEvent) => {
      if (!filterIds || filterIds.includes(event.filterId)) {
        callback(event);
      }
    };

    return subscribe(handler);
  }, [subscribe, callback, filterIds]);
}

/**
 * 获取所有活跃过滤器的 Hook
 */
export function useActiveFilters() {
  const { state, hasValue } = useFilterContext();

  return useMemo(() => {
    return Object.entries(state.values)
      .filter(([id]) => hasValue(id))
      .map(([id, value]) => ({
        id,
        value,
        definition: state.definitions.find(d => d.id === id),
      }));
  }, [state.values, state.definitions, hasValue]);
}
