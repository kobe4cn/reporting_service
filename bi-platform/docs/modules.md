# InsightFlow BI 平台 - 模块介绍

## 架构概览

InsightFlow 采用微服务架构，由多个独立服务组成，通过 API Gateway 统一对外提供服务。

```
                    ┌─────────────────┐
                    │   API Gateway   │
                    └────────┬────────┘
                             │
        ┌────────────────────┼────────────────────┐
        │                    │                    │
   ┌────┴────┐         ┌────┴────┐         ┌────┴────┐
   │ Auth    │         │ Tenant  │         │ Other   │
   │ Service │         │ Service │         │ Services│
   └─────────┘         └─────────┘         └─────────┘
        │                    │                    │
        └────────────────────┼────────────────────┘
                             │
                    ┌────────┴────────┐
                    │  Shared Layer   │
                    │ (Common/Domain/ │
                    │  Infrastructure)│
                    └─────────────────┘
```

## 核心服务

### API Gateway (`api-gateway`)

**功能**：统一 API 入口点

- 路由转发
- 请求认证和授权
- 限流和熔断
- 请求日志和追踪
- CORS 处理
- 压缩响应

**端口**：8000

### 认证服务 (`auth-service`)

**功能**：用户认证和授权

- JWT Token 签发和验证
- 密码加密（Argon2）
- OAuth2/OIDC 集成
- 刷新令牌管理
- 会话管理

**端口**：8001

### 租户服务 (`tenant-service`)

**功能**：多租户管理

- 租户 CRUD
- 租户配额管理
- 用户管理
- 角色权限管理
- 租户隔离（Schema 级别）

**端口**：8002

### 数据源服务 (`datasource-service`)

**功能**：数据源连接管理

- 支持多种数据库：PostgreSQL、MySQL、ClickHouse、BigQuery 等
- 连接池管理
- 元数据提取
- 连接测试
- 数据采样

**端口**：8003

**支持的数据源**：
| 类型 | 状态 |
|------|------|
| PostgreSQL | ✓ |
| MySQL | ✓ |
| ClickHouse | ✓ |
| BigQuery | ✓ |
| Snowflake | 规划中 |
| Databricks | 规划中 |

### 数据建模服务 (`modeling-service`)

**功能**：语义层建模

- 数据集定义
- 维度和度量管理
- 计算字段
- 关系定义
- 数据模型版本控制

**端口**：8004

### 查询引擎 (`query-engine`)

**功能**：查询执行和优化

- SQL 生成
- 查询优化
- 查询缓存
- 查询分页
- 查询超时控制

**端口**：8005

### 可视化服务 (`visualization-service`)

**功能**：图表和仪表板

- 图表配置管理
- 仪表板布局
- 图表类型：折线图、柱状图、饼图、散点图、地图等
- 交互和联动
- 数据钻取

**端口**：8006

**支持的图表类型**：
- 折线图 (Line)
- 柱状图 (Bar)
- 饼图 (Pie)
- 散点图 (Scatter)
- 面积图 (Area)
- 雷达图 (Radar)
- 漏斗图 (Funnel)
- 热力图 (Heatmap)
- 树图 (Treemap)
- 表格 (Table)
- 指标卡 (KPI Card)
- 地图 (Map)

### 报表服务 (`report-service`)

**功能**：报表生成和调度

- 报表模板管理
- 定时调度
- 导出格式：PDF、Excel、PNG
- 邮件分发
- 报表订阅

**端口**：8007

### 高级分析服务 (`analytics-service`)

**功能**：高级分析功能

- 异常检测（Z-Score、IQR、孤立森林）
- 预测分析（线性回归、ARIMA）
- 聚类分析（K-Means）
- 趋势分析
- 相关性分析

**端口**：8008

### 自然语言查询服务 (`nlq-service`)

**功能**：AI 驱动的自然语言查询

- 自然语言转 SQL
- LLM 集成（OpenAI、Claude）
- 查询建议
- 意图识别
- 上下文理解

**端口**：8009

### 实时数据服务 (`streaming-service`)

**功能**：实时数据处理

- WebSocket 数据推送
- 实时聚合
- 物化视图管理
- CDC（变更数据捕获）
- 流式处理
- 检查点管理（Exactly-once 语义）
- 背压处理（Backpressure）
- 流数据窗口聚合

**端口**：8010

### 数据质量服务 (`quality-service`)

**功能**：数据质量监控

- 质量规则定义
- 数据剖析
- 质量评分
- 异常告警
- 质量报告

**端口**：8011

### 缓存服务 (`cache-service`)

**功能**：分布式缓存

- 查询结果缓存
- 缓存失效策略
- 预热机制
- 缓存统计
- 多级缓存

**端口**：8012

### 协作服务 (`collaboration-service`)

**功能**：团队协作

- 工作区管理
- 资源共享
- 评论系统
- 通知系统
- 活动日志
- WebSocket 实时推送
- 告警规则管理
- @提及和评论回复

**端口**：8013

### 嵌入式分析服务 (`embedding-service`)

**功能**：嵌入式 BI

- 嵌入令牌生成
- 权限控制
- 主题定制
- 白标支持
- SDK 支持（React/Vue/Angular）
- RLS 上下文注入
- 域名白名单管理
- 交互事件回调

**端口**：8014

### 数据治理服务 (`governance-service`)

**功能**：数据治理

- 数据目录
- 数据血缘
- 访问策略
- 数据脱敏
- 合规审计
- 审计日志增强
- 数据质量评分
- 敏感数据分类

**端口**：8015

## 共享模块

### common

公共工具和配置：

- 配置管理
- 错误处理
- 日志和追踪
- 工具函数

### domain

领域模型：

- 实体定义（SeaORM）
- 值对象
- 领域事件

### infrastructure

基础设施抽象：

- 数据库连接池
- Redis 客户端
- NATS 消息队列
- HTTP 客户端

### testing

测试工具：

- Fixtures 生成器
- Mock 实现
- 测试辅助函数
- 集成测试框架

## 服务间通信

- **同步通信**：gRPC（服务间）
- **异步通信**：NATS JetStream（事件驱动）
- **缓存**：Redis
- **数据库**：PostgreSQL（每个租户独立 Schema）

## 编译状态

| 服务 | 状态 | 说明 |
|------|------|------|
| api-gateway | ✓ | 统一入口 |
| auth-service | ✓ | JWT 认证 |
| tenant-service | ✓ | 多租户管理 |
| governance-service | ✓ | 数据治理（审计增强） |
| collaboration-service | ✓ | 协作功能（WebSocket 推送） |
| embedding-service | ✓ | 嵌入式分析（RLS 上下文） |
| visualization-service | ✓ | 图表可视化 |
| cache-service | ✓ | 分布式缓存 |
| analytics-service | ✓ | 高级分析 |
| nlq-service | ✓ | 自然语言查询 |
| modeling-service | ✓ | 数据建模（关系/计算字段） |
| streaming-service | ✓ | 实时流（检查点/背压） |
| report-service | ✓ | 报表服务 |
| datasource-service | ✓ | 数据源连接 |
| query-engine | ✓ | 查询引擎 |
| quality-service | ✓ | 数据质量 |

## 前端组件状态

| 组件分类 | 状态 | 说明 |
|---------|------|------|
| 图表组件 (28 种) | ✓ | ECharts 封装 |
| 仪表板编辑器 | ✓ | dnd-kit 拖拽 |
| 数据建模组件 | ✓ | React Flow ER 图 |
| SQL 编辑器 | ✓ | Monaco Editor |
| KPI 卡片 | ✓ | 指标展示 |
| 数据表格 | ✓ | 虚拟滚动 |
| 实时图表 | ✓ | WebSocket/SSE |
| 地理图表 | ✓ | 地图可视化 |

## 测试覆盖

| 类型 | 状态 | 说明 |
|------|------|------|
| 前端单元测试 | ✓ | Vitest + React Testing Library |
| 后端单元测试 | ✓ | Rust 内置测试框架 |
| 集成测试 | ✓ | API 端到端测试 |
| E2E 测试 | 规划中 | Playwright |
