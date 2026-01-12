# Change: Create Enterprise BI Platform (InsightFlow)

## Why

当前市场上的 BI 平台各有优缺点：PowerBI 在企业集成和 DAX 计算方面领先，Tableau 在可视化美感和用户体验上无可匹敌，Looker 的语义层建模能力强大，Qlik 的关联数据模型独具特色，而 Metabase 和 Superset 作为开源方案提供了灵活性。

我们需要构建一个全新的企业级 BI 平台 **InsightFlow**，综合各家所长：
- 采用 Rust 后端确保高性能和内存安全
- 使用 AWS Cloudscape Design System 构建现代化企业级 UI
- 支持多租户架构满足 SaaS 部署需求
- 提供强大的数据建模和计算能力
- 实现直观的拖拽式操作体验

## What Changes

### 核心平台能力

1. **多租户系统** (multi-tenant)
   - 租户隔离和资源管理
   - 基于角色的访问控制 (RBAC)
   - 行级安全 (RLS) 和对象级安全
   - SSO/OAuth/SAML 集成
   - 审计日志和合规支持

2. **数据源管理** (data-source)
   - 100+ 数据源连接器支持
   - 连接池和凭证安全管理
   - 实时 (DirectQuery) 和导入 (Import) 双模式
   - 增量数据同步和 CDC 支持
   - 数据源健康监控
   - **实时流数据接入** (Kafka/Kinesis)
   - **跨源数据联邦查询**
   - **数据质量引擎**

3. **数据建模** (data-modeling)
   - 可视化 ETL/ELT 流程设计器
   - 语义层建模（类似 LookML）
   - DAX 风格的计算表达式引擎
   - 关联数据模型支持
   - 数据血缘追踪
   - **物化视图和预聚合表**
   - **ClickHouse 列存储集成**
   - **多级智能缓存**

4. **可视化引擎** (visualization)
   - 50+ 内置图表类型
   - 基于 ECharts/D3.js 的渲染引擎
   - 自定义图表扩展机制
   - 智能图表推荐
   - 响应式和主题定制

5. **报表和仪表板** (report-dashboard)
   - 拖拽式仪表板设计器
   - 网格和自由布局模式
   - 交互式过滤器和切片器
   - 移动端响应式设计
   - PDF/Excel/PPT 导出

6. **数据分析** (analytics)
   - 计算字段和度量值
   - 时间智能函数
   - 统计分析和预测
   - **自然语言查询 (NLQ/Text-to-SQL)**
   - **AI 驱动的智能洞察**
   - **预测分析 (ARIMA/Prophet)**
   - **What-If 假设分析**

9. **NLQ & AI 智能分析** (nlq-ai) - 新增
   - Text-to-SQL 自然语言查询
   - 多轮对话上下文理解
   - 业务术语同义词映射
   - 异常检测和趋势发现
   - 归因分析和相关性分析
   - 时间序列预测
   - 智能图表推荐
   - LLM 多模型支持 (OpenAI/Claude)

7. **协作功能** (collaboration)
   - 实时协作编辑
   - 评论和讨论
   - 工作空间和项目管理
   - 邮件订阅和告警
   - 版本控制

8. **嵌入式分析** (embedding)
   - JavaScript/React SDK
   - REST API
   - 自定义身份验证
   - 白标支持
   - 嵌入式仪表板

## Impact

### 新增规范

| 能力 | 描述 |
|-----|------|
| `multi-tenant` | 多租户架构和权限管理 |
| `data-source` | 数据源连接、实时流、数据质量 |
| `data-modeling` | 数据建模、物化视图、智能缓存 |
| `visualization` | 可视化图表引擎 |
| `report-dashboard` | 报表和仪表板设计 |
| `analytics` | 数据分析和计算引擎 |
| `collaboration` | 协作和分享功能 |
| `embedding` | 嵌入式分析能力 |
| `nlq-ai` | **自然语言查询和 AI 智能分析** |

### 技术栈

**后端 (Rust)**
- Web 框架: Axum
- ORM: SeaORM / SQLx
- 异步运行时: Tokio
- 缓存: Redis (L2 分布式缓存)
- 消息队列: NATS
- 数据库: PostgreSQL (主库)
- 分析存储: ClickHouse (列存储加速)
- 向量数据库: Qdrant / pgvector (NLQ 语义检索)
- 对象存储: S3 兼容
- 流处理: Kafka / Kinesis 连接器

**前端 (React/TypeScript)**
- UI 框架: AWS Cloudscape Design System
- 状态管理: React Query + Zustand
- 图表库: ECharts / D3.js
- 拖拽: React DnD / DnD Kit
- 构建工具: Vite

### 代码结构

```
bi-platform/
├── backend/                    # Rust 后端
│   ├── api-gateway/           # API 网关服务
│   ├── auth-service/          # 认证授权服务
│   ├── tenant-service/        # 租户管理服务
│   ├── datasource-service/    # 数据源服务
│   ├── modeling-service/      # 数据建模服务
│   ├── query-engine/          # 查询引擎
│   ├── visualization-service/ # 可视化服务
│   ├── report-service/        # 报表服务
│   ├── analytics-service/     # 分析服务
│   ├── nlq-service/           # NLQ/AI 智能分析服务 (新增)
│   ├── streaming-service/     # 实时流处理服务 (新增)
│   ├── quality-service/       # 数据质量服务 (新增)
│   ├── cache-service/         # 智能缓存服务 (新增)
│   └── shared/                # 共享库
│       ├── common/            # 通用工具
│       ├── domain/            # 领域模型
│       └── infrastructure/    # 基础设施
├── frontend/                   # React 前端
│   ├── src/
│   │   ├── components/        # 通用组件
│   │   ├── features/          # 功能模块
│   │   ├── pages/             # 页面
│   │   ├── hooks/             # 自定义 Hooks
│   │   ├── stores/            # 状态管理
│   │   ├── services/          # API 服务
│   │   └── utils/             # 工具函数
│   └── public/
├── shared/                     # 前后端共享
│   └── proto/                 # gRPC/API 定义
├── deploy/                     # 部署配置
│   ├── docker/
│   ├── kubernetes/
│   └── terraform/
└── docs/                       # 文档
```

## Design Decisions

详见 `design.md` 文档，包含：
- 微服务架构设计
- 数据库设计（PostgreSQL + ClickHouse 双引擎）
- 查询引擎架构
- NLQ/AI 服务架构（LLM + RAG）
- 实时流处理架构
- 智能缓存架构（L1/L2/物化视图）
- 数据质量引擎架构
- 安全架构
- 可扩展性设计

## Success Criteria

1. **功能完整性**: 覆盖 PowerBI 80% 以上的核心功能
2. **性能指标**:
   - 仪表板加载时间 < 2s
   - 查询响应时间 p95 < 5s
   - 缓存命中率 > 80%
   - 支持 10K+ 并发用户
3. **AI 能力**:
   - NLQ 查询准确率 > 85%
   - 智能洞察召回率 > 70%
   - 预测误差率 < 15%
4. **用户体验**:
   - 拖拽操作流畅度媲美 Tableau
   - 可视化效果美观度达到专业水准
   - 自然语言查询响应 < 3s
5. **可扩展性**:
   - 支持水平扩展
   - 插件化架构支持扩展
6. **数据质量**:
   - 自动数据剖析覆盖率 100%
   - 质量问题检测率 > 95%
