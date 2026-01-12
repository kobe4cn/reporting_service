/**
 * 嵌入仪表板组件
 *
 * 支持将 InsightFlow 仪表板嵌入到第三方应用中
 */

import React, { useEffect, useRef, useState, useCallback } from 'react';
import type {
  EmbeddedDashboardProps,
  DashboardInfo,
  EmbedError,
  ChartClickEvent,
  DrillEvent,
} from '../types';
import { useInsightFlow } from '../context/InsightFlowContext';

/**
 * 嵌入仪表板组件
 *
 * @example
 * ```tsx
 * <EmbeddedDashboard
 *   embedId="embed-123"
 *   dashboardId="dashboard-456"
 *   auth={{ type: 'token', token: 'jwt-token' }}
 *   theme={{ mode: 'light' }}
 *   onLoad={(info) => console.log('Loaded:', info)}
 *   onError={(error) => console.error('Error:', error)}
 * />
 * ```
 */
export const EmbeddedDashboard: React.FC<EmbeddedDashboardProps> = ({
  embedId,
  dashboardId,
  auth,
  theme,
  rls,
  locale = 'zh-CN',
  timezone,
  responsive = true,
  refreshInterval = 0,
  showToolbar = true,
  showFilters = true,
  allowExport = false,
  allowFullscreen = true,
  initialFilters,
  containerStyle,
  containerClassName,
  layoutMode = 'auto',
  showTitle = true,
  showDescription = false,
  allowLayoutEdit = false,
  hiddenCharts,
  highlightedChart,
  maxColumns,
  chartGap,
  onLoad,
  onError,
  onFilterChange,
  onChartClick,
  onDrill,
  onDataRefresh,
}) => {
  const sdk = useInsightFlow();
  const containerRef = useRef<HTMLDivElement>(null);
  const iframeRef = useRef<HTMLIFrameElement>(null);

  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<EmbedError | null>(null);
  const [dashboardInfo, setDashboardInfo] = useState<DashboardInfo | null>(null);
  const [currentFilters, setCurrentFilters] = useState<Record<string, unknown>>(initialFilters || {});

  // 构建 iframe URL
  const buildEmbedUrl = useCallback(() => {
    const params = new URLSearchParams();
    if (embedId) params.set('embedId', embedId);
    params.set('dashboardId', dashboardId);
    params.set('locale', locale);
    params.set('theme', theme?.mode || 'light');
    params.set('showToolbar', String(showToolbar));
    params.set('showFilters', String(showFilters));
    params.set('allowExport', String(allowExport));
    params.set('allowFullscreen', String(allowFullscreen));
    params.set('layoutMode', layoutMode);
    params.set('showTitle', String(showTitle));

    if (timezone) params.set('timezone', timezone);
    if (maxColumns) params.set('maxColumns', String(maxColumns));
    if (chartGap) params.set('chartGap', String(chartGap));
    if (hiddenCharts?.length) params.set('hiddenCharts', hiddenCharts.join(','));
    if (highlightedChart) params.set('highlightedChart', highlightedChart);
    if (initialFilters) params.set('filters', JSON.stringify(initialFilters));

    // RLS 参数（安全处理）
    if (rls) {
      if (rls.externalUserId) params.set('rlsUserId', rls.externalUserId);
      if (rls.externalTenantId) params.set('rlsTenantId', rls.externalTenantId);
      if (rls.roleTags?.length) params.set('rlsRoles', rls.roleTags.join(','));
    }

    return `${sdk?.version ? '/embed/dashboard' : '/embed/dashboard'}?${params.toString()}`;
  }, [
    embedId, dashboardId, locale, timezone, theme, showToolbar, showFilters,
    allowExport, allowFullscreen, layoutMode, showTitle, maxColumns, chartGap,
    hiddenCharts, highlightedChart, initialFilters, rls, sdk
  ]);

  // 处理来自 iframe 的消息
  useEffect(() => {
    const handleMessage = (event: MessageEvent) => {
      // 验证消息来源（实际实现中需要验证域名）
      if (!event.data || typeof event.data !== 'object') return;

      const { type, payload } = event.data;

      switch (type) {
        case 'EMBED_LOADED':
          setLoading(false);
          setDashboardInfo(payload as DashboardInfo);
          onLoad?.(payload as DashboardInfo);
          break;

        case 'EMBED_ERROR':
          setLoading(false);
          setError(payload as EmbedError);
          onError?.(payload as EmbedError);
          break;

        case 'FILTER_CHANGE':
          setCurrentFilters(payload);
          onFilterChange?.(payload);
          break;

        case 'CHART_CLICK':
          onChartClick?.(payload as ChartClickEvent);
          break;

        case 'DRILL':
          onDrill?.(payload as DrillEvent);
          break;

        case 'DATA_REFRESH':
          onDataRefresh?.();
          break;
      }
    };

    window.addEventListener('message', handleMessage);
    return () => window.removeEventListener('message', handleMessage);
  }, [onLoad, onError, onFilterChange, onChartClick, onDrill, onDataRefresh]);

  // 自动刷新
  useEffect(() => {
    if (refreshInterval <= 0) return;

    const intervalId = setInterval(() => {
      iframeRef.current?.contentWindow?.postMessage(
        { type: 'REFRESH_DATA' },
        '*'
      );
    }, refreshInterval * 1000);

    return () => clearInterval(intervalId);
  }, [refreshInterval]);

  // 发送过滤器更新到 iframe
  const updateFilters = useCallback((filters: Record<string, unknown>) => {
    iframeRef.current?.contentWindow?.postMessage(
      { type: 'SET_FILTERS', payload: filters },
      '*'
    );
    setCurrentFilters(filters);
  }, []);

  // 刷新数据
  const refresh = useCallback(() => {
    iframeRef.current?.contentWindow?.postMessage(
      { type: 'REFRESH_DATA' },
      '*'
    );
  }, []);

  // 进入全屏
  const enterFullscreen = useCallback(() => {
    containerRef.current?.requestFullscreen?.();
  }, []);

  // 渲染加载状态
  if (loading) {
    return (
      <div
        ref={containerRef}
        className={containerClassName}
        style={{
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'center',
          minHeight: 400,
          ...containerStyle,
        }}
      >
        <div className="insightflow-embed-loading">
          <div className="loading-spinner" />
          <span>加载中...</span>
        </div>
      </div>
    );
  }

  // 渲染错误状态
  if (error) {
    return (
      <div
        ref={containerRef}
        className={containerClassName}
        style={{
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'center',
          minHeight: 400,
          ...containerStyle,
        }}
      >
        <div className="insightflow-embed-error">
          <div className="error-icon">!</div>
          <div className="error-message">{error.message}</div>
          {error.retryable && (
            <button onClick={refresh} className="retry-button">
              重试
            </button>
          )}
        </div>
      </div>
    );
  }

  return (
    <div
      ref={containerRef}
      className={`insightflow-embed-container ${containerClassName || ''}`}
      style={{
        width: '100%',
        height: '100%',
        minHeight: 400,
        position: 'relative',
        ...containerStyle,
      }}
    >
      <iframe
        ref={iframeRef}
        src={buildEmbedUrl()}
        style={{
          width: '100%',
          height: '100%',
          border: 'none',
        }}
        title={dashboardInfo?.name || 'InsightFlow Dashboard'}
        allowFullScreen={allowFullscreen}
        sandbox="allow-scripts allow-same-origin allow-forms allow-popups"
      />
    </div>
  );
};

export default EmbeddedDashboard;
