/**
 * ChartContainer 组件测试
 */

import { describe, it, expect, vi } from 'vitest';
import { render, screen } from '@testing-library/react';
import { ChartContainer } from '../ChartContainer';

// Mock stores
vi.mock('@/stores', () => ({
  useUIStore: vi.fn(() => ({
    resolvedTheme: 'light',
  })),
}));

describe('ChartContainer', () => {
  it('应该正确渲染子组件', () => {
    render(
      <ChartContainer>
        <div data-testid="child">Chart Content</div>
      </ChartContainer>
    );

    expect(screen.getByTestId('child')).toBeInTheDocument();
    expect(screen.getByText('Chart Content')).toBeInTheDocument();
  });

  it('应该显示加载状态', () => {
    render(
      <ChartContainer loading={true}>
        <div>Chart Content</div>
      </ChartContainer>
    );

    expect(screen.getByText('加载中...')).toBeInTheDocument();
  });

  it('应该显示错误状态', () => {
    const errorMessage = '数据加载失败';
    render(
      <ChartContainer error={errorMessage}>
        <div>Chart Content</div>
      </ChartContainer>
    );

    expect(screen.getByText(errorMessage)).toBeInTheDocument();
  });

  it('应该显示空数据状态', () => {
    render(
      <ChartContainer empty={true}>
        <div>Chart Content</div>
      </ChartContainer>
    );

    expect(screen.getByText('暂无数据')).toBeInTheDocument();
  });

  it('应该支持自定义空状态文案', () => {
    render(
      <ChartContainer empty={true} emptyMessage="没有找到数据">
        <div>Chart Content</div>
      </ChartContainer>
    );

    expect(screen.getByText('没有找到数据')).toBeInTheDocument();
  });

  it('应该支持自定义样式', () => {
    const { container } = render(
      <ChartContainer style={{ backgroundColor: 'red' }}>
        <div>Chart Content</div>
      </ChartContainer>
    );

    const wrapper = container.firstChild as HTMLElement;
    expect(wrapper.style.backgroundColor).toBe('red');
  });

  it('应该支持自定义 className', () => {
    const { container } = render(
      <ChartContainer className="custom-container">
        <div>Chart Content</div>
      </ChartContainer>
    );

    const wrapper = container.firstChild as HTMLElement;
    expect(wrapper).toHaveClass('custom-container');
  });

  it('加载状态优先于错误状态', () => {
    render(
      <ChartContainer loading={true} error="Error message">
        <div>Chart Content</div>
      </ChartContainer>
    );

    expect(screen.getByText('加载中...')).toBeInTheDocument();
    expect(screen.queryByText('Error message')).not.toBeInTheDocument();
  });

  it('错误状态优先于空数据状态', () => {
    const errorMessage = '加载错误';
    render(
      <ChartContainer error={errorMessage} empty={true}>
        <div>Chart Content</div>
      </ChartContainer>
    );

    expect(screen.getByText(errorMessage)).toBeInTheDocument();
    expect(screen.queryByText('暂无数据')).not.toBeInTheDocument();
  });
});
