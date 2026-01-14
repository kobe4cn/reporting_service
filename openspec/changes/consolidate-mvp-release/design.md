# Design: Consolidate MVP Release

## 1. Overview

本文档描述 MVP 发布整合的技术设计，重点解决四个 P0 阻断项的架构方案。

## 2. System Context

```
┌─────────────────────────────────────────────────────────────────┐
│                      InsightFlow BI Platform                     │
├─────────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐              │
│  │   前端应用   │  │ 嵌入式 SDK  │  │  第三方应用  │              │
│  └──────┬──────┘  └──────┬──────┘  └──────┬──────┘              │
│         │                │                │                      │
│         └────────────────┼────────────────┘                      │
│                          ▼                                       │
│  ┌───────────────────────────────────────────────────────────┐  │
│  │                    API Gateway (8080)                      │  │
│  │   • JWT 验证 • 路由转发 • 限流 • CORS                       │  │
│  └───────────────────────────────────────────────────────────┘  │
│         │                                                        │
│         ▼                                                        │
│  ┌─────────────────────────────────────────────────────────────┐│
│  │                     Backend Services                         ││
│  │  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐        ││
│  │  │  Auth    │ │Datasource│ │Dashboard │ │Collabora-│        ││
│  │  │ Service  │ │ Service  │ │ Service  │ │  tion    │        ││
│  │  └──────────┘ └──────────┘ └──────────┘ └──────────┘        ││
│  │  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐        ││
│  │  │Embedding │ │Governance│ │ Report   │ │  NLQ     │        ││
│  │  │ Service  │ │ Service  │ │ Service  │ │ Service  │        ││
│  │  └──────────┘ └──────────┘ └──────────┘ └──────────┘        ││
│  └─────────────────────────────────────────────────────────────┘│
│         │                                                        │
│         ▼                                                        │
│  ┌───────────────┐ ┌───────────────┐ ┌───────────────┐          │
│  │  PostgreSQL   │ │    Redis      │ │    NATS       │          │
│  │  (主数据库)    │ │   (缓存)      │ │  (消息队列)    │          │
│  └───────────────┘ └───────────────┘ └───────────────┘          │
└─────────────────────────────────────────────────────────────────┘
```

## 3. Component Design

### 3.1 REST API 数据源连接器

#### 架构设计

```
┌─────────────────────────────────────────────────────────────┐
│                  REST Connector Architecture                 │
├─────────────────────────────────────────────────────────────┤
│                                                              │
│  ┌──────────────┐    ┌──────────────┐    ┌──────────────┐  │
│  │ Auth Strategy│    │   Request    │    │   Response   │  │
│  │   Manager    │ ─▶ │   Builder    │ ─▶ │   Parser     │  │
│  └──────────────┘    └──────────────┘    └──────────────┘  │
│         │                   │                   │           │
│         ▼                   ▼                   ▼           │
│  ┌──────────────┐    ┌──────────────┐    ┌──────────────┐  │
│  │• Basic Auth  │    │• URL 构建    │    │• JSON Path   │  │
│  │• API Key     │    │• Header 设置 │    │• 字段映射    │  │
│  │• Bearer Token│    │• Body 构建   │    │• 类型推断    │  │
│  │• OAuth2      │    │• 分页参数    │    │• 数组展平    │  │
│  └──────────────┘    └──────────────┘    └──────────────┘  │
│                                                              │
│  ┌─────────────────────────────────────────────────────────┐│
│  │                     Pagination Handler                   ││
│  │  • Offset-based (page, offset, limit)                   ││
│  │  • Cursor-based (next_token, cursor)                    ││
│  │  • Link Header (RFC 5988)                               ││
│  └─────────────────────────────────────────────────────────┘│
└─────────────────────────────────────────────────────────────┘
```

#### 数据模型

```rust
// backend/datasource-service/src/connectors/rest.rs

pub struct RestConnectorConfig {
    pub base_url: String,
    pub auth: AuthConfig,
    pub headers: HashMap<String, String>,
    pub timeout_seconds: u32,
    pub retry_policy: RetryPolicy,
}

pub enum AuthConfig {
    None,
    Basic { username: String, password: String },
    ApiKey { key: String, header_name: String, prefix: Option<String> },
    Bearer { token: String },
    OAuth2 {
        client_id: String,
        client_secret: String,
        token_url: String,
        scope: Option<String>,
    },
}

pub struct RestEndpoint {
    pub path: String,
    pub method: HttpMethod,
    pub query_params: HashMap<String, String>,
    pub body_template: Option<String>,
    pub response_path: String,       // JSONPath to data array
    pub pagination: PaginationConfig,
}

pub enum PaginationConfig {
    None,
    Offset { param_page: String, param_limit: String, default_limit: u32 },
    Cursor { param_cursor: String, response_cursor_path: String },
    LinkHeader,
}
```

#### 前端配置界面

```typescript
// frontend/src/components/datasource/RestConnectorForm.tsx

interface RestConnectorFormProps {
  onSubmit: (config: RestConnectorConfig) => void;
}

// 分步配置向导：
// Step 1: 基础配置（URL、认证方式）
// Step 2: 认证参数（根据认证方式动态表单）
// Step 3: 端点配置（路径、方法、参数）
// Step 4: 响应解析（JSONPath、字段映射）
// Step 5: 分页配置
// Step 6: 测试连接
```

### 3.2 协作功能前端组件

#### 组件架构

```
┌─────────────────────────────────────────────────────────────┐
│                  Collaboration Components                    │
├─────────────────────────────────────────────────────────────┤
│                                                              │
│  ┌──────────────────────────────────────────────────────┐   │
│  │                   CollaborationProvider               │   │
│  │   • WebSocket 连接管理                                │   │
│  │   • 实时事件订阅                                      │   │
│  │   • 通知状态管理                                      │   │
│  └──────────────────────────────────────────────────────┘   │
│         │                                                    │
│         ▼                                                    │
│  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌──────────┐    │
│  │ Share    │  │ Comment  │  │Notifica- │  │ Alert    │    │
│  │ Dialog   │  │  Panel   │  │tion      │  │ Config   │    │
│  │          │  │          │  │ Center   │  │ Dialog   │    │
│  └──────────┘  └──────────┘  └──────────┘  └──────────┘    │
│         │            │            │              │          │
│         ▼            ▼            ▼              ▼          │
│  ┌─────────────────────────────────────────────────────────┐│
│  │                 collaboration.service.ts                 ││
│  │  • shareResource() • addComment() • markAsRead()        ││
│  │  • createAlert()   • getNotifications()                 ││
│  └─────────────────────────────────────────────────────────┘│
└─────────────────────────────────────────────────────────────┘
```

#### 核心组件设计

```typescript
// frontend/src/components/collaboration/ShareDialog.tsx

interface ShareDialogProps {
  resourceType: 'dashboard' | 'report' | 'dataset';
  resourceId: string;
  onClose: () => void;
}

// 功能：
// 1. 用户搜索和选择
// 2. 权限级别选择（查看/编辑/管理）
// 3. 生成分享链接
// 4. 设置链接有效期
// 5. 复制链接到剪贴板

// frontend/src/components/collaboration/CommentPanel.tsx

interface CommentPanelProps {
  resourceType: 'dashboard' | 'report' | 'chart';
  resourceId: string;
  anchorPosition?: { x: number; y: number }; // 支持定点评论
}

// 功能：
// 1. 评论列表（线程式）
// 2. 回复评论
// 3. @提及用户
// 4. 表情反应
// 5. 编辑/删除评论

// frontend/src/components/collaboration/NotificationCenter.tsx

interface NotificationCenterProps {
  maxVisible?: number;
}

// 功能：
// 1. 通知列表（分组：今天/本周/更早）
// 2. 已读/未读状态
// 3. 一键全部已读
// 4. 通知设置入口
// 5. 点击跳转到相关资源
```

#### WebSocket 实时通信

```typescript
// frontend/src/services/collaboration.service.ts

class CollaborationService {
  private ws: WebSocket | null = null;
  private subscribers: Map<string, Set<Function>> = new Map();

  connect(token: string): void {
    this.ws = new WebSocket(`ws://localhost:8080/ws/collaboration?token=${token}`);

    this.ws.onmessage = (event) => {
      const message = JSON.parse(event.data);
      this.notify(message.type, message.payload);
    };
  }

  subscribe(eventType: string, callback: Function): () => void {
    // 订阅事件，返回取消订阅函数
  }

  private notify(eventType: string, payload: any): void {
    // 通知所有订阅者
  }
}

// 事件类型：
// - 'comment:new' - 新评论
// - 'comment:reply' - 评论回复
// - 'share:received' - 收到分享
// - 'alert:triggered' - 告警触发
// - 'mention' - 被@提及
```

### 3.3 嵌入式 SDK

#### SDK 架构

```
┌─────────────────────────────────────────────────────────────┐
│                    InsightFlow Embed SDK                     │
├─────────────────────────────────────────────────────────────┤
│                                                              │
│  ┌──────────────────────────────────────────────────────┐   │
│  │                     SDK Core                          │   │
│  │  • Token 管理 (获取、刷新、验证)                       │   │
│  │  • 主题系统 (内置主题、自定义 CSS)                     │   │
│  │  • 事件总线 (父子通信)                                │   │
│  │  • 错误处理                                          │   │
│  └──────────────────────────────────────────────────────┘   │
│         │                                                    │
│         ▼                                                    │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐          │
│  │ Embedded    │  │ Embedded    │  │ Embedded    │          │
│  │ Dashboard   │  │ Chart       │  │ Explorer    │          │
│  └─────────────┘  └─────────────┘  └─────────────┘          │
│         │                │                │                  │
│         └────────────────┼────────────────┘                  │
│                          ▼                                   │
│  ┌─────────────────────────────────────────────────────────┐│
│  │                   iframe Container                       ││
│  │  • 沙箱隔离                                              ││
│  │  • postMessage 通信                                     ││
│  │  • 响应式尺寸调整                                        ││
│  └─────────────────────────────────────────────────────────┘│
└─────────────────────────────────────────────────────────────┘
```

#### API 设计

```typescript
// frontend/src/sdk/index.ts

export interface InsightFlowConfig {
  serverUrl: string;          // InsightFlow 服务器地址
  token?: string;             // 嵌入令牌
  tokenProvider?: () => Promise<string>;  // 动态令牌获取
  theme?: 'light' | 'dark' | ThemeConfig;
  locale?: string;            // 语言
  onError?: (error: Error) => void;
}

export class InsightFlow {
  constructor(config: InsightFlowConfig);

  // 嵌入仪表板
  embedDashboard(container: HTMLElement | string, options: DashboardOptions): EmbeddedDashboard;

  // 嵌入单个图表
  embedChart(container: HTMLElement | string, options: ChartOptions): EmbeddedChart;

  // 嵌入数据探索器
  embedExplorer(container: HTMLElement | string, options: ExplorerOptions): EmbeddedExplorer;

  // 销毁实例
  destroy(): void;
}

export interface DashboardOptions {
  dashboardId: string;
  filters?: Record<string, any>;    // 预设筛选器
  hiddenWidgets?: string[];         // 隐藏的组件
  interactiveFilters?: boolean;     // 是否允许交互筛选
  onFilterChange?: (filters: Record<string, any>) => void;
  onWidgetClick?: (widgetId: string, data: any) => void;
}

export interface EmbeddedDashboard {
  setFilters(filters: Record<string, any>): void;
  refresh(): void;
  export(format: 'pdf' | 'png'): Promise<Blob>;
  on(event: string, handler: Function): void;
  off(event: string, handler?: Function): void;
  destroy(): void;
}
```

#### React 组件封装

```tsx
// frontend/src/sdk/react/EmbeddedDashboard.tsx

import { useEffect, useRef } from 'react';
import { InsightFlow, DashboardOptions } from '../core';

interface EmbeddedDashboardProps extends DashboardOptions {
  className?: string;
  style?: React.CSSProperties;
  serverUrl: string;
  token: string;
}

export const EmbeddedDashboard: React.FC<EmbeddedDashboardProps> = ({
  className,
  style,
  serverUrl,
  token,
  dashboardId,
  ...options
}) => {
  const containerRef = useRef<HTMLDivElement>(null);
  const instanceRef = useRef<InsightFlow | null>(null);

  useEffect(() => {
    if (!containerRef.current) return;

    instanceRef.current = new InsightFlow({ serverUrl, token });
    const dashboard = instanceRef.current.embedDashboard(containerRef.current, {
      dashboardId,
      ...options,
    });

    return () => {
      dashboard.destroy();
      instanceRef.current?.destroy();
    };
  }, [serverUrl, token, dashboardId]);

  return <div ref={containerRef} className={className} style={style} />;
};
```

#### 构建配置

```javascript
// frontend/rollup.config.sdk.js

export default [
  // ESM build
  {
    input: 'src/sdk/index.ts',
    output: { file: 'dist/sdk/insightflow-embed.esm.js', format: 'esm' },
    external: ['react', 'react-dom'],
  },
  // UMD build (standalone)
  {
    input: 'src/sdk/index.ts',
    output: {
      file: 'dist/sdk/insightflow-embed.umd.js',
      format: 'umd',
      name: 'InsightFlow',
      globals: { react: 'React', 'react-dom': 'ReactDOM' },
    },
  },
  // CommonJS build
  {
    input: 'src/sdk/index.ts',
    output: { file: 'dist/sdk/insightflow-embed.cjs.js', format: 'cjs' },
    external: ['react', 'react-dom'],
  },
];
```

### 3.4 权限管理 UI

#### 组件架构

```
┌─────────────────────────────────────────────────────────────┐
│                  Permission Management UI                    │
├─────────────────────────────────────────────────────────────┤
│                                                              │
│  ┌──────────────────────────────────────────────────────┐   │
│  │                Settings Page Layout                   │   │
│  │  ┌─────────────┐ ┌────────────────────────────────┐  │   │
│  │  │   Sidebar   │ │        Content Area            │  │   │
│  │  │             │ │                                │  │   │
│  │  │ • 用户管理  │ │  ┌────────────────────────────┐│  │   │
│  │  │ • 角色管理  │ │  │    RoleManagement         ││  │   │
│  │  │ • 权限配置  │ │  │    或                      ││  │   │
│  │  │ • 审计日志  │ │  │    PermissionMatrix       ││  │   │
│  │  │             │ │  │    或                      ││  │   │
│  │  │             │ │  │    UserRoleAssignment     ││  │   │
│  │  │             │ │  └────────────────────────────┘│  │   │
│  │  └─────────────┘ └────────────────────────────────┘  │   │
│  └──────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────┘
```

#### 核心组件

```typescript
// frontend/src/components/permissions/RoleManagement.tsx

interface RoleManagementProps {
  tenantId: string;
}

// 功能：
// 1. 角色列表（表格）
// 2. 创建角色（模态框）
// 3. 编辑角色名称和描述
// 4. 删除角色（确认对话框）
// 5. 查看角色权限

// frontend/src/components/permissions/PermissionMatrix.tsx

interface PermissionMatrixProps {
  roleId: string;
  onSave: (permissions: Permission[]) => void;
}

// 功能：
// 1. 权限矩阵表格（行：资源类型，列：操作类型）
// 2. 批量勾选/取消
// 3. 按资源类型展开/折叠
// 4. 权限继承可视化
// 5. 保存变更

// frontend/src/components/permissions/UserRoleAssignment.tsx

interface UserRoleAssignmentProps {
  tenantId: string;
}

// 功能：
// 1. 用户列表（支持搜索）
// 2. 用户角色分配（多选下拉）
// 3. 批量分配角色
// 4. 角色变更历史
```

## 4. Data Flow

### 4.1 协作通知流程

```
用户 A 评论  →  collaboration-service  →  NATS 发布
                     │
                     ▼
              PostgreSQL 持久化
                     │
                     ▼
              NATS 订阅者 (用户 B 的 WebSocket 连接)
                     │
                     ▼
              WebSocket 推送  →  前端 NotificationCenter 更新
```

### 4.2 嵌入式仪表板加载流程

```
第三方应用
     │
     ▼
InsightFlow SDK (嵌入令牌)
     │
     ▼
API Gateway (令牌验证、权限检查)
     │
     ▼
embedding-service (解析令牌、获取资源)
     │
     ▼
visualization-service (获取仪表板配置)
     │
     ▼
query-engine (执行查询)
     │
     ▼
返回仪表板数据  →  iframe 渲染
```

## 5. Security Considerations

### 5.1 REST 连接器

- 凭证加密存储（AES-256-GCM）
- 运行时凭证不记录日志
- OAuth2 Token 定期刷新

### 5.2 嵌入式 SDK

- 嵌入令牌有效期限制（默认 1 小时）
- 域名白名单验证
- 行级安全（RLS）上下文传递
- iframe 沙箱隔离

### 5.3 协作功能

- 分享链接可设置有效期
- 评论内容 XSS 过滤
- 权限变更审计日志

## 6. Testing Strategy

### 6.1 单元测试

| 模块 | 测试重点 | 覆盖率目标 |
|------|----------|-----------|
| REST 连接器 | 认证策略、分页处理、响应解析 | 80% |
| 协作组件 | 用户交互、状态管理 | 70% |
| SDK | Token 管理、事件通信 | 80% |
| 权限组件 | 权限矩阵计算、角色继承 | 75% |

### 6.2 集成测试

1. REST 连接器 + 外部 API（Mock Server）
2. 协作 WebSocket + 后端服务
3. SDK 嵌入 + iframe 通信

### 6.3 E2E 测试

| 场景 | 步骤 |
|------|------|
| 分享仪表板 | 登录 → 打开仪表板 → 分享 → 用户 B 接收 → 查看 |
| REST 数据源 | 创建数据源 → 配置 REST → 测试连接 → 预览数据 |
| 嵌入仪表板 | 生成令牌 → 示例页面嵌入 → 筛选交互 |

## 7. Migration & Rollout

### 7.1 数据库迁移

无新增迁移，复用现有表结构。

### 7.2 发布策略

1. **内部测试**：开发环境 2 周
2. **Beta 发布**：邀请 5-10 个种子用户测试
3. **正式发布**：全量用户开放

### 7.3 回滚方案

- 前端：CDN 版本回滚
- 后端：Docker 镜像回滚
- 数据库：无破坏性变更，无需回滚
