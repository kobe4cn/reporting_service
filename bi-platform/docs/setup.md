# InsightFlow BI 平台 - 快速开始指南

> 完整开发环境配置请参阅 [DEVELOPMENT.md](./DEVELOPMENT.md)

## 一分钟快速启动

```bash
# 1. 克隆项目
git clone https://github.com/insightflow/bi-platform.git
cd bi-platform

# 2. 复制环境配置
cp .env.example .env

# 3. 一键启动开发环境
make setup    # 首次运行，安装依赖
make dev      # 启动后端 + 前端
```

启动后访问：
- 前端应用（Vite 开发）：http://localhost:5173
- 后端 API（API Gateway）：http://localhost:8080/api/v1

---

## 环境要求

| 软件 | 版本要求 | 安装命令 |
|------|----------|----------|
| **Rust** | 1.82+ | `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \| sh` |
| **Node.js** | 18+ | `nvm install 18` |
| **Docker** | 24+ | 官网下载 Docker Desktop |
| **Docker Compose** | 2.20+ | 随 Docker Desktop 安装 |

### 验证环境

```bash
make check-deps
```

---

## 分步启动

### 1. 启动中间件（Docker 容器）

```bash
# 启动所有中间件
docker compose up -d

# 或仅启动核心服务
docker compose up -d postgres redis nats
```

**中间件服务**：

| 服务 | 端口 | 用途 |
|------|------|------|
| PostgreSQL | 5432 | 主数据库 |
| Redis | 6379 | 缓存 |
| NATS | 4222 | 消息队列 |
| ClickHouse | 8123 | 分析数据库 |
| MinIO | 9002/9001 | 对象存储 |
| Jaeger | 16686 | 分布式追踪 |
| Prometheus | 9090 | 指标收集 |
| Grafana | 3001 | 监控仪表板 |

### 2. 初始化数据库

> `scripts/init-db.sql` 会在 PostgreSQL 首次启动时自动执行：创建 `system` schema、基础租户表，并插入默认租户 `default`（ID: `00000000-0000-0000-0000-000000000001`）。如需重新初始化，请先执行 `make db-reset`。

```bash
# 运行迁移
make db-migrate

# 或手动
cd backend && cargo run --bin migration -- up
```

数据样例：仓库未包含业务示例数据，建议通过前端/接口创建数据源并导入 CSV/Excel，或在 PostgreSQL 手工导入自有样例。

### 3. 启动后端服务

```bash
# 开发模式（热重载）
make dev-backend

# 或手动
cd backend && cargo watch -x 'run --bin api-gateway'
```

可执行服务：

| 服务 | 说明 | 默认端口 | 启动命令 |
|------|------|---------|---------|
| API Gateway | 统一入口，整合认证/路由 | 8080 | `cargo run -p insightflow-api-gateway --bin api-gateway` |
| Governance Service | 数据目录、血缘、合规 API | 8090 | `cargo run -p insightflow-governance-service` |

说明：
- 其他后端目录（auth、datasource、nlq 等）目前以库形式被网关复用，无独立可执行入口。
- 生产模式：`cargo build --release` 后运行 `./target/release/api-gateway`，如需治理能力并行运行 `./target/release/insightflow-governance-service`。

### 4. 启动前端服务

```bash
# 开发模式
make dev-frontend

# 或手动
cd frontend && npm run dev
```

前端将在 http://localhost:5173 启动（Vite 默认端口，可通过 `VITE_PORT` 覆盖）。

---

## 环境配置

### .env 关键配置项

```bash
# 数据库
DATABASE_URL=postgresql://insightflow:insightflow_dev@localhost:5432/insightflow
DATABASE_MAX_CONNECTIONS=20

# Redis
REDIS_URL=redis://localhost:6379

# NATS
NATS_URL=nats://localhost:4222
NATS_HTTP_MONITOR=http://localhost:8222

# ClickHouse
CLICKHOUSE_URL=http://localhost:8123
CLICKHOUSE_DATABASE=insightflow
CLICKHOUSE_USER=insightflow
CLICKHOUSE_PASSWORD=insightflow_dev

# 对象存储 (MinIO / S3)
S3_ENDPOINT=http://localhost:9002
S3_ACCESS_KEY=insightflow
S3_SECRET_KEY=insightflow_dev
S3_BUCKET=insightflow
S3_REGION=us-east-1

# 追踪与日志
OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4317
LOG_LEVEL=debug

# JWT（生产环境必须修改！）
JWT_SECRET=your-super-secret-jwt-key-change-in-production

# NLQ 功能（可选）
OPENAI_API_KEY=sk-xxx
ANTHROPIC_API_KEY=sk-xxx

# 前端调用后端
VITE_API_BASE_URL=http://localhost:8080/api/v1
```

---

## 常用命令

```bash
# 开发
make dev              # 启动完整开发环境
make dev-backend      # 仅启动后端
make dev-frontend     # 仅启动前端

# 构建
make build            # 构建全部
make build-backend    # 构建后端 (release)
make build-frontend   # 构建前端

# 测试
make test             # 运行全部测试
make lint             # 代码检查
make fmt              # 格式化代码

# Docker
make docker-up        # 启动中间件
make docker-down      # 停止中间件
make docker-logs      # 查看日志

# 数据库
make db-migrate       # 运行迁移
make db-reset         # 重置数据库
```

---

## 相关文档

| 文档 | 说明 |
|------|------|
| [DEVELOPMENT.md](./DEVELOPMENT.md) | 完整开发环境配置指南 |
| [modules.md](./modules.md) | 微服务模块说明 |
| [user-guide.md](./user-guide.md) | 使用手册 |
| [sdk-guide.md](./sdk-guide.md) | 嵌入式 SDK 开发指南 |
| [project-analysis.md](./project-analysis.md) | 项目完成度分析 |
| [troubleshooting.md](./troubleshooting.md) | 常见问题排查 |

---

## 前端开发

### 技术栈

- **React 18** + **TypeScript**
- **Vite** - 构建工具
- **AWS Cloudscape Design System** - UI 组件库
- **ECharts** - 数据可视化图表
- **dnd-kit** - 拖拽功能
- **Zustand** - 状态管理
- **TanStack Query (React Query)** - 服务端状态管理

### 安装依赖

```bash
cd frontend
npm install
```

### 环境配置

创建环境变量文件：

```bash
cp .env.example .env
```

配置 API 代理：

```env
# .env
VITE_API_BASE_URL=http://localhost:8000/api/v1
```

### 启动开发服务器

```bash
npm run dev
```

前端将在 http://localhost:5173 启动。

### 构建生产版本

```bash
npm run build
```

构建产物将输出到 `dist/` 目录。

### 预览生产构建

```bash
npm run preview
```

### 其他命令

```bash
# 代码检查
npm run lint

# 类型检查
npm run type-check

# 格式化代码
npm run format

# 运行单元测试
npm run test

# 运行测试并生成覆盖率报告
npm run test:coverage

# 运行端到端测试
npm run test:e2e
```

### 测试配置

项目使用 **Vitest** 作为测试框架，配合 **React Testing Library** 进行组件测试。

测试文件命名规范：
- 单元测试：`*.test.ts` 或 `*.test.tsx`
- 测试目录：`src/**/__tests__/`

运行特定测试：

```bash
# 运行匹配的测试
npm run test -- --filter "BaseChart"

# 监听模式
npm run test -- --watch
```

### 前端功能模块

| 模块 | 路径 | 功能 |
|------|------|------|
| 登录页 | `/login` | 用户认证 |
| 首页 | `/` | 概览和快捷入口 |
| 仪表板列表 | `/dashboards` | 管理仪表板 |
| 仪表板编辑器 | `/dashboards/:id/edit` | 拖拽式仪表板设计 |
| 数据源管理 | `/datasources` | 连接和管理数据源 |
| 数据集管理 | `/datasets` | 创建和配置数据集 |
| 报表管理 | `/reports` | 报表和调度管理 |
| 系统设置 | `/settings` | 用户和系统配置 |
| 数据建模 | `/datasets/:id/model` | 可视化 ER 图建模 |
| SQL 查询 | `/sql` | SQL 查询工作台 |
| NLQ 查询 | `/nlq` | 自然语言查询 |

### 前端代码结构

```
frontend/
├── src/
│   ├── components/       # 可复用组件
│   │   ├── charts/       # ECharts 图表组件
│   │   ├── dashboard/    # 仪表板编辑器组件
│   │   │   ├── editor/   # 画布和拖拽
│   │   │   ├── palette/  # Widget 调色板
│   │   │   ├── widget/   # Widget 渲染器
│   │   │   └── filter/   # 筛选器组件
│   │   ├── modeling/     # 数据建模组件
│   │   │   ├── ERDiagramEditor.tsx  # ER 图编辑器
│   │   │   ├── TableNode.tsx        # 表节点
│   │   │   ├── RelationshipEdge.tsx # 关系边
│   │   │   └── FieldConfigPanel.tsx # 字段配置面板
│   │   ├── sql-editor/   # SQL 编辑器组件
│   │   │   ├── SQLEditor.tsx    # SQL 编辑器
│   │   │   └── SchemaBrowser.tsx # Schema 浏览器
│   │   └── layout/       # 布局组件
│   ├── hooks/            # React Query Hooks
│   ├── pages/            # 页面组件
│   ├── services/         # API 服务层
│   ├── stores/           # Zustand 状态管理
│   ├── types/            # TypeScript 类型定义
│   └── utils/            # 工具函数
├── public/               # 静态资源
└── index.html            # HTML 入口
```

### API 代理配置

开发环境下，Vite 会自动代理 `/api` 请求到后端服务。配置在 `vite.config.ts`：

```typescript
export default defineConfig({
  server: {
    proxy: {
      '/api': {
        target: 'http://localhost:8080',
        changeOrigin: true,
      },
    },
  },
});
```

### 主要功能说明

#### 仪表板编辑器

1. **拖拽添加组件**：从左侧调色板拖拽 Widget 到画布
2. **布局调整**：拖拽调整 Widget 位置，拖拽边角调整大小
3. **组件配置**：点击 Widget 打开右侧配置面板
4. **撤销/重做**：支持历史记录操作
5. **预览/保存**：实时预览和保存功能

#### 支持的 Widget 类型

| 类型 | 说明 |
|------|------|
| 柱状图 | 分类数据对比 |
| 折线图 | 趋势变化展示 |
| 饼图 | 占比分布 |
| 面积图 | 累计趋势 |
| 散点图 | 数据分布 |
| 雷达图 | 多维度对比 |
| 漏斗图 | 转化流程 |
| 仪表盘 | 进度指标 |
| 热力图 | 密度分布 |
| KPI 卡片 | 关键指标 |
| 数据表格 | 明细数据 |
| 筛选器 | 交互筛选 |
| 文本框 | 文本说明 |
| 图片 | 图片展示 |
| 树图 | 层级结构 |
| 旭日图 | 层级占比 |
| 桑基图 | 流向分布 |
| 箱线图 | 统计分布 |
| 瀑布图 | 增减分析 |
| 直方图 | 频率分布 |
| 地图 | 地理数据 |
| 散点地图 | 地理分布 |
| K线图 | 股票行情 |
| 词云图 | 文本分析 |
| 关系图 | 网络关系 |
| 日历热力图 | 时间模式 |
| 水球图 | 进度指示 |
| 双轴图 | 复合指标 |

---

## 目录结构

```
bi-platform/
├── backend/
│   ├── api-gateway/          # API 网关
│   ├── auth-service/         # 认证服务
│   ├── tenant-service/       # 租户服务
│   ├── datasource-service/   # 数据源服务
│   ├── modeling-service/     # 数据建模服务
│   ├── query-engine/         # 查询引擎
│   ├── visualization-service/# 可视化服务
│   ├── report-service/       # 报表服务
│   ├── analytics-service/    # 高级分析服务
│   ├── nlq-service/          # 自然语言查询服务
│   ├── streaming-service/    # 实时数据服务
│   ├── quality-service/      # 数据质量服务
│   ├── cache-service/        # 缓存服务
│   ├── collaboration-service/# 协作服务
│   ├── embedding-service/    # 嵌入式分析服务
│   ├── governance-service/   # 数据治理服务
│   └── shared/
│       ├── common/           # 公共配置和工具
│       ├── domain/           # 领域模型
│       ├── infrastructure/   # 基础设施（数据库、消息队列等）
│       └── testing/          # 测试工具
├── frontend/                 # 前端应用
├── docs/                     # 文档
├── docker/                   # Docker 配置
├── migrations/               # 数据库迁移
└── Cargo.toml               # Workspace 配置
```

## 开发工作流

### 添加新功能

1. 创建功能分支：`git checkout -b feature/your-feature`
2. 编写代码和测试
3. 运行 `cargo clippy` 检查代码质量
4. 运行 `cargo fmt` 格式化代码
5. 运行 `cargo test` 确保测试通过
6. 提交并创建 Pull Request

### 代码规范

- 使用 `cargo fmt` 格式化代码
- 使用 `cargo clippy` 进行静态分析
- 为公共 API 编写文档注释
- 遵循 Rust 官方命名规范

## 常见问题

### 编译错误：找不到依赖

确保在 workspace 根目录运行 `cargo build`。

### 数据库连接失败

1. 检查 PostgreSQL 是否运行
2. 检查 `DATABASE_URL` 环境变量
3. 确认数据库用户权限

### Redis 连接失败

1. 检查 Redis 是否运行：`redis-cli ping`
2. 检查 `REDIS_URL` 环境变量

### NATS 连接失败

1. 检查 NATS 是否运行
2. 检查 `NATS_URL` 环境变量

## 嵌入式 SDK

InsightFlow 提供嵌入式 SDK，允许将仪表板和图表嵌入到您的应用中。

### 安装

```bash
npm install @insightflow/sdk
```

### 快速使用

```tsx
import { InsightFlowDashboard } from '@insightflow/sdk/react';

function App() {
  return (
    <InsightFlowDashboard
      token="your-embed-token"
      dashboardId="dash-123"
      theme={{ primaryColor: '#0972d3' }}
    />
  );
}
```

### 构建 SDK

```bash
cd frontend
npm run build:sdk
```

SDK 构建产物输出到 `dist/sdk/`，支持 ESM、CJS 和 UMD 格式。

详细文档请参阅 [SDK 开发指南](./sdk-guide.md)。

---

## 支持的数据源

| 类型 | 状态 | 说明 |
|------|------|------|
| PostgreSQL | ✅ 完整 | 使用 sqlx 连接池 |
| MySQL | ✅ 完整 | 使用 sqlx 连接池 |
| ClickHouse | ✅ 完整 | 使用 HTTP API |
| SQL Server | ✅ 完整 | 使用 tiberius |
| Snowflake | ✅ 完整 | 使用 REST API |
| BigQuery | ✅ 完整 | 使用 REST API + OAuth2 |
| Oracle | ✅ 完整 | 使用 sqlplus |
| 文件 | ✅ 完整 | CSV/TSV/JSON/JSONL/Excel |
| REST API | ✅ 完整 | 支持多种认证和分页 |
| GraphQL | ✅ 完整 | 支持内省和查询 |

### REST API 连接器

支持的认证方式：
- Basic Auth
- Bearer Token
- API Key（Header/Query）
- OAuth2 Client Credentials

支持的分页方式：
- Offset 分页
- Cursor 分页
- Link Header 分页（RFC 5988）

### GraphQL 连接器

支持的功能：
- GraphQL 查询执行
- 变量传递
- Schema 内省
- 认证（Bearer/API Key/Basic）

---

## 协作功能

### 分享

支持将仪表板分享给其他用户：
- 查看权限
- 编辑权限
- 管理权限
- 分享链接（可设置有效期）

### 评论

支持在仪表板和 Widget 上添加评论：
- 线程式评论
- @提及用户
- Markdown 格式

### 通知

实时通知功能：
- WebSocket 推送
- 浏览器通知
- 邮件通知（可配置）

### 告警

数据告警功能：
- 阈值告警
- 变化率告警
- 自定义告警规则

---

## 权限管理

### 角色管理

- 创建自定义角色
- 分配权限到角色
- 角色继承

### 权限类型

| 资源类型 | 支持的操作 |
|----------|-----------|
| 仪表板 | 查看、编辑、删除、分享 |
| 数据源 | 查看、创建、编辑、删除 |
| 数据集 | 查看、创建、编辑、删除 |
| 报表 | 查看、创建、编辑、删除、调度 |
| 用户 | 查看、创建、编辑、删除 |
| 角色 | 查看、创建、编辑、删除 |

---

## 下一步

- 阅读 [模块介绍](./modules.md) 了解各服务功能
- 阅读 [使用手册](./user-guide.md) 了解 API 使用方法
- 阅读 [SDK 开发指南](./sdk-guide.md) 了解嵌入式分析
- 阅读 [问题排查指南](./troubleshooting.md) 解决常见问题
