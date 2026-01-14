# InsightFlow SDK 开发指南

## 概述

InsightFlow SDK 允许您将 InsightFlow BI 的仪表板、图表和数据表嵌入到您自己的应用程序中。SDK 支持多种使用方式：

- **React 组件** - 原生 React 集成
- **Vue 组件** - Vue 3 支持
- **Vanilla JavaScript** - 纯 JS 使用方式
- **UMD 构建** - 通过 CDN 直接引入

## 安装

### npm / yarn / pnpm

```bash
# npm
npm install @insightflow/sdk

# yarn
yarn add @insightflow/sdk

# pnpm
pnpm add @insightflow/sdk
```

### CDN

```html
<!-- UMD 构建 (包含所有依赖) -->
<script src="https://cdn.jsdelivr.net/npm/@insightflow/sdk/dist/insightflow-sdk.umd.js"></script>

<!-- ES Module -->
<script type="module">
  import { InsightFlow } from 'https://cdn.jsdelivr.net/npm/@insightflow/sdk/dist/index.js';
</script>
```

## 快速开始

### React

```tsx
import { InsightFlowDashboard } from '@insightflow/sdk/react';

function App() {
  return (
    <InsightFlowDashboard
      token="your-embed-token"
      dashboardId="dash-123"
      theme={{ primaryColor: '#0972d3' }}
      onInteract={(event) => console.log(event)}
    />
  );
}
```

### Vue 3

```vue
<template>
  <InsightFlowDashboard
    :token="token"
    dashboard-id="dash-123"
    :theme="{ primaryColor: '#0972d3' }"
    @interact="handleInteract"
  />
</template>

<script setup>
import { InsightFlowDashboard } from '@insightflow/sdk/vue';

const token = 'your-embed-token';
const handleInteract = (event) => console.log(event);
</script>
```

### Vanilla JavaScript

```html
<div id="dashboard"></div>

<script>
  InsightFlow.init({
    token: 'your-embed-token',
    baseUrl: 'https://api.insightflow.com'
  });

  InsightFlow.embed({
    container: '#dashboard',
    dashboardId: 'dash-123'
  });
</script>
```

## 获取嵌入令牌

嵌入令牌用于授权访问特定资源。您需要从后端 API 获取令牌：

```bash
POST /api/v1/embed/tokens
Content-Type: application/json
Authorization: Bearer <your-api-key>

{
  "resourceType": "dashboard",
  "resourceId": "dash-123",
  "permissions": ["view"],
  "expiresIn": 3600,
  "userId": "user-456",
  "rls": {
    "enabled": true,
    "policies": [
      {
        "datasetId": "sales-data",
        "field": "region",
        "operator": "eq",
        "value": "APAC"
      }
    ]
  }
}
```

响应：

```json
{
  "token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
  "expiresAt": "2024-01-01T12:00:00Z"
}
```

### 令牌负载结构

```typescript
interface EmbedTokenPayload {
  type: 'embed';
  tenantId: string;
  userId?: string;
  exp: number; // Unix 时间戳
  resources: Array<{
    type: 'dashboard' | 'chart' | 'table' | 'dataset';
    id: string;
    actions: ('view' | 'export' | 'interact')[];
  }>;
  permissions: ('embed:view' | 'embed:export' | 'embed:filter')[];
  rls?: {
    enabled: boolean;
    policies: RLSPolicy[];
  };
}
```

## API 参考

### InsightFlowDashboard

嵌入完整仪表板。

#### Props

| 属性 | 类型 | 必填 | 默认值 | 说明 |
|------|------|------|--------|------|
| `token` | `string` | 是 | - | 嵌入令牌 |
| `dashboardId` | `string` | 是 | - | 仪表板 ID |
| `theme` | `EmbedThemeConfig` | 否 | - | 主题配置 |
| `rlsContext` | `RLSContext` | 否 | - | 运行时 RLS 上下文 |
| `whiteLabel` | `WhiteLabelConfig` | 否 | - | 白标配置 |
| `responsive` | `ResponsiveConfig` | 否 | - | 响应式配置 |
| `autoRefresh` | `boolean` | 否 | `false` | 自动刷新数据 |
| `refreshInterval` | `number` | 否 | `300000` | 刷新间隔（毫秒） |
| `initialFilters` | `Record<string, FilterValue>` | 否 | - | 初始过滤器值 |
| `showFilters` | `boolean` | 否 | `true` | 显示过滤器栏 |
| `allowFullscreen` | `boolean` | 否 | `true` | 允许全屏 |
| `allowExport` | `boolean` | 否 | `true` | 允许导出 |
| `hiddenWidgets` | `string[]` | 否 | `[]` | 隐藏的 Widget ID |
| `layoutMode` | `'fixed' \| 'responsive'` | 否 | `'responsive'` | 布局模式 |

#### 事件

| 事件 | 参数 | 说明 |
|------|------|------|
| `onLoad` | `()` | 仪表板加载完成 |
| `onError` | `(error: EmbedError)` | 发生错误 |
| `onInteract` | `(event: InteractionEvent)` | 用户交互 |

#### 实例方法

```typescript
interface DashboardInstance {
  // 刷新数据
  refresh(): Promise<void>;

  // 销毁实例
  destroy(): void;

  // 更新配置
  updateConfig(config: Partial<DashboardEmbedConfig>): void;

  // 过滤器操作
  setFilter(filterId: string, value: FilterValue): void;
  clearFilters(): void;
  getFilterState(): Record<string, FilterState>;

  // 导出
  exportData(format: 'csv' | 'xlsx'): Promise<Blob>;
  exportImage(format: 'png' | 'pdf'): Promise<Blob>;

  // 全屏
  enterFullscreen(): void;
  exitFullscreen(): void;

  // Widget 操作
  getWidget(widgetId: string): WidgetInstance | null;
  getWidgetIds(): string[];
  refreshWidget(widgetId: string): Promise<void>;
}
```

### InsightFlowChart

嵌入单个图表。

#### Props

| 属性 | 类型 | 必填 | 默认值 | 说明 |
|------|------|------|--------|------|
| `token` | `string` | 是 | - | 嵌入令牌 |
| `chartId` | `string` | 条件 | - | 图表 ID（三选一） |
| `widgetId` | `string` | 条件 | - | Widget ID（三选一） |
| `datasetId` | `string` | 条件 | - | 数据集 ID（三选一） |
| `chartConfig` | `ChartConfig` | 否 | - | 图表配置 |
| `theme` | `EmbedThemeConfig` | 否 | - | 主题配置 |
| `height` | `number \| string` | 否 | `'100%'` | 高度 |
| `width` | `number \| string` | 否 | `'100%'` | 宽度 |
| `showToolbar` | `boolean` | 否 | `true` | 显示工具栏 |
| `allowDrillDown` | `boolean` | 否 | `true` | 允许钻取 |

### InsightFlowTable

嵌入数据表。

#### Props

| 属性 | 类型 | 必填 | 默认值 | 说明 |
|------|------|------|--------|------|
| `token` | `string` | 是 | - | 嵌入令牌 |
| `tableId` | `string` | 条件 | - | 表格 ID（三选一） |
| `widgetId` | `string` | 条件 | - | Widget ID（三选一） |
| `datasetId` | `string` | 条件 | - | 数据集 ID（三选一） |
| `columns` | `TableColumnConfig[]` | 否 | - | 列配置 |
| `pagination` | `PaginationConfig` | 否 | - | 分页配置 |
| `allowSort` | `boolean` | 否 | `true` | 允许排序 |
| `allowFilter` | `boolean` | 否 | `true` | 允许筛选 |
| `allowExport` | `boolean` | 否 | `true` | 允许导出 |
| `height` | `number \| string` | 否 | `'auto'` | 高度 |

## 主题配置

### 完整主题配置

```typescript
interface EmbedThemeConfig {
  // 预设主题
  preset?: 'default' | 'dark' | 'minimal';

  // 主题模式
  mode?: 'light' | 'dark' | 'auto';

  // 颜色配置
  colors?: {
    primary?: string;
    secondary?: string;
    background?: string;
    surface?: string;
    text?: string;
    textSecondary?: string;
    border?: string;
    error?: string;
    success?: string;
    warning?: string;
    info?: string;
    chartPalette?: string[];
  };

  // 字体配置
  typography?: {
    fontFamily?: string;
    fontSize?: {
      small?: number;
      medium?: number;
      large?: number;
      xlarge?: number;
    };
    fontWeight?: {
      normal?: number;
      medium?: number;
      bold?: number;
    };
  };

  // 边框圆角
  borderRadius?: {
    small?: number;
    medium?: number;
    large?: number;
  };

  // 间距
  spacing?: {
    xs?: number;
    sm?: number;
    md?: number;
    lg?: number;
    xl?: number;
  };
}
```

### 示例

```tsx
<InsightFlowDashboard
  token={token}
  dashboardId="dash-123"
  theme={{
    mode: 'light',
    colors: {
      primary: '#1890ff',
      background: '#f0f2f5',
      chartPalette: [
        '#1890ff', '#52c41a', '#faad14', '#f5222d',
        '#722ed1', '#13c2c2', '#eb2f96', '#fa8c16'
      ]
    },
    typography: {
      fontFamily: '"Helvetica Neue", Arial, sans-serif'
    },
    borderRadius: {
      small: 2,
      medium: 4,
      large: 8
    }
  }}
/>
```

## 行级安全 (RLS)

RLS 允许您在运行时限制用户可以看到的数据。

### 令牌级 RLS

在生成嵌入令牌时配置 RLS：

```json
{
  "rls": {
    "enabled": true,
    "policies": [
      {
        "datasetId": "sales-data",
        "field": "region",
        "operator": "eq",
        "value": "APAC"
      }
    ]
  }
}
```

### 运行时 RLS

在组件级别添加额外的 RLS 限制：

```tsx
<InsightFlowDashboard
  token={token}
  dashboardId="dash-123"
  rlsContext={{
    filters: [
      {
        datasetId: 'sales-data',
        field: 'department',
        operator: 'in',
        value: ['Sales', 'Marketing']
      }
    ]
  }}
/>
```

### 支持的操作符

| 操作符 | 说明 | 示例值 |
|--------|------|--------|
| `eq` | 等于 | `"APAC"` |
| `ne` | 不等于 | `"EMEA"` |
| `gt` | 大于 | `100` |
| `gte` | 大于等于 | `100` |
| `lt` | 小于 | `100` |
| `lte` | 小于等于 | `100` |
| `in` | 包含在 | `["A", "B"]` |
| `nin` | 不包含在 | `["C", "D"]` |
| `like` | 模糊匹配 | `"%keyword%"` |
| `between` | 区间 | `[0, 100]` |

## 白标配置

自定义品牌和外观：

```tsx
<InsightFlowDashboard
  token={token}
  dashboardId="dash-123"
  whiteLabel={{
    // 品牌信息
    productName: 'Your Analytics',
    logoUrl: 'https://your-domain.com/logo.png',
    faviconUrl: 'https://your-domain.com/favicon.ico',

    // 控制显示
    hideBranding: false,      // 隐藏 InsightFlow 品牌
    hidePoweredBy: true,      // 隐藏 "Powered by" 文字
    hideHelp: false,          // 隐藏帮助按钮

    // 自定义链接
    helpUrl: 'https://your-domain.com/help',
    supportEmail: 'support@your-domain.com',
    termsUrl: 'https://your-domain.com/terms',
    privacyUrl: 'https://your-domain.com/privacy',

    // 页脚
    footerText: '© 2024 Your Company',

    // 自定义 CSS
    customCss: `
      .insightflow-dashboard {
        font-family: 'Your Font', sans-serif;
      }
    `
  }}
/>
```

## 交互事件

### 事件类型

```typescript
interface InteractionEvent {
  type: InteractionEventType;
  widgetId?: string;
  timestamp: number;
  payload: InteractionEventPayload;
}

type InteractionEventType =
  | 'click'           // 点击数据点
  | 'drill_down'      // 钻取
  | 'drill_up'        // 返回上级
  | 'filter_change'   // 过滤器变更
  | 'select'          // 选择数据点
  | 'hover'           // 悬停
  | 'export'          // 导出
  | 'fullscreen_enter'// 进入全屏
  | 'fullscreen_exit' // 退出全屏
  | 'refresh'         // 刷新
  | 'error';          // 错误
```

### 处理事件

```tsx
<InsightFlowDashboard
  token={token}
  dashboardId="dash-123"
  onInteract={(event) => {
    switch (event.type) {
      case 'click':
        console.log('点击:', event.payload.dataPoint);
        // 处理点击，例如跳转到详情页
        break;

      case 'drill_down':
        console.log('钻取:', event.payload.drillInfo);
        // 更新 URL 参数
        break;

      case 'filter_change':
        console.log('过滤器:', event.payload.filterChange);
        // 同步过滤器状态到父应用
        break;

      case 'export':
        console.log('导出:', event.payload.exportInfo);
        // 记录导出日志
        break;
    }
  }}
/>
```

## 响应式配置

```tsx
<InsightFlowDashboard
  token={token}
  dashboardId="dash-123"
  responsive={{
    breakpoints: {
      mobile: 480,
      tablet: 768,
      desktop: 1024,
      wide: 1440
    },
    mobile: {
      layoutMode: 'single-column',
      hideWidgets: ['large-chart'],
      showMobileNav: true
    },
    tablet: {
      layoutMode: 'grid',
      columns: 2
    },
    desktop: {
      layoutMode: 'grid',
      columns: 3
    }
  }}
/>
```

## 错误处理

```tsx
<InsightFlowDashboard
  token={token}
  dashboardId="dash-123"
  onError={(error) => {
    switch (error.code) {
      case 'INVALID_TOKEN':
      case 'TOKEN_EXPIRED':
        // 刷新令牌
        refreshToken();
        break;

      case 'UNAUTHORIZED':
      case 'PERMISSION_DENIED':
        // 显示权限错误
        showAccessDenied();
        break;

      case 'RESOURCE_NOT_FOUND':
        // 资源不存在
        show404();
        break;

      case 'NETWORK_ERROR':
        // 网络错误，稍后重试
        showRetryPrompt();
        break;

      default:
        // 通用错误处理
        showError(error.message);
    }
  }}
  errorContent={(error) => (
    <CustomErrorComponent error={error} />
  )}
/>
```

### 错误代码

| 代码 | 说明 |
|------|------|
| `INVALID_TOKEN` | 令牌格式无效 |
| `TOKEN_EXPIRED` | 令牌已过期 |
| `UNAUTHORIZED` | 未授权访问 |
| `PERMISSION_DENIED` | 权限不足 |
| `RESOURCE_NOT_FOUND` | 资源不存在 |
| `NETWORK_ERROR` | 网络错误 |
| `API_ERROR` | API 返回错误 |
| `RENDER_ERROR` | 渲染错误 |
| `CONFIG_ERROR` | 配置错误 |
| `DATA_ERROR` | 数据错误 |

## Hooks (React)

### useInsightFlow

SDK 初始化 Hook：

```tsx
import { useInsightFlow } from '@insightflow/sdk/react';

function App() {
  const { initialized, error, init, cleanup } = useInsightFlow({
    token: 'your-token',
    baseUrl: 'https://api.insightflow.com'
  });

  if (error) {
    return <div>初始化失败: {error.message}</div>;
  }

  if (!initialized) {
    return <div>正在初始化...</div>;
  }

  return <InsightFlowDashboard dashboardId="dash-123" />;
}
```

### useDashboardEmbed

仪表板嵌入 Hook：

```tsx
import { useDashboardEmbed } from '@insightflow/sdk/react';

function CustomDashboard({ dashboardId }: { dashboardId: string }) {
  const {
    loading,
    error,
    refresh,
    setFilter,
    clearFilters,
    filterState,
    theme
  } = useDashboardEmbed({
    token: 'your-token',
    dashboardId
  });

  // 自定义渲染逻辑
}
```

### useTheme

主题 Hook：

```tsx
import { useTheme } from '@insightflow/sdk/react';

function ThemedComponent() {
  const theme = useTheme({ mode: 'auto' });

  return (
    <div style={{
      backgroundColor: theme.colors.background,
      color: theme.colors.text
    }}>
      内容
    </div>
  );
}
```

## 构建格式

SDK 提供多种构建格式：

| 格式 | 文件 | 用途 |
|------|------|------|
| ESM | `dist/sdk/index.js` | 现代打包工具 (Vite, Webpack 5+) |
| CJS | `dist/sdk/index.cjs` | Node.js / CommonJS |
| UMD | `dist/sdk/insightflow-sdk.umd.js` | CDN / 浏览器直接引入 |

### 子路径导出

```typescript
// React 组件
import { InsightFlowDashboard } from '@insightflow/sdk/react';

// Vue 组件
import { InsightFlowDashboard } from '@insightflow/sdk/vue';

// Vanilla JS
import { embedDashboard } from '@insightflow/sdk/vanilla';

// 核心功能
import { InsightFlowEmbed, AuthHandler } from '@insightflow/sdk';
```

## 浏览器兼容性

| 浏览器 | 最低版本 |
|--------|----------|
| Chrome | 80+ |
| Firefox | 78+ |
| Safari | 14+ |
| Edge | 88+ |

## 常见问题

### Q: 如何刷新嵌入令牌？

A: SDK 会在令牌即将过期时通过 `postMessage` 通知父页面。您可以监听消息并提供新令牌：

```javascript
window.addEventListener('message', (event) => {
  if (event.data.type === 'INSIGHTFLOW_TOKEN_REFRESH_REQUEST') {
    // 从后端获取新令牌
    fetchNewToken().then(newToken => {
      event.source.postMessage({
        type: 'INSIGHTFLOW_TOKEN_REFRESH_RESPONSE',
        token: newToken
      }, event.origin);
    });
  }
});
```

### Q: 如何在 iframe 中使用？

A: SDK 支持 iframe 嵌入。确保设置正确的 CSP 和 CORS：

```html
<iframe
  src="https://your-domain.com/embed"
  allow="fullscreen"
  style="border: none; width: 100%; height: 600px;"
></iframe>
```

### Q: 如何实现 SSO？

A: 将用户身份信息包含在嵌入令牌中，由后端生成：

```javascript
// 后端
const token = generateEmbedToken({
  userId: currentUser.id,
  tenantId: currentUser.tenantId,
  // ... 其他配置
});
```

## 更新日志

### v1.0.0
- 初始发布
- 支持 Dashboard、Chart、Table 嵌入
- React 和 Vue 组件
- Vanilla JS API
- 主题系统
- RLS 支持
- 白标功能
