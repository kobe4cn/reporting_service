/**
 * InsightFlow Chart 嵌入组件
 * 提供独立图表的嵌入功能
 */

import React, {
  forwardRef,
  useEffect,
  useImperativeHandle,
  useRef,
  useState,
  useCallback,
  useMemo,
} from 'react';
import ReactEChartsCore from 'echarts-for-react/lib/core';
import * as echarts from 'echarts/core';
import {
  BarChart,
  LineChart,
  PieChart,
  ScatterChart,
  RadarChart,
  FunnelChart,
  GaugeChart,
  HeatmapChart,
} from 'echarts/charts';
import {
  GridComponent,
  TooltipComponent,
  LegendComponent,
  TitleComponent,
  DataZoomComponent,
  ToolboxComponent,
} from 'echarts/components';
import { CanvasRenderer } from 'echarts/renderers';

import type {
  InsightFlowChartProps,
  EmbedInstance,
  EmbedError,
  InteractionEvent,
} from '../types';
import { useChartEmbed, useInteractionHandler } from './useInsightFlow';
import { generateThemeStyles } from '../core/ThemeProvider';

// 注册 ECharts 组件
echarts.use([
  BarChart,
  LineChart,
  PieChart,
  ScatterChart,
  RadarChart,
  FunnelChart,
  GaugeChart,
  HeatmapChart,
  GridComponent,
  TooltipComponent,
  LegendComponent,
  TitleComponent,
  DataZoomComponent,
  ToolboxComponent,
  CanvasRenderer,
]);

// ============================================================================
// 样式常量
// ============================================================================

const containerStyles: React.CSSProperties = {
  position: 'relative',
  overflow: 'hidden',
};

const loadingOverlayStyles: React.CSSProperties = {
  position: 'absolute',
  top: 0,
  left: 0,
  right: 0,
  bottom: 0,
  display: 'flex',
  alignItems: 'center',
  justifyContent: 'center',
  backgroundColor: 'var(--if-color-background, #ffffff)',
  zIndex: 100,
};

const errorContainerStyles: React.CSSProperties = {
  position: 'absolute',
  top: 0,
  left: 0,
  right: 0,
  bottom: 0,
  display: 'flex',
  flexDirection: 'column',
  alignItems: 'center',
  justifyContent: 'center',
  backgroundColor: 'var(--if-color-background, #ffffff)',
  color: 'var(--if-color-error, #d91515)',
  padding: '20px',
  textAlign: 'center',
};

const toolbarStyles: React.CSSProperties = {
  position: 'absolute',
  top: 8,
  right: 8,
  display: 'flex',
  gap: '4px',
  zIndex: 10,
  opacity: 0,
  transition: 'opacity 0.2s',
};

const toolbarButtonStyles: React.CSSProperties = {
  padding: '4px 8px',
  borderRadius: 'var(--if-border-radius-small, 4px)',
  border: '1px solid var(--if-color-border, #e9ebed)',
  backgroundColor: 'var(--if-color-surface, #f9fafb)',
  color: 'var(--if-color-text, #000716)',
  cursor: 'pointer',
  fontSize: 'var(--if-font-size-small, 12px)',
};

// ============================================================================
// 默认加载和错误组件
// ============================================================================

const DefaultLoadingContent: React.FC = () => (
  <div style={loadingOverlayStyles}>
    <div style={{ textAlign: 'center' }}>
      <div
        style={{
          width: 32,
          height: 32,
          border: '3px solid var(--if-color-border, #e9ebed)',
          borderTopColor: 'var(--if-color-primary, #0972d3)',
          borderRadius: '50%',
          animation: 'insightflow-spin 1s linear infinite',
        }}
      />
      <style>{`
        @keyframes insightflow-spin {
          to { transform: rotate(360deg); }
        }
      `}</style>
    </div>
  </div>
);

const DefaultErrorContent: React.FC<{ error: EmbedError; onRetry?: () => void }> = ({
  error,
  onRetry,
}) => (
  <div style={errorContainerStyles}>
    <div
      style={{
        width: 40,
        height: 40,
        borderRadius: '50%',
        backgroundColor: 'var(--if-color-error, #d91515)',
        color: '#fff',
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'center',
        fontSize: 20,
        marginBottom: 12,
      }}
    >
      !
    </div>
    <p style={{ margin: 0, color: 'var(--if-color-text-secondary, #5f6b7a)', fontSize: 12 }}>
      {error.message}
    </p>
    {onRetry && (
      <button
        style={{ ...toolbarButtonStyles, marginTop: 12 }}
        onClick={onRetry}
      >
        重试
      </button>
    )}
  </div>
);

// ============================================================================
// InsightFlowChart 组件
// ============================================================================

/**
 * InsightFlow Chart 嵌入组件
 */
export const InsightFlowChart = forwardRef<EmbedInstance, InsightFlowChartProps>(
  (props, ref) => {
    const {
      className,
      style,
      loadingContent,
      errorContent,
      instanceRef,
      onLoad,
      onError,
      onInteract,
      height = '100%',
      width = '100%',
      ...config
    } = props;

    // 使用 Chart 嵌入 Hook
    const {
      loading,
      error,
      initialized,
      refresh,
      setFilter,
      clearFilters,
      filterState,
      theme,
      chartConfig,
      showToolbar,
      allowDrillDown,
    } = useChartEmbed({
      ...config,
      height,
      width,
      onLoad,
      onError,
      onInteract,
    });

    // 引用
    const containerRef = useRef<HTMLDivElement>(null);
    const chartRef = useRef<ReactEChartsCore>(null);

    // 工具栏悬停状态
    const [isHovered, setIsHovered] = useState(false);

    // 交互处理器
    const { handleClick, handleDrillDown } = useInteractionHandler(onInteract);

    // 图表 ID
    const chartId = config.chartId ?? config.widgetId ?? config.datasetId ?? 'chart';

    // 创建实例
    const instance: EmbedInstance = useMemo(
      () => ({
        id: `chart-${chartId}`,
        initialized,
        refresh,
        destroy: () => {
          chartRef.current?.getEchartsInstance()?.dispose();
        },
        updateConfig: () => {},
        setFilter,
        clearFilters,
        getFilterState: () => filterState,
        exportData: async () => new Blob(),
        exportImage: async (format) => {
          const echartsInstance = chartRef.current?.getEchartsInstance();
          if (!echartsInstance) {
            return new Blob();
          }

          const dataUrl = echartsInstance.getDataURL({
            type: format === 'pdf' ? 'png' : 'png',
            pixelRatio: 2,
            backgroundColor: theme.colors.background,
          });

          // 转换 base64 为 Blob
          const byteString = atob(dataUrl.split(',')[1]);
          const mimeString = dataUrl.split(',')[0].split(':')[1].split(';')[0];
          const ab = new ArrayBuffer(byteString.length);
          const ia = new Uint8Array(ab);
          for (let i = 0; i < byteString.length; i++) {
            ia[i] = byteString.charCodeAt(i);
          }
          return new Blob([ab], { type: mimeString });
        },
        enterFullscreen: () => {
          containerRef.current?.requestFullscreen?.();
        },
        exitFullscreen: () => {
          document.exitFullscreen?.();
        },
        on: () => {},
        off: () => {},
      }),
      [initialized, refresh, setFilter, clearFilters, filterState, chartId, theme]
    );

    // 暴露实例
    useImperativeHandle(ref, () => instance, [instance]);

    useEffect(() => {
      if (instanceRef) {
        if (typeof instanceRef === 'function') {
          instanceRef(instance);
        } else {
          instanceRef.current = instance;
        }
      }
    }, [instance, instanceRef]);

    // 生成主题样式
    const themeStyles = useMemo(
      () => generateThemeStyles(theme, `.insightflow-chart-${chartId}`),
      [theme, chartId]
    );

    // 构建 ECharts 配置
    const echartsOption = useMemo(() => {
      // 基础配置 - 实际使用时应该根据 chartConfig 动态生成
      const baseOption: echarts.EChartsCoreOption = {
        color: theme.colors.chartPalette,
        backgroundColor: 'transparent',
        textStyle: {
          fontFamily: theme.typography.fontFamily,
          color: theme.colors.text,
        },
        title: config.chartConfig?.title
          ? {
              text: config.chartConfig.title,
              left: 'center',
              textStyle: {
                color: theme.colors.text,
                fontSize: theme.typography.fontSize.large,
                fontWeight: theme.typography.fontWeight.bold,
              },
            }
          : undefined,
        tooltip: {
          trigger: 'item',
          backgroundColor: theme.colors.surface,
          borderColor: theme.colors.border,
          textStyle: {
            color: theme.colors.text,
          },
        },
        legend: {
          bottom: 0,
          textStyle: {
            color: theme.colors.text,
          },
        },
        // 示例数据 - 实际应该从 API 获取
        xAxis: {
          type: 'category',
          data: ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'],
          axisLine: {
            lineStyle: {
              color: theme.colors.border,
            },
          },
          axisLabel: {
            color: theme.colors.textSecondary,
          },
        },
        yAxis: {
          type: 'value',
          axisLine: {
            lineStyle: {
              color: theme.colors.border,
            },
          },
          axisLabel: {
            color: theme.colors.textSecondary,
          },
          splitLine: {
            lineStyle: {
              color: theme.colors.border,
              type: 'dashed',
            },
          },
        },
        series: [
          {
            type: config.chartConfig?.type === 'line' ? 'line' : 'bar',
            data: [120, 200, 150, 80, 70, 110, 130],
            itemStyle: {
              borderRadius: [theme.borderRadius.small, theme.borderRadius.small, 0, 0],
            },
          },
        ],
        grid: {
          left: '3%',
          right: '4%',
          bottom: '15%',
          top: config.chartConfig?.title ? '15%' : '8%',
          containLabel: true,
        },
      };

      return baseOption;
    }, [config.chartConfig, theme]);

    // 处理图表事件
    const onChartEvents = useMemo(
      () => ({
        click: (params: any) => {
          handleClick(chartId, params);

          // 处理钻取
          if (allowDrillDown && params.data) {
            handleDrillDown(
              chartId,
              params.name ?? 'dimension',
              params.value,
              [{ dimension: params.name, value: params.value }]
            );
          }
        },
      }),
      [chartId, handleClick, handleDrillDown, allowDrillDown]
    );

    // 渲染加载状态
    if (loading && !initialized) {
      return (
        <div
          ref={containerRef}
          className={`insightflow-embed insightflow-chart insightflow-chart-${chartId} ${className ?? ''}`}
          style={{
            ...containerStyles,
            width,
            height,
            ...style,
          }}
        >
          <style>{themeStyles}</style>
          {loadingContent ?? <DefaultLoadingContent />}
        </div>
      );
    }

    // 渲染错误状态
    if (error) {
      const errorNode =
        typeof errorContent === 'function'
          ? errorContent(error)
          : errorContent ?? <DefaultErrorContent error={error} onRetry={refresh} />;

      return (
        <div
          ref={containerRef}
          className={`insightflow-embed insightflow-chart insightflow-chart-${chartId} ${className ?? ''}`}
          style={{
            ...containerStyles,
            width,
            height,
            ...style,
          }}
        >
          <style>{themeStyles}</style>
          {errorNode}
        </div>
      );
    }

    // 渲染图表
    return (
      <div
        ref={containerRef}
        className={`insightflow-embed insightflow-chart insightflow-chart-${chartId} ${className ?? ''}`}
        style={{
          ...containerStyles,
          width,
          height,
          backgroundColor: theme.colors.background,
          borderRadius: theme.borderRadius.medium,
          ...style,
        }}
        onMouseEnter={() => setIsHovered(true)}
        onMouseLeave={() => setIsHovered(false)}
      >
        <style>{themeStyles}</style>

        {/* 工具栏 */}
        {showToolbar && (
          <div style={{ ...toolbarStyles, opacity: isHovered ? 1 : 0 }}>
            <button style={toolbarButtonStyles} onClick={() => refresh()}>
              刷新
            </button>
            <button
              style={toolbarButtonStyles}
              onClick={async () => {
                const blob = await instance.exportImage('png');
                const url = URL.createObjectURL(blob);
                const a = document.createElement('a');
                a.href = url;
                a.download = `chart-${chartId}.png`;
                a.click();
                URL.revokeObjectURL(url);
              }}
            >
              下载
            </button>
            <button
              style={toolbarButtonStyles}
              onClick={() => instance.enterFullscreen()}
            >
              全屏
            </button>
          </div>
        )}

        {/* ECharts 图表 */}
        <ReactEChartsCore
          ref={chartRef}
          echarts={echarts}
          option={echartsOption}
          style={{ width: '100%', height: '100%' }}
          opts={{ renderer: 'canvas' }}
          onEvents={onChartEvents}
          notMerge={true}
          lazyUpdate={true}
        />

        {/* 加载覆盖层 */}
        {loading && (
          <div
            style={{
              ...loadingOverlayStyles,
              backgroundColor: 'rgba(255, 255, 255, 0.7)',
            }}
          >
            <DefaultLoadingContent />
          </div>
        )}
      </div>
    );
  }
);

InsightFlowChart.displayName = 'InsightFlowChart';

export default InsightFlowChart;
