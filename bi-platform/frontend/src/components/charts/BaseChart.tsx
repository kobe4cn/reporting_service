/**
 * ECharts 基础封装组件
 * 提供统一的图表渲染、主题、事件处理
 */

import React, { useRef, useEffect, useCallback, forwardRef, useImperativeHandle } from 'react';
import * as echarts from 'echarts/core';
import {
  BarChart,
  LineChart,
  PieChart,
  ScatterChart,
  RadarChart,
  HeatmapChart,
  FunnelChart,
  GaugeChart,
} from 'echarts/charts';
import {
  TitleComponent,
  TooltipComponent,
  GridComponent,
  LegendComponent,
  DataZoomComponent,
  ToolboxComponent,
  VisualMapComponent,
  MarkLineComponent,
  MarkPointComponent,
  MarkAreaComponent,
} from 'echarts/components';
import { CanvasRenderer } from 'echarts/renderers';
import type { EChartsOption } from 'echarts';
import type { EChartsType } from 'echarts/core';
import { useUIStore } from '@/stores';
import { getChartTheme } from './chartTheme';

// 注册 ECharts 组件
echarts.use([
  BarChart,
  LineChart,
  PieChart,
  ScatterChart,
  RadarChart,
  HeatmapChart,
  FunnelChart,
  GaugeChart,
  TitleComponent,
  TooltipComponent,
  GridComponent,
  LegendComponent,
  DataZoomComponent,
  ToolboxComponent,
  VisualMapComponent,
  MarkLineComponent,
  MarkPointComponent,
  MarkAreaComponent,
  CanvasRenderer,
]);

export interface BaseChartProps {
  option: EChartsOption;
  style?: React.CSSProperties;
  className?: string;
  height?: string | number;
  loading?: boolean;
  notMerge?: boolean;
  lazyUpdate?: boolean;
  showLoading?: boolean;
  loadingOption?: object;
  onChartReady?: (chart: EChartsType) => void;
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  onEvents?: Record<string, (params: any) => void>;
  autoResize?: boolean;
}

export interface BaseChartRef {
  getEchartsInstance: () => EChartsType | null;
  resize: () => void;
  clear: () => void;
  dispose: () => void;
}

/**
 * ECharts 基础封装组件
 */
export const BaseChart = forwardRef<BaseChartRef, BaseChartProps>(
  (
    {
      option,
      style,
      className,
      height,
      loading = false,
      notMerge = false,
      lazyUpdate = false,
      showLoading = true,
      loadingOption,
      onChartReady,
      onEvents,
      autoResize = true,
    },
    ref
  ) => {
    const containerRef = useRef<HTMLDivElement>(null);
    const chartRef = useRef<EChartsType | null>(null);
    const { resolvedTheme } = useUIStore();

    // 暴露方法给父组件
    useImperativeHandle(ref, () => ({
      getEchartsInstance: () => chartRef.current,
      resize: () => chartRef.current?.resize(),
      clear: () => chartRef.current?.clear(),
      dispose: () => {
        chartRef.current?.dispose();
        chartRef.current = null;
      },
    }));

    // 初始化图表
    const initChart = useCallback(() => {
      if (!containerRef.current) return;

      // 如果已存在实例，先销毁
      if (chartRef.current) {
        chartRef.current.dispose();
      }

      // 创建新实例
      const chart = echarts.init(containerRef.current, undefined, {
        renderer: 'canvas',
      });
      chartRef.current = chart;

      // 触发 ready 回调
      onChartReady?.(chart);

      return chart;
    }, [onChartReady]);

    // 更新图表配置
    const updateChart = useCallback(() => {
      if (!chartRef.current) return;

      const themeOption = getChartTheme(resolvedTheme);
      const mergedOption = echarts.util.merge(
        echarts.util.clone(themeOption),
        option,
        true
      );

      chartRef.current.setOption(mergedOption, {
        notMerge,
        lazyUpdate,
      });
    }, [option, resolvedTheme, notMerge, lazyUpdate]);

    // 绑定事件
    const bindEvents = useCallback(() => {
      if (!chartRef.current || !onEvents) return;

      // 移除所有事件
      chartRef.current.off('click');
      chartRef.current.off('dblclick');
      chartRef.current.off('mousedown');
      chartRef.current.off('mousemove');
      chartRef.current.off('mouseup');
      chartRef.current.off('mouseover');
      chartRef.current.off('mouseout');
      chartRef.current.off('legendselectchanged');
      chartRef.current.off('datazoom');

      // 绑定新事件
      Object.entries(onEvents).forEach(([eventName, handler]) => {
        chartRef.current?.on(eventName, handler);
      });
    }, [onEvents]);

    // 初始化
    useEffect(() => {
      const chart = initChart();
      if (chart) {
        updateChart();
        bindEvents();
      }

      return () => {
        chartRef.current?.dispose();
        chartRef.current = null;
      };
    }, []);

    // 更新配置
    useEffect(() => {
      updateChart();
    }, [updateChart]);

    // 绑定事件
    useEffect(() => {
      bindEvents();
    }, [bindEvents]);

    // 处理 loading 状态
    useEffect(() => {
      if (!chartRef.current) return;

      if (loading && showLoading) {
        chartRef.current.showLoading('default', {
          text: '加载中...',
          color: resolvedTheme === 'dark' ? '#539fe5' : '#0972d3',
          textColor: resolvedTheme === 'dark' ? '#d1d5db' : '#000716',
          maskColor: resolvedTheme === 'dark' ? 'rgba(15, 27, 42, 0.8)' : 'rgba(255, 255, 255, 0.8)',
          ...loadingOption,
        });
      } else {
        chartRef.current.hideLoading();
      }
    }, [loading, showLoading, loadingOption, resolvedTheme]);

    // 自动调整大小
    useEffect(() => {
      if (!autoResize) return;

      const resizeObserver = new ResizeObserver(() => {
        chartRef.current?.resize();
      });

      if (containerRef.current) {
        resizeObserver.observe(containerRef.current);
      }

      return () => {
        resizeObserver.disconnect();
      };
    }, [autoResize]);

    // 主题变化时重新渲染
    useEffect(() => {
      updateChart();
    }, [resolvedTheme, updateChart]);

    return (
      <div
        ref={containerRef}
        className={className}
        style={{
          width: '100%',
          height: height || '100%',
          minHeight: 200,
          ...style,
        }}
      />
    );
  }
);

BaseChart.displayName = 'BaseChart';

export default BaseChart;
