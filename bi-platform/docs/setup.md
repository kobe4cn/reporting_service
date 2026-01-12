# InsightFlow BI 平台 - 项目初始化指南

## 环境要求

### 开发环境

- **Rust**: 1.82+ (支持 edition 2024)
- **Node.js**: 18+
- **PostgreSQL**: 15+
- **Redis**: 7+
- **NATS**: 2.10+
- **Docker & Docker Compose**: 最新版本

### 推荐 IDE

- VS Code + rust-analyzer
- IntelliJ IDEA + Rust 插件

## 快速开始

### 1. 克隆项目

```bash
git clone https://github.com/insightflow/bi-platform.git
cd bi-platform
```

### 2. 安装 Rust 工具链

```bash
# 安装 rustup（如果未安装）
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 确保使用最新稳定版
rustup default stable
rustup update
```

### 3. 启动基础设施服务

使用 Docker Compose 启动依赖服务：

```bash
docker-compose up -d postgres redis nats
```

### 4. 配置环境变量

复制示例配置并根据需要修改：

```bash
cp .env.example .env
```

主要配置项：

```bash
# 数据库
DATABASE_URL=postgres://insightflow:password@localhost:5432/insightflow

# Redis
REDIS_URL=redis://localhost:6379

# NATS
NATS_URL=nats://localhost:4222

# JWT 密钥
JWT_SECRET=your-secret-key-here

# 服务端口
API_GATEWAY_PORT=8000
AUTH_SERVICE_PORT=8001
TENANT_SERVICE_PORT=8002
```

### 5. 运行数据库迁移

```bash
# 使用 sea-orm-cli
cargo install sea-orm-cli
sea-orm-cli migrate up
```

### 6. 编译项目

```bash
# 编译所有模块
cargo build

# 或只编译指定服务
cargo build -p insightflow-api-gateway
```

### 7. 运行测试

```bash
# 运行所有测试
cargo test

# 运行特定服务测试
cargo test -p insightflow-auth-service
```

### 8. 启动后端服务

开发模式：

```bash
# 启动 API Gateway
cargo run -p insightflow-api-gateway

# 在另一个终端启动其他服务
cargo run -p insightflow-auth-service
cargo run -p insightflow-tenant-service
# ... 其他服务
```

生产模式：

```bash
cargo build --release
./target/release/api-gateway
```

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
        target: 'http://localhost:8000',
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

## 下一步

- 阅读 [模块介绍](./modules.md) 了解各服务功能
- 阅读 [使用手册](./user-guide.md) 了解 API 使用方法
- 阅读 [问题排查指南](./troubleshooting.md) 解决常见问题
