# Changelog

所有重要更改都会记录在此文件中。

格式基于 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.0.0/)，
遵循 [Semantic Versioning](https://semver.org/lang/zh-CN/)。

---

## [0.1.0] - 2026-01-13

### 概述

InsightFlow BI 平台的首个 MVP 版本发布！

这是一个功能完整的企业级 BI 分析平台，支持多数据源连接、拖拽式仪表板设计、自然语言查询、实时协作等核心功能。

### 新增功能

#### 仪表板与可视化
- 拖拽式仪表板编辑器
- 支持 28 种图表类型（柱状图、折线图、饼图、热力图、漏斗图等）
- 响应式网格布局系统
- 仪表板主题定制
- 全局筛选器和联动
- 仪表板导出（PDF、PNG）

#### 数据源连接
- PostgreSQL 连接器
- MySQL 连接器
- ClickHouse 连接器
- SQL Server 连接器
- Snowflake 连接器
- BigQuery 连接器
- Oracle 连接器
- 文件连接器（CSV、JSON、Excel）
- REST API 连接器（支持 Basic Auth、API Key、Bearer Token、OAuth2）
- GraphQL 连接器（支持认证和 Schema 内省）

#### 自然语言查询 (NLQ)
- 基于 LLM 的自然语言转 SQL
- 对话式数据探索
- 业务术语表支持
- 查询建议和自动补全
- 查询结果可视化

#### 协作功能
- 仪表板分享（用户、角色、公开链接）
- 评论和讨论
- 实时通知
- 活动动态
- 数据告警

#### 权限管理
- 基于角色的访问控制 (RBAC)
- 内置角色（超级管理员、管理员、编辑者、查看者、分析师）
- 自定义角色创建
- 细粒度权限配置
- 资源级权限控制

#### 报表功能
- 定时报表生成
- 多格式导出（PDF、Excel、CSV）
- 邮件订阅
- 报表调度管理

#### 嵌入式 SDK
- React 组件库
- Vanilla JavaScript 支持
- 多格式构建（ESM、CJS、UMD）
- 主题定制
- 事件回调
- 行级安全 (RLS)

#### 系统管理
- 用户管理
- 数据源管理
- 系统设置
- 审计日志
- 健康检查

### 技术栈

#### 后端
- Rust + Axum 框架
- PostgreSQL 数据库
- Redis 缓存
- NATS 消息队列
- JWT 认证
- OpenTelemetry 可观测性

#### 前端
- React 18 + TypeScript
- Vite 构建工具
- Cloudscape Design System (AWS)
- ECharts 图表库
- dnd-kit 拖拽库
- Zustand 状态管理
- TanStack Query 数据获取

### 部署方式

- Docker / Docker Compose
- Kubernetes + Helm
- 支持水平扩展

### 文档

- [快速开始指南](./docs/setup.md)
- [管理员配置指南](./docs/admin-guide.md)
- [部署指南](./docs/deployment.md)
- [API 参考](./docs/api-reference.md)
- [SDK 指南](./docs/sdk-guide.md)

### 已知问题

1. **GraphQL 连接器**: Schema 内省在某些复杂 Schema 下可能不完整
2. **大数据集**: 超过 100 万行的数据集在预览时可能较慢
3. **WebSocket 重连**: 网络切换时可能需要手动刷新页面
4. **IE 浏览器**: 不支持 Internet Explorer

### 后续计划

- ETL 可视化编辑器
- 预测分析和 What-If 分析
- 数据目录和数据治理
- 移动端适配
- 多租户支持增强

---

## [Unreleased]

### 计划中
- ETL 可视化画布
- 时间序列预测 UI
- What-If 分析界面
- 数据目录浏览器
- 数据质量仪表板增强

---

[0.1.0]: https://github.com/your-org/insightflow/releases/tag/v0.1.0
[Unreleased]: https://github.com/your-org/insightflow/compare/v0.1.0...HEAD
