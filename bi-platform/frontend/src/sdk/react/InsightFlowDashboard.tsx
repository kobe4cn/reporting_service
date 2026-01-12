/**
 * InsightFlow Dashboard 嵌入组件
 * 提供完整的仪表板嵌入功能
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
import type {
  InsightFlowDashboardProps,
  DashboardInstance,
  EmbedError,
  InteractionEvent,
  FilterValue,
  FilterState,
  WidgetInstance,
} from '../types';
import { useDashboardEmbed, useInteractionHandler } from './useInsightFlow';
import { generateThemeStyles } from '../core/ThemeProvider';

// ============================================================================
// 样式常量
// ============================================================================

const baseStyles: React.CSSProperties = {
  width: '100%',
  height: '100%',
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

const contentStyles: React.CSSProperties = {
  width: '100%',
  height: '100%',
  position: 'relative',
};

const headerStyles: React.CSSProperties = {
  display: 'flex',
  justifyContent: 'space-between',
  alignItems: 'center',
  padding: '12px 16px',
  borderBottom: '1px solid var(--if-color-border, #e9ebed)',
  backgroundColor: 'var(--if-color-surface, #f9fafb)',
};

const filterBarStyles: React.CSSProperties = {
  display: 'flex',
  gap: '12px',
  padding: '12px 16px',
  borderBottom: '1px solid var(--if-color-border, #e9ebed)',
  backgroundColor: 'var(--if-color-surface, #f9fafb)',
  flexWrap: 'wrap',
};

const gridStyles: React.CSSProperties = {
  flex: 1,
  padding: '16px',
  overflow: 'auto',
};

const toolbarStyles: React.CSSProperties = {
  display: 'flex',
  gap: '8px',
};

const buttonStyles: React.CSSProperties = {
  padding: '6px 12px',
  borderRadius: 'var(--if-border-radius-small, 4px)',
  border: '1px solid var(--if-color-border, #e9ebed)',
  backgroundColor: 'var(--if-color-surface, #f9fafb)',
  color: 'var(--if-color-text, #000716)',
  cursor: 'pointer',
  fontSize: 'var(--if-font-size-small, 12px)',
};

const brandingStyles: React.CSSProperties = {
  display: 'flex',
  alignItems: 'center',
  gap: '8px',
  fontSize: 'var(--if-font-size-small, 12px)',
  color: 'var(--if-color-text-secondary, #5f6b7a)',
};

// ============================================================================
// 默认加载和错误组件
// ============================================================================

const DefaultLoadingContent: React.FC = () => (
  <div style={loadingOverlayStyles}>
    <div style={{ textAlign: 'center' }}>
      <div
        style={{
          width: 40,
          height: 40,
          border: '3px solid var(--if-color-border, #e9ebed)',
          borderTopColor: 'var(--if-color-primary, #0972d3)',
          borderRadius: '50%',
          animation: 'spin 1s linear infinite',
        }}
      />
      <style>{`
        @keyframes spin {
          to { transform: rotate(360deg); }
        }
      `}</style>
      <p style={{ marginTop: 12, color: 'var(--if-color-text-secondary, #5f6b7a)' }}>
        Loading dashboard...
      </p>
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
        width: 48,
        height: 48,
        borderRadius: '50%',
        backgroundColor: 'var(--if-color-error, #d91515)',
        color: '#fff',
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'center',
        fontSize: 24,
        marginBottom: 16,
      }}
    >
      !
    </div>
    <h3 style={{ margin: '0 0 8px', color: 'var(--if-color-text, #000716)' }}>
      加载失败
    </h3>
    <p style={{ margin: '0 0 16px', color: 'var(--if-color-text-secondary, #5f6b7a)' }}>
      {error.message}
    </p>
    <p style={{ margin: 0, fontSize: 12, color: 'var(--if-color-text-secondary, #5f6b7a)' }}>
      错误代码: {error.code}
    </p>
    {onRetry && (
      <button
        style={{ ...buttonStyles, marginTop: 16 }}
        onClick={onRetry}
      >
        重试
      </button>
    )}
  </div>
);

// ============================================================================
// InsightFlowDashboard 组件
// ============================================================================

/**
 * InsightFlow Dashboard 嵌入组件
 */
export const InsightFlowDashboard = forwardRef<DashboardInstance, InsightFlowDashboardProps>(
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
      ...config
    } = props;

    // 使用 Dashboard 嵌入 Hook
    const {
      loading,
      error,
      initialized,
      refresh,
      setFilter,
      clearFilters,
      filterState,
      theme,
      dashboardConfig,
      showFilters,
      allowFullscreen,
      allowExport,
      hiddenWidgets,
    } = useDashboardEmbed({
      ...config,
      onLoad,
      onError,
      onInteract,
    });

    // 容器引用
    const containerRef = useRef<HTMLDivElement>(null);

    // Widget 实例映射
    const widgetInstances = useRef<Map<string, WidgetInstance>>(new Map());

    // 全屏状态
    const [isFullscreen, setIsFullscreen] = useState(false);

    // 交互处理器
    const { handleClick, handleDrillDown, handleSelect } = useInteractionHandler(onInteract);

    // 创建实例方法
    const instance: DashboardInstance = useMemo(
      () => ({
        id: `dashboard-${config.dashboardId}`,
        initialized,
        refresh,
        destroy: () => {
          widgetInstances.current.clear();
        },
        updateConfig: (updates) => {
          // 配置更新由 React 状态管理处理
        },
        setFilter,
        clearFilters,
        getFilterState: () => filterState,
        exportData: async (format) => {
          // TODO: 实现数据导出
          return new Blob();
        },
        exportImage: async (format) => {
          // TODO: 实现图片导出
          return new Blob();
        },
        enterFullscreen: () => {
          containerRef.current?.requestFullscreen?.();
          setIsFullscreen(true);
        },
        exitFullscreen: () => {
          document.exitFullscreen?.();
          setIsFullscreen(false);
        },
        on: (event, handler) => {
          // 事件由 props 回调处理
        },
        off: (event, handler) => {
          // 事件由 props 回调处理
        },
        getWidget: (widgetId) => widgetInstances.current.get(widgetId) ?? null,
        getWidgetIds: () => Array.from(widgetInstances.current.keys()),
        refreshWidget: async (widgetId) => {
          const widget = widgetInstances.current.get(widgetId);
          if (widget) {
            await widget.refresh();
          }
        },
      }),
      [initialized, refresh, setFilter, clearFilters, filterState, config.dashboardId]
    );

    // 暴露实例给父组件
    useImperativeHandle(ref, () => instance, [instance]);

    // 同时支持 instanceRef prop
    useEffect(() => {
      if (instanceRef) {
        if (typeof instanceRef === 'function') {
          instanceRef(instance);
        } else {
          instanceRef.current = instance;
        }
      }
    }, [instance, instanceRef]);

    // 监听全屏变化
    useEffect(() => {
      const handleFullscreenChange = () => {
        setIsFullscreen(!!document.fullscreenElement);
      };

      document.addEventListener('fullscreenchange', handleFullscreenChange);
      return () => {
        document.removeEventListener('fullscreenchange', handleFullscreenChange);
      };
    }, []);

    // 生成主题样式
    const themeStyles = useMemo(
      () => generateThemeStyles(theme, `.insightflow-dashboard-${config.dashboardId}`),
      [theme, config.dashboardId]
    );

    // 渲染加载状态
    if (loading && !initialized) {
      return (
        <div
          ref={containerRef}
          className={`insightflow-embed insightflow-dashboard insightflow-dashboard-${config.dashboardId} ${className ?? ''}`}
          style={{ ...baseStyles, ...style }}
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
          className={`insightflow-embed insightflow-dashboard insightflow-dashboard-${config.dashboardId} ${className ?? ''}`}
          style={{ ...baseStyles, ...style }}
        >
          <style>{themeStyles}</style>
          {errorNode}
        </div>
      );
    }

    // 渲染仪表板
    return (
      <div
        ref={containerRef}
        className={`insightflow-embed insightflow-dashboard insightflow-dashboard-${config.dashboardId} ${className ?? ''}`}
        style={{ ...baseStyles, ...style }}
      >
        <style>{themeStyles}</style>

        {/* Header */}
        <div style={headerStyles}>
          {/* 白标 Logo */}
          {!dashboardConfig.whiteLabel?.hideBranding && (
            <div style={brandingStyles}>
              {dashboardConfig.whiteLabel?.logoUrl ? (
                <img
                  src={dashboardConfig.whiteLabel.logoUrl}
                  alt="Logo"
                  style={{ height: 24 }}
                />
              ) : (
                <span style={{ fontWeight: 600, color: 'var(--if-color-primary)' }}>
                  {dashboardConfig.whiteLabel?.productName ?? 'InsightFlow'}
                </span>
              )}
            </div>
          )}

          {/* 工具栏 */}
          <div style={toolbarStyles}>
            <button style={buttonStyles} onClick={() => refresh()}>
              刷新
            </button>
            {allowExport && (
              <button style={buttonStyles}>
                导出
              </button>
            )}
            {allowFullscreen && (
              <button
                style={buttonStyles}
                onClick={() => {
                  if (isFullscreen) {
                    instance.exitFullscreen();
                  } else {
                    instance.enterFullscreen();
                  }
                }}
              >
                {isFullscreen ? '退出全屏' : '全屏'}
              </button>
            )}
          </div>
        </div>

        {/* 过滤器栏 */}
        {showFilters && (
          <div style={filterBarStyles}>
            {Object.entries(filterState).map(([filterId, state]) => (
              <div
                key={filterId}
                style={{
                  padding: '4px 8px',
                  backgroundColor: 'var(--if-color-background)',
                  borderRadius: 'var(--if-border-radius-small)',
                  border: '1px solid var(--if-color-border)',
                  fontSize: 'var(--if-font-size-small)',
                }}
              >
                <span style={{ color: 'var(--if-color-text-secondary)' }}>
                  {filterId}:
                </span>{' '}
                <span style={{ color: 'var(--if-color-text)' }}>
                  {String(state.value)}
                </span>
                <button
                  style={{
                    marginLeft: 8,
                    background: 'none',
                    border: 'none',
                    cursor: 'pointer',
                    color: 'var(--if-color-text-secondary)',
                  }}
                  onClick={() => {
                    const newState = { ...filterState };
                    delete newState[filterId];
                    // 触发过滤器变更
                  }}
                >
                  x
                </button>
              </div>
            ))}
            {Object.keys(filterState).length > 0 && (
              <button
                style={{
                  ...buttonStyles,
                  backgroundColor: 'transparent',
                  border: 'none',
                }}
                onClick={clearFilters}
              >
                清除全部
              </button>
            )}
          </div>
        )}

        {/* Dashboard 网格区域 */}
        <div style={gridStyles}>
          {/*
            实际的 Widget 渲染需要集成现有的 Dashboard 组件系统
            这里是占位内容，展示基本结构
          */}
          <div
            style={{
              display: 'grid',
              gridTemplateColumns: 'repeat(auto-fill, minmax(300px, 1fr))',
              gap: '16px',
            }}
          >
            <div
              style={{
                padding: '20px',
                backgroundColor: 'var(--if-color-surface)',
                borderRadius: 'var(--if-border-radius-medium)',
                border: '1px solid var(--if-color-border)',
                minHeight: '200px',
                display: 'flex',
                alignItems: 'center',
                justifyContent: 'center',
                color: 'var(--if-color-text-secondary)',
              }}
            >
              Dashboard ID: {config.dashboardId}
              <br />
              <small>Widget 内容将在这里渲染</small>
            </div>
          </div>
        </div>

        {/* Powered by 标记 */}
        {!dashboardConfig.whiteLabel?.hidePoweredBy && (
          <div
            style={{
              position: 'absolute',
              bottom: 8,
              right: 12,
              fontSize: 10,
              color: 'var(--if-color-text-secondary)',
              opacity: 0.7,
            }}
          >
            {dashboardConfig.whiteLabel?.footerText ?? 'Powered by InsightFlow'}
          </div>
        )}

        {/* 加载覆盖层 */}
        {loading && (
          <div
            style={{
              ...loadingOverlayStyles,
              backgroundColor: 'rgba(255, 255, 255, 0.8)',
            }}
          >
            <DefaultLoadingContent />
          </div>
        )}
      </div>
    );
  }
);

InsightFlowDashboard.displayName = 'InsightFlowDashboard';

export default InsightFlowDashboard;
