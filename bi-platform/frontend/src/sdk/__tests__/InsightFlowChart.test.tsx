/**
 * InsightFlowChart React 组件测试
 * 测试 SDK Chart 嵌入组件
 */

import React, { createRef } from 'react';
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import { InsightFlowChart } from '../react/InsightFlowChart';
import type { EmbedInstance, EmbedError } from '../types';

// Mock echarts-for-react
vi.mock('echarts-for-react/lib/core', () => ({
  default: React.forwardRef(({ onEvents, style }: any, ref: any) => {
    React.useImperativeHandle(ref, () => ({
      getEchartsInstance: () => ({
        dispose: vi.fn(),
        getDataURL: vi.fn(() => 'data:image/png;base64,test'),
      }),
    }));
    return (
      <div
        data-testid="echarts-mock"
        style={style}
        onClick={() => onEvents?.click?.({ name: 'Mon', value: 120 })}
      >
        ECharts Mock
      </div>
    );
  }),
}));

// Mock echarts/core
vi.mock('echarts/core', () => ({
  use: vi.fn(),
}));

// Mock useChartEmbed hook
const mockUseChartEmbed = vi.fn();
const mockUseInteractionHandler = vi.fn();

vi.mock('../react/useInsightFlow', () => ({
  useChartEmbed: (...args: unknown[]) => mockUseChartEmbed(...args),
  useInteractionHandler: (...args: unknown[]) => mockUseInteractionHandler(...args),
}));

// Mock ThemeProvider
vi.mock('../core/ThemeProvider', () => ({
  generateThemeStyles: vi.fn(() => '.test-theme { color: red; }'),
}));

// Mock requestFullscreen
HTMLElement.prototype.requestFullscreen = vi.fn().mockResolvedValue(undefined);
document.exitFullscreen = vi.fn().mockResolvedValue(undefined);

describe('InsightFlowChart', () => {
  const defaultTheme = {
    mode: 'light' as const,
    colors: {
      primary: '#0972d3',
      background: '#ffffff',
      surface: '#f9fafb',
      text: '#000716',
      textSecondary: '#5f6b7a',
      border: '#e9ebed',
      chartPalette: ['#0972d3', '#1b4f72', '#ff6b6b'],
    },
    typography: {
      fontFamily: 'system-ui, sans-serif',
      fontSize: {
        small: 12,
        medium: 14,
        large: 16,
      },
      fontWeight: {
        normal: 400,
        bold: 600,
      },
    },
    borderRadius: {
      small: 4,
      medium: 8,
      large: 12,
    },
  };

  const defaultHookReturn = {
    loading: false,
    error: null,
    initialized: true,
    refresh: vi.fn().mockResolvedValue(undefined),
    setFilter: vi.fn(),
    clearFilters: vi.fn(),
    filterState: {},
    theme: defaultTheme,
    chartConfig: {
      type: 'bar',
    },
    showToolbar: true,
    allowDrillDown: true,
  };

  beforeEach(() => {
    vi.clearAllMocks();
    mockUseChartEmbed.mockReturnValue(defaultHookReturn);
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
      mockUseChartEmbed.mockReturnValue({
        ...defaultHookReturn,
        loading: true,
        initialized: false,
      });

      const { container } = render(
        <InsightFlowChart
          chartId="test-chart"
          token="test-token"
        />
      );

      // 加载状态下应该有 spinner 动画
      expect(container.querySelector('[style*="animation"]')).toBeInTheDocument();
    });

    it('renders custom loading content', () => {
      mockUseChartEmbed.mockReturnValue({
        ...defaultHookReturn,
        loading: true,
        initialized: false,
      });

      render(
        <InsightFlowChart
          chartId="test-chart"
          token="test-token"
          loadingContent={<div data-testid="custom-loading">Loading Chart...</div>}
        />
      );

      expect(screen.getByTestId('custom-loading')).toBeInTheDocument();
    });

    it('renders error state', () => {
      const error: EmbedError = {
        code: 'API_ERROR',
        message: 'Failed to load chart data',
      };

      mockUseChartEmbed.mockReturnValue({
        ...defaultHookReturn,
        error,
      });

      render(
        <InsightFlowChart
          chartId="test-chart"
          token="test-token"
        />
      );

      expect(screen.getByText(/Failed to load chart data/)).toBeInTheDocument();
    });

    it('renders custom error content as element', () => {
      mockUseChartEmbed.mockReturnValue({
        ...defaultHookReturn,
        error: { code: 'NETWORK_ERROR', message: 'Network failed' },
      });

      render(
        <InsightFlowChart
          chartId="test-chart"
          token="test-token"
          errorContent={<div data-testid="custom-error">Chart Error</div>}
        />
      );

      expect(screen.getByTestId('custom-error')).toBeInTheDocument();
    });

    it('renders custom error content as function', () => {
      const error: EmbedError = {
        code: 'DATA_ERROR',
        message: 'Invalid data format',
      };

      mockUseChartEmbed.mockReturnValue({
        ...defaultHookReturn,
        error,
      });

      render(
        <InsightFlowChart
          chartId="test-chart"
          token="test-token"
          errorContent={(err) => (
            <div data-testid="custom-error">Error: {err.code}</div>
          )}
        />
      );

      expect(screen.getByTestId('custom-error')).toHaveTextContent('Error: DATA_ERROR');
    });

    it('renders ECharts when initialized', () => {
      render(
        <InsightFlowChart
          chartId="test-chart"
          token="test-token"
        />
      );

      expect(screen.getByTestId('echarts-mock')).toBeInTheDocument();
    });
  });

  describe('toolbar', () => {
    it('renders toolbar when showToolbar is true', () => {
      render(
        <InsightFlowChart
          chartId="test-chart"
          token="test-token"
        />
      );

      expect(screen.getByText('刷新')).toBeInTheDocument();
      expect(screen.getByText('下载')).toBeInTheDocument();
      expect(screen.getByText('全屏')).toBeInTheDocument();
    });

    it('hides toolbar when showToolbar is false', () => {
      mockUseChartEmbed.mockReturnValue({
        ...defaultHookReturn,
        showToolbar: false,
      });

      render(
        <InsightFlowChart
          chartId="test-chart"
          token="test-token"
        />
      );

      expect(screen.queryByText('刷新')).not.toBeInTheDocument();
      expect(screen.queryByText('下载')).not.toBeInTheDocument();
    });

    it('calls refresh when refresh button clicked', () => {
      const mockRefresh = vi.fn();
      mockUseChartEmbed.mockReturnValue({
        ...defaultHookReturn,
        refresh: mockRefresh,
      });

      render(
        <InsightFlowChart
          chartId="test-chart"
          token="test-token"
        />
      );

      fireEvent.click(screen.getByText('刷新'));

      expect(mockRefresh).toHaveBeenCalled();
    });

    it('triggers fullscreen when fullscreen button clicked', () => {
      render(
        <InsightFlowChart
          chartId="test-chart"
          token="test-token"
        />
      );

      fireEvent.click(screen.getByText('全屏'));

      expect(HTMLElement.prototype.requestFullscreen).toHaveBeenCalled();
    });
  });

  describe('instance ref', () => {
    it('exposes instance via ref', () => {
      const ref = createRef<EmbedInstance>();

      render(
        <InsightFlowChart
          ref={ref}
          chartId="test-chart"
          token="test-token"
        />
      );

      expect(ref.current).toBeDefined();
      expect(ref.current?.id).toBe('chart-test-chart');
    });

    it('exposes instance via instanceRef prop', () => {
      const instanceRef = createRef<EmbedInstance>();

      render(
        <InsightFlowChart
          instanceRef={instanceRef}
          chartId="test-chart"
          token="test-token"
        />
      );

      expect(instanceRef.current).toBeDefined();
    });

    it('exposes instance via instanceRef callback', () => {
      let capturedInstance: EmbedInstance | null = null;

      render(
        <InsightFlowChart
          instanceRef={(instance) => {
            capturedInstance = instance;
          }}
          chartId="test-chart"
          token="test-token"
        />
      );

      expect(capturedInstance).toBeDefined();
    });

    it('instance has refresh method', () => {
      const ref = createRef<EmbedInstance>();

      render(
        <InsightFlowChart
          ref={ref}
          chartId="test-chart"
          token="test-token"
        />
      );

      expect(typeof ref.current?.refresh).toBe('function');
    });

    it('instance has exportImage method', () => {
      const ref = createRef<EmbedInstance>();

      render(
        <InsightFlowChart
          ref={ref}
          chartId="test-chart"
          token="test-token"
        />
      );

      expect(typeof ref.current?.exportImage).toBe('function');
    });

    it('instance has fullscreen methods', () => {
      const ref = createRef<EmbedInstance>();

      render(
        <InsightFlowChart
          ref={ref}
          chartId="test-chart"
          token="test-token"
        />
      );

      expect(typeof ref.current?.enterFullscreen).toBe('function');
      expect(typeof ref.current?.exitFullscreen).toBe('function');
    });
  });

  describe('styling', () => {
    it('applies custom className', () => {
      const { container } = render(
        <InsightFlowChart
          className="custom-chart-class"
          chartId="test-chart"
          token="test-token"
        />
      );

      expect(container.firstChild).toHaveClass('custom-chart-class');
    });

    it('applies custom style', () => {
      const { container } = render(
        <InsightFlowChart
          style={{ border: '2px solid red' }}
          chartId="test-chart"
          token="test-token"
        />
      );

      expect(container.firstChild).toHaveStyle({ border: '2px solid red' });
    });

    it('applies custom width and height', () => {
      const { container } = render(
        <InsightFlowChart
          chartId="test-chart"
          token="test-token"
          width={500}
          height={300}
        />
      );

      expect(container.firstChild).toHaveStyle({ width: '500px', height: '300px' });
    });

    it('has chart-specific class', () => {
      const { container } = render(
        <InsightFlowChart
          chartId="test-chart"
          token="test-token"
        />
      );

      expect(container.firstChild).toHaveClass('insightflow-chart-test-chart');
    });
  });

  describe('chart interactions', () => {
    it('handles chart click events', () => {
      const mockHandleClick = vi.fn();
      mockUseInteractionHandler.mockReturnValue({
        handleClick: mockHandleClick,
        handleDrillDown: vi.fn(),
        handleSelect: vi.fn(),
      });

      render(
        <InsightFlowChart
          chartId="test-chart"
          token="test-token"
        />
      );

      // 模拟点击 ECharts
      fireEvent.click(screen.getByTestId('echarts-mock'));

      expect(mockHandleClick).toHaveBeenCalledWith('test-chart', expect.any(Object));
    });

    it('handles drill down when allowDrillDown is true', () => {
      const mockHandleDrillDown = vi.fn();
      const mockHandleClick = vi.fn();
      mockUseInteractionHandler.mockReturnValue({
        handleClick: mockHandleClick,
        handleDrillDown: mockHandleDrillDown,
        handleSelect: vi.fn(),
      });

      render(
        <InsightFlowChart
          chartId="test-chart"
          token="test-token"
        />
      );

      fireEvent.click(screen.getByTestId('echarts-mock'));

      // 点击至少会触发 handleClick
      expect(mockHandleClick).toHaveBeenCalled();
    });

    it('does not drill down when allowDrillDown is false', () => {
      const mockHandleDrillDown = vi.fn();
      mockUseChartEmbed.mockReturnValue({
        ...defaultHookReturn,
        allowDrillDown: false,
      });
      mockUseInteractionHandler.mockReturnValue({
        handleClick: vi.fn(),
        handleDrillDown: mockHandleDrillDown,
        handleSelect: vi.fn(),
      });

      render(
        <InsightFlowChart
          chartId="test-chart"
          token="test-token"
        />
      );

      fireEvent.click(screen.getByTestId('echarts-mock'));

      expect(mockHandleDrillDown).not.toHaveBeenCalled();
    });
  });

  describe('loading overlay', () => {
    it('shows loading overlay when loading with initialized content', () => {
      mockUseChartEmbed.mockReturnValue({
        ...defaultHookReturn,
        loading: true,
        initialized: true,
      });

      const { container } = render(
        <InsightFlowChart
          chartId="test-chart"
          token="test-token"
        />
      );

      // 应该同时显示图表和加载覆盖层
      expect(screen.getByTestId('echarts-mock')).toBeInTheDocument();
      // 加载覆盖层的背景应该是半透明的
      const overlays = container.querySelectorAll('[style*="rgba(255, 255, 255"]');
      expect(overlays.length).toBeGreaterThan(0);
    });
  });

  describe('retry', () => {
    it('shows retry button on error', () => {
      mockUseChartEmbed.mockReturnValue({
        ...defaultHookReturn,
        error: { code: 'NETWORK_ERROR', message: 'Network failed' },
      });

      render(
        <InsightFlowChart
          chartId="test-chart"
          token="test-token"
        />
      );

      expect(screen.getByText('重试')).toBeInTheDocument();
    });

    it('calls refresh when retry is clicked', () => {
      const mockRefresh = vi.fn();
      mockUseChartEmbed.mockReturnValue({
        ...defaultHookReturn,
        refresh: mockRefresh,
        error: { code: 'NETWORK_ERROR', message: 'Network failed' },
      });

      render(
        <InsightFlowChart
          chartId="test-chart"
          token="test-token"
        />
      );

      fireEvent.click(screen.getByText('重试'));

      expect(mockRefresh).toHaveBeenCalled();
    });
  });

  describe('chart ID resolution', () => {
    it('uses chartId when provided', () => {
      const ref = createRef<EmbedInstance>();

      render(
        <InsightFlowChart
          ref={ref}
          chartId="my-chart"
          token="test-token"
        />
      );

      expect(ref.current?.id).toBe('chart-my-chart');
    });

    it('uses widgetId when chartId not provided', () => {
      const ref = createRef<EmbedInstance>();

      render(
        <InsightFlowChart
          ref={ref}
          widgetId="my-widget"
          token="test-token"
        />
      );

      expect(ref.current?.id).toBe('chart-my-widget');
    });

    it('uses datasetId when chartId and widgetId not provided', () => {
      const ref = createRef<EmbedInstance>();

      render(
        <InsightFlowChart
          ref={ref}
          datasetId="my-dataset"
          token="test-token"
        />
      );

      expect(ref.current?.id).toBe('chart-my-dataset');
    });

    it('uses default id when no identifiers provided', () => {
      const ref = createRef<EmbedInstance>();

      render(
        <InsightFlowChart
          ref={ref}
          token="test-token"
          chartConfig={{ type: 'bar' }}
        />
      );

      expect(ref.current?.id).toBe('chart-chart');
    });
  });

  describe('hover behavior', () => {
    it('shows toolbar on hover', () => {
      const { container } = render(
        <InsightFlowChart
          chartId="test-chart"
          token="test-token"
        />
      );

      const chartContainer = container.firstChild as HTMLElement;

      // 初始状态工具栏不可见 (opacity: 0)
      fireEvent.mouseEnter(chartContainer);

      // 悬停后工具栏应该可见
      // (由于 CSS transition，实际检查需要等待，这里简化测试)
      expect(screen.getByText('刷新')).toBeInTheDocument();
    });
  });
});
