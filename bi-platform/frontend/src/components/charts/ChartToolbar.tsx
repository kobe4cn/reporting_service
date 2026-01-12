/**
 * 图表工具栏组件
 * 提供缩放、导出（PNG/SVG）、全屏等功能
 */

import React, { useState, useCallback, useRef } from 'react';
import {
  SpaceBetween,
  Button,
  ButtonDropdown,
  Box,
  Popover,
  Slider,
  Toggle,
  Icon,
} from '@cloudscape-design/components';
import type { EChartsType } from 'echarts/core';

export interface ChartToolbarProps {
  /** ECharts 实例获取函数 */
  getChartInstance: () => EChartsType | null;
  /** 图表标题（用于导出文件名） */
  chartTitle?: string;
  /** 是否显示缩放控制 */
  showZoomControls?: boolean;
  /** 是否显示导出按钮 */
  showExportButton?: boolean;
  /** 是否显示全屏按钮 */
  showFullscreenButton?: boolean;
  /** 是否显示刷新按钮 */
  showRefreshButton?: boolean;
  /** 当前缩放级别 */
  zoomLevel?: number;
  /** 缩放级别变更回调 */
  onZoomChange?: (level: number) => void;
  /** 刷新回调 */
  onRefresh?: () => void;
  /** 全屏切换回调 */
  onFullscreenToggle?: () => void;
  /** 是否全屏 */
  isFullscreen?: boolean;
  /** 紧凑模式 */
  compact?: boolean;
}

export function ChartToolbar({
  getChartInstance,
  chartTitle = 'chart',
  showZoomControls = true,
  showExportButton = true,
  showFullscreenButton = true,
  showRefreshButton = false,
  zoomLevel = 100,
  onZoomChange,
  onRefresh,
  onFullscreenToggle,
  isFullscreen = false,
  compact = false,
}: ChartToolbarProps) {
  const [exporting, setExporting] = useState(false);

  // 导出为 PNG
  const exportAsPNG = useCallback(async () => {
    const chart = getChartInstance();
    if (!chart) return;

    setExporting(true);
    try {
      const dataUrl = chart.getDataURL({
        type: 'png',
        pixelRatio: 2,
        backgroundColor: '#fff',
      });

      const link = document.createElement('a');
      link.download = `${chartTitle}-${Date.now()}.png`;
      link.href = dataUrl;
      link.click();
    } finally {
      setExporting(false);
    }
  }, [getChartInstance, chartTitle]);

  // 导出为 SVG
  const exportAsSVG = useCallback(async () => {
    const chart = getChartInstance();
    if (!chart) return;

    setExporting(true);
    try {
      // 需要使用 SVG 渲染器才能导出 SVG
      // 这里使用 canvas 转换为 SVG 的替代方案
      const dataUrl = chart.getDataURL({
        type: 'svg',
        pixelRatio: 2,
        backgroundColor: '#fff',
      });

      const link = document.createElement('a');
      link.download = `${chartTitle}-${Date.now()}.svg`;
      link.href = dataUrl;
      link.click();
    } catch {
      // 如果 SVG 导出失败，尝试使用 PNG
      console.warn('SVG 导出不支持，使用 PNG 代替');
      await exportAsPNG();
    } finally {
      setExporting(false);
    }
  }, [getChartInstance, chartTitle, exportAsPNG]);

  // 复制到剪贴板
  const copyToClipboard = useCallback(async () => {
    const chart = getChartInstance();
    if (!chart) return;

    try {
      const dataUrl = chart.getDataURL({
        type: 'png',
        pixelRatio: 2,
        backgroundColor: '#fff',
      });

      // 将 dataURL 转换为 Blob
      const response = await fetch(dataUrl);
      const blob = await response.blob();

      // 写入剪贴板
      await navigator.clipboard.write([
        new ClipboardItem({ 'image/png': blob }),
      ]);

      // 可以添加一个 toast 提示
      console.log('图表已复制到剪贴板');
    } catch (err) {
      console.error('复制失败:', err);
    }
  }, [getChartInstance]);

  // 缩放控制
  const handleZoomIn = useCallback(() => {
    const newLevel = Math.min(zoomLevel + 10, 200);
    onZoomChange?.(newLevel);
  }, [zoomLevel, onZoomChange]);

  const handleZoomOut = useCallback(() => {
    const newLevel = Math.max(zoomLevel - 10, 50);
    onZoomChange?.(newLevel);
  }, [zoomLevel, onZoomChange]);

  const handleZoomReset = useCallback(() => {
    onZoomChange?.(100);
  }, [onZoomChange]);

  // 导出选项
  const exportItems = [
    {
      id: 'png',
      text: '导出为 PNG',
      iconName: 'download' as const,
    },
    {
      id: 'svg',
      text: '导出为 SVG',
      iconName: 'download' as const,
    },
    {
      id: 'copy',
      text: '复制到剪贴板',
      iconName: 'copy' as const,
    },
  ];

  const handleExportAction = useCallback(
    (itemId: string) => {
      switch (itemId) {
        case 'png':
          exportAsPNG();
          break;
        case 'svg':
          exportAsSVG();
          break;
        case 'copy':
          copyToClipboard();
          break;
      }
    },
    [exportAsPNG, exportAsSVG, copyToClipboard]
  );

  if (compact) {
    return (
      <SpaceBetween direction="horizontal" size="xxs">
        {showZoomControls && (
          <>
            <Button variant="icon" iconName="zoom-out" onClick={handleZoomOut} />
            <Box fontSize="body-s" padding={{ horizontal: 'xxs' }}>
              {zoomLevel}%
            </Box>
            <Button variant="icon" iconName="zoom-in" onClick={handleZoomIn} />
          </>
        )}
        {showExportButton && (
          <ButtonDropdown
            variant="icon"
            items={exportItems}
            onItemClick={({ detail }) => handleExportAction(detail.id)}
            loading={exporting}
          />
        )}
        {showFullscreenButton && (
          <Button
            variant="icon"
            iconName={isFullscreen ? 'shrink' : 'expand'}
            onClick={onFullscreenToggle}
          />
        )}
      </SpaceBetween>
    );
  }

  return (
    <SpaceBetween direction="horizontal" size="xs">
      {/* 缩放控制 */}
      {showZoomControls && (
        <SpaceBetween direction="horizontal" size="xxs">
          <Button variant="icon" iconName="zoom-out" onClick={handleZoomOut}>
            缩小
          </Button>
          <Popover
            dismissButton={false}
            position="bottom"
            size="small"
            triggerType="custom"
            content={
              <Box padding="s">
                <Slider
                  value={zoomLevel}
                  onChange={({ detail }) => onZoomChange?.(detail.value)}
                  min={50}
                  max={200}
                  step={10}
                />
              </Box>
            }
          >
            <Button variant="normal">
              {zoomLevel}%
            </Button>
          </Popover>
          <Button variant="icon" iconName="zoom-in" onClick={handleZoomIn}>
            放大
          </Button>
          <Button variant="icon" iconName="redo" onClick={handleZoomReset}>
            重置
          </Button>
        </SpaceBetween>
      )}

      {/* 刷新按钮 */}
      {showRefreshButton && (
        <Button variant="icon" iconName="refresh" onClick={onRefresh}>
          刷新
        </Button>
      )}

      {/* 导出按钮 */}
      {showExportButton && (
        <ButtonDropdown
          items={exportItems}
          onItemClick={({ detail }) => handleExportAction(detail.id)}
          loading={exporting}
        >
          导出
        </ButtonDropdown>
      )}

      {/* 全屏按钮 */}
      {showFullscreenButton && (
        <Button
          variant="icon"
          iconName={isFullscreen ? 'shrink' : 'expand'}
          onClick={onFullscreenToggle}
        >
          {isFullscreen ? '退出全屏' : '全屏'}
        </Button>
      )}
    </SpaceBetween>
  );
}

/**
 * 带工具栏的图表容器
 */
export interface ChartWithToolbarProps {
  /** 图表渲染函数 */
  children: (props: { zoomLevel: number }) => React.ReactNode;
  /** 图表标题 */
  title?: string;
  /** ECharts 实例引用 */
  chartRef: React.RefObject<{ getEchartsInstance: () => EChartsType | null }>;
  /** 工具栏位置 */
  toolbarPosition?: 'top' | 'bottom';
  /** 是否显示工具栏 */
  showToolbar?: boolean;
  /** 刷新回调 */
  onRefresh?: () => void;
  /** 容器样式 */
  style?: React.CSSProperties;
  /** 容器类名 */
  className?: string;
}

export function ChartWithToolbar({
  children,
  title = 'chart',
  chartRef,
  toolbarPosition = 'top',
  showToolbar = true,
  onRefresh,
  style,
  className,
}: ChartWithToolbarProps) {
  const [zoomLevel, setZoomLevel] = useState(100);
  const [isFullscreen, setIsFullscreen] = useState(false);
  const containerRef = useRef<HTMLDivElement>(null);

  // 切换全屏
  const handleFullscreenToggle = useCallback(async () => {
    if (!containerRef.current) return;

    if (!isFullscreen) {
      try {
        await containerRef.current.requestFullscreen();
        setIsFullscreen(true);
      } catch (err) {
        console.error('全屏请求失败:', err);
      }
    } else {
      try {
        await document.exitFullscreen();
        setIsFullscreen(false);
      } catch (err) {
        console.error('退出全屏失败:', err);
      }
    }
  }, [isFullscreen]);

  // 监听全屏变化
  React.useEffect(() => {
    const handleFullscreenChange = () => {
      setIsFullscreen(!!document.fullscreenElement);
    };

    document.addEventListener('fullscreenchange', handleFullscreenChange);
    return () => {
      document.removeEventListener('fullscreenchange', handleFullscreenChange);
    };
  }, []);

  const getChartInstance = useCallback(() => {
    return chartRef.current?.getEchartsInstance() ?? null;
  }, [chartRef]);

  const toolbar = showToolbar && (
    <Box padding={{ vertical: 'xxs' }}>
      <ChartToolbar
        getChartInstance={getChartInstance}
        chartTitle={title}
        zoomLevel={zoomLevel}
        onZoomChange={setZoomLevel}
        onRefresh={onRefresh}
        onFullscreenToggle={handleFullscreenToggle}
        isFullscreen={isFullscreen}
        showRefreshButton={!!onRefresh}
      />
    </Box>
  );

  return (
    <div
      ref={containerRef}
      className={className}
      style={{
        display: 'flex',
        flexDirection: 'column',
        height: '100%',
        backgroundColor: isFullscreen ? '#fff' : 'transparent',
        ...style,
      }}
    >
      {toolbarPosition === 'top' && toolbar}
      <div
        style={{
          flex: 1,
          transform: `scale(${zoomLevel / 100})`,
          transformOrigin: 'top left',
          width: `${10000 / zoomLevel}%`,
          height: `${10000 / zoomLevel}%`,
        }}
      >
        {children({ zoomLevel })}
      </div>
      {toolbarPosition === 'bottom' && toolbar}
    </div>
  );
}

/**
 * 图表导出工具函数
 */
export const chartExportUtils = {
  /**
   * 导出 ECharts 实例为图片
   */
  exportChart: async (
    chart: EChartsType,
    options: {
      type?: 'png' | 'svg' | 'jpeg';
      filename?: string;
      pixelRatio?: number;
      backgroundColor?: string;
    } = {}
  ) => {
    const {
      type = 'png',
      filename = `chart-${Date.now()}`,
      pixelRatio = 2,
      backgroundColor = '#fff',
    } = options;

    const dataUrl = chart.getDataURL({
      type: type === 'svg' ? 'svg' : type,
      pixelRatio,
      backgroundColor,
    });

    const link = document.createElement('a');
    link.download = `${filename}.${type}`;
    link.href = dataUrl;
    link.click();
  },

  /**
   * 获取图表的 Base64 数据
   */
  getChartBase64: (
    chart: EChartsType,
    options: {
      type?: 'png' | 'svg' | 'jpeg';
      pixelRatio?: number;
      backgroundColor?: string;
    } = {}
  ): string => {
    const {
      type = 'png',
      pixelRatio = 2,
      backgroundColor = '#fff',
    } = options;

    return chart.getDataURL({
      type: type === 'svg' ? 'svg' : type,
      pixelRatio,
      backgroundColor,
    });
  },

  /**
   * 复制图表到剪贴板
   */
  copyChartToClipboard: async (chart: EChartsType): Promise<boolean> => {
    try {
      const dataUrl = chart.getDataURL({
        type: 'png',
        pixelRatio: 2,
        backgroundColor: '#fff',
      });

      const response = await fetch(dataUrl);
      const blob = await response.blob();

      await navigator.clipboard.write([
        new ClipboardItem({ 'image/png': blob }),
      ]);

      return true;
    } catch (err) {
      console.error('复制失败:', err);
      return false;
    }
  },
};

export default ChartToolbar;
