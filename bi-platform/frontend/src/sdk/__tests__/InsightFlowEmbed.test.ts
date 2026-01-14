/**
 * InsightFlowEmbed 核心类测试
 * 测试 SDK 主入口类的功能
 */

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { InsightFlowEmbed, getInsightFlow, initInsightFlow } from '../core/InsightFlowEmbed';

// 创建有效的 JWT 令牌（仅用于测试）
function createTestToken(payload: object): string {
  const header = { alg: 'HS256', typ: 'JWT' };
  const encodeBase64Url = (obj: object) => {
    const json = JSON.stringify(obj);
    const base64 = btoa(json);
    return base64.replace(/\+/g, '-').replace(/\//g, '_').replace(/=/g, '');
  };
  const headerPart = encodeBase64Url(header);
  const payloadPart = encodeBase64Url(payload);
  const signature = 'test-signature';
  return `${headerPart}.${payloadPart}.${signature}`;
}

// 创建有效的嵌入令牌
function createValidEmbedToken(): string {
  const now = Math.floor(Date.now() / 1000);
  return createTestToken({
    type: 'embed',
    tenantId: 'test-tenant',
    userId: 'test-user',
    exp: now + 3600,
    iat: now,
    permissions: ['view', 'export'],
    resources: [
      { type: 'dashboard', id: 'dash-1', actions: ['view'] },
    ],
  });
}

const VALID_TOKEN = createValidEmbedToken();

// Mock DOM
const mockContainer = document.createElement('div');
mockContainer.id = 'test-container';
document.body.appendChild(mockContainer);

// Mock requestFullscreen
HTMLElement.prototype.requestFullscreen = vi.fn().mockResolvedValue(undefined);
document.exitFullscreen = vi.fn().mockResolvedValue(undefined);

// Mock CustomEvent dispatch
const dispatchedEvents: CustomEvent[] = [];
const originalDispatchEvent = window.dispatchEvent;
window.dispatchEvent = vi.fn((event: Event) => {
  if (event instanceof CustomEvent) {
    dispatchedEvents.push(event);
  }
  return originalDispatchEvent.call(window, event);
});

describe('InsightFlowEmbed', () => {
  let sdk: InsightFlowEmbed;

  beforeEach(() => {
    vi.clearAllMocks();
    dispatchedEvents.length = 0;
    // 清理单例
    (InsightFlowEmbed as any).instance = null;
    sdk = InsightFlowEmbed.getInstance();
  });

  afterEach(() => {
    sdk.cleanup();
  });

  describe('getInstance', () => {
    it('returns singleton instance', () => {
      const instance1 = InsightFlowEmbed.getInstance();
      const instance2 = InsightFlowEmbed.getInstance();

      expect(instance1).toBe(instance2);
    });

    it('getInsightFlow helper returns same instance', () => {
      const instance1 = getInsightFlow();
      const instance2 = InsightFlowEmbed.getInstance();

      expect(instance1).toBe(instance2);
    });
  });

  describe('init', () => {
    it('initializes SDK with valid config', () => {
      const error = sdk.init({
        baseUrl: 'https://api.example.com',
        token: VALID_TOKEN,
      });

      expect(error).toBeNull();
      expect(sdk.isInitialized()).toBe(true);
    });

    it('returns error when token is missing', () => {
      const error = sdk.init({
        baseUrl: 'https://api.example.com',
        token: '',
      });

      expect(error).not.toBeNull();
      expect(error?.code).toBe('INVALID_TOKEN');
    });

    it('initInsightFlow helper works correctly', () => {
      const error = initInsightFlow({
        baseUrl: 'https://api.example.com',
        token: VALID_TOKEN,
      });

      expect(error).toBeNull();
    });
  });

  describe('embedDashboard', () => {
    beforeEach(() => {
      sdk.init({
        baseUrl: 'https://api.example.com',
        token: VALID_TOKEN,
      });
    });

    it('creates dashboard instance with valid config', async () => {
      const instance = await sdk.embedDashboard({
        container: mockContainer,
        dashboardId: 'test-dashboard',
        token: VALID_TOKEN,
      });

      expect(instance).toBeDefined();
      expect(instance.id).toContain('dashboard-test-dashboard');
      expect(instance.initialized).toBe(true);
    });

    it('creates dashboard instance with string selector', async () => {
      const instance = await sdk.embedDashboard({
        container: '#test-container',
        dashboardId: 'test-dashboard',
        token: VALID_TOKEN,
      });

      expect(instance).toBeDefined();
    });

    it('throws error when container not found', async () => {
      await expect(
        sdk.embedDashboard({
          container: '#non-existent',
          dashboardId: 'test-dashboard',
          token: VALID_TOKEN,
        })
      ).rejects.toMatchObject({
        code: 'CONFIG_ERROR',
        message: expect.stringContaining('容器'),
      });
    });

    it('dispatches mount event', async () => {
      await sdk.embedDashboard({
        container: mockContainer,
        dashboardId: 'test-dashboard',
        token: VALID_TOKEN,
      });

      const mountEvent = dispatchedEvents.find(
        (e) => e.type === 'insightflow:mount'
      );
      expect(mountEvent).toBeDefined();
      expect(mountEvent?.detail.type).toBe('dashboard');
    });
  });

  describe('embedChart', () => {
    beforeEach(() => {
      sdk.init({
        baseUrl: 'https://api.example.com',
        token: VALID_TOKEN,
      });
    });

    it('creates chart instance with chartId', async () => {
      const instance = await sdk.embedChart({
        container: mockContainer,
        chartId: 'test-chart',
        token: VALID_TOKEN,
      });

      expect(instance).toBeDefined();
      expect(instance.id).toContain('chart-test-chart');
    });

    it('creates chart instance with widgetId', async () => {
      const instance = await sdk.embedChart({
        container: mockContainer,
        widgetId: 'test-widget',
        token: VALID_TOKEN,
      });

      expect(instance).toBeDefined();
      expect(instance.id).toContain('chart-test-widget');
    });

    it('creates chart instance with datasetId and chartConfig', async () => {
      const instance = await sdk.embedChart({
        container: mockContainer,
        datasetId: 'test-dataset',
        chartConfig: {
          type: 'bar',
          xField: 'category',
          yField: 'value',
        },
        token: VALID_TOKEN,
      });

      expect(instance).toBeDefined();
      expect(instance.id).toContain('chart-test-dataset');
    });

    it('throws error when no data source specified', async () => {
      await expect(
        sdk.embedChart({
          container: mockContainer,
          token: VALID_TOKEN,
        } as any)
      ).rejects.toMatchObject({
        code: 'CONFIG_ERROR',
      });
    });
  });

  describe('embedTable', () => {
    beforeEach(() => {
      sdk.init({
        baseUrl: 'https://api.example.com',
        token: VALID_TOKEN,
      });
    });

    it('creates table instance', async () => {
      const instance = await sdk.embedTable({
        container: mockContainer,
        tableId: 'test-table',
        token: VALID_TOKEN,
      });

      expect(instance).toBeDefined();
      expect(instance.id).toContain('table-test-table');
    });

    it('creates table with pagination options', async () => {
      const instance = await sdk.embedTable({
        container: mockContainer,
        tableId: 'test-table',
        token: VALID_TOKEN,
        pagination: {
          enabled: true,
          pageSize: 20,
        },
      });

      expect(instance).toBeDefined();
    });
  });

  describe('instance management', () => {
    beforeEach(() => {
      sdk.init({
        baseUrl: 'https://api.example.com',
        token: VALID_TOKEN,
      });
    });

    it('gets instance by id', async () => {
      const created = await sdk.embedDashboard({
        container: mockContainer,
        dashboardId: 'test-dashboard',
        token: VALID_TOKEN,
      });

      const retrieved = sdk.getInstance(created.id);

      expect(retrieved).toBe(created);
    });

    it('returns undefined for non-existent instance', () => {
      const instance = sdk.getInstance('non-existent');

      expect(instance).toBeUndefined();
    });

    it('getAllInstances returns all created instances', async () => {
      await sdk.embedDashboard({
        container: mockContainer,
        dashboardId: 'dashboard-1',
        token: VALID_TOKEN,
      });

      await sdk.embedChart({
        container: mockContainer,
        chartId: 'chart-1',
        token: VALID_TOKEN,
      });

      const instances = sdk.getAllInstances();

      expect(instances.length).toBe(2);
    });

    it('destroyInstance removes instance', async () => {
      const instance = await sdk.embedDashboard({
        container: mockContainer,
        dashboardId: 'test-dashboard',
        token: VALID_TOKEN,
      });

      sdk.destroyInstance(instance.id);

      expect(sdk.getInstance(instance.id)).toBeUndefined();
    });

    it('destroyAll removes all instances', async () => {
      await sdk.embedDashboard({
        container: mockContainer,
        dashboardId: 'dashboard-1',
        token: VALID_TOKEN,
      });

      await sdk.embedChart({
        container: mockContainer,
        chartId: 'chart-1',
        token: VALID_TOKEN,
      });

      sdk.destroyAll();

      expect(sdk.getAllInstances().length).toBe(0);
    });
  });

  describe('cleanup', () => {
    it('resets SDK state', async () => {
      sdk.init({
        baseUrl: 'https://api.example.com',
        token: VALID_TOKEN,
      });

      await sdk.embedDashboard({
        container: mockContainer,
        dashboardId: 'test-dashboard',
        token: VALID_TOKEN,
      });

      sdk.cleanup();

      expect(sdk.isInitialized()).toBe(false);
      expect(sdk.getAllInstances().length).toBe(0);
    });

    it('resets singleton instance', () => {
      sdk.init({
        baseUrl: 'https://api.example.com',
        token: VALID_TOKEN,
      });

      sdk.cleanup();

      const newInstance = InsightFlowEmbed.getInstance();
      expect(newInstance.isInitialized()).toBe(false);
    });
  });
});

describe('EmbedInstance', () => {
  let sdk: InsightFlowEmbed;
  let instance: any;

  beforeEach(async () => {
    (InsightFlowEmbed as any).instance = null;
    sdk = InsightFlowEmbed.getInstance();
    sdk.init({
      baseUrl: 'https://api.example.com',
      token: VALID_TOKEN,
    });

    instance = await sdk.embedDashboard({
      container: mockContainer,
      dashboardId: 'test-dashboard',
      token: VALID_TOKEN,
    });
  });

  afterEach(() => {
    sdk.cleanup();
  });

  describe('refresh', () => {
    it('dispatches refresh event', async () => {
      dispatchedEvents.length = 0;

      await instance.refresh();

      const refreshEvent = dispatchedEvents.find(
        (e) => e.type === 'insightflow:refresh'
      );
      expect(refreshEvent).toBeDefined();
      expect(refreshEvent?.detail.id).toBe(instance.id);
    });
  });

  describe('setFilter', () => {
    it('dispatches filter event', () => {
      dispatchedEvents.length = 0;

      instance.setFilter('category', 'Electronics');

      const filterEvent = dispatchedEvents.find(
        (e) => e.type === 'insightflow:filter'
      );
      expect(filterEvent).toBeDefined();
      expect(filterEvent?.detail.filterId).toBe('category');
      expect(filterEvent?.detail.value).toBe('Electronics');
    });
  });

  describe('clearFilters', () => {
    it('dispatches clearFilters event', () => {
      dispatchedEvents.length = 0;

      instance.clearFilters();

      const clearEvent = dispatchedEvents.find(
        (e) => e.type === 'insightflow:clearFilters'
      );
      expect(clearEvent).toBeDefined();
    });
  });

  describe('updateConfig', () => {
    it('dispatches update event', () => {
      dispatchedEvents.length = 0;

      instance.updateConfig({ autoRefresh: true });

      const updateEvent = dispatchedEvents.find(
        (e) => e.type === 'insightflow:update'
      );
      expect(updateEvent).toBeDefined();
      expect(updateEvent?.detail.updates).toEqual({ autoRefresh: true });
    });
  });

  describe('fullscreen', () => {
    it('enterFullscreen requests fullscreen', () => {
      instance.enterFullscreen();

      expect(HTMLElement.prototype.requestFullscreen).toHaveBeenCalled();
    });

    it('exitFullscreen calls document.exitFullscreen', () => {
      instance.exitFullscreen();

      expect(document.exitFullscreen).toHaveBeenCalled();
    });
  });

  describe('destroy', () => {
    it('dispatches unmount event', () => {
      dispatchedEvents.length = 0;

      instance.destroy();

      const unmountEvent = dispatchedEvents.find(
        (e) => e.type === 'insightflow:unmount'
      );
      expect(unmountEvent).toBeDefined();
    });

    it('removes container element', () => {
      const wrapperId = instance.id;
      const wrapper = document.getElementById(wrapperId);
      expect(wrapper).not.toBeNull();

      instance.destroy();

      const wrapperAfter = document.getElementById(wrapperId);
      expect(wrapperAfter).toBeNull();
    });
  });
});

describe('DashboardInstance', () => {
  let sdk: InsightFlowEmbed;
  let dashboard: any;

  beforeEach(async () => {
    (InsightFlowEmbed as any).instance = null;
    sdk = InsightFlowEmbed.getInstance();
    sdk.init({
      baseUrl: 'https://api.example.com',
      token: VALID_TOKEN,
    });

    dashboard = await sdk.embedDashboard({
      container: mockContainer,
      dashboardId: 'test-dashboard',
      token: VALID_TOKEN,
    });
  });

  afterEach(() => {
    sdk.cleanup();
  });

  describe('getWidget', () => {
    it('returns null for non-existent widget', () => {
      const widget = dashboard.getWidget('non-existent');

      expect(widget).toBeNull();
    });
  });

  describe('getWidgetIds', () => {
    it('returns empty array initially', () => {
      const widgetIds = dashboard.getWidgetIds();

      expect(widgetIds).toEqual([]);
    });
  });

  describe('refreshWidget', () => {
    it('does not throw for non-existent widget', async () => {
      await expect(
        dashboard.refreshWidget('non-existent')
      ).resolves.toBeUndefined();
    });
  });
});
