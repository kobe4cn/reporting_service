/**
 * InsightFlowDashboard React 组件测试
 * 测试 SDK Dashboard 嵌入组件
 */

import React, { createRef } from 'react';
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, screen, fireEvent, waitFor, act } from '@testing-library/react';
import { InsightFlowDashboard } from '../react/InsightFlowDashboard';
import type { DashboardInstance, EmbedError } from '../types';

// Mock useDashboardEmbed hook
const mockUseDashboardEmbed = vi.fn();
const mockUseInteractionHandler = vi.fn();

vi.mock('../react/useInsightFlow', () => ({
  useDashboardEmbed: (...args: unknown[]) => mockUseDashboardEmbed(...args),
  useInteractionHandler: (...args: unknown[]) => mockUseInteractionHandler(...args),
}));

// Mock ThemeProvider
vi.mock('../core/ThemeProvider', () => ({
  generateThemeStyles: vi.fn(() => '.test-theme { color: red; }'),
}));

// Mock requestFullscreen
HTMLElement.prototype.requestFullscreen = vi.fn().mockResolvedValue(undefined);
document.exitFullscreen = vi.fn().mockResolvedValue(undefined);

describe('InsightFlowDashboard', () => {
  const defaultHookReturn = {
    loading: false,
    error: null,
    initialized: true,
    refresh: vi.fn().mockResolvedValue(undefined),
    setFilter: vi.fn(),
    clearFilters: vi.fn(),
    filterState: {},
    theme: { mode: 'light' as const },
    dashboardConfig: {
      whiteLabel: {},
    },
    showFilters: true,
    allowFullscreen: true,
    allowExport: true,
    hiddenWidgets: [],
  };

  beforeEach(() => {
    vi.clearAllMocks();
    mockUseDashboardEmbed.mockReturnValue(defaultHookReturn);
    mockUseInteractionHandler.mockReturnValue({
      handleClick: vi.fn(),
      handleDrillDown: vi.fn(),
      handleSelect: vi.fn(),
    });
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  describe('rendering states', () => {
    it('renders loading state', () => {
      mockUseDashboardEmbed.mockReturnValue({
        ...defaultHookReturn,
        loading: true,
        initialized: false,
      });

      render(
        <InsightFlowDashboard
          dashboardId="test-dashboard"
          token="test-token"
        />
      );

      expect(screen.getByText(/Loading dashboard/i)).toBeInTheDocument();
    });

    it('renders custom loading content', () => {
      mockUseDashboardEmbed.mockReturnValue({
        ...defaultHookReturn,
        loading: true,
        initialized: false,
      });

      render(
        <InsightFlowDashboard
          dashboardId="test-dashboard"
          token="test-token"
          loadingContent={<div data-testid="custom-loading">Custom Loading</div>}
        />
      );

      expect(screen.getByTestId('custom-loading')).toBeInTheDocument();
    });

    it('renders error state', () => {
      const error: EmbedError = {
        code: 'API_ERROR',
        message: 'Failed to load dashboard',
      };

      mockUseDashboardEmbed.mockReturnValue({
        ...defaultHookReturn,
        error,
      });

      render(
        <InsightFlowDashboard
          dashboardId="test-dashboard"
          token="test-token"
        />
      );

      expect(screen.getByText(/加载失败/)).toBeInTheDocument();
      expect(screen.getByText(/Failed to load dashboard/)).toBeInTheDocument();
      expect(screen.getByText(/API_ERROR/)).toBeInTheDocument();
    });

    it('renders custom error content as element', () => {
      const error: EmbedError = {
        code: 'NETWORK_ERROR',
        message: 'Network failed',
      };

      mockUseDashboardEmbed.mockReturnValue({
        ...defaultHookReturn,
        error,
      });

      render(
        <InsightFlowDashboard
          dashboardId="test-dashboard"
          token="test-token"
          errorContent={<div data-testid="custom-error">Custom Error</div>}
        />
      );

      expect(screen.getByTestId('custom-error')).toBeInTheDocument();
    });

    it('renders custom error content as function', () => {
      const error: EmbedError = {
        code: 'PERMISSION_DENIED',
        message: 'Access denied',
      };

      mockUseDashboardEmbed.mockReturnValue({
        ...defaultHookReturn,
        error,
      });

      render(
        <InsightFlowDashboard
          dashboardId="test-dashboard"
          token="test-token"
          errorContent={(err) => (
            <div data-testid="custom-error">Error: {err.code}</div>
          )}
        />
      );

      expect(screen.getByTestId('custom-error')).toHaveTextContent(
        'Error: PERMISSION_DENIED'
      );
    });

    it('renders dashboard content when initialized', () => {
      render(
        <InsightFlowDashboard
          dashboardId="test-dashboard"
          token="test-token"
        />
      );

      expect(screen.getByText(/Dashboard ID: test-dashboard/)).toBeInTheDocument();
    });
  });

  describe('header and toolbar', () => {
    it('renders refresh button', () => {
      render(
        <InsightFlowDashboard
          dashboardId="test-dashboard"
          token="test-token"
        />
      );

      expect(screen.getByText('刷新')).toBeInTheDocument();
    });

    it('calls refresh when button clicked', () => {
      const mockRefresh = vi.fn();
      mockUseDashboardEmbed.mockReturnValue({
        ...defaultHookReturn,
        refresh: mockRefresh,
      });

      render(
        <InsightFlowDashboard
          dashboardId="test-dashboard"
          token="test-token"
        />
      );

      fireEvent.click(screen.getByText('刷新'));

      expect(mockRefresh).toHaveBeenCalled();
    });

    it('renders export button when allowExport is true', () => {
      render(
        <InsightFlowDashboard
          dashboardId="test-dashboard"
          token="test-token"
        />
      );

      expect(screen.getByText('导出')).toBeInTheDocument();
    });

    it('hides export button when allowExport is false', () => {
      mockUseDashboardEmbed.mockReturnValue({
        ...defaultHookReturn,
        allowExport: false,
      });

      render(
        <InsightFlowDashboard
          dashboardId="test-dashboard"
          token="test-token"
        />
      );

      expect(screen.queryByText('导出')).not.toBeInTheDocument();
    });

    it('renders fullscreen button when allowFullscreen is true', () => {
      render(
        <InsightFlowDashboard
          dashboardId="test-dashboard"
          token="test-token"
        />
      );

      expect(screen.getByText('全屏')).toBeInTheDocument();
    });

    it('hides fullscreen button when allowFullscreen is false', () => {
      mockUseDashboardEmbed.mockReturnValue({
        ...defaultHookReturn,
        allowFullscreen: false,
      });

      render(
        <InsightFlowDashboard
          dashboardId="test-dashboard"
          token="test-token"
        />
      );

      expect(screen.queryByText('全屏')).not.toBeInTheDocument();
    });
  });

  describe('branding', () => {
    it('shows default product name', () => {
      render(
        <InsightFlowDashboard
          dashboardId="test-dashboard"
          token="test-token"
        />
      );

      expect(screen.getByText('InsightFlow')).toBeInTheDocument();
    });

    it('shows custom product name', () => {
      mockUseDashboardEmbed.mockReturnValue({
        ...defaultHookReturn,
        dashboardConfig: {
          whiteLabel: {
            productName: 'MyAnalytics',
          },
        },
      });

      render(
        <InsightFlowDashboard
          dashboardId="test-dashboard"
          token="test-token"
        />
      );

      expect(screen.getByText('MyAnalytics')).toBeInTheDocument();
    });

    it('shows custom logo', () => {
      mockUseDashboardEmbed.mockReturnValue({
        ...defaultHookReturn,
        dashboardConfig: {
          whiteLabel: {
            logoUrl: 'https://example.com/logo.png',
          },
        },
      });

      render(
        <InsightFlowDashboard
          dashboardId="test-dashboard"
          token="test-token"
        />
      );

      const logo = screen.getByAltText('Logo');
      expect(logo).toHaveAttribute('src', 'https://example.com/logo.png');
    });

    it('hides branding when hideBranding is true', () => {
      mockUseDashboardEmbed.mockReturnValue({
        ...defaultHookReturn,
        dashboardConfig: {
          whiteLabel: {
            hideBranding: true,
          },
        },
      });

      render(
        <InsightFlowDashboard
          dashboardId="test-dashboard"
          token="test-token"
        />
      );

      expect(screen.queryByText('InsightFlow')).not.toBeInTheDocument();
    });

    it('shows "Powered by" footer', () => {
      render(
        <InsightFlowDashboard
          dashboardId="test-dashboard"
          token="test-token"
        />
      );

      expect(screen.getByText('Powered by InsightFlow')).toBeInTheDocument();
    });

    it('shows custom footer text', () => {
      mockUseDashboardEmbed.mockReturnValue({
        ...defaultHookReturn,
        dashboardConfig: {
          whiteLabel: {
            footerText: 'Custom Footer',
          },
        },
      });

      render(
        <InsightFlowDashboard
          dashboardId="test-dashboard"
          token="test-token"
        />
      );

      expect(screen.getByText('Custom Footer')).toBeInTheDocument();
    });

    it('hides powered by when hidePoweredBy is true', () => {
      mockUseDashboardEmbed.mockReturnValue({
        ...defaultHookReturn,
        dashboardConfig: {
          whiteLabel: {
            hidePoweredBy: true,
          },
        },
      });

      render(
        <InsightFlowDashboard
          dashboardId="test-dashboard"
          token="test-token"
        />
      );

      expect(screen.queryByText(/Powered by/)).not.toBeInTheDocument();
    });
  });

  describe('filters', () => {
    it('renders filter bar when showFilters is true', () => {
      mockUseDashboardEmbed.mockReturnValue({
        ...defaultHookReturn,
        filterState: {
          category: { id: 'category', value: 'Electronics', applied: true },
        },
      });

      render(
        <InsightFlowDashboard
          dashboardId="test-dashboard"
          token="test-token"
        />
      );

      expect(screen.getByText('category:')).toBeInTheDocument();
      expect(screen.getByText('Electronics')).toBeInTheDocument();
    });

    it('hides filter bar when showFilters is false', () => {
      mockUseDashboardEmbed.mockReturnValue({
        ...defaultHookReturn,
        showFilters: false,
        filterState: {
          category: { id: 'category', value: 'Electronics', applied: true },
        },
      });

      render(
        <InsightFlowDashboard
          dashboardId="test-dashboard"
          token="test-token"
        />
      );

      expect(screen.queryByText('category:')).not.toBeInTheDocument();
    });

    it('shows clear all button when filters are applied', () => {
      mockUseDashboardEmbed.mockReturnValue({
        ...defaultHookReturn,
        filterState: {
          category: { id: 'category', value: 'Electronics', applied: true },
        },
      });

      render(
        <InsightFlowDashboard
          dashboardId="test-dashboard"
          token="test-token"
        />
      );

      expect(screen.getByText('清除全部')).toBeInTheDocument();
    });

    it('calls clearFilters when clear all button clicked', () => {
      const mockClearFilters = vi.fn();
      mockUseDashboardEmbed.mockReturnValue({
        ...defaultHookReturn,
        clearFilters: mockClearFilters,
        filterState: {
          category: { id: 'category', value: 'Electronics', applied: true },
        },
      });

      render(
        <InsightFlowDashboard
          dashboardId="test-dashboard"
          token="test-token"
        />
      );

      fireEvent.click(screen.getByText('清除全部'));

      expect(mockClearFilters).toHaveBeenCalled();
    });
  });

  describe('instance ref', () => {
    it('exposes instance via ref', () => {
      const ref = createRef<DashboardInstance>();

      render(
        <InsightFlowDashboard
          ref={ref}
          dashboardId="test-dashboard"
          token="test-token"
        />
      );

      expect(ref.current).toBeDefined();
      expect(ref.current?.id).toBe('dashboard-test-dashboard');
    });

    it('exposes instance via instanceRef prop', () => {
      const instanceRef = createRef<DashboardInstance>();

      render(
        <InsightFlowDashboard
          instanceRef={instanceRef}
          dashboardId="test-dashboard"
          token="test-token"
        />
      );

      expect(instanceRef.current).toBeDefined();
    });

    it('exposes instance via instanceRef callback', () => {
      let capturedInstance: DashboardInstance | null = null;

      render(
        <InsightFlowDashboard
          instanceRef={(instance) => {
            capturedInstance = instance;
          }}
          dashboardId="test-dashboard"
          token="test-token"
        />
      );

      expect(capturedInstance).toBeDefined();
    });

    it('instance has refresh method', () => {
      const ref = createRef<DashboardInstance>();

      render(
        <InsightFlowDashboard
          ref={ref}
          dashboardId="test-dashboard"
          token="test-token"
        />
      );

      expect(typeof ref.current?.refresh).toBe('function');
    });

    it('instance has setFilter method', () => {
      const ref = createRef<DashboardInstance>();

      render(
        <InsightFlowDashboard
          ref={ref}
          dashboardId="test-dashboard"
          token="test-token"
        />
      );

      expect(typeof ref.current?.setFilter).toBe('function');
    });

    it('instance has fullscreen methods', () => {
      const ref = createRef<DashboardInstance>();

      render(
        <InsightFlowDashboard
          ref={ref}
          dashboardId="test-dashboard"
          token="test-token"
        />
      );

      expect(typeof ref.current?.enterFullscreen).toBe('function');
      expect(typeof ref.current?.exitFullscreen).toBe('function');
    });
  });

  describe('fullscreen', () => {
    it('toggles fullscreen text when clicked', async () => {
      render(
        <InsightFlowDashboard
          dashboardId="test-dashboard"
          token="test-token"
        />
      );

      const fullscreenButton = screen.getByText('全屏');
      expect(fullscreenButton).toBeInTheDocument();

      // 模拟全屏变化
      fireEvent.click(fullscreenButton);
      expect(HTMLElement.prototype.requestFullscreen).toHaveBeenCalled();
    });
  });

  describe('styling', () => {
    it('applies custom className', () => {
      const { container } = render(
        <InsightFlowDashboard
          className="custom-class"
          dashboardId="test-dashboard"
          token="test-token"
        />
      );

      expect(container.firstChild).toHaveClass('custom-class');
    });

    it('applies custom style', () => {
      const { container } = render(
        <InsightFlowDashboard
          style={{ border: '2px solid red' }}
          dashboardId="test-dashboard"
          token="test-token"
        />
      );

      expect(container.firstChild).toHaveStyle({ border: '2px solid red' });
    });

    it('has dashboard-specific class', () => {
      const { container } = render(
        <InsightFlowDashboard
          dashboardId="test-dashboard"
          token="test-token"
        />
      );

      expect(container.firstChild).toHaveClass('insightflow-dashboard-test-dashboard');
    });
  });

  describe('loading overlay', () => {
    it('shows loading overlay when loading with initialized content', () => {
      mockUseDashboardEmbed.mockReturnValue({
        ...defaultHookReturn,
        loading: true,
        initialized: true,
      });

      render(
        <InsightFlowDashboard
          dashboardId="test-dashboard"
          token="test-token"
        />
      );

      // 应该同时显示内容和加载覆盖层
      expect(screen.getByText(/Dashboard ID: test-dashboard/)).toBeInTheDocument();
      expect(screen.getByText(/Loading dashboard/)).toBeInTheDocument();
    });
  });

  describe('retry', () => {
    it('shows retry button on error', () => {
      mockUseDashboardEmbed.mockReturnValue({
        ...defaultHookReturn,
        error: { code: 'NETWORK_ERROR', message: 'Network failed' },
      });

      render(
        <InsightFlowDashboard
          dashboardId="test-dashboard"
          token="test-token"
        />
      );

      expect(screen.getByText('重试')).toBeInTheDocument();
    });

    it('calls refresh when retry is clicked', () => {
      const mockRefresh = vi.fn();
      mockUseDashboardEmbed.mockReturnValue({
        ...defaultHookReturn,
        refresh: mockRefresh,
        error: { code: 'NETWORK_ERROR', message: 'Network failed' },
      });

      render(
        <InsightFlowDashboard
          dashboardId="test-dashboard"
          token="test-token"
        />
      );

      fireEvent.click(screen.getByText('重试'));

      expect(mockRefresh).toHaveBeenCalled();
    });
  });
});
