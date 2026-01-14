/**
 * InsightFlow SDK 嵌入示例应用
 *
 * 演示如何在 React 应用中使用 InsightFlow SDK 嵌入仪表板和图表
 */

import React, { useState, useCallback } from 'react';

// 模拟的嵌入令牌（实际使用时从后端获取）
const DEMO_TOKEN = 'eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJ0eXBlIjoiZW1iZWQiLCJ0ZW5hbnRJZCI6ImRlbW8tdGVuYW50IiwidXNlcklkIjoiZGVtby11c2VyIiwiZXhwIjoxNzM2NzAwMDAwLCJyZXNvdXJjZXMiOlt7InR5cGUiOiJkYXNoYm9hcmQiLCJpZCI6ImRhc2gtMTIzIiwiYWN0aW9ucyI6WyJ2aWV3Il19XSwicGVybWlzc2lvbnMiOlsiZW1iZWQ6dmlldyJdfQ.demo-signature';

// ============================================================================
// React 组件示例
// ============================================================================

/**
 * 模拟的 InsightFlowDashboard 组件
 * 实际使用时从 @insightflow/sdk/react 导入
 */
const InsightFlowDashboard: React.FC<{
  token: string;
  dashboardId: string;
  theme?: {
    primaryColor?: string;
    mode?: 'light' | 'dark' | 'auto';
  };
  showFilters?: boolean;
  allowFullscreen?: boolean;
  onLoad?: () => void;
  onError?: (error: { code: string; message: string }) => void;
  onInteract?: (event: { type: string; payload: unknown }) => void;
}> = ({
  token,
  dashboardId,
  theme,
  showFilters = true,
  allowFullscreen = true,
  onLoad,
  onError,
  onInteract,
}) => {
  const [loaded, setLoaded] = useState(false);

  React.useEffect(() => {
    // 模拟加载
    const timer = setTimeout(() => {
      setLoaded(true);
      onLoad?.();
    }, 1000);
    return () => clearTimeout(timer);
  }, [onLoad]);

  if (!loaded) {
    return (
      <div style={{
        width: '100%',
        height: '100%',
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'center',
        backgroundColor: theme?.mode === 'dark' ? '#1a1a2e' : '#f9fafb',
      }}>
        <div style={{ textAlign: 'center' }}>
          <div style={{
            width: 40,
            height: 40,
            border: '3px solid #e9ebed',
            borderTopColor: theme?.primaryColor || '#0972d3',
            borderRadius: '50%',
            animation: 'spin 1s linear infinite',
          }} />
          <p style={{ marginTop: 12, color: '#5f6b7a' }}>加载仪表板...</p>
          <style>{`
            @keyframes spin {
              to { transform: rotate(360deg); }
            }
          `}</style>
        </div>
      </div>
    );
  }

  return (
    <div style={{
      width: '100%',
      height: '100%',
      backgroundColor: theme?.mode === 'dark' ? '#1a1a2e' : '#ffffff',
      borderRadius: 8,
      overflow: 'hidden',
      display: 'flex',
      flexDirection: 'column',
    }}>
      {/* 工具栏 */}
      <div style={{
        padding: '12px 16px',
        borderBottom: '1px solid #e9ebed',
        display: 'flex',
        justifyContent: 'space-between',
        alignItems: 'center',
        backgroundColor: theme?.mode === 'dark' ? '#252542' : '#f9fafb',
      }}>
        <span style={{
          fontWeight: 600,
          color: theme?.primaryColor || '#0972d3',
        }}>
          InsightFlow
        </span>
        <div style={{ display: 'flex', gap: 8 }}>
          <button
            style={{
              padding: '6px 12px',
              borderRadius: 4,
              border: '1px solid #e9ebed',
              background: 'white',
              cursor: 'pointer',
              fontSize: 12,
            }}
            onClick={() => onInteract?.({ type: 'refresh', payload: {} })}
          >
            刷新
          </button>
          {allowFullscreen && (
            <button
              style={{
                padding: '6px 12px',
                borderRadius: 4,
                border: '1px solid #e9ebed',
                background: 'white',
                cursor: 'pointer',
                fontSize: 12,
              }}
            >
              全屏
            </button>
          )}
        </div>
      </div>

      {/* 过滤器栏 */}
      {showFilters && (
        <div style={{
          padding: '8px 16px',
          borderBottom: '1px solid #e9ebed',
          backgroundColor: theme?.mode === 'dark' ? '#252542' : '#f9fafb',
          display: 'flex',
          gap: 8,
        }}>
          <span style={{ fontSize: 12, color: '#5f6b7a' }}>过滤器：</span>
          <select style={{ fontSize: 12, padding: '4px 8px', border: '1px solid #e9ebed', borderRadius: 4 }}>
            <option>全部时间</option>
            <option>今天</option>
            <option>本周</option>
            <option>本月</option>
          </select>
        </div>
      )}

      {/* 内容区域 */}
      <div style={{
        flex: 1,
        padding: 16,
        display: 'grid',
        gridTemplateColumns: 'repeat(2, 1fr)',
        gap: 16,
      }}>
        {/* 示例图表占位 */}
        {[1, 2, 3, 4].map((i) => (
          <div
            key={i}
            style={{
              backgroundColor: theme?.mode === 'dark' ? '#252542' : '#f9fafb',
              borderRadius: 8,
              padding: 16,
              display: 'flex',
              flexDirection: 'column',
            }}
            onClick={() => onInteract?.({ type: 'click', payload: { widgetId: `widget-${i}` } })}
          >
            <div style={{
              fontSize: 14,
              fontWeight: 500,
              marginBottom: 12,
              color: theme?.mode === 'dark' ? '#ffffff' : '#000716',
            }}>
              图表 {i}
            </div>
            <div style={{
              flex: 1,
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'center',
              color: '#5f6b7a',
              fontSize: 12,
            }}>
              Dashboard ID: {dashboardId}
            </div>
          </div>
        ))}
      </div>

      {/* 底部品牌 */}
      <div style={{
        padding: '8px 16px',
        fontSize: 10,
        color: '#5f6b7a',
        textAlign: 'right',
      }}>
        Powered by InsightFlow
      </div>
    </div>
  );
};

/**
 * 模拟的 InsightFlowChart 组件
 */
const InsightFlowChart: React.FC<{
  token: string;
  chartId: string;
  chartConfig?: {
    type?: 'bar' | 'line' | 'pie';
    title?: string;
  };
  theme?: {
    primaryColor?: string;
  };
  height?: number | string;
  width?: number | string;
}> = ({
  token,
  chartId,
  chartConfig,
  theme,
  height = 300,
  width = '100%',
}) => {
  return (
    <div style={{
      width,
      height,
      backgroundColor: '#ffffff',
      borderRadius: 8,
      padding: 16,
      display: 'flex',
      flexDirection: 'column',
    }}>
      {chartConfig?.title && (
        <div style={{
          fontSize: 14,
          fontWeight: 600,
          marginBottom: 12,
          color: '#000716',
        }}>
          {chartConfig.title}
        </div>
      )}
      <div style={{
        flex: 1,
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'center',
        backgroundColor: '#f9fafb',
        borderRadius: 4,
        color: '#5f6b7a',
        fontSize: 12,
      }}>
        {chartConfig?.type || 'bar'} 图表 - ID: {chartId}
      </div>
    </div>
  );
};

// ============================================================================
// 主应用
// ============================================================================

type TabType = 'react' | 'vanilla' | 'config';

const App: React.FC = () => {
  const [activeTab, setActiveTab] = useState<TabType>('react');
  const [dashboardId, setDashboardId] = useState('demo-dashboard-1');
  const [theme, setTheme] = useState<'light' | 'dark'>('light');
  const [primaryColor, setPrimaryColor] = useState('#0972d3');
  const [showFilters, setShowFilters] = useState(true);
  const [events, setEvents] = useState<string[]>([]);

  const handleInteraction = useCallback((event: { type: string; payload: unknown }) => {
    const eventStr = `[${new Date().toLocaleTimeString()}] ${event.type}: ${JSON.stringify(event.payload)}`;
    setEvents(prev => [eventStr, ...prev.slice(0, 9)]);
  }, []);

  return (
    <div className="app-container">
      <div className="header">
        <h1>InsightFlow SDK 嵌入示例</h1>
        <p>演示如何在您的应用中嵌入 InsightFlow 仪表板和图表</p>
      </div>

      {/* 配置面板 */}
      <div className="config-panel">
        <h3>配置选项</h3>
        <div className="config-row">
          <div className="config-field">
            <label>Dashboard ID</label>
            <input
              type="text"
              value={dashboardId}
              onChange={(e) => setDashboardId(e.target.value)}
            />
          </div>
          <div className="config-field">
            <label>主题模式</label>
            <select value={theme} onChange={(e) => setTheme(e.target.value as 'light' | 'dark')}>
              <option value="light">浅色</option>
              <option value="dark">深色</option>
            </select>
          </div>
          <div className="config-field">
            <label>主色调</label>
            <input
              type="color"
              value={primaryColor}
              onChange={(e) => setPrimaryColor(e.target.value)}
              style={{ minWidth: 80, height: 36 }}
            />
          </div>
          <div className="config-field">
            <label>显示过滤器</label>
            <select
              value={showFilters ? 'yes' : 'no'}
              onChange={(e) => setShowFilters(e.target.value === 'yes')}
            >
              <option value="yes">是</option>
              <option value="no">否</option>
            </select>
          </div>
        </div>
      </div>

      {/* 标签页 */}
      <div className="tabs">
        <div
          className={`tab ${activeTab === 'react' ? 'active' : ''}`}
          onClick={() => setActiveTab('react')}
        >
          React 示例
        </div>
        <div
          className={`tab ${activeTab === 'vanilla' ? 'active' : ''}`}
          onClick={() => setActiveTab('vanilla')}
        >
          Vanilla JS 示例
        </div>
        <div
          className={`tab ${activeTab === 'config' ? 'active' : ''}`}
          onClick={() => setActiveTab('config')}
        >
          高级配置
        </div>
      </div>

      {/* 示例内容 */}
      <div className="examples-grid">
        {activeTab === 'react' && (
          <>
            {/* Dashboard 示例 */}
            <div className="example-card">
              <div className="example-card-header">
                <h3>嵌入式仪表板</h3>
                <span className="badge badge-react">React</span>
              </div>
              <div className="example-content">
                <InsightFlowDashboard
                  token={DEMO_TOKEN}
                  dashboardId={dashboardId}
                  theme={{ primaryColor, mode: theme }}
                  showFilters={showFilters}
                  allowFullscreen={true}
                  onLoad={() => handleInteraction({ type: 'load', payload: { dashboardId } })}
                  onInteract={handleInteraction}
                />
              </div>
            </div>

            {/* Chart 示例 */}
            <div className="example-card">
              <div className="example-card-header">
                <h3>嵌入式图表</h3>
                <span className="badge badge-react">React</span>
              </div>
              <div className="example-content">
                <InsightFlowChart
                  token={DEMO_TOKEN}
                  chartId="chart-001"
                  chartConfig={{ type: 'bar', title: '月度销售趋势' }}
                  theme={{ primaryColor }}
                  height={280}
                />
              </div>
            </div>

            {/* 代码示例 */}
            <div className="example-card" style={{ gridColumn: '1 / -1' }}>
              <div className="example-card-header">
                <h3>React 代码示例</h3>
              </div>
              <div className="example-content">
                <div className="code-block">
                  <pre>{`import { InsightFlowDashboard } from '@insightflow/sdk/react';

function MyApp() {
  return (
    <InsightFlowDashboard
      token="${DEMO_TOKEN.slice(0, 50)}..."
      dashboardId="${dashboardId}"
      theme={{
        primaryColor: '${primaryColor}',
        mode: '${theme}'
      }}
      showFilters={${showFilters}}
      allowFullscreen={true}
      onLoad={() => console.log('Dashboard loaded')}
      onInteract={(event) => console.log('Interaction:', event)}
    />
  );
}`}</pre>
                </div>
              </div>
            </div>
          </>
        )}

        {activeTab === 'vanilla' && (
          <>
            {/* Vanilla JS 示例 */}
            <div className="example-card" style={{ gridColumn: '1 / -1' }}>
              <div className="example-card-header">
                <h3>Vanilla JavaScript 使用方式</h3>
                <span className="badge badge-vanilla">Vanilla JS</span>
              </div>
              <div className="example-content">
                <div className="code-block">
                  <pre>{`<!-- 1. 引入 SDK -->
<script src="https://cdn.example.com/insightflow-sdk.umd.js"></script>

<!-- 2. 创建容器 -->
<div id="dashboard-container" style="width: 100%; height: 600px;"></div>

<!-- 3. 初始化嵌入 -->
<script>
  // 初始化 SDK
  InsightFlow.init({
    token: '${DEMO_TOKEN.slice(0, 50)}...',
    baseUrl: 'https://api.insightflow.com'
  });

  // 嵌入仪表板
  InsightFlow.embed({
    container: '#dashboard-container',
    dashboardId: '${dashboardId}',
    theme: {
      primaryColor: '${primaryColor}',
      mode: '${theme}'
    },
    showFilters: ${showFilters},
    allowFullscreen: true,
    onLoad: function() {
      console.log('Dashboard loaded');
    },
    onInteract: function(event) {
      console.log('Interaction:', event);
    }
  });
</script>`}</pre>
                </div>
              </div>
            </div>

            {/* UMD 方式 */}
            <div className="example-card">
              <div className="example-card-header">
                <h3>CDN 引入方式</h3>
              </div>
              <div className="example-content">
                <div className="code-block">
                  <pre>{`<!-- UMD 构建 (包含所有依赖) -->
<script src="https://cdn.example.com/insightflow-sdk.umd.js"></script>

<!-- 或使用 ES Module -->
<script type="module">
  import { InsightFlow } from 'https://cdn.example.com/insightflow-sdk.esm.js';

  InsightFlow.init({ token: 'your-token' });
</script>`}</pre>
                </div>
              </div>
            </div>

            {/* npm 安装 */}
            <div className="example-card">
              <div className="example-card-header">
                <h3>npm 安装</h3>
              </div>
              <div className="example-content">
                <div className="code-block">
                  <pre>{`# 安装 SDK
npm install @insightflow/sdk

# 或使用 yarn
yarn add @insightflow/sdk

# 或使用 pnpm
pnpm add @insightflow/sdk`}</pre>
                </div>
              </div>
            </div>
          </>
        )}

        {activeTab === 'config' && (
          <>
            {/* 主题配置 */}
            <div className="example-card">
              <div className="example-card-header">
                <h3>主题配置</h3>
              </div>
              <div className="example-content">
                <div className="code-block">
                  <pre>{`const theme = {
  // 主题模式
  mode: 'light' | 'dark' | 'auto',

  // 颜色配置
  colors: {
    primary: '${primaryColor}',
    background: '#ffffff',
    surface: '#f9fafb',
    text: '#000716',
    textSecondary: '#5f6b7a',
    border: '#e9ebed',
    error: '#d91515',
    success: '#037f0c',
    warning: '#8a6500',
    // 图表调色板
    chartPalette: [
      '#0972d3', '#2ea597', '#8456ce', '#e07941',
      '#df2a87', '#5f6b7a', '#037f0c', '#8a6500'
    ]
  },

  // 字体配置
  typography: {
    fontFamily: '-apple-system, BlinkMacSystemFont, "Segoe UI"',
    fontSize: { small: 12, medium: 14, large: 18 },
    fontWeight: { normal: 400, medium: 500, bold: 600 }
  },

  // 边框圆角
  borderRadius: { small: 4, medium: 8, large: 12 }
};`}</pre>
                </div>
              </div>
            </div>

            {/* RLS 配置 */}
            <div className="example-card">
              <div className="example-card-header">
                <h3>行级安全 (RLS)</h3>
              </div>
              <div className="example-content">
                <div className="code-block">
                  <pre>{`<InsightFlowDashboard
  token={token}
  dashboardId="dash-123"
  // 运行时 RLS 上下文
  rlsContext={{
    filters: [
      {
        datasetId: 'sales-data',
        field: 'region',
        operator: 'eq',
        value: 'APAC'
      },
      {
        datasetId: 'sales-data',
        field: 'department',
        operator: 'in',
        value: ['Sales', 'Marketing']
      }
    ]
  }}
/>`}</pre>
                </div>
              </div>
            </div>

            {/* 白标配置 */}
            <div className="example-card">
              <div className="example-card-header">
                <h3>白标配置</h3>
              </div>
              <div className="example-content">
                <div className="code-block">
                  <pre>{`<InsightFlowDashboard
  token={token}
  dashboardId="dash-123"
  whiteLabel={{
    // 自定义品牌
    productName: 'Your Analytics',
    logoUrl: 'https://your-domain.com/logo.png',
    faviconUrl: 'https://your-domain.com/favicon.ico',

    // 隐藏品牌元素
    hideBranding: false,
    hidePoweredBy: true,

    // 自定义链接
    helpUrl: 'https://your-domain.com/help',
    supportEmail: 'support@your-domain.com',

    // 页脚文字
    footerText: '© 2024 Your Company'
  }}
/>`}</pre>
                </div>
              </div>
            </div>

            {/* 事件处理 */}
            <div className="example-card">
              <div className="example-card-header">
                <h3>事件处理</h3>
              </div>
              <div className="example-content">
                <div className="code-block">
                  <pre>{`<InsightFlowDashboard
  token={token}
  dashboardId="dash-123"
  onInteract={(event) => {
    switch (event.type) {
      case 'click':
        console.log('点击了:', event.payload);
        break;
      case 'drill_down':
        console.log('钻取:', event.payload.drillInfo);
        break;
      case 'filter_change':
        console.log('过滤器变更:', event.payload.filterChange);
        break;
      case 'export':
        console.log('导出:', event.payload);
        break;
    }
  }}
/>`}</pre>
                </div>
              </div>
            </div>
          </>
        )}
      </div>

      {/* 事件日志 */}
      <div className="example-card" style={{ marginTop: 24 }}>
        <div className="example-card-header">
          <h3>事件日志</h3>
          <button className="btn btn-secondary" onClick={() => setEvents([])}>
            清除
          </button>
        </div>
        <div className="example-content" style={{ minHeight: 100, maxHeight: 200, overflow: 'auto' }}>
          {events.length === 0 ? (
            <div style={{ color: '#5f6b7a', fontSize: 12 }}>
              与嵌入组件交互后，事件将显示在这里...
            </div>
          ) : (
            <div style={{ fontFamily: 'monospace', fontSize: 12 }}>
              {events.map((event, i) => (
                <div key={i} style={{ padding: '4px 0', borderBottom: '1px solid #e9ebed' }}>
                  {event}
                </div>
              ))}
            </div>
          )}
        </div>
      </div>
    </div>
  );
};

export default App;
