/**
 * Vanilla JS 嵌入脚本
 * 提供无框架依赖的嵌入支持
 */

import type {
  VanillaDashboardOptions,
  VanillaChartOptions,
  VanillaTableOptions,
  EmbedInstance,
  DashboardInstance,
  EmbedError,
  InteractionEvent,
  FilterValue,
  FilterState,
  InsightFlowSDKConfig,
} from '../types';
import {
  embedConfigManager,
  validateDashboardConfig,
  validateChartConfig,
  validateTableConfig,
  normalizeDashboardConfig,
  normalizeChartConfig,
  normalizeTableConfig,
} from '../core/EmbedConfig';
import { AuthHandler, createAuthHandler } from '../core/AuthHandler';
import {
  ThemeProvider,
  createThemeProvider,
  resolveTheme,
  generateThemeStyles,
} from '../core/ThemeProvider';

// ============================================================================
// 工具函数
// ============================================================================

/**
 * 解析容器元素
 */
function resolveContainer(container: string | HTMLElement): HTMLElement | null {
  if (typeof container === 'string') {
    return document.querySelector(container);
  }
  return container;
}

/**
 * 生成唯一 ID
 */
function generateId(): string {
  return `insightflow-${Date.now()}-${Math.random().toString(36).substr(2, 9)}`;
}

/**
 * 创建加载占位符
 */
function createLoadingPlaceholder(theme: ReturnType<typeof resolveTheme>): HTMLElement {
  const loading = document.createElement('div');
  loading.className = 'insightflow-loading';
  loading.style.cssText = `
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    bottom: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    background-color: ${theme.colors.background};
    z-index: 100;
  `;

  const spinner = document.createElement('div');
  spinner.style.cssText = `
    width: 40px;
    height: 40px;
    border: 3px solid ${theme.colors.border};
    border-top-color: ${theme.colors.primary};
    border-radius: 50%;
    animation: insightflow-spin 1s linear infinite;
  `;
  loading.appendChild(spinner);

  return loading;
}

/**
 * 创建错误占位符
 */
function createErrorPlaceholder(
  error: EmbedError,
  theme: ReturnType<typeof resolveTheme>,
  onRetry?: () => void
): HTMLElement {
  const errorDiv = document.createElement('div');
  errorDiv.className = 'insightflow-error';
  errorDiv.style.cssText = `
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    bottom: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    background-color: ${theme.colors.background};
    color: ${theme.colors.error};
    padding: 20px;
    text-align: center;
  `;

  errorDiv.innerHTML = `
    <div style="
      width: 48px;
      height: 48px;
      border-radius: 50%;
      background-color: ${theme.colors.error};
      color: #fff;
      display: flex;
      align-items: center;
      justify-content: center;
      font-size: 24px;
      margin-bottom: 16px;
    ">!</div>
    <h3 style="margin: 0 0 8px; color: ${theme.colors.text};">加载失败</h3>
    <p style="margin: 0 0 16px; color: ${theme.colors.textSecondary};">${error.message}</p>
    <p style="margin: 0; font-size: 12px; color: ${theme.colors.textSecondary};">
      错误代码: ${error.code}
    </p>
  `;

  if (onRetry) {
    const retryBtn = document.createElement('button');
    retryBtn.textContent = '重试';
    retryBtn.style.cssText = `
      margin-top: 16px;
      padding: 6px 12px;
      border-radius: ${theme.borderRadius.small}px;
      border: 1px solid ${theme.colors.border};
      background-color: ${theme.colors.surface};
      color: ${theme.colors.text};
      cursor: pointer;
    `;
    retryBtn.onclick = onRetry;
    errorDiv.appendChild(retryBtn);
  }

  return errorDiv;
}

/**
 * 注入全局样式
 */
function injectGlobalStyles(): void {
  if (document.getElementById('insightflow-global-styles')) {
    return;
  }

  const style = document.createElement('style');
  style.id = 'insightflow-global-styles';
  style.textContent = `
    @keyframes insightflow-spin {
      to { transform: rotate(360deg); }
    }

    .insightflow-embed {
      box-sizing: border-box;
    }

    .insightflow-embed * {
      box-sizing: border-box;
    }
  `;
  document.head.appendChild(style);
}

// ============================================================================
// BaseVanillaEmbed 基类
// ============================================================================

/**
 * Vanilla JS 嵌入基类
 */
abstract class BaseVanillaEmbed implements EmbedInstance {
  readonly id: string;
  protected container: HTMLElement;
  protected wrapper: HTMLElement;
  protected authHandler: AuthHandler;
  protected themeProvider: ThemeProvider;
  protected _initialized = false;
  protected filterStates = new Map<string, FilterState>();
  protected refreshTimer: ReturnType<typeof setInterval> | null = null;
  protected eventListeners = new Map<string, Set<(event: InteractionEvent) => void>>();
  protected config: any;

  constructor(id: string, container: HTMLElement, config: any) {
    this.id = id;
    this.container = container;
    this.config = config;

    // 注入全局样式
    injectGlobalStyles();

    // 创建包装器
    this.wrapper = document.createElement('div');
    this.wrapper.id = id;
    this.wrapper.className = 'insightflow-embed';
    this.wrapper.style.cssText = `
      width: 100%;
      height: 100%;
      position: relative;
      overflow: hidden;
    `;
    this.container.appendChild(this.wrapper);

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
   * 初始化
   */
  protected async initialize(): Promise<void> {
    const theme = this.themeProvider.getTheme();

    // 显示加载
    const loading = createLoadingPlaceholder(theme);
    this.wrapper.appendChild(loading);

    // 应用主题样式
    const styleId = `${this.id}-theme`;
    let styleEl = document.getElementById(styleId) as HTMLStyleElement | null;
    if (!styleEl) {
      styleEl = document.createElement('style');
      styleEl.id = styleId;
      document.head.appendChild(styleEl);
    }
    styleEl.textContent = generateThemeStyles(theme, `#${this.id}`);

    // 应用主题到包装器
    this.wrapper.style.backgroundColor = theme.colors.background;
    this.wrapper.style.fontFamily = theme.typography.fontFamily;
    this.wrapper.style.color = theme.colors.text;
    this.wrapper.style.borderRadius = `${theme.borderRadius.medium}px`;

    try {
      // 子类实现具体渲染逻辑
      await this.render();

      // 移除加载
      loading.remove();

      this._initialized = true;
      this.config.onLoad?.();

      // 设置自动刷新
      if (this.config.autoRefresh && this.config.refreshInterval) {
        this.startAutoRefresh(this.config.refreshInterval);
      }
    } catch (error) {
      loading.remove();
      this.handleError({
        code: 'RENDER_ERROR',
        message: '渲染失败',
        originalError: error instanceof Error ? error : new Error(String(error)),
      });
    }
  }

  /**
   * 渲染内容（子类实现）
   */
  protected abstract render(): Promise<void>;

  /**
   * 刷新数据
   */
  async refresh(): Promise<void> {
    if (!this._initialized) return;

    const theme = this.themeProvider.getTheme();
    const loading = createLoadingPlaceholder(theme);
    loading.style.backgroundColor = 'rgba(255, 255, 255, 0.8)';
    this.wrapper.appendChild(loading);

    try {
      await this.render();
    } finally {
      loading.remove();
    }
  }

  /**
   * 销毁实例
   */
  destroy(): void {
    this.stopAutoRefresh();
    this.themeProvider.destroy();
    this.authHandler.destroy();
    this.eventListeners.clear();

    // 移除样式
    const styleEl = document.getElementById(`${this.id}-theme`);
    if (styleEl) {
      styleEl.remove();
    }

    // 移除 DOM
    this.wrapper.remove();

    embedConfigManager.removeInstance(this.id);
  }

  updateConfig(updates: any): void {
    this.config = { ...this.config, ...updates };

    if (updates.theme) {
      this.themeProvider.updateConfig(updates.theme);
      const theme = this.themeProvider.getTheme();
      const styleEl = document.getElementById(`${this.id}-theme`) as HTMLStyleElement;
      if (styleEl) {
        styleEl.textContent = generateThemeStyles(theme, `#${this.id}`);
      }
    }

    if (updates.token) {
      this.authHandler.setToken(updates.token);
    }
  }

  setFilter(filterId: string, value: FilterValue): void {
    this.filterStates.set(filterId, {
      id: filterId,
      value,
      applied: true,
    });

    this.emitEvent({
      type: 'filter_change',
      timestamp: Date.now(),
      payload: {
        filterChange: {
          filterId,
          newValue: value,
        },
      },
    });
  }

  clearFilters(): void {
    this.filterStates.clear();
    this.refresh();
  }

  getFilterState(): Record<string, FilterState> {
    const result: Record<string, FilterState> = {};
    this.filterStates.forEach((state, id) => {
      result[id] = state;
    });
    return result;
  }

  async exportData(format: 'csv' | 'xlsx'): Promise<Blob> {
    return new Blob();
  }

  async exportImage(format: 'png' | 'pdf'): Promise<Blob> {
    return new Blob();
  }

  enterFullscreen(): void {
    this.wrapper.requestFullscreen?.();
  }

  exitFullscreen(): void {
    document.exitFullscreen?.();
  }

  on(event: string, handler: (event: InteractionEvent) => void): void {
    if (!this.eventListeners.has(event)) {
      this.eventListeners.set(event, new Set());
    }
    this.eventListeners.get(event)!.add(handler);
  }

  off(event: string, handler?: (event: InteractionEvent) => void): void {
    if (!handler) {
      this.eventListeners.delete(event);
    } else {
      this.eventListeners.get(event)?.delete(handler);
    }
  }

  protected emitEvent(event: InteractionEvent): void {
    this.config.onInteract?.(event);
    this.eventListeners.get(event.type)?.forEach(handler => handler(event));
  }

  protected handleError(error: EmbedError): void {
    this.config.onError?.(error);

    const theme = this.themeProvider.getTheme();
    const errorPlaceholder = createErrorPlaceholder(error, theme, () => this.refresh());

    // 清空并显示错误
    this.wrapper.innerHTML = '';
    this.wrapper.appendChild(errorPlaceholder);
  }

  protected startAutoRefresh(interval: number): void {
    this.stopAutoRefresh();
    this.refreshTimer = setInterval(() => this.refresh(), interval);
  }

  protected stopAutoRefresh(): void {
    if (this.refreshTimer) {
      clearInterval(this.refreshTimer);
      this.refreshTimer = null;
    }
  }
}

// ============================================================================
// VanillaDashboardEmbed 类
// ============================================================================

/**
 * Vanilla JS Dashboard 嵌入
 */
class VanillaDashboardEmbed extends BaseVanillaEmbed implements DashboardInstance {
  protected async render(): Promise<void> {
    const theme = this.themeProvider.getTheme();
    const config = normalizeDashboardConfig(this.config);

    this.wrapper.innerHTML = '';

    // Header
    const header = document.createElement('div');
    header.style.cssText = `
      display: flex;
      justify-content: space-between;
      align-items: center;
      padding: 12px 16px;
      border-bottom: 1px solid ${theme.colors.border};
      background-color: ${theme.colors.surface};
    `;

    // 品牌
    if (!config.whiteLabel?.hideBranding) {
      const branding = document.createElement('div');
      branding.style.cssText = `
        display: flex;
        align-items: center;
        gap: 8px;
        font-size: ${theme.typography.fontSize.small}px;
        color: ${theme.colors.textSecondary};
      `;

      if (config.whiteLabel?.logoUrl) {
        const logo = document.createElement('img');
        logo.src = config.whiteLabel.logoUrl;
        logo.style.height = '24px';
        branding.appendChild(logo);
      } else {
        const name = document.createElement('span');
        name.style.cssText = `font-weight: 600; color: ${theme.colors.primary};`;
        name.textContent = config.whiteLabel?.productName ?? 'InsightFlow';
        branding.appendChild(name);
      }

      header.appendChild(branding);
    }

    // 工具栏
    const toolbar = document.createElement('div');
    toolbar.style.cssText = 'display: flex; gap: 8px;';

    const buttonStyle = `
      padding: 6px 12px;
      border-radius: ${theme.borderRadius.small}px;
      border: 1px solid ${theme.colors.border};
      background-color: ${theme.colors.surface};
      color: ${theme.colors.text};
      cursor: pointer;
      font-size: ${theme.typography.fontSize.small}px;
    `;

    const refreshBtn = document.createElement('button');
    refreshBtn.textContent = '刷新';
    refreshBtn.style.cssText = buttonStyle;
    refreshBtn.onclick = () => this.refresh();
    toolbar.appendChild(refreshBtn);

    if (config.allowExport) {
      const exportBtn = document.createElement('button');
      exportBtn.textContent = '导出';
      exportBtn.style.cssText = buttonStyle;
      toolbar.appendChild(exportBtn);
    }

    if (config.allowFullscreen) {
      const fullscreenBtn = document.createElement('button');
      fullscreenBtn.textContent = '全屏';
      fullscreenBtn.style.cssText = buttonStyle;
      fullscreenBtn.onclick = () => this.enterFullscreen();
      toolbar.appendChild(fullscreenBtn);
    }

    header.appendChild(toolbar);
    this.wrapper.appendChild(header);

    // 内容区
    const content = document.createElement('div');
    content.style.cssText = `
      flex: 1;
      padding: 16px;
      overflow: auto;
    `;

    // 占位内容
    const placeholder = document.createElement('div');
    placeholder.style.cssText = `
      display: grid;
      grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
      gap: 16px;
    `;

    const widget = document.createElement('div');
    widget.style.cssText = `
      padding: 20px;
      background-color: ${theme.colors.surface};
      border-radius: ${theme.borderRadius.medium}px;
      border: 1px solid ${theme.colors.border};
      min-height: 200px;
      display: flex;
      align-items: center;
      justify-content: center;
      color: ${theme.colors.textSecondary};
      text-align: center;
    `;
    widget.innerHTML = `
      Dashboard ID: ${config.dashboardId}<br>
      <small>Widget 内容将在这里渲染</small>
    `;
    placeholder.appendChild(widget);

    content.appendChild(placeholder);
    this.wrapper.appendChild(content);

    // Powered by
    if (!config.whiteLabel?.hidePoweredBy) {
      const poweredBy = document.createElement('div');
      poweredBy.style.cssText = `
        position: absolute;
        bottom: 8px;
        right: 12px;
        font-size: 10px;
        color: ${theme.colors.textSecondary};
        opacity: 0.7;
      `;
      poweredBy.textContent = config.whiteLabel?.footerText ?? 'Powered by InsightFlow';
      this.wrapper.appendChild(poweredBy);
    }
  }

  getWidget(widgetId: string): null {
    return null;
  }

  getWidgetIds(): string[] {
    return [];
  }

  async refreshWidget(widgetId: string): Promise<void> {}
}

// ============================================================================
// VanillaChartEmbed 类
// ============================================================================

/**
 * Vanilla JS Chart 嵌入
 */
class VanillaChartEmbed extends BaseVanillaEmbed {
  protected async render(): Promise<void> {
    const theme = this.themeProvider.getTheme();
    const config = normalizeChartConfig(this.config);

    this.wrapper.innerHTML = '';
    this.wrapper.style.width = typeof config.width === 'number' ? `${config.width}px` : config.width;
    this.wrapper.style.height = typeof config.height === 'number' ? `${config.height}px` : config.height;

    // 简单的 SVG 图表
    const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    svg.setAttribute('width', '100%');
    svg.setAttribute('height', '100%');
    svg.setAttribute('viewBox', '0 0 400 200');
    svg.setAttribute('preserveAspectRatio', 'xMidYMid meet');
    svg.style.cssText = 'padding: 16px; box-sizing: border-box;';

    const data = [120, 200, 150, 80, 70, 110, 130];
    const labels = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];

    // 网格线
    for (let i = 0; i < 5; i++) {
      const line = document.createElementNS('http://www.w3.org/2000/svg', 'line');
      line.setAttribute('x1', '40');
      line.setAttribute('y1', String(40 + i * 30));
      line.setAttribute('x2', '380');
      line.setAttribute('y2', String(40 + i * 30));
      line.setAttribute('stroke', theme.colors.border);
      line.setAttribute('stroke-dasharray', '2,2');
      svg.appendChild(line);
    }

    // 柱状图
    data.forEach((value, index) => {
      const rect = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
      rect.setAttribute('x', String(60 + index * 45));
      rect.setAttribute('y', String(180 - (value / 200) * 140));
      rect.setAttribute('width', '30');
      rect.setAttribute('height', String((value / 200) * 140));
      rect.setAttribute('fill', theme.colors.chartPalette[0]);
      rect.setAttribute('rx', String(theme.borderRadius.small));
      rect.style.cursor = 'pointer';

      rect.onclick = () => {
        this.emitEvent({
          type: 'click',
          chartId: this.config.chartId,
          timestamp: Date.now(),
          payload: {
            dataPoint: {
              dimensions: { label: labels[index] },
              measures: { value },
            },
          },
        });
      };

      svg.appendChild(rect);

      // 标签
      const text = document.createElementNS('http://www.w3.org/2000/svg', 'text');
      text.setAttribute('x', String(75 + index * 45));
      text.setAttribute('y', '195');
      text.setAttribute('fill', theme.colors.textSecondary);
      text.setAttribute('font-size', '10');
      text.setAttribute('text-anchor', 'middle');
      text.textContent = labels[index];
      svg.appendChild(text);
    });

    this.wrapper.appendChild(svg);

    // 工具栏
    if (config.showToolbar) {
      const toolbar = document.createElement('div');
      toolbar.style.cssText = `
        position: absolute;
        top: 8px;
        right: 8px;
        display: flex;
        gap: 4px;
        opacity: 0;
        transition: opacity 0.2s;
      `;

      const buttonStyle = `
        padding: 4px 8px;
        border-radius: ${theme.borderRadius.small}px;
        border: 1px solid ${theme.colors.border};
        background-color: ${theme.colors.surface};
        color: ${theme.colors.text};
        cursor: pointer;
        font-size: ${theme.typography.fontSize.small}px;
      `;

      const refreshBtn = document.createElement('button');
      refreshBtn.textContent = '刷新';
      refreshBtn.style.cssText = buttonStyle;
      refreshBtn.onclick = () => this.refresh();
      toolbar.appendChild(refreshBtn);

      this.wrapper.appendChild(toolbar);

      this.wrapper.onmouseenter = () => {
        toolbar.style.opacity = '1';
      };
      this.wrapper.onmouseleave = () => {
        toolbar.style.opacity = '0';
      };
    }
  }
}

// ============================================================================
// VanillaTableEmbed 类
// ============================================================================

/**
 * Vanilla JS Table 嵌入
 */
class VanillaTableEmbed extends BaseVanillaEmbed {
  private currentPage = 1;
  private sortConfig: { key: string; direction: 'asc' | 'desc' } | null = null;
  private data = [
    { id: '1', name: '产品 A', category: '电子', value: 1200, date: '2024-01-15' },
    { id: '2', name: '产品 B', category: '服装', value: 850, date: '2024-01-16' },
    { id: '3', name: '产品 C', category: '电子', value: 2100, date: '2024-01-17' },
    { id: '4', name: '产品 D', category: '食品', value: 450, date: '2024-01-18' },
    { id: '5', name: '产品 E', category: '服装', value: 1680, date: '2024-01-19' },
  ];

  protected async render(): Promise<void> {
    const theme = this.themeProvider.getTheme();
    const config = normalizeTableConfig(this.config);

    this.wrapper.innerHTML = '';
    this.wrapper.style.display = 'flex';
    this.wrapper.style.flexDirection = 'column';
    this.wrapper.style.height = typeof config.height === 'number' ? `${config.height}px` : config.height;
    this.wrapper.style.border = `1px solid ${theme.colors.border}`;

    const columns = config.columns ?? [
      { key: 'id', title: 'ID', width: '80px' },
      { key: 'name', title: '名称', sortable: true },
      { key: 'category', title: '类别' },
      { key: 'value', title: '数值', align: 'right', sortable: true },
      { key: 'date', title: '日期', sortable: true },
    ];

    // 头部
    const header = document.createElement('div');
    header.style.cssText = `
      display: flex;
      justify-content: space-between;
      align-items: center;
      padding: 8px 12px;
      border-bottom: 1px solid ${theme.colors.border};
      background-color: ${theme.colors.surface};
    `;

    const info = document.createElement('div');
    info.style.cssText = `color: ${theme.colors.textSecondary}; font-size: 12px;`;
    info.textContent = `共 ${this.data.length} 条记录`;
    header.appendChild(info);

    const toolbar = document.createElement('div');
    toolbar.style.cssText = 'display: flex; gap: 8px;';

    const buttonStyle = `
      padding: 4px 8px;
      border-radius: ${theme.borderRadius.small}px;
      border: 1px solid ${theme.colors.border};
      background-color: ${theme.colors.surface};
      color: ${theme.colors.text};
      cursor: pointer;
      font-size: ${theme.typography.fontSize.small}px;
    `;

    const refreshBtn = document.createElement('button');
    refreshBtn.textContent = '刷新';
    refreshBtn.style.cssText = buttonStyle;
    refreshBtn.onclick = () => this.refresh();
    toolbar.appendChild(refreshBtn);

    if (config.allowExport) {
      const exportBtn = document.createElement('button');
      exportBtn.textContent = '导出 CSV';
      exportBtn.style.cssText = buttonStyle;
      exportBtn.onclick = () => this.exportCSV(columns);
      toolbar.appendChild(exportBtn);
    }

    header.appendChild(toolbar);
    this.wrapper.appendChild(header);

    // 表格
    const tableContainer = document.createElement('div');
    tableContainer.style.cssText = 'flex: 1; overflow: auto;';

    const table = document.createElement('table');
    table.style.cssText = `
      width: 100%;
      border-collapse: collapse;
      font-size: ${theme.typography.fontSize.medium}px;
    `;

    // 表头
    const thead = document.createElement('thead');
    const headerRow = document.createElement('tr');

    columns.forEach((col: any) => {
      const th = document.createElement('th');
      th.style.cssText = `
        padding: 10px 12px;
        text-align: ${col.align ?? 'left'};
        background-color: ${theme.colors.surface};
        border-bottom: 2px solid ${theme.colors.border};
        font-weight: 600;
        color: ${theme.colors.text};
        white-space: nowrap;
        position: sticky;
        top: 0;
        width: ${col.width ?? 'auto'};
        cursor: ${config.allowSort && col.sortable ? 'pointer' : 'default'};
      `;
      th.textContent = col.title;

      if (this.sortConfig?.key === col.key) {
        th.textContent += this.sortConfig?.direction === 'asc' ? ' ↑' : ' ↓';
      }

      if (config.allowSort && col.sortable) {
        th.onclick = () => this.handleSort(col.key);
      }

      headerRow.appendChild(th);
    });

    thead.appendChild(headerRow);
    table.appendChild(thead);

    // 表体
    const tbody = document.createElement('tbody');
    const sortedData = this.getSortedData();

    sortedData.forEach((row: any, index: number) => {
      const tr = document.createElement('tr');
      tr.style.cssText = `
        background-color: ${index % 2 === 0 ? 'transparent' : theme.colors.surface};
        cursor: pointer;
      `;
      tr.onmouseover = () => {
        tr.style.backgroundColor = `${theme.colors.primary}15`;
      };
      tr.onmouseout = () => {
        tr.style.backgroundColor = index % 2 === 0 ? 'transparent' : theme.colors.surface;
      };
      tr.onclick = () => {
        this.emitEvent({
          type: 'click',
          timestamp: Date.now(),
          payload: { rawData: row },
        });
      };

      columns.forEach((col: any) => {
        const td = document.createElement('td');
        td.style.cssText = `
          padding: 10px 12px;
          border-bottom: 1px solid ${theme.colors.border};
          color: ${theme.colors.text};
          text-align: ${col.align ?? 'left'};
        `;
        td.textContent = String(row[col.key] ?? '');
        tr.appendChild(td);
      });

      tbody.appendChild(tr);
    });

    table.appendChild(tbody);
    tableContainer.appendChild(table);
    this.wrapper.appendChild(tableContainer);
  }

  private getSortedData(): any[] {
    if (!this.sortConfig) return this.data;

    return [...this.data].sort((a: any, b: any) => {
      const aVal = a[this.sortConfig!.key];
      const bVal = b[this.sortConfig!.key];

      let comparison = 0;
      if (typeof aVal === 'number' && typeof bVal === 'number') {
        comparison = aVal - bVal;
      } else {
        comparison = String(aVal).localeCompare(String(bVal));
      }

      return this.sortConfig!.direction === 'desc' ? -comparison : comparison;
    });
  }

  private handleSort(key: string): void {
    if (this.sortConfig?.key === key) {
      if (this.sortConfig.direction === 'asc') {
        this.sortConfig = { key, direction: 'desc' };
      } else {
        this.sortConfig = null;
      }
    } else {
      this.sortConfig = { key, direction: 'asc' };
    }
    this.render();
  }

  private exportCSV(columns: any[]): void {
    const headers = columns.map((col: any) => col.title).join(',');
    const rows = this.data.map((row: any) =>
      columns.map((col: any) => row[col.key] ?? '').join(',')
    );
    const csv = [headers, ...rows].join('\n');
    const blob = new Blob([csv], { type: 'text/csv;charset=utf-8;' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `table-${this.id}.csv`;
    a.click();
    URL.revokeObjectURL(url);
  }
}

// ============================================================================
// 导出工厂函数
// ============================================================================

/**
 * 嵌入 Dashboard
 */
export async function embedDashboard(options: VanillaDashboardOptions): Promise<DashboardInstance> {
  const container = resolveContainer(options.container);
  if (!container) {
    throw { code: 'CONFIG_ERROR', message: '找不到容器元素' } as EmbedError;
  }

  const error = validateDashboardConfig(options);
  if (error) {
    throw error;
  }

  const id = generateId();
  const instance = new VanillaDashboardEmbed(id, container, options);
  await (instance as any).initialize();

  return instance;
}

/**
 * 嵌入 Chart
 */
export async function embedChart(options: VanillaChartOptions): Promise<EmbedInstance> {
  const container = resolveContainer(options.container);
  if (!container) {
    throw { code: 'CONFIG_ERROR', message: '找不到容器元素' } as EmbedError;
  }

  const error = validateChartConfig(options);
  if (error) {
    throw error;
  }

  const id = generateId();
  const instance = new VanillaChartEmbed(id, container, options);
  await (instance as any).initialize();

  return instance;
}

/**
 * 嵌入 Table
 */
export async function embedTable(options: VanillaTableOptions): Promise<EmbedInstance> {
  const container = resolveContainer(options.container);
  if (!container) {
    throw { code: 'CONFIG_ERROR', message: '找不到容器元素' } as EmbedError;
  }

  const error = validateTableConfig(options);
  if (error) {
    throw error;
  }

  const id = generateId();
  const instance = new VanillaTableEmbed(id, container, options);
  await (instance as any).initialize();

  return instance;
}
