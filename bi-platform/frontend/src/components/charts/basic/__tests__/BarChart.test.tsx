/**
 * BarChart 组件测试
 */

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render } from '@testing-library/react';
import { BarChart } from '../BarChart';

// Mock stores
vi.mock('@/stores', () => ({
  useUIStore: vi.fn(() => ({
    resolvedTheme: 'light',
  })),
}));

// Mock BaseChart
vi.mock('../../BaseChart', () => ({
  BaseChart: vi.fn(({ option }: { option: object }) => (
    <div data-testid="base-chart" data-option={JSON.stringify(option)} />
  )),
}));

describe('BarChart', () => {
  const defaultData = {
    categories: ['一月', '二月', '三月', '四月', '五月'],
    series: [
      {
        name: '销售额',
        data: [120, 200, 150, 80, 70],
      },
    ],
  };

  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('应该渲染 BaseChart', () => {
    const { getByTestId } = render(<BarChart data={defaultData} />);

    expect(getByTestId('base-chart')).toBeInTheDocument();
  });

  it('应该正确传递数据', () => {
    const { getByTestId } = render(<BarChart data={defaultData} />);

    const chart = getByTestId('base-chart');
    const option = JSON.parse(chart.getAttribute('data-option') || '{}');

    // 验证 xAxis 包含类别
    expect(option.xAxis.data).toEqual(defaultData.categories);
  });

  it('应该支持多系列数据', () => {
    const multiSeriesData = {
      categories: ['Q1', 'Q2', 'Q3', 'Q4'],
      series: [
        { name: '产品A', data: [100, 200, 150, 180] },
        { name: '产品B', data: [80, 150, 120, 200] },
      ],
    };

    const { getByTestId } = render(<BarChart data={multiSeriesData} />);

    const chart = getByTestId('base-chart');
    const option = JSON.parse(chart.getAttribute('data-option') || '{}');

    expect(option.series).toHaveLength(2);
  });

  it('应该支持水平柱状图', () => {
    const { getByTestId } = render(
      <BarChart data={defaultData} horizontal={true} />
    );

    const chart = getByTestId('base-chart');
    const option = JSON.parse(chart.getAttribute('data-option') || '{}');

    // 水平模式下 yAxis 应该是类别轴
    expect(option.yAxis.type).toBe('category');
  });

  it('应该支持堆叠模式', () => {
    const stackedData = {
      categories: ['A', 'B', 'C'],
      series: [
        { name: '系列1', data: [10, 20, 30] },
        { name: '系列2', data: [15, 25, 35] },
      ],
    };

    const { getByTestId } = render(
      <BarChart data={stackedData} stacked={true} />
    );

    const chart = getByTestId('base-chart');
    const option = JSON.parse(chart.getAttribute('data-option') || '{}');

    // 堆叠模式下系列应该有 stack 属性
    option.series.forEach((s: { stack?: string }) => {
      expect(s.stack).toBeDefined();
    });
  });

  it('应该支持自定义颜色', () => {
    const colors = ['#ff0000', '#00ff00', '#0000ff'];
    const { getByTestId } = render(
      <BarChart data={defaultData} colors={colors} />
    );

    const chart = getByTestId('base-chart');
    const option = JSON.parse(chart.getAttribute('data-option') || '{}');

    expect(option.color).toEqual(colors);
  });

  it('应该支持显示/隐藏图例', () => {
    const { getByTestId, rerender } = render(
      <BarChart data={defaultData} showLegend={true} />
    );

    let chart = getByTestId('base-chart');
    let option = JSON.parse(chart.getAttribute('data-option') || '{}');
    expect(option.legend.show).toBe(true);

    rerender(<BarChart data={defaultData} showLegend={false} />);

    chart = getByTestId('base-chart');
    option = JSON.parse(chart.getAttribute('data-option') || '{}');
    expect(option.legend.show).toBe(false);
  });

  it('应该支持数据标签', () => {
    const { getByTestId } = render(
      <BarChart data={defaultData} showLabels={true} />
    );

    const chart = getByTestId('base-chart');
    const option = JSON.parse(chart.getAttribute('data-option') || '{}');

    expect(option.series[0].label?.show).toBe(true);
  });

  it('应该支持自定义标题', () => {
    const { getByTestId } = render(
      <BarChart data={defaultData} title="月度销售趋势" />
    );

    const chart = getByTestId('base-chart');
    const option = JSON.parse(chart.getAttribute('data-option') || '{}');

    expect(option.title.text).toBe('月度销售趋势');
  });

  it('应该处理空数据', () => {
    const emptyData = {
      categories: [],
      series: [],
    };

    const { getByTestId } = render(<BarChart data={emptyData} />);

    expect(getByTestId('base-chart')).toBeInTheDocument();
  });

  it('应该支持圆角柱子', () => {
    const { getByTestId } = render(
      <BarChart data={defaultData} barBorderRadius={4} />
    );

    const chart = getByTestId('base-chart');
    const option = JSON.parse(chart.getAttribute('data-option') || '{}');

    expect(option.series[0].itemStyle?.borderRadius).toBe(4);
  });
});
