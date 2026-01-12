/**
 * InsightFlow React Hook
 * 提供嵌入式组件的状态管理和数据获取
 */

import { useState, useEffect, useCallback, useRef, useMemo } from 'react';
import type {
  InsightFlowSDKConfig,
  EmbedConfigBase,
  DashboardEmbedConfig,
  ChartEmbedConfig,
  TableEmbedConfig,
  EmbedError,
  InteractionEvent,
  FilterValue,
  FilterState,
  ResolvedTheme,
  RLSPolicy,
} from '../types';
import {
  embedConfigManager,
  normalizeDashboardConfig,
  normalizeChartConfig,
  normalizeTableConfig,
} from '../core/EmbedConfig';
import { AuthHandler, createAuthHandler } from '../core/AuthHandler';
import { ThemeProvider, createThemeProvider, resolveTheme } from '../core/ThemeProvider';

// ============================================================================
// 类型定义
// ============================================================================

export interface UseInsightFlowReturn {
  /** SDK 是否已初始化 */
  initialized: boolean;
  /** 初始化错误 */
  error: EmbedError | null;
  /** 认证处理器 */
  authHandler: AuthHandler;
  /** 主题提供者 */
  themeProvider: ThemeProvider;
  /** 解析后的主题 */
  theme: ResolvedTheme;
  /** 初始化 SDK */
  init: (config: InsightFlowSDKConfig) => EmbedError | null;
  /** 清理 SDK */
  cleanup: () => void;
}

export interface UseEmbedStateOptions {
  /** 嵌入配置 */
  config: EmbedConfigBase;
  /** 是否自动初始化 */
  autoInit?: boolean;
}

export interface UseEmbedStateReturn<T = unknown> {
  /** 是否正在加载 */
  loading: boolean;
  /** 错误信息 */
  error: EmbedError | null;
  /** 数据 */
  data: T | null;
  /** 是否已初始化 */
  initialized: boolean;
  /** 刷新数据 */
  refresh: () => Promise<void>;
  /** 设置过滤器 */
  setFilter: (filterId: string, value: FilterValue) => void;
  /** 清除过滤器 */
  clearFilters: () => void;
  /** 过滤器状态 */
  filterState: Record<string, FilterState>;
  /** 解析后的主题 */
  theme: ResolvedTheme;
  /** 认证处理器 */
  authHandler: AuthHandler;
  /** RLS 策略 */
  rlsPolicies: RLSPolicy[];
}

// ============================================================================
// useInsightFlow - SDK 初始化 Hook
// ============================================================================

/**
 * InsightFlow SDK 初始化 Hook
 * 用于在应用顶层初始化 SDK
 */
export function useInsightFlow(config?: InsightFlowSDKConfig): UseInsightFlowReturn {
  const [initialized, setInitialized] = useState(false);
  const [error, setError] = useState<EmbedError | null>(null);

  const authHandlerRef = useRef<AuthHandler | null>(null);
  const themeProviderRef = useRef<ThemeProvider | null>(null);

  // 懒初始化
  if (!authHandlerRef.current) {
    authHandlerRef.current = createAuthHandler({
      onAuthError: setError,
    });
  }

  if (!themeProviderRef.current) {
    themeProviderRef.current = createThemeProvider();
  }

  const theme = useMemo(() => {
    return themeProviderRef.current!.getTheme();
  }, [initialized]);

  const init = useCallback((sdkConfig: InsightFlowSDKConfig): EmbedError | null => {
    const configError = embedConfigManager.initialize(sdkConfig);
    if (configError) {
      setError(configError);
      return configError;
    }

    const tokenError = authHandlerRef.current!.setToken(sdkConfig.token);
    if (tokenError) {
      setError(tokenError);
      return tokenError;
    }

    setInitialized(true);
    setError(null);
    return null;
  }, []);

  const cleanup = useCallback(() => {
    authHandlerRef.current?.destroy();
    themeProviderRef.current?.destroy();
    embedConfigManager.clear();
    setInitialized(false);
    setError(null);
  }, []);

  // 自动初始化
  useEffect(() => {
    if (config) {
      init(config);
    }

    return () => {
      cleanup();
    };
  }, [config?.token]);

  return {
    initialized,
    error,
    authHandler: authHandlerRef.current!,
    themeProvider: themeProviderRef.current!,
    theme,
    init,
    cleanup,
  };
}

// ============================================================================
// useEmbedState - 通用嵌入状态 Hook
// ============================================================================

/**
 * 通用嵌入状态管理 Hook
 */
export function useEmbedState<T = unknown>(
  options: UseEmbedStateOptions
): UseEmbedStateReturn<T> {
  const { config, autoInit = true } = options;

  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<EmbedError | null>(null);
  const [data, setData] = useState<T | null>(null);
  const [initialized, setInitialized] = useState(false);
  const [filterState, setFilterState] = useState<Record<string, FilterState>>({});

  const authHandlerRef = useRef<AuthHandler | null>(null);
  const themeProviderRef = useRef<ThemeProvider | null>(null);
  const refreshTimerRef = useRef<ReturnType<typeof setInterval> | null>(null);

  // 初始化认证和主题
  useEffect(() => {
    authHandlerRef.current = createAuthHandler({
      onAuthError: setError,
    });

    const tokenError = authHandlerRef.current.setToken(config.token);
    if (tokenError) {
      setError(tokenError);
      setLoading(false);
      return;
    }

    themeProviderRef.current = createThemeProvider(config.theme);
    themeProviderRef.current.applyStyles();

    setInitialized(true);

    return () => {
      authHandlerRef.current?.destroy();
      themeProviderRef.current?.destroy();
      if (refreshTimerRef.current) {
        clearInterval(refreshTimerRef.current);
      }
    };
  }, [config.token]);

  // 获取解析后的主题
  const theme = useMemo(() => {
    return resolveTheme(config.theme);
  }, [config.theme]);

  // 获取 RLS 策略
  const rlsPolicies = useMemo(() => {
    if (!authHandlerRef.current) return [];
    return authHandlerRef.current.mergeRLSContext(config.rlsContext);
  }, [config.rlsContext, initialized]);

  // 刷新数据
  const refresh = useCallback(async () => {
    setLoading(true);
    try {
      // 实际数据获取逻辑由具体组件实现
      // 这里触发刷新事件
      config.onLoad?.();
    } catch (err) {
      const embedError: EmbedError = {
        code: 'DATA_ERROR',
        message: '数据刷新失败',
        originalError: err instanceof Error ? err : new Error(String(err)),
      };
      setError(embedError);
      config.onError?.(embedError);
    } finally {
      setLoading(false);
    }
  }, [config]);

  // 设置过滤器
  const setFilter = useCallback((filterId: string, value: FilterValue) => {
    setFilterState(prev => ({
      ...prev,
      [filterId]: {
        id: filterId,
        value,
        applied: true,
      },
    }));

    config.onInteract?.({
      type: 'filter_change',
      timestamp: Date.now(),
      payload: {
        filterChange: {
          filterId,
          newValue: value,
        },
      },
    });
  }, [config.onInteract]);

  // 清除过滤器
  const clearFilters = useCallback(() => {
    setFilterState({});
    refresh();
  }, [refresh]);

  // 自动刷新
  useEffect(() => {
    if (config.autoRefresh && config.refreshInterval && initialized) {
      refreshTimerRef.current = setInterval(refresh, config.refreshInterval);

      return () => {
        if (refreshTimerRef.current) {
          clearInterval(refreshTimerRef.current);
        }
      };
    }
  }, [config.autoRefresh, config.refreshInterval, initialized, refresh]);

  return {
    loading,
    error,
    data,
    initialized,
    refresh,
    setFilter,
    clearFilters,
    filterState,
    theme,
    authHandler: authHandlerRef.current!,
    rlsPolicies,
  };
}

// ============================================================================
// useDashboardEmbed - Dashboard 嵌入 Hook
// ============================================================================

export interface UseDashboardEmbedReturn extends UseEmbedStateReturn {
  /** Dashboard 配置 */
  dashboardConfig: DashboardEmbedConfig;
  /** 是否显示过滤器 */
  showFilters: boolean;
  /** 允许全屏 */
  allowFullscreen: boolean;
  /** 允许导出 */
  allowExport: boolean;
  /** 隐藏的 Widget */
  hiddenWidgets: string[];
}

/**
 * Dashboard 嵌入 Hook
 */
export function useDashboardEmbed(config: DashboardEmbedConfig): UseDashboardEmbedReturn {
  const normalizedConfig = useMemo(
    () => normalizeDashboardConfig(config),
    [config]
  );

  const embedState = useEmbedState({ config: normalizedConfig });

  return {
    ...embedState,
    dashboardConfig: normalizedConfig,
    showFilters: normalizedConfig.showFilters,
    allowFullscreen: normalizedConfig.allowFullscreen,
    allowExport: normalizedConfig.allowExport,
    hiddenWidgets: normalizedConfig.hiddenWidgets,
  };
}

// ============================================================================
// useChartEmbed - Chart 嵌入 Hook
// ============================================================================

export interface UseChartEmbedReturn extends UseEmbedStateReturn {
  /** Chart 配置 */
  chartConfig: ChartEmbedConfig;
  /** 是否显示工具栏 */
  showToolbar: boolean;
  /** 允许钻取 */
  allowDrillDown: boolean;
}

/**
 * Chart 嵌入 Hook
 */
export function useChartEmbed(config: ChartEmbedConfig): UseChartEmbedReturn {
  const normalizedConfig = useMemo(
    () => normalizeChartConfig(config),
    [config]
  );

  const embedState = useEmbedState({ config: normalizedConfig });

  return {
    ...embedState,
    chartConfig: normalizedConfig,
    showToolbar: normalizedConfig.showToolbar,
    allowDrillDown: normalizedConfig.allowDrillDown,
  };
}

// ============================================================================
// useTableEmbed - Table 嵌入 Hook
// ============================================================================

export interface UseTableEmbedReturn extends UseEmbedStateReturn {
  /** Table 配置 */
  tableConfig: TableEmbedConfig;
  /** 允许排序 */
  allowSort: boolean;
  /** 允许筛选 */
  allowFilter: boolean;
  /** 允许导出 */
  allowExport: boolean;
}

/**
 * Table 嵌入 Hook
 */
export function useTableEmbed(config: TableEmbedConfig): UseTableEmbedReturn {
  const normalizedConfig = useMemo(
    () => normalizeTableConfig(config),
    [config]
  );

  const embedState = useEmbedState({ config: normalizedConfig });

  return {
    ...embedState,
    tableConfig: normalizedConfig,
    allowSort: normalizedConfig.allowSort,
    allowFilter: normalizedConfig.allowFilter,
    allowExport: normalizedConfig.allowExport,
  };
}

// ============================================================================
// useTheme - 主题 Hook
// ============================================================================

/**
 * 主题 Hook
 */
export function useTheme(config?: EmbedConfigBase['theme']) {
  const [theme, setTheme] = useState(() => resolveTheme(config));

  useEffect(() => {
    setTheme(resolveTheme(config));
  }, [config]);

  // 监听系统主题变化
  useEffect(() => {
    if (config?.mode === 'auto' && typeof window !== 'undefined') {
      const mediaQuery = window.matchMedia('(prefers-color-scheme: dark)');

      const handler = () => {
        setTheme(resolveTheme(config));
      };

      mediaQuery.addEventListener('change', handler);
      return () => mediaQuery.removeEventListener('change', handler);
    }
  }, [config?.mode]);

  return theme;
}

// ============================================================================
// useInteractionHandler - 交互处理 Hook
// ============================================================================

/**
 * 交互处理 Hook
 */
export function useInteractionHandler(
  onInteract?: (event: InteractionEvent) => void
) {
  const handleClick = useCallback(
    (widgetId: string, data: unknown) => {
      onInteract?.({
        type: 'click',
        widgetId,
        timestamp: Date.now(),
        payload: {
          rawData: data,
        },
      });
    },
    [onInteract]
  );

  const handleDrillDown = useCallback(
    (widgetId: string, dimension: string, value: unknown, path: unknown[]) => {
      onInteract?.({
        type: 'drill_down',
        widgetId,
        timestamp: Date.now(),
        payload: {
          drillInfo: {
            level: path.length,
            dimension,
            value,
            path: path as Array<{ dimension: string; value: unknown }>,
          },
        },
      });
    },
    [onInteract]
  );

  const handleSelect = useCallback(
    (widgetId: string, points: unknown[]) => {
      onInteract?.({
        type: 'select',
        widgetId,
        timestamp: Date.now(),
        payload: {
          selectedPoints: points as any[],
        },
      });
    },
    [onInteract]
  );

  return {
    handleClick,
    handleDrillDown,
    handleSelect,
  };
}
