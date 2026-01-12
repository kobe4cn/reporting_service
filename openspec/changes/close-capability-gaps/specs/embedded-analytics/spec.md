# Spec: Embedded Analytics SDK

## Overview

提供完整的嵌入式分析 SDK，让第三方应用能够嵌入 InsightFlow 的仪表板和图表，支持白标定制。

## ADDED Requirements

### Requirement: React SDK
系统 SHALL 提供此功能。
React 组件 SDK。

#### Scenario: Install SDK via npm
- **Given** 开发者要集成嵌入式分析
- **When** 运行 `npm install @insightflow/embed-sdk`
- **Then** SDK 包安装成功
- **And** 包含 TypeScript 类型定义

#### Scenario: Initialize SDK
- **Given** 开发者导入 SDK
- **When** 调用初始化函数
- **Then** 提供 API 端点和认证令牌
```typescript
import { InsightFlowSDK } from '@insightflow/embed-sdk';

const sdk = new InsightFlowSDK({
  apiEndpoint: 'https://api.insightflow.com',
  token: 'embed_token_xxx',
  theme: 'light',
});
```

#### Scenario: Embed dashboard component
- **Given** SDK 已初始化
- **When** 使用 EmbeddedDashboard 组件
- **Then** 仪表板渲染在容器中
```typescript
<EmbeddedDashboard
  dashboardId="dash_123"
  filters={{ region: 'APAC' }}
  height="600px"
  onWidgetClick={(widget) => console.log(widget)}
/>
```

#### Scenario: Embed single chart
- **Given** SDK 已初始化
- **When** 使用 EmbeddedChart 组件
- **Then** 单个图表渲染在容器中
- **And** 支持动态数据更新

### Requirement: Vanilla JavaScript SDK
系统 SHALL 提供此功能。
原生 JavaScript SDK。

#### Scenario: Include via CDN
- **Given** 开发者使用非 React 框架
- **When** 通过 script 标签引入
- **Then** SDK 全局可用
```html
<script src="https://cdn.insightflow.com/embed-sdk.js"></script>
<script>
  const sdk = new InsightFlowSDK({ ... });
  sdk.embedDashboard('container', 'dash_123');
</script>
```

#### Scenario: iFrame fallback
- **Given** 环境限制无法使用 SDK
- **When** 使用 iFrame 方式
- **Then** 提供预签名的 iFrame URL
- **And** 支持 postMessage 通信

### Requirement: Token Management
系统 SHALL 提供此功能。
嵌入令牌管理。

#### Scenario: Generate embed token
- **Given** 管理员配置嵌入应用
- **When** 调用令牌生成 API
- **Then** 返回有时效的 JWT 令牌
- **And** 令牌包含资源和权限信息

#### Scenario: Token with row-level security
- **Given** 需要用户级数据隔离
- **When** 生成令牌时指定用户属性
- **Then** 令牌包含 RLS 上下文
- **And** 查询自动应用行级过滤

#### Scenario: Token refresh
- **Given** 令牌即将过期
- **When** SDK 检测到过期时间接近
- **Then** 自动调用刷新回调
- **And** 无缝更新令牌

### Requirement: Theming and White-label
系统 SHALL 提供此功能。
主题定制和白标。

#### Scenario: Apply custom theme
- **Given** 用户配置自定义主题
- **When** 初始化 SDK
- **Then** 应用自定义颜色、字体
```typescript
const sdk = new InsightFlowSDK({
  theme: {
    primaryColor: '#1a73e8',
    backgroundColor: '#ffffff',
    fontFamily: 'Inter, sans-serif',
    borderRadius: '8px',
  },
});
```

#### Scenario: Remove branding
- **Given** 用户购买白标版本
- **When** 配置白标选项
- **Then** 移除 InsightFlow 品牌标识
- **And** 可替换为自定义 Logo

#### Scenario: Custom CSS injection
- **Given** 需要细粒度样式控制
- **When** 提供自定义 CSS
- **Then** CSS 应用到嵌入组件
- **And** 不影响宿主页面样式

### Requirement: Interaction Events
系统 SHALL 提供此功能。
交互事件。

#### Scenario: Widget click event
- **Given** 用户点击嵌入的图表
- **When** 触发点击事件
- **Then** SDK 发送事件回调
- **And** 包含点击的数据点信息

#### Scenario: Filter change event
- **Given** 嵌入的仪表板有筛选器
- **When** 用户更改筛选条件
- **Then** SDK 发送筛选变更事件
- **And** 宿主应用可同步状态

#### Scenario: Export event
- **Given** 用户点击导出按钮
- **When** 触发导出操作
- **Then** SDK 可拦截并自定义导出行为
- **And** 宿主应用可处理导出数据

### Requirement: Security Controls
系统 SHALL 提供此功能。
安全控制。

#### Scenario: Domain whitelist
- **Given** 配置了允许的嵌入域名
- **When** 从非白名单域名访问
- **Then** SDK 拒绝加载
- **And** 显示错误信息

#### Scenario: Feature toggles
- **Given** 管理员配置嵌入权限
- **When** 初始化 SDK
- **Then** 可控制以下功能开关:
  - 导出（drillDown: false）
  - 下载（export: false）
  - 筛选器（filter: false）
  - 全屏（fullscreen: false）

#### Scenario: Content Security Policy
- **Given** 宿主页面有 CSP
- **When** 嵌入 InsightFlow 组件
- **Then** SDK 兼容常见 CSP 配置
- **And** 提供 CSP 配置指南

## MODIFIED Requirements

### REQ-EMB-M01: Backend Embedding Service
与后端嵌入服务集成。

#### Scenario: Validate embed request
- **Given** SDK 发送请求
- **When** 后端收到请求
- **Then** 验证令牌和域名
- **And** 返回授权的资源数据

## Technical Notes

### SDK 包结构

```
@insightflow/embed-sdk/
├── dist/
│   ├── embed-sdk.esm.js      # ES Module
│   ├── embed-sdk.umd.js      # UMD (CDN)
│   └── embed-sdk.d.ts        # TypeScript types
├── src/
│   ├── index.ts              # 入口
│   ├── sdk.ts                # SDK 主类
│   ├── components/
│   │   ├── EmbeddedDashboard.tsx
│   │   ├── EmbeddedChart.tsx
│   │   └── EmbeddedFilter.tsx
│   ├── auth/
│   │   ├── tokenManager.ts
│   │   └── validator.ts
│   ├── theme/
│   │   ├── themeProvider.tsx
│   │   └── defaultTheme.ts
│   └── events/
│       └── eventEmitter.ts
└── package.json
```

### 浏览器兼容性

| 浏览器 | 最低版本 |
|--------|----------|
| Chrome | 80+ |
| Firefox | 75+ |
| Safari | 13+ |
| Edge | 80+ |

### 性能目标

- SDK 包大小: <50KB (gzipped)
- 首次渲染: <2s
- 交互响应: <100ms
