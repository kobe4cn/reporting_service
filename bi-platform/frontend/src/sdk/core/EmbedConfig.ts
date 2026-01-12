/**
 * 嵌入配置管理
 * 负责配置的验证、合并和默认值处理
 */

import type {
  InsightFlowSDKConfig,
  EmbedConfigBase,
  DashboardEmbedConfig,
  ChartEmbedConfig,
  TableEmbedConfig,
  EmbedThemeConfig,
  ResponsiveConfig,
  WhiteLabelConfig,
  PaginationConfig,
  BreakpointConfig,
  EmbedError,
} from '../types';

// ============================================================================
// 默认配置常量
// ============================================================================

/** 默认 API 基础 URL */
export const DEFAULT_BASE_URL = '/api/v1';

/** 默认语言 */
export const DEFAULT_LOCALE = 'zh-CN';

/** 默认刷新间隔（5分钟） */
export const DEFAULT_REFRESH_INTERVAL = 5 * 60 * 1000;

/** 默认断点配置 */
export const DEFAULT_BREAKPOINTS: BreakpointConfig = {
  xs: 0,
  sm: 576,
  md: 768,
  lg: 992,
  xl: 1200,
};

/** 默认分页配置 */
export const DEFAULT_PAGINATION: PaginationConfig = {
  enabled: true,
  pageSize: 20,
  pageSizeOptions: [10, 20, 50, 100],
  showQuickJumper: true,
  showTotal: true,
};

/** 默认主题配置 */
export const DEFAULT_THEME_CONFIG: EmbedThemeConfig = {
  mode: 'light',
  fontFamily: '"Amazon Ember", "Helvetica Neue", Roboto, Arial, sans-serif',
  fontSize: {
    small: 12,
    medium: 14,
    large: 16,
    xlarge: 20,
  },
  borderRadius: {
    small: 4,
    medium: 8,
    large: 12,
  },
};

/** 默认响应式配置 */
export const DEFAULT_RESPONSIVE_CONFIG: ResponsiveConfig = {
  breakpoints: DEFAULT_BREAKPOINTS,
  hideOnMobile: [],
  minHeight: 200,
  minWidth: 300,
};

/** 默认白标配置 */
export const DEFAULT_WHITE_LABEL_CONFIG: WhiteLabelConfig = {
  hideBranding: false,
  hidePoweredBy: false,
};

// ============================================================================
// 配置验证函数
// ============================================================================

/**
 * 验证嵌入令牌格式
 * JWT 格式：header.payload.signature
 */
export function validateToken(token: string): boolean {
  if (!token || typeof token !== 'string') {
    return false;
  }
  const parts = token.split('.');
  return parts.length === 3 && parts.every(part => part.length > 0);
}

/**
 * 验证颜色值格式
 */
export function validateColor(color: string): boolean {
  if (!color || typeof color !== 'string') {
    return false;
  }
  // 支持 hex, rgb, rgba, hsl, hsla 格式
  const hexRegex = /^#([A-Fa-f0-9]{3}|[A-Fa-f0-9]{6}|[A-Fa-f0-9]{8})$/;
  const rgbRegex = /^rgba?\(\s*\d{1,3}\s*,\s*\d{1,3}\s*,\s*\d{1,3}\s*(,\s*[\d.]+\s*)?\)$/;
  const hslRegex = /^hsla?\(\s*\d{1,3}\s*,\s*\d{1,3}%\s*,\s*\d{1,3}%\s*(,\s*[\d.]+\s*)?\)$/;
  return hexRegex.test(color) || rgbRegex.test(color) || hslRegex.test(color);
}

/**
 * 验证 URL 格式
 */
export function validateUrl(url: string): boolean {
  if (!url || typeof url !== 'string') {
    return false;
  }
  try {
    // 支持相对路径和绝对路径
    if (url.startsWith('/') || url.startsWith('./')) {
      return true;
    }
    new URL(url);
    return true;
  } catch {
    return false;
  }
}

/**
 * 验证 SDK 配置
 */
export function validateSDKConfig(config: InsightFlowSDKConfig): EmbedError | null {
  if (!config) {
    return {
      code: 'CONFIG_ERROR',
      message: 'SDK 配置不能为空',
    };
  }

  if (!validateToken(config.token)) {
    return {
      code: 'INVALID_TOKEN',
      message: '无效的嵌入令牌格式',
    };
  }

  if (config.baseUrl && !validateUrl(config.baseUrl)) {
    return {
      code: 'CONFIG_ERROR',
      message: '无效的 API 基础 URL',
    };
  }

  return null;
}

/**
 * 验证 Dashboard 嵌入配置
 */
export function validateDashboardConfig(config: DashboardEmbedConfig): EmbedError | null {
  if (!config.dashboardId || typeof config.dashboardId !== 'string') {
    return {
      code: 'CONFIG_ERROR',
      message: 'dashboardId 是必需的',
    };
  }

  if (!validateToken(config.token)) {
    return {
      code: 'INVALID_TOKEN',
      message: '无效的嵌入令牌格式',
    };
  }

  if (config.refreshInterval !== undefined && config.refreshInterval < 10000) {
    return {
      code: 'CONFIG_ERROR',
      message: '刷新间隔不能小于 10 秒',
    };
  }

  return null;
}

/**
 * 验证 Chart 嵌入配置
 */
export function validateChartConfig(config: ChartEmbedConfig): EmbedError | null {
  if (!config.chartId && !config.widgetId && !config.datasetId) {
    return {
      code: 'CONFIG_ERROR',
      message: '必须提供 chartId、widgetId 或 datasetId',
    };
  }

  if (!validateToken(config.token)) {
    return {
      code: 'INVALID_TOKEN',
      message: '无效的嵌入令牌格式',
    };
  }

  return null;
}

/**
 * 验证 Table 嵌入配置
 */
export function validateTableConfig(config: TableEmbedConfig): EmbedError | null {
  if (!config.tableId && !config.widgetId && !config.datasetId) {
    return {
      code: 'CONFIG_ERROR',
      message: '必须提供 tableId、widgetId 或 datasetId',
    };
  }

  if (!validateToken(config.token)) {
    return {
      code: 'INVALID_TOKEN',
      message: '无效的嵌入令牌格式',
    };
  }

  return null;
}

// ============================================================================
// 配置合并函数
// ============================================================================

/**
 * 深度合并对象
 */
export function deepMerge<T extends object>(target: T, source: Partial<T>): T {
  const result = { ...target };

  for (const key in source) {
    if (Object.prototype.hasOwnProperty.call(source, key)) {
      const sourceValue = source[key];
      const targetValue = target[key];

      if (
        sourceValue !== null &&
        typeof sourceValue === 'object' &&
        !Array.isArray(sourceValue) &&
        targetValue !== null &&
        typeof targetValue === 'object' &&
        !Array.isArray(targetValue)
      ) {
        result[key] = deepMerge(
          targetValue as Record<string, unknown>,
          sourceValue as Record<string, unknown>
        ) as T[typeof key];
      } else if (sourceValue !== undefined) {
        result[key] = sourceValue as T[typeof key];
      }
    }
  }

  return result;
}

/**
 * 合并主题配置
 */
export function mergeThemeConfig(
  userTheme?: EmbedThemeConfig
): EmbedThemeConfig {
  if (!userTheme) {
    return { ...DEFAULT_THEME_CONFIG };
  }
  return deepMerge(DEFAULT_THEME_CONFIG, userTheme);
}

/**
 * 合并响应式配置
 */
export function mergeResponsiveConfig(
  userConfig?: ResponsiveConfig
): ResponsiveConfig {
  if (!userConfig) {
    return { ...DEFAULT_RESPONSIVE_CONFIG };
  }
  return deepMerge(DEFAULT_RESPONSIVE_CONFIG, userConfig);
}

/**
 * 合并白标配置
 */
export function mergeWhiteLabelConfig(
  userConfig?: WhiteLabelConfig
): WhiteLabelConfig {
  if (!userConfig) {
    return { ...DEFAULT_WHITE_LABEL_CONFIG };
  }
  return deepMerge(DEFAULT_WHITE_LABEL_CONFIG, userConfig);
}

/**
 * 合并分页配置
 */
export function mergePaginationConfig(
  userConfig?: PaginationConfig
): PaginationConfig {
  if (!userConfig) {
    return { ...DEFAULT_PAGINATION };
  }
  return deepMerge(DEFAULT_PAGINATION, userConfig);
}

// ============================================================================
// 配置转换函数
// ============================================================================

/**
 * 标准化 Dashboard 配置
 */
export function normalizeDashboardConfig(
  config: DashboardEmbedConfig
): Required<Omit<DashboardEmbedConfig, 'onLoad' | 'onError' | 'onInteract'>> &
  Pick<DashboardEmbedConfig, 'onLoad' | 'onError' | 'onInteract'> {
  return {
    ...config,
    theme: mergeThemeConfig(config.theme),
    responsive: mergeResponsiveConfig(config.responsive),
    whiteLabel: mergeWhiteLabelConfig(config.whiteLabel),
    rlsContext: config.rlsContext ?? {},
    initialFilters: config.initialFilters ?? {},
    showFilters: config.showFilters ?? true,
    allowFullscreen: config.allowFullscreen ?? true,
    allowExport: config.allowExport ?? true,
    hiddenWidgets: config.hiddenWidgets ?? [],
    layoutMode: config.layoutMode ?? 'responsive',
    autoRefresh: config.autoRefresh ?? false,
    refreshInterval: config.refreshInterval ?? DEFAULT_REFRESH_INTERVAL,
  };
}

/**
 * 标准化 Chart 配置
 */
export function normalizeChartConfig(
  config: ChartEmbedConfig
): Required<Omit<ChartEmbedConfig, 'onLoad' | 'onError' | 'onInteract' | 'chartConfig' | 'chartId' | 'widgetId' | 'datasetId'>> &
  Pick<ChartEmbedConfig, 'onLoad' | 'onError' | 'onInteract' | 'chartConfig' | 'chartId' | 'widgetId' | 'datasetId'> {
  return {
    ...config,
    theme: mergeThemeConfig(config.theme),
    responsive: mergeResponsiveConfig(config.responsive),
    whiteLabel: mergeWhiteLabelConfig(config.whiteLabel),
    rlsContext: config.rlsContext ?? {},
    height: config.height ?? '100%',
    width: config.width ?? '100%',
    showToolbar: config.showToolbar ?? false,
    allowDrillDown: config.allowDrillDown ?? true,
    autoRefresh: config.autoRefresh ?? false,
    refreshInterval: config.refreshInterval ?? DEFAULT_REFRESH_INTERVAL,
  };
}

/**
 * 标准化 Table 配置
 */
export function normalizeTableConfig(
  config: TableEmbedConfig
): Required<Omit<TableEmbedConfig, 'onLoad' | 'onError' | 'onInteract' | 'columns' | 'tableId' | 'widgetId' | 'datasetId'>> &
  Pick<TableEmbedConfig, 'onLoad' | 'onError' | 'onInteract' | 'columns' | 'tableId' | 'widgetId' | 'datasetId'> {
  return {
    ...config,
    theme: mergeThemeConfig(config.theme),
    responsive: mergeResponsiveConfig(config.responsive),
    whiteLabel: mergeWhiteLabelConfig(config.whiteLabel),
    rlsContext: config.rlsContext ?? {},
    pagination: mergePaginationConfig(config.pagination),
    allowSort: config.allowSort ?? true,
    allowFilter: config.allowFilter ?? true,
    allowExport: config.allowExport ?? true,
    height: config.height ?? '100%',
    autoRefresh: config.autoRefresh ?? false,
    refreshInterval: config.refreshInterval ?? DEFAULT_REFRESH_INTERVAL,
  };
}

// ============================================================================
// EmbedConfigManager 类
// ============================================================================

/**
 * 嵌入配置管理器
 * 管理 SDK 全局配置和实例配置
 */
export class EmbedConfigManager {
  private sdkConfig: InsightFlowSDKConfig | null = null;
  private instanceConfigs: Map<string, EmbedConfigBase> = new Map();

  /**
   * 初始化 SDK 配置
   */
  initialize(config: InsightFlowSDKConfig): EmbedError | null {
    const error = validateSDKConfig(config);
    if (error) {
      return error;
    }

    this.sdkConfig = {
      ...config,
      baseUrl: config.baseUrl ?? DEFAULT_BASE_URL,
      locale: config.locale ?? DEFAULT_LOCALE,
      debug: config.debug ?? false,
    };

    return null;
  }

  /**
   * 获取 SDK 配置
   */
  getSDKConfig(): InsightFlowSDKConfig | null {
    return this.sdkConfig;
  }

  /**
   * 获取 API 基础 URL
   */
  getBaseUrl(): string {
    return this.sdkConfig?.baseUrl ?? DEFAULT_BASE_URL;
  }

  /**
   * 获取嵌入令牌
   */
  getToken(): string | null {
    return this.sdkConfig?.token ?? null;
  }

  /**
   * 注册实例配置
   */
  registerInstance(instanceId: string, config: EmbedConfigBase): void {
    this.instanceConfigs.set(instanceId, config);
  }

  /**
   * 获取实例配置
   */
  getInstanceConfig(instanceId: string): EmbedConfigBase | undefined {
    return this.instanceConfigs.get(instanceId);
  }

  /**
   * 更新实例配置
   */
  updateInstanceConfig(instanceId: string, updates: Partial<EmbedConfigBase>): void {
    const existing = this.instanceConfigs.get(instanceId);
    if (existing) {
      this.instanceConfigs.set(instanceId, { ...existing, ...updates });
    }
  }

  /**
   * 移除实例配置
   */
  removeInstance(instanceId: string): void {
    this.instanceConfigs.delete(instanceId);
  }

  /**
   * 清理所有配置
   */
  clear(): void {
    this.sdkConfig = null;
    this.instanceConfigs.clear();
  }

  /**
   * 是否处于调试模式
   */
  isDebugMode(): boolean {
    return this.sdkConfig?.debug ?? false;
  }
}

// 单例实例
export const embedConfigManager = new EmbedConfigManager();
