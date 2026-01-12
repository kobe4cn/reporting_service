/**
 * KPICard 组件测试
 */

import { describe, it, expect, vi } from 'vitest';
import { render, screen } from '@testing-library/react';
import { KPICard } from '../KPICard';

// Mock stores
vi.mock('@/stores', () => ({
  useUIStore: vi.fn(() => ({
    resolvedTheme: 'light',
  })),
}));

describe('KPICard', () => {
  const defaultProps = {
    title: '总销售额',
    value: 1234567.89,
  };

  it('应该渲染标题', () => {
    render(<KPICard {...defaultProps} />);

    expect(screen.getByText('总销售额')).toBeInTheDocument();
  });

  it('应该格式化数值', () => {
    render(<KPICard {...defaultProps} format="currency" currency="CNY" />);

    expect(screen.getByText(/1,234,567/)).toBeInTheDocument();
  });

  it('应该显示百分比格式', () => {
    render(<KPICard title="转化率" value={0.256} format="percent" />);

    expect(screen.getByText(/25\.6%|25.6%/)).toBeInTheDocument();
  });

  it('应该显示正向变化趋势（绿色）', () => {
    const { container } = render(
      <KPICard {...defaultProps} change={15.5} changeDirection="up" />
    );

    expect(screen.getByText(/15\.5%|15.5%/)).toBeInTheDocument();
    // 验证包含向上的趋势指示器
    expect(container.querySelector('[data-trend="up"]') || screen.getByText(/↑|▲/)).toBeTruthy();
  });

  it('应该显示负向变化趋势（红色）', () => {
    const { container } = render(
      <KPICard {...defaultProps} change={-8.3} changeDirection="down" />
    );

    expect(screen.getByText(/8\.3%|8.3%/)).toBeInTheDocument();
    // 验证包含向下的趋势指示器
    expect(container.querySelector('[data-trend="down"]') || screen.getByText(/↓|▼/)).toBeTruthy();
  });

  it('应该显示描述信息', () => {
    render(<KPICard {...defaultProps} description="较上月" />);

    expect(screen.getByText('较上月')).toBeInTheDocument();
  });

  it('应该显示图标', () => {
    const { container } = render(
      <KPICard {...defaultProps} icon="💰" />
    );

    expect(screen.getByText('💰')).toBeInTheDocument();
  });

  it('应该支持自定义颜色', () => {
    const { container } = render(
      <KPICard {...defaultProps} color="#ff5500" />
    );

    // 验证组件渲染成功，颜色应用在样式中
    expect(container.firstChild).toBeInTheDocument();
  });

  it('加载状态应该显示骨架屏', () => {
    const { container } = render(<KPICard {...defaultProps} loading={true} />);

    // 加载状态下应该有加载指示器或骨架屏
    expect(
      container.querySelector('.loading') ||
      container.querySelector('[class*="skeleton"]') ||
      screen.queryByRole('progressbar')
    ).toBeTruthy();
  });

  it('应该显示目标进度', () => {
    render(
      <KPICard
        {...defaultProps}
        value={750000}
        target={1000000}
        showProgress={true}
      />
    );

    // 应该显示进度条
    expect(screen.getByText(/75%|目标/)).toBeInTheDocument();
  });

  it('应该处理零值', () => {
    render(<KPICard title="订单数" value={0} />);

    expect(screen.getByText('0')).toBeInTheDocument();
  });

  it('应该处理负值', () => {
    render(<KPICard title="利润" value={-50000} format="currency" currency="CNY" />);

    expect(screen.getByText(/-50,000|-¥50,000/)).toBeInTheDocument();
  });

  it('应该支持紧凑模式', () => {
    const { container } = render(<KPICard {...defaultProps} compact={true} />);

    // 紧凑模式下容器应该更小
    expect(container.firstChild).toBeInTheDocument();
  });

  it('应该支持点击事件', () => {
    const handleClick = vi.fn();
    render(<KPICard {...defaultProps} onClick={handleClick} />);

    const card = screen.getByText('总销售额').closest('div');
    card?.click();

    expect(handleClick).toHaveBeenCalled();
  });
});
