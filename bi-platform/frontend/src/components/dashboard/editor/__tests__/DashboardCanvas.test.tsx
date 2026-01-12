/**
 * DashboardCanvas 组件测试
 */

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/react';
import { DashboardCanvas } from '../DashboardCanvas';
import type { WidgetLayout } from '@/types';

// Mock stores
const mockDashboardStore = {
  selection: { widgetIds: [] },
  clearSelection: vi.fn(),
  getState: () => mockDashboardStore,
};

vi.mock('@/stores', () => ({
  useDashboardStore: Object.assign(vi.fn(() => mockDashboardStore), {
    getState: () => mockDashboardStore,
  }),
  useUIStore: vi.fn(() => ({
    resolvedTheme: 'light',
  })),
}));

// Mock WidgetWrapper
vi.mock('../WidgetWrapper', () => ({
  WidgetWrapper: ({ children, widget }: { children: React.ReactNode; widget: WidgetLayout }) => (
    <div data-testid={`widget-${widget.id}`}>{children}</div>
  ),
}));

// Mock gridUtils
vi.mock('../gridUtils', () => ({
  calculateCanvasHeight: vi.fn(() => 800),
  generateGridLines: vi.fn(() => ({
    vertical: [0, 100, 200],
    horizontal: [0, 100, 200],
  })),
}));

describe('DashboardCanvas', () => {
  const defaultGridConfig = {
    columns: 12,
    rowHeight: 50,
    gap: 16,
    containerWidth: 1200,
  };

  const mockWidgets: WidgetLayout[] = [
    {
      id: 'widget-1',
      widgetId: 'w-1',
      x: 0,
      y: 0,
      width: 4,
      height: 3,
      minWidth: 2,
      minHeight: 2,
    },
    {
      id: 'widget-2',
      widgetId: 'w-2',
      x: 4,
      y: 0,
      width: 4,
      height: 3,
      minWidth: 2,
      minHeight: 2,
    },
  ];

  const defaultProps = {
    widgets: mockWidgets,
    gridConfig: defaultGridConfig,
    isEditing: true,
    showGrid: true,
    zoom: 1,
    onWidgetSelect: vi.fn(),
    onWidgetConfigure: vi.fn(),
    onWidgetDelete: vi.fn(),
    onWidgetDuplicate: vi.fn(),
    onWidgetResize: vi.fn(),
    renderWidget: (widget: WidgetLayout) => (
      <div data-testid={`widget-content-${widget.id}`}>Widget Content</div>
    ),
  };

  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('应该渲染所有 widgets', () => {
    render(<DashboardCanvas {...defaultProps} />);

    expect(screen.getByTestId('widget-widget-1')).toBeInTheDocument();
    expect(screen.getByTestId('widget-widget-2')).toBeInTheDocument();
  });

  it('应该渲染 widget 内容', () => {
    render(<DashboardCanvas {...defaultProps} />);

    expect(screen.getByTestId('widget-content-widget-1')).toBeInTheDocument();
    expect(screen.getByTestId('widget-content-widget-2')).toBeInTheDocument();
  });

  it('空状态时应该显示提示', () => {
    render(<DashboardCanvas {...defaultProps} widgets={[]} />);

    expect(screen.getByText('从左侧拖拽组件到这里')).toBeInTheDocument();
  });

  it('非编辑模式空状态应该显示不同提示', () => {
    render(<DashboardCanvas {...defaultProps} widgets={[]} isEditing={false} />);

    expect(screen.getByText('暂无内容')).toBeInTheDocument();
  });

  it('编辑模式下应该显示网格', () => {
    const { container } = render(<DashboardCanvas {...defaultProps} />);

    const svg = container.querySelector('svg');
    expect(svg).toBeInTheDocument();
  });

  it('非编辑模式下不应该显示网格', () => {
    const { container } = render(
      <DashboardCanvas {...defaultProps} isEditing={false} />
    );

    const svg = container.querySelector('svg');
    expect(svg).not.toBeInTheDocument();
  });

  it('showGrid 为 false 时不显示网格', () => {
    const { container } = render(
      <DashboardCanvas {...defaultProps} showGrid={false} />
    );

    const svg = container.querySelector('svg');
    expect(svg).not.toBeInTheDocument();
  });

  it('点击画布空白区域应该清除选择', () => {
    const { container } = render(<DashboardCanvas {...defaultProps} />);

    const canvas = container.firstChild as HTMLElement;
    fireEvent.click(canvas);

    expect(mockDashboardStore.clearSelection).toHaveBeenCalled();
  });

  it('应该正确应用缩放', () => {
    const { container } = render(
      <DashboardCanvas {...defaultProps} zoom={0.8} />
    );

    const canvas = container.firstChild as HTMLElement;
    expect(canvas.style.transform).toBe('scale(0.8)');
  });

  it('应该应用正确的容器宽度', () => {
    const { container } = render(<DashboardCanvas {...defaultProps} />);

    const canvas = container.firstChild as HTMLElement;
    expect(canvas.style.width).toBe('1200px');
  });
});
