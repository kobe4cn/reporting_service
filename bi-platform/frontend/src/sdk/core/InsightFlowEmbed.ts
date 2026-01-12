/**
 * InsightFlow 嵌入核心类
 * 提供嵌入式分析的核心功能和统一入口
 */

import type {
  InsightFlowSDKConfig,
  EmbedConfigBase,
  DashboardEmbedConfig,
  ChartEmbedConfig,
  TableEmbedConfig,
  EmbedError,
  EmbedInstance,
  DashboardInstance,
  InteractionEvent,
  InteractionEventType,
  FilterValue,
  FilterState,
  RLSPolicy,
  VanillaDashboardOptions,
  VanillaChartOptions,
  VanillaTableOptions,
} from '../types';

import {
  embedConfigManager,
  validateDashboardConfig,
  validateChartConfig,
  validateTableConfig,
  normalizeDashboardConfig,
  normalizeChartConfig,
  normalizeTableConfig,
  DEFAULT_BASE_URL,
} from './EmbedConfig';

import {
  AuthHandler,
  createAuthHandler,
  getAuthHandler,
} from './AuthHandler';

import {
  ThemeProvider,
  createThemeProvider,
  getThemeProvider,
} from './ThemeProvider';

// ============================================================================
// 事件发射器
// ============================================================================

type EventCallback<T = unknown> = (data: T) => void;

/**
 * 简单的事件发射器
 */
class EventEmitter<Events extends object> {
  private listeners = new Map<keyof Events, Set<EventCallback<unknown>>>();

  on<K extends keyof Events>(event: K, callback: EventCallback<Events[K]>): void {
    if (!this.listeners.has(event)) {
      this.listeners.set(event, new Set());
    }
    this.listeners.get(event)!.add(callback as EventCallback<unknown>);
  }

  off<K extends keyof Events>(event: K, callback?: EventCallback<Events[K]>): void {
    if (!callback) {
      this.listeners.delete(event);
    } else {
      this.listeners.get(event)?.delete(callback as EventCallback<unknown>);
    }
  }

  emit<K extends keyof Events>(event: K, data: Events[K]): void {
    this.listeners.get(event)?.forEach(callback => callback(data));
  }

  removeAllListeners(): void {
    this.listeners.clear();
  }
}

// ============================================================================
// 基础嵌入实例
// ============================================================================

interface EmbedEvents {
  load: void;
  error: EmbedError;
  interact: InteractionEvent;
  destroy: void;
}

/**
 * 基础嵌入实例实现
 * 使用组合而非继承 EventEmitter，避免方法签名冲突
 */
abstract class BaseEmbedInstance implements EmbedInstance {
  readonly id: string;
  protected _initialized = false;
  protected config: EmbedConfigBase;
  protected authHandler: AuthHandler;
  protected themeProvider: ThemeProvider;
  protected container: HTMLElement | null = null;
  protected filterStates = new Map<string, FilterState>();
  protected refreshTimer: ReturnType<typeof setInterval> | null = null;
  protected eventEmitter = new EventEmitter<EmbedEvents>();

  constructor(
    id: string,
    config: EmbedConfigBase,
    container?: HTMLElement
  ) {
    this.id = id;
    this.config = config;
    this.container = container ?? null;

    // 创建认证处理器
    this.authHandler = createAuthHandler({
      onAuthError: (error) => this.handleError(error),
    });

    // 设置令牌
    const tokenError = this.authHandler.setToken(config.token);
    if (tokenError) {
      this.handleError(tokenError);
    }

    // 创建主题提供者
    this.themeProvider = createThemeProvider(config.theme, id);
  }

  get initialized(): boolean {
    return this._initialized;
  }

  /**
   * 初始化实例
   */
  protected async initialize(): Promise<void> {
    if (this._initialized) {
      return;
    }

    try {
      // 应用主题
      this.themeProvider.applyStyles();

      // 设置自动刷新
      if (this.config.autoRefresh && this.config.refreshInterval) {
        this.startAutoRefresh(this.config.refreshInterval);
      }

      this._initialized = true;
      this.config.onLoad?.();
      this.eventEmitter.emit('load', undefined);
    } catch (error) {
      this.handleError({
        code: 'RENDER_ERROR',
        message: '初始化失败',
        originalError: error instanceof Error ? error : new Error(String(error)),
      });
    }
  }

  /**
   * 刷新数据
   */
  abstract refresh(): Promise<void>;

  /**
   * 销毁实例
   */
  destroy(): void {
    this.stopAutoRefresh();
    this.themeProvider.destroy();
    this.authHandler.destroy();
    this.eventEmitter.removeAllListeners();

    if (this.container) {
      this.container.innerHTML = '';
    }

    embedConfigManager.removeInstance(this.id);
    this.eventEmitter.emit('destroy', undefined);
  }

  /**
   * 更新配置
   */
  updateConfig(config: Partial<EmbedConfigBase>): void {
    this.config = { ...this.config, ...config };

    if (config.theme) {
      this.themeProvider.updateConfig(config.theme);
    }

    if (config.token) {
      this.authHandler.setToken(config.token);
    }

    if (config.autoRefresh !== undefined || config.refreshInterval !== undefined) {
      this.stopAutoRefresh();
      if (this.config.autoRefresh && this.config.refreshInterval) {
        this.startAutoRefresh(this.config.refreshInterval);
      }
    }

    embedConfigManager.updateInstanceConfig(this.id, config);
  }

  /**
   * 设置过滤器
   */
  setFilter(filterId: string, value: FilterValue): void {
    const previousState = this.filterStates.get(filterId);
    this.filterStates.set(filterId, {
      id: filterId,
      value,
      applied: true,
    });

    // 触发交互事件
    this.handleInteraction({
      type: 'filter_change',
      timestamp: Date.now(),
      payload: {
        filterChange: {
          filterId,
          previousValue: previousState?.value,
          newValue: value,
        },
      },
    });
  }

  /**
   * 清除过滤器
   */
  clearFilters(): void {
    this.filterStates.clear();
    this.refresh();
  }

  /**
   * 获取过滤器状态
   */
  getFilterState(): Record<string, FilterState> {
    const result: Record<string, FilterState> = {};
    this.filterStates.forEach((state, id) => {
      result[id] = state;
    });
    return result;
  }

  /**
   * 导出数据
   */
  async exportData(format: 'csv' | 'xlsx'): Promise<Blob> {
    throw new Error('Not implemented');
  }

  /**
   * 导出图片
   */
  async exportImage(format: 'png' | 'pdf'): Promise<Blob> {
    throw new Error('Not implemented');
  }

  /**
   * 进入全屏
   */
  enterFullscreen(): void {
    if (this.container && this.container.requestFullscreen) {
      this.container.requestFullscreen();
      this.handleInteraction({
        type: 'fullscreen_enter',
        timestamp: Date.now(),
        payload: {},
      });
    }
  }

  /**
   * 退出全屏
   */
  exitFullscreen(): void {
    if (document.fullscreenElement) {
      document.exitFullscreen();
      this.handleInteraction({
        type: 'fullscreen_exit',
        timestamp: Date.now(),
        payload: {},
      });
    }
  }

  /**
   * 添加交互事件监听
   * 使用不同的方法名避免与 EventEmitter 的 on/off 冲突
   */
  onInteraction(event: InteractionEventType, handler: (event: InteractionEvent) => void): void {
    this.eventEmitter.on('interact', (e) => {
      if (e.type === event) {
        handler(e);
      }
    });
  }

  /**
   * 移除交互事件监听
   */
  offInteraction(event: InteractionEventType, _handler?: (event: InteractionEvent) => void): void {
    // 简化实现，移除所有该事件的监听器
    this.eventEmitter.off('interact');
  }

  // EmbedInstance 接口实现
  on(event: InteractionEventType, handler: (event: InteractionEvent) => void): void {
    this.onInteraction(event, handler);
  }

  off(event: InteractionEventType, handler?: (event: InteractionEvent) => void): void {
    this.offInteraction(event, handler);
  }

  /**
   * 处理交互事件
   */
  protected handleInteraction(event: InteractionEvent): void {
    this.config.onInteract?.(event);
    this.eventEmitter.emit('interact', event);
  }

  /**
   * 处理错误
   */
  protected handleError(error: EmbedError): void {
    this.config.onError?.(error);
    this.eventEmitter.emit('error', error);
  }

  /**
   * 开始自动刷新
   */
  protected startAutoRefresh(interval: number): void {
    this.stopAutoRefresh();
    this.refreshTimer = setInterval(() => {
      this.refresh();
    }, interval);
  }

  /**
   * 停止自动刷新
   */
  protected stopAutoRefresh(): void {
    if (this.refreshTimer) {
      clearInterval(this.refreshTimer);
      this.refreshTimer = null;
    }
  }

  /**
   * 构建 API 请求 URL
   */
  protected buildApiUrl(path: string): string {
    const baseUrl = embedConfigManager.getBaseUrl();
    return `${baseUrl}${path}`;
  }

  /**
   * 执行 API 请求
   */
  protected async fetchApi<T>(
    path: string,
    options?: RequestInit
  ): Promise<T> {
    const url = this.buildApiUrl(path);
    const headers = {
      ...this.authHandler.getAuthHeaders(),
      'Content-Type': 'application/json',
      ...(options?.headers ?? {}),
    };

    try {
      const response = await fetch(url, {
        ...options,
        headers,
      });

      if (!response.ok) {
        const errorData = await response.json().catch(() => ({}));
        throw {
          code: response.status === 401 ? 'UNAUTHORIZED' :
                response.status === 403 ? 'PERMISSION_DENIED' :
                response.status === 404 ? 'RESOURCE_NOT_FOUND' :
                'API_ERROR',
          message: errorData.message ?? `请求失败: ${response.status}`,
          details: errorData,
        } as EmbedError;
      }

      return response.json();
    } catch (error) {
      if ((error as EmbedError).code) {
        throw error;
      }
      throw {
        code: 'NETWORK_ERROR',
        message: '网络请求失败',
        originalError: error instanceof Error ? error : new Error(String(error)),
      } as EmbedError;
    }
  }

  /**
   * 获取合并后的 RLS 策略
   */
  protected getRLSPolicies(): RLSPolicy[] {
    return this.authHandler.mergeRLSContext(this.config.rlsContext);
  }
}

// ============================================================================
// InsightFlowEmbed 主类
// ============================================================================

/**
 * InsightFlow 嵌入 SDK 主类
 */
export class InsightFlowEmbed {
  private static instance: InsightFlowEmbed | null = null;
  private initialized = false;
  private instances = new Map<string, EmbedInstance>();
  private authHandler: AuthHandler;
  private themeProvider: ThemeProvider;

  private constructor() {
    this.authHandler = getAuthHandler();
    this.themeProvider = getThemeProvider();
  }

  /**
   * 获取单例实例
   */
  static getInstance(): InsightFlowEmbed {
    if (!InsightFlowEmbed.instance) {
      InsightFlowEmbed.instance = new InsightFlowEmbed();
    }
    return InsightFlowEmbed.instance;
  }

  /**
   * 初始化 SDK
   */
  init(config: InsightFlowSDKConfig): EmbedError | null {
    const error = embedConfigManager.initialize(config);
    if (error) {
      return error;
    }

    const tokenError = this.authHandler.setToken(config.token);
    if (tokenError) {
      return tokenError;
    }

    this.initialized = true;
    return null;
  }

  /**
   * 检查是否已初始化
   */
  isInitialized(): boolean {
    return this.initialized;
  }

  /**
   * 嵌入 Dashboard（Vanilla JS）
   */
  async embedDashboard(options: VanillaDashboardOptions): Promise<DashboardInstance> {
    const container = this.resolveContainer(options.container);
    if (!container) {
      throw {
        code: 'CONFIG_ERROR',
        message: '找不到容器元素',
      } as EmbedError;
    }

    const config: DashboardEmbedConfig = {
      token: options.token,
      dashboardId: options.dashboardId,
      theme: options.theme,
      onLoad: options.onLoad,
      onError: options.onError,
      onInteract: options.onInteract,
      rlsContext: options.rlsContext,
      whiteLabel: options.whiteLabel,
      responsive: options.responsive,
      autoRefresh: options.autoRefresh,
      refreshInterval: options.refreshInterval,
      initialFilters: options.initialFilters,
      showFilters: options.showFilters,
      allowFullscreen: options.allowFullscreen,
      allowExport: options.allowExport,
      hiddenWidgets: options.hiddenWidgets,
      layoutMode: options.layoutMode,
    };

    const error = validateDashboardConfig(config);
    if (error) {
      throw error;
    }

    const normalizedConfig = normalizeDashboardConfig(config);
    const instanceId = `dashboard-${normalizedConfig.dashboardId}-${Date.now()}`;

    // 创建简化的实例（实际渲染由框架组件处理）
    const instance = this.createDashboardInstance(instanceId, normalizedConfig, container);
    this.instances.set(instanceId, instance);
    embedConfigManager.registerInstance(instanceId, normalizedConfig);

    return instance;
  }

  /**
   * 嵌入 Chart（Vanilla JS）
   */
  async embedChart(options: VanillaChartOptions): Promise<EmbedInstance> {
    const container = this.resolveContainer(options.container);
    if (!container) {
      throw {
        code: 'CONFIG_ERROR',
        message: '找不到容器元素',
      } as EmbedError;
    }

    const config: ChartEmbedConfig = {
      token: options.token,
      chartId: options.chartId,
      widgetId: options.widgetId,
      datasetId: options.datasetId,
      chartConfig: options.chartConfig,
      theme: options.theme,
      onLoad: options.onLoad,
      onError: options.onError,
      onInteract: options.onInteract,
      rlsContext: options.rlsContext,
      whiteLabel: options.whiteLabel,
      responsive: options.responsive,
      autoRefresh: options.autoRefresh,
      refreshInterval: options.refreshInterval,
      height: options.height,
      width: options.width,
      showToolbar: options.showToolbar,
      allowDrillDown: options.allowDrillDown,
    };

    const error = validateChartConfig(config);
    if (error) {
      throw error;
    }

    const normalizedConfig = normalizeChartConfig(config);
    const instanceId = `chart-${config.chartId ?? config.widgetId ?? config.datasetId}-${Date.now()}`;

    const instance = this.createChartInstance(instanceId, normalizedConfig, container);
    this.instances.set(instanceId, instance);
    embedConfigManager.registerInstance(instanceId, normalizedConfig);

    return instance;
  }

  /**
   * 嵌入 Table（Vanilla JS）
   */
  async embedTable(options: VanillaTableOptions): Promise<EmbedInstance> {
    const container = this.resolveContainer(options.container);
    if (!container) {
      throw {
        code: 'CONFIG_ERROR',
        message: '找不到容器元素',
      } as EmbedError;
    }

    const config: TableEmbedConfig = {
      token: options.token,
      tableId: options.tableId,
      widgetId: options.widgetId,
      datasetId: options.datasetId,
      columns: options.columns,
      theme: options.theme,
      onLoad: options.onLoad,
      onError: options.onError,
      onInteract: options.onInteract,
      rlsContext: options.rlsContext,
      whiteLabel: options.whiteLabel,
      responsive: options.responsive,
      autoRefresh: options.autoRefresh,
      refreshInterval: options.refreshInterval,
      pagination: options.pagination,
      allowSort: options.allowSort,
      allowFilter: options.allowFilter,
      allowExport: options.allowExport,
      height: options.height,
    };

    const error = validateTableConfig(config);
    if (error) {
      throw error;
    }

    const normalizedConfig = normalizeTableConfig(config);
    const instanceId = `table-${config.tableId ?? config.widgetId ?? config.datasetId}-${Date.now()}`;

    const instance = this.createTableInstance(instanceId, normalizedConfig, container);
    this.instances.set(instanceId, instance);
    embedConfigManager.registerInstance(instanceId, normalizedConfig);

    return instance;
  }

  /**
   * 获取实例
   */
  getInstance(instanceId: string): EmbedInstance | undefined {
    return this.instances.get(instanceId);
  }

  /**
   * 获取所有实例
   */
  getAllInstances(): EmbedInstance[] {
    return Array.from(this.instances.values());
  }

  /**
   * 销毁实例
   */
  destroyInstance(instanceId: string): void {
    const instance = this.instances.get(instanceId);
    if (instance) {
      instance.destroy();
      this.instances.delete(instanceId);
    }
  }

  /**
   * 销毁所有实例
   */
  destroyAll(): void {
    this.instances.forEach(instance => instance.destroy());
    this.instances.clear();
  }

  /**
   * 完全清理 SDK
   */
  cleanup(): void {
    this.destroyAll();
    embedConfigManager.clear();
    this.authHandler.destroy();
    this.themeProvider.destroy();
    this.initialized = false;
    InsightFlowEmbed.instance = null;
  }

  /**
   * 解析容器元素
   */
  private resolveContainer(container: string | HTMLElement): HTMLElement | null {
    if (typeof container === 'string') {
      return document.querySelector(container);
    }
    return container;
  }

  /**
   * 创建 Dashboard 实例
   */
  private createDashboardInstance(
    id: string,
    config: DashboardEmbedConfig,
    container: HTMLElement
  ): DashboardInstance {
    // 创建包装器 - 实际的 React 渲染由 React 组件处理
    const wrapper = document.createElement('div');
    wrapper.id = id;
    wrapper.className = 'insightflow-embed insightflow-dashboard';
    wrapper.style.width = '100%';
    wrapper.style.height = '100%';
    container.appendChild(wrapper);

    // 触发 React 渲染事件
    const event = new CustomEvent('insightflow:mount', {
      detail: { type: 'dashboard', id, config, container: wrapper },
    });
    window.dispatchEvent(event);

    // 返回代理实例
    return {
      id,
      initialized: true,
      refresh: async () => {
        window.dispatchEvent(new CustomEvent('insightflow:refresh', { detail: { id } }));
      },
      destroy: () => {
        window.dispatchEvent(new CustomEvent('insightflow:unmount', { detail: { id } }));
        wrapper.remove();
      },
      updateConfig: (updates) => {
        window.dispatchEvent(new CustomEvent('insightflow:update', { detail: { id, updates } }));
      },
      setFilter: (filterId, value) => {
        window.dispatchEvent(new CustomEvent('insightflow:filter', {
          detail: { id, filterId, value },
        }));
      },
      clearFilters: () => {
        window.dispatchEvent(new CustomEvent('insightflow:clearFilters', { detail: { id } }));
      },
      getFilterState: () => ({}),
      exportData: async () => new Blob(),
      exportImage: async () => new Blob(),
      enterFullscreen: () => {
        wrapper.requestFullscreen?.();
      },
      exitFullscreen: () => {
        document.exitFullscreen?.();
      },
      on: () => {},
      off: () => {},
      getWidget: () => null,
      getWidgetIds: () => [],
      refreshWidget: async () => {},
    };
  }

  /**
   * 创建 Chart 实例
   */
  private createChartInstance(
    id: string,
    config: ChartEmbedConfig,
    container: HTMLElement
  ): EmbedInstance {
    const wrapper = document.createElement('div');
    wrapper.id = id;
    wrapper.className = 'insightflow-embed insightflow-chart';
    wrapper.style.width = config.width as string;
    wrapper.style.height = config.height as string;
    container.appendChild(wrapper);

    const event = new CustomEvent('insightflow:mount', {
      detail: { type: 'chart', id, config, container: wrapper },
    });
    window.dispatchEvent(event);

    return {
      id,
      initialized: true,
      refresh: async () => {
        window.dispatchEvent(new CustomEvent('insightflow:refresh', { detail: { id } }));
      },
      destroy: () => {
        window.dispatchEvent(new CustomEvent('insightflow:unmount', { detail: { id } }));
        wrapper.remove();
      },
      updateConfig: (updates) => {
        window.dispatchEvent(new CustomEvent('insightflow:update', { detail: { id, updates } }));
      },
      setFilter: (filterId, value) => {
        window.dispatchEvent(new CustomEvent('insightflow:filter', {
          detail: { id, filterId, value },
        }));
      },
      clearFilters: () => {
        window.dispatchEvent(new CustomEvent('insightflow:clearFilters', { detail: { id } }));
      },
      getFilterState: () => ({}),
      exportData: async () => new Blob(),
      exportImage: async () => new Blob(),
      enterFullscreen: () => wrapper.requestFullscreen?.(),
      exitFullscreen: () => document.exitFullscreen?.(),
      on: () => {},
      off: () => {},
    };
  }

  /**
   * 创建 Table 实例
   */
  private createTableInstance(
    id: string,
    config: TableEmbedConfig,
    container: HTMLElement
  ): EmbedInstance {
    const wrapper = document.createElement('div');
    wrapper.id = id;
    wrapper.className = 'insightflow-embed insightflow-table';
    wrapper.style.width = '100%';
    wrapper.style.height = config.height as string;
    container.appendChild(wrapper);

    const event = new CustomEvent('insightflow:mount', {
      detail: { type: 'table', id, config, container: wrapper },
    });
    window.dispatchEvent(event);

    return {
      id,
      initialized: true,
      refresh: async () => {
        window.dispatchEvent(new CustomEvent('insightflow:refresh', { detail: { id } }));
      },
      destroy: () => {
        window.dispatchEvent(new CustomEvent('insightflow:unmount', { detail: { id } }));
        wrapper.remove();
      },
      updateConfig: (updates) => {
        window.dispatchEvent(new CustomEvent('insightflow:update', { detail: { id, updates } }));
      },
      setFilter: (filterId, value) => {
        window.dispatchEvent(new CustomEvent('insightflow:filter', {
          detail: { id, filterId, value },
        }));
      },
      clearFilters: () => {
        window.dispatchEvent(new CustomEvent('insightflow:clearFilters', { detail: { id } }));
      },
      getFilterState: () => ({}),
      exportData: async () => new Blob(),
      exportImage: async () => new Blob(),
      enterFullscreen: () => wrapper.requestFullscreen?.(),
      exitFullscreen: () => document.exitFullscreen?.(),
      on: () => {},
      off: () => {},
    };
  }
}

// ============================================================================
// 便捷导出
// ============================================================================

/**
 * 获取 InsightFlow 实例
 */
export function getInsightFlow(): InsightFlowEmbed {
  return InsightFlowEmbed.getInstance();
}

/**
 * 初始化 InsightFlow SDK
 */
export function initInsightFlow(config: InsightFlowSDKConfig): EmbedError | null {
  return InsightFlowEmbed.getInstance().init(config);
}
