# Project Context

## Purpose

**InsightFlow** - 企业级商业智能 (BI) 平台

构建一个功能完善、性能卓越、用户体验一流的企业级 BI 平台，综合 PowerBI、Tableau、Looker、Qlik、Superset、Metabase 等主流 BI 产品的优势，为企业提供：

- 多租户 SaaS 架构
- 丰富的数据源连接能力
- 强大的数据建模和计算能力
- 直观的拖拽式可视化设计
- 专业级的数据可视化效果
- 灵活的协作和分享功能
- 安全的嵌入式分析能力

## Tech Stack

### Backend (Rust)

- **Web Framework**: Axum - 高性能异步 Web 框架
- **ORM**: SeaORM - 异步 ORM 框架
- **Async Runtime**: Tokio - 异步运行时
- **Serialization**: Serde - JSON 序列化
- **Validation**: Validator - 请求验证
- **Database**: PostgreSQL - 主数据库
- **Cache**: Redis - 缓存和会话
- **Message Queue**: NATS - 消息队列
- **Object Storage**: S3 Compatible - 文件存储

### Frontend (React/TypeScript)

- **UI Framework**: AWS Cloudscape Design System - 企业级 UI 组件库
- **State Management**:
  - React Query - 服务端状态管理
  - Zustand - 客户端状态管理
- **Charts**:
  - ECharts - 主图表库
  - D3.js - 自定义可视化
- **Drag & Drop**: DnD Kit - 拖拽功能
- **Build Tool**: Vite - 构建工具
- **Testing**: Vitest + Playwright

## Project Conventions

### Code Style

**Rust**
- 遵循 Rust 官方风格指南
- 使用 `rustfmt` 格式化代码
- 使用 `clippy` 进行代码检查
- 错误处理使用 `thiserror` 定义领域错误
- 异步代码使用 `async/await`

**TypeScript/React**
- 使用 ESLint + Prettier 格式化
- 组件使用函数式组件 + Hooks
- 使用 TypeScript 严格模式
- 遵循 Cloudscape Design System 设计规范

### Architecture Patterns

**Backend**
- 微服务架构，按领域划分服务
- 六边形架构（端口与适配器）
- CQRS 用于复杂查询场景
- 事件驱动用于服务间通信

**Frontend**
- 特性驱动的目录结构
- 组件复用优先于重复
- 服务端状态与 UI 状态分离
- 渐进式加载和虚拟化

### Testing Strategy

- 单元测试覆盖率目标 80%
- 集成测试覆盖核心业务流程
- E2E 测试覆盖关键用户路径
- 性能测试确保 SLA 达标

### Git Workflow

- 主分支: `main`
- 开发分支: `develop`
- 功能分支: `feature/xxx`
- 修复分支: `fix/xxx`
- 发布分支: `release/vX.X.X`

提交信息格式:
```
<type>(<scope>): <subject>

<body>

<footer>
```

Type: feat, fix, docs, style, refactor, test, chore

## Domain Context

### 核心概念

- **Tenant (租户)**: 独立的客户组织，拥有隔离的数据和配置
- **Workspace (工作空间)**: 租户内的资源组织单元
- **Data Source (数据源)**: 外部数据系统的连接配置
- **Dataset (数据集)**: 基于数据源定义的语义数据模型
- **Dashboard (仪表板)**: 包含多个可视化组件的交互式页面
- **Report (报表)**: 可打印的分页数据报告
- **Chart (图表)**: 单个数据可视化组件

### 用户角色

- **System Admin**: 系统管理员，管理租户
- **Tenant Admin**: 租户管理员，管理用户和权限
- **Developer**: 开发者，创建数据集和仪表板
- **Analyst**: 分析师，使用数据探索和分析
- **Viewer**: 查看者，只能查看仪表板

## Important Constraints

- 必须支持多租户数据隔离
- 查询超时限制: 5 分钟
- 单个仪表板最多 50 个组件
- 文件上传大小限制: 100MB
- API 速率限制: 1000 请求/分钟/租户

## External Dependencies

- **Identity Provider**: 支持 OAuth2, OIDC, SAML
- **Email Service**: SMTP 或云邮件服务 (SES, SendGrid)
- **Map Service**: 可选集成 (Mapbox, Google Maps)
- **Cloud Storage**: S3 或兼容存储
