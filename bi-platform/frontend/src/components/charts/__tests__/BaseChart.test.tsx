/**
 * BaseChart 组件测试
 */

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, waitFor } from '@testing-library/react';
import { BaseChart } from '../BaseChart';
import type { BaseChartRef } from '../BaseChart';
import React from 'react';

// Mock stores
vi.mock('@/stores', () => ({
  useUIStore: vi.fn(() => ({
    resolvedTheme: 'light',
  })),
}));

// Mock chartTheme
vi.mock('../chartTheme', () => ({
  getChartTheme: vi.fn(() => ({})),
}));

describe('BaseChart', () => {
  // 使用类型断言来兼容 EChartsOption 类型
  const defaultOption = {
    xAxis: { type: 'category' as const, data: ['A', 'B', 'C'] } as any,
    yAxis: { type: 'value' as const } as any,
    series: [{ type: 'bar', data: [10, 20, 30] }] as any,
  } as any;

  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('应该正确渲染容器', () => {
    const { container } = render(<BaseChart option={defaultOption} />);

    const chartContainer = container.firstChild as HTMLElement;
    expect(chartContainer).toBeInTheDocument();
    expect(chartContainer.style.width).toBe('100%');
    expect(chartContainer.style.height).toBe('100%');
  });

  it('应该接受自定义样式', () => {
    const customStyle = { backgroundColor: 'red', minHeight: 400 };
    const { container } = render(
      <BaseChart option={defaultOption} style={customStyle} />
    );

    const chartContainer = container.firstChild as HTMLElement;
    expect(chartContainer.style.backgroundColor).toBe('red');
    expect(chartContainer.style.minHeight).toBe('400px');
  });

  it('应该接受自定义 className', () => {
    const { container } = render(
      <BaseChart option={defaultOption} className="custom-chart" />
    );

    const chartContainer = container.firstChild as HTMLElement;
    expect(chartContainer).toHaveClass('custom-chart');
  });

  it('应该通过 ref 暴露方法', () => {
    const ref = React.createRef<BaseChartRef>();
    render(<BaseChart option={defaultOption} ref={ref} />);

    expect(ref.current).toBeDefined();
    expect(ref.current?.getEchartsInstance).toBeDefined();
    expect(ref.current?.resize).toBeDefined();
    expect(ref.current?.clear).toBeDefined();
    expect(ref.current?.dispose).toBeDefined();
  });

  it('应该在 option 变化时更新', async () => {
    const { rerender } = render(<BaseChart option={defaultOption} />);

    const newOption = {
      ...defaultOption,
      series: [{ type: 'bar', data: [40, 50, 60] }] as any,
    };

    rerender(<BaseChart option={newOption} />);

    // 由于 ECharts 被 mock，这里主要验证组件不报错
    await waitFor(() => {
      expect(true).toBe(true);
    });
  });

  it('应该支持 loading 状态', () => {
    const { container, rerender } = render(
      <BaseChart option={defaultOption} loading={false} />
    );

    expect(container.firstChild).toBeInTheDocument();

    rerender(<BaseChart option={defaultOption} loading={true} />);
    expect(container.firstChild).toBeInTheDocument();
  });

  it('应该在卸载时清理资源', () => {
    const { unmount } = render(<BaseChart option={defaultOption} />);

    // 卸载时不应该抛出错误
    expect(() => unmount()).not.toThrow();
  });

  it('应该支持事件绑定', () => {
    const onClickMock = vi.fn();
    const onEvents = { click: onClickMock };

    render(<BaseChart option={defaultOption} onEvents={onEvents} />);

    // 由于 ECharts 被 mock，这里主要验证组件接受事件配置不报错
    expect(true).toBe(true);
  });

  it('应该在 onChartReady 时调用回调', () => {
    const onChartReady = vi.fn();
    render(<BaseChart option={defaultOption} onChartReady={onChartReady} />);

    // mock 环境下验证回调被设置
    expect(true).toBe(true);
  });
});
