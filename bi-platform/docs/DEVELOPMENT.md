# InsightFlow BI 平台 - 开发环境完整指南

> 本文档提供详细的开发环境搭建、服务启动和调试说明

## 目录

1. [环境要求](#一环境要求)
2. [中间件安装](#二中间件安装docker-容器)
3. [项目初始化](#三项目初始化)
4. [数据库初始化](#四数据库初始化)
5. [后端服务启动](#五后端服务启动)
6. [前端服务启动](#六前端服务启动)
7. [完整开发流程](#七完整开发流程)
8. [常见问题排查](#八常见问题排查)
9. [生产部署](#九生产部署)

---

## 一、环境要求

### 1.1 必需软件

| 软件 | 最低版本 | 推荐版本 | 说明 |
|------|----------|----------|------|
| **Rust** | 1.82+ | stable 最新 | 后端开发语言 |
| **Node.js** | 18+ | 20 LTS | 前端运行时 |
| **npm** | 9+ | 10+ | 包管理器 |
| **Docker** | 24+ | 最新 | 容器运行时 |
| **Docker Compose** | 2.20+ | 最新 | 容器编排 |
| **Git** | 2.40+ | 最新 | 版本控制 |

### 1.2 可选软件

| 软件 | 用途 |
|------|------|
| **cargo-watch** | 后端热重载 |
| **sea-orm-cli** | 数据库迁移工具 |
| **sqlx-cli** | SQL 验证工具 |

### 1.3 验证环境

```bash
# 检查 Rust
rustc --version    # 应显示 1.82.0 或更高
cargo --version

# 检查 Node.js
node --version     # 应显示 v18.x 或更高
npm --version

# 检查 Docker
docker --version
docker compose version

# 一键检查（使用项目 Makefile）
make check-deps
```

### 1.4 安装 Rust 工具链

```bash
# macOS/Linux
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 更新到最新版本
rustup update stable
rustup default stable

# 安装开发工具
cargo install cargo-watch      # 热重载
cargo install sea-orm-cli      # 数据库迁移
```

### 1.5 安装 Node.js（推荐 nvm）

```bash
# 安装 nvm (macOS/Linux)
curl -o- https://raw.githubusercontent.com/nvm-sh/nvm/v0.39.7/install.sh | bash

# 安装 Node.js 20 LTS
nvm install 20
nvm use 20
nvm alias default 20
```

---

## 二、中间件安装（Docker 容器）

### 2.1 中间件清单

InsightFlow 依赖以下中间件服务：

| 服务 | 镜像 | 端口 | 用途 |
|------|------|------|------|
| **PostgreSQL** | postgres:16-alpine | 5432 | 主数据库（多租户） |
| **Redis** | redis:7-alpine | 6379 | 缓存/会话 |
| **NATS** | nats:2.10-alpine | 4222/8222 | 消息队列（JetStream） |
| **ClickHouse** | clickhouse:24-alpine | 8123/9000 | 分析数据库 |
| **MinIO** | minio/minio:latest | 9002/9001 | 对象存储（S3 兼容） |
| **Jaeger** | jaegertracing/all-in-one:1.53 | 16686/4317 | 分布式追踪 |
| **Prometheus** | prom/prometheus:v2.48.0 | 9090 | 指标收集 |
| **Grafana** | grafana/grafana:10.2.2 | 3001 | 监控仪表板 |

### 2.2 一键启动所有中间件

```bash
# 进入项目根目录
cd /path/to/bi-platform

# 启动所有 Docker 服务
docker compose up -d

# 查看服务状态
docker compose ps

# 查看日志
docker compose logs -f
```

### 2.3 分步启动（最小依赖）

如果只需要核心功能，可以只启动必需服务：

```bash
# 最小启动（PostgreSQL + Redis + NATS）
docker compose up -d postgres redis nats

# 完整分析功能需要 ClickHouse
docker compose up -d postgres redis nats clickhouse

# 需要文件上传功能
docker compose up -d postgres redis nats minio
```

### 2.4 单独安装各中间件

如果不使用 Docker Compose，可以单独安装：

#### PostgreSQL 16

```bash
# Docker 安装
docker run -d \
  --name insightflow-postgres \
  -e POSTGRES_USER=insightflow \
  -e POSTGRES_PASSWORD=insightflow_dev \
  -e POSTGRES_DB=insightflow \
  -p 5432:5432 \
  -v postgres_data:/var/lib/postgresql/data \
  postgres:16-alpine

# macOS (Homebrew)
brew install postgresql@16
brew services start postgresql@16

# Ubuntu/Debian
sudo apt install postgresql-16
sudo systemctl start postgresql
```

#### Redis 7

```bash
# Docker 安装
docker run -d \
  --name insightflow-redis \
  -p 6379:6379 \
  -v redis_data:/data \
  redis:7-alpine redis-server --appendonly yes

# macOS (Homebrew)
brew install redis
brew services start redis

# Ubuntu/Debian
sudo apt install redis-server
sudo systemctl start redis
```

#### NATS (JetStream)

```bash
# Docker 安装
docker run -d \
  --name insightflow-nats \
  -p 4222:4222 \
  -p 8222:8222 \
  -v nats_data:/data \
  nats:2.10-alpine \
  --jetstream \
  --store_dir=/data \
  --http_port=8222

# macOS (Homebrew)
brew install nats-server
nats-server --jetstream
```

#### ClickHouse

```bash
# Docker 安装
docker run -d \
  --name insightflow-clickhouse \
  -e CLICKHOUSE_DB=insightflow \
  -e CLICKHOUSE_USER=insightflow \
  -e CLICKHOUSE_PASSWORD=insightflow_dev \
  -p 8123:8123 \
  -p 9000:9000 \
  -v clickhouse_data:/var/lib/clickhouse \
  --ulimit nofile=262144:262144 \
  clickhouse/clickhouse-server:24-alpine
```

#### MinIO (S3 兼容存储)

```bash
# Docker 安装
docker run -d \
  --name insightflow-minio \
  -e MINIO_ROOT_USER=insightflow \
  -e MINIO_ROOT_PASSWORD=insightflow_dev \
  -p 9002:9000 \
  -p 9001:9001 \
  -v minio_data:/data \
  minio/minio:latest server /data --console-address ":9001"
```

### 2.5 验证中间件状态

```bash
# PostgreSQL
docker exec insightflow-postgres pg_isready -U insightflow
# 或 psql 连接测试
PGPASSWORD=insightflow_dev psql -h localhost -U insightflow -d insightflow -c "SELECT 1"

# Redis
docker exec insightflow-redis redis-cli ping
# 应返回: PONG

# NATS
curl http://localhost:8222/healthz
# 应返回: ok

# ClickHouse
curl 'http://localhost:8123/?query=SELECT%201'
# 应返回: 1

# MinIO
curl http://localhost:9002/minio/health/live
# 应返回: HTTP 200
```

### 2.6 中间件 Web 控制台

启动后可访问以下管理界面：

| 服务 | URL | 默认账号 |
|------|-----|----------|
| **NATS Monitoring** | http://localhost:8222 | 无需认证 |
| **MinIO Console** | http://localhost:9001 | insightflow / insightflow_dev |
| **Jaeger UI** | http://localhost:16686 | 无需认证 |
| **Prometheus** | http://localhost:9090 | 无需认证 |
| **Grafana** | http://localhost:3001 | admin / admin |

---

## 三、项目初始化

### 3.1 克隆项目

```bash
git clone https://github.com/insightflow/bi-platform.git
cd bi-platform
```

### 3.2 配置环境变量

```bash
# 复制示例配置
cp .env.example .env

# 编辑配置（可选，默认值适用于开发环境）
vim .env
```

### 3.3 .env 配置说明

```bash
# ====== 应用配置 ======
APP_ENV=development          # 环境: development | staging | production
APP_NAME=InsightFlow
APP_VERSION=0.1.0
SERVER_HOST=0.0.0.0          # 监听地址
SERVER_PORT=8080             # API Gateway 端口

# ====== 数据库配置 ======
DATABASE_URL=postgresql://insightflow:insightflow_dev@localhost:5432/insightflow
DATABASE_MAX_CONNECTIONS=20  # 连接池最大连接数
DATABASE_MIN_CONNECTIONS=5   # 连接池最小连接数

# ====== Redis 配置 ======
REDIS_URL=redis://localhost:6379

# ====== NATS 配置 ======
NATS_URL=nats://localhost:4222

# ====== ClickHouse 配置 ======
CLICKHOUSE_URL=http://localhost:8123
CLICKHOUSE_DATABASE=insightflow
CLICKHOUSE_USER=insightflow
CLICKHOUSE_PASSWORD=insightflow_dev

# ====== MinIO/S3 配置 ======
S3_ENDPOINT=http://localhost:9002
S3_ACCESS_KEY=insightflow
S3_SECRET_KEY=insightflow_dev
S3_BUCKET=insightflow
S3_REGION=us-east-1

# ====== JWT 配置 ======
JWT_SECRET=your-super-secret-jwt-key-change-in-production  # 生产环境必须修改！
JWT_EXPIRY_HOURS=24          # Access Token 有效期
JWT_REFRESH_EXPIRY_DAYS=7    # Refresh Token 有效期

# ====== LLM 配置 (NLQ 功能) ======
OPENAI_API_KEY=sk-xxx        # OpenAI API Key (可选)
ANTHROPIC_API_KEY=sk-xxx     # Anthropic API Key (可选)
LLM_PROVIDER=openai          # 默认 LLM 提供商: openai | anthropic

# ====== 可观测性配置 ======
OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4317
OTEL_SERVICE_NAME=insightflow
LOG_LEVEL=info               # 日志级别: trace | debug | info | warn | error

# ====== 前端配置 ======
VITE_API_BASE_URL=http://localhost:8080/api/v1
```

### 3.4 安装依赖

```bash
# 后端依赖
cd backend
cargo fetch

# 前端依赖
cd ../frontend
npm install

# 或使用 Makefile
cd ..
make setup
```

---

## 四、数据库初始化

### 4.1 自动初始化（Docker Compose）

如果使用 `docker compose up -d`，PostgreSQL 会自动执行初始化脚本：

```bash
# 初始化脚本位置
scripts/init-db.sql
```

该脚本会：
1. 创建必要的扩展（uuid-ossp, pg_trgm 等）
2. 创建初始 schema

### 4.2 手动初始化数据库

如果 PostgreSQL 未自动初始化：

```bash
# 连接 PostgreSQL
PGPASSWORD=insightflow_dev psql -h localhost -U insightflow -d insightflow

# 执行初始化脚本
\i scripts/init-db.sql
```

### 4.3 运行数据库迁移

```bash
cd backend

# 方式1: 使用 sea-orm-cli
sea-orm-cli migrate up

# 方式2: 使用项目内置迁移工具
cargo run --bin migration -- up

# 方式3: 使用 Makefile
cd ..
make db-migrate
```

### 4.4 迁移文件说明

迁移文件位于 `backend/migrations/`：

| 迁移文件 | 内容 |
|----------|------|
| 001_create_tenants.sql | 租户表和多租户隔离 |
| 002_create_users.sql | 用户、角色、权限表 |
| 003_create_tenant_schema_template.sql | 租户 Schema 模板 |
| 004_create_query_history.sql | 查询历史记录 |
| 005_create_datasources.sql | 数据源配置 |
| 006_create_modeling_tables.sql | 数据模型表 |
| 007_create_reporting_tables.sql | 报表相关表 |
| 008_create_visualization_tables.sql | 可视化配置 |
| 009_create_embedding_tables.sql | 嵌入式分析 |
| 010_create_quality_tables.sql | 数据质量规则 |
| 011_create_performance_tables.sql | 性能指标 |
| 012_create_collaboration_tables.sql | 协作和通知 |

### 4.5 创建测试数据（可选）

```bash
# 插入测试租户和用户
cd backend
cargo run --bin seed-data

# 或手动执行
PGPASSWORD=insightflow_dev psql -h localhost -U insightflow -d insightflow << 'EOF'
-- 创建默认租户
INSERT INTO public.tenants (id, name, slug, status, created_at)
VALUES (
  '00000000-0000-0000-0000-000000000001',
  'Default Tenant',
  'default',
  'active',
  NOW()
) ON CONFLICT DO NOTHING;

-- 创建管理员用户 (密码: admin123)
INSERT INTO public.users (id, tenant_id, email, password_hash, display_name, role, status, created_at)
VALUES (
  '00000000-0000-0000-0000-000000000001',
  '00000000-0000-0000-0000-000000000001',
  'admin@example.com',
  '$argon2id$v=19$m=19456,t=2,p=1$xxx',  -- admin123
  'Admin User',
  'admin',
  'active',
  NOW()
) ON CONFLICT DO NOTHING;
EOF
```

### 4.6 重置数据库

```bash
# 完全重置（删除所有数据）
make db-reset

# 或手动
cd backend
cargo run --bin migration -- fresh
```

---

## 五、后端服务启动

### 5.1 微服务架构说明

InsightFlow 后端由 17 个微服务 + 1 个 API Gateway 组成：

| 服务 | 端口 | 说明 | 是否必需 |
|------|------|------|----------|
| **api-gateway** | 8080 | 统一入口，路由和认证 | ✅ 必需 |
| **auth-service** | 8001 | 用户认证授权 | ✅ 必需 |
| **tenant-service** | 8002 | 多租户管理 | ✅ 必需 |
| **datasource-service** | 8003 | 数据源连接 | ✅ 必需 |
| **modeling-service** | 8004 | 数据建模 | ✅ 必需 |
| **query-engine** | 8005 | 查询执行 | ✅ 必需 |
| **visualization-service** | 8006 | 仪表板和图表 | ✅ 必需 |
| **report-service** | 8007 | 报表生成 | 可选 |
| **analytics-service** | 8008 | 高级分析 | 可选 |
| **nlq-service** | 8009 | 自然语言查询 | 可选 |
| **streaming-service** | 8010 | 实时数据流 | 可选 |
| **quality-service** | 8011 | 数据质量 | 可选 |
| **cache-service** | 8012 | 缓存管理 | 可选 |
| **collaboration-service** | 8013 | 协作功能 | 可选 |
| **embedding-service** | 8014 | 嵌入式分析 | 可选 |
| **governance-service** | 8015 | 数据治理 | 可选 |
| **performance-service** | 8016 | 性能监控 | 可选 |

### 5.2 开发模式启动（推荐）

使用 API Gateway 单进程启动（内部集成所有服务路由）：

```bash
cd backend

# 方式1: 直接运行
cargo run --bin api-gateway

# 方式2: 热重载模式（推荐开发时使用）
cargo watch -x 'run --bin api-gateway'

# 方式3: 使用 Makefile
cd ..
make dev-backend
```

### 5.3 分布式模式启动

如需独立启动各服务（模拟生产环境）：

```bash
# 终端1: API Gateway
cargo run --bin api-gateway

# 终端2: Auth Service
cargo run --bin auth-service

# 终端3: Datasource Service
cargo run --bin datasource-service

# ... 其他服务类似
```

或使用脚本批量启动：

```bash
#!/bin/bash
# scripts/start-all-services.sh

services=(
  "api-gateway"
  "auth-service"
  "tenant-service"
  "datasource-service"
  "modeling-service"
  "query-engine"
  "visualization-service"
)

for service in "${services[@]}"; do
  echo "Starting $service..."
  cargo run --bin $service &
done

wait
```

### 5.4 验证后端服务

```bash
# 健康检查
curl http://localhost:8080/health
# 应返回: {"status":"healthy"}

# API 版本
curl http://localhost:8080/api/v1/version
# 应返回: {"version":"0.1.0","name":"InsightFlow"}

# 认证测试（获取 Token）
curl -X POST http://localhost:8080/api/v1/auth/login \
  -H "Content-Type: application/json" \
  -d '{"email":"admin@example.com","password":"admin123"}'
```

### 5.5 后端编译优化

```bash
# 开发编译（快速，无优化）
cargo build

# Release 编译（生产，完全优化）
cargo build --release

# 增量编译提速
export CARGO_INCREMENTAL=1

# 使用 mold 链接器（Linux，更快链接）
# 安装: sudo apt install mold
RUSTFLAGS="-C link-arg=-fuse-ld=mold" cargo build
```

---

## 六、前端服务启动

### 6.1 开发模式启动

```bash
cd frontend

# 启动开发服务器
npm run dev

# 或使用 Makefile
cd ..
make dev-frontend
```

前端将在 http://localhost:3000 启动（Vite 默认端口）。

### 6.2 配置 API 代理

开发模式下，前端通过 Vite 代理访问后端 API。配置在 `vite.config.ts`：

```typescript
export default defineConfig({
  server: {
    port: 3000,
    proxy: {
      '/api': {
        target: 'http://localhost:8080',
        changeOrigin: true,
      },
    },
  },
});
```

### 6.3 环境变量配置

前端环境变量在 `.env` 或 `.env.local`：

```bash
# .env.local (开发环境，不提交到 Git)
VITE_API_BASE_URL=http://localhost:8080/api/v1
VITE_ENABLE_MOCK=false
VITE_DEBUG=true
```

### 6.4 构建生产版本

```bash
cd frontend

# 构建
npm run build

# 预览构建结果
npm run preview
```

构建产物输出到 `frontend/dist/`。

### 6.5 其他前端命令

```bash
# 类型检查
npm run type-check

# 代码检查
npm run lint

# 格式化
npm run format

# 单元测试
npm run test

# E2E 测试
npm run test:e2e
```

---

## 七、完整开发流程

### 7.1 一键启动（推荐）

```bash
# 1. 启动所有中间件
make docker-up

# 2. 等待服务就绪（约 10 秒）
sleep 10

# 3. 运行数据库迁移
make db-migrate

# 4. 同时启动后端和前端
make dev
```

或分步执行：

```bash
# 终端1: 启动后端
make dev-backend

# 终端2: 启动前端
make dev-frontend
```

### 7.2 访问应用

| 服务 | URL | 说明 |
|------|-----|------|
| **前端应用** | http://localhost:3000 | 主应用入口 |
| **后端 API** | http://localhost:8080/api/v1 | REST API |
| **API 文档** | http://localhost:8080/swagger-ui | Swagger UI（如有） |
| **Jaeger** | http://localhost:16686 | 分布式追踪 |
| **Grafana** | http://localhost:3001 | 监控仪表板 |

### 7.3 开发工作流

```
1. 编写代码
     ↓
2. 保存文件 → cargo-watch 自动重编译（后端）
     ↓         → Vite HMR 热更新（前端）
3. 浏览器自动刷新
     ↓
4. 测试功能
     ↓
5. 运行测试: make test
     ↓
6. 代码检查: make lint
     ↓
7. 提交代码: git commit
```

### 7.4 调试技巧

**后端调试**：

```bash
# 启用详细日志
RUST_LOG=debug cargo run --bin api-gateway

# 启用 SQL 日志
RUST_LOG=sqlx=debug cargo run --bin api-gateway

# 启用追踪
RUST_BACKTRACE=1 cargo run --bin api-gateway
```

**前端调试**：

```bash
# 启用 React DevTools
npm install -g react-devtools
react-devtools

# 启用 Source Maps（默认开启）
npm run dev
```

---

## 八、常见问题排查

### 8.1 数据库连接失败

**症状**：`error connecting to database`

**检查步骤**：
```bash
# 1. 检查 PostgreSQL 是否运行
docker ps | grep postgres

# 2. 测试连接
PGPASSWORD=insightflow_dev psql -h localhost -U insightflow -d insightflow

# 3. 检查 DATABASE_URL 环境变量
echo $DATABASE_URL

# 4. 检查防火墙/端口
nc -zv localhost 5432
```

### 8.2 Redis 连接失败

**症状**：`Redis connection refused`

```bash
# 检查 Redis 是否运行
docker exec insightflow-redis redis-cli ping

# 检查端口
nc -zv localhost 6379
```

### 8.3 编译错误：找不到依赖

**症状**：`error[E0432]: unresolved import`

```bash
# 在 workspace 根目录运行
cd /path/to/bi-platform
cargo clean
cargo build
```

### 8.4 前端无法连接后端

**症状**：`Network Error` 或 CORS 错误

```bash
# 1. 确认后端运行中
curl http://localhost:8080/health

# 2. 检查 Vite 代理配置
cat frontend/vite.config.ts

# 3. 确认 .env 配置正确
cat frontend/.env
```

### 8.5 Docker 容器启动失败

```bash
# 查看详细日志
docker compose logs postgres
docker compose logs redis

# 重建容器
docker compose down
docker compose up -d --force-recreate

# 清理卷数据（谨慎！会删除数据）
docker compose down -v
docker compose up -d
```

### 8.6 端口冲突

```bash
# 查找占用端口的进程
lsof -i :5432
lsof -i :8080
lsof -i :3000

# 终止进程
kill -9 <PID>
```

---

## 九、生产部署

### 9.1 构建生产镜像

```bash
# 后端镜像
docker build -f docker/Dockerfile.backend \
  --build-arg BUILD_SERVICE=api-gateway \
  -t insightflow/api-gateway:latest .

# 前端镜像
docker build -f docker/Dockerfile.frontend \
  -t insightflow/frontend:latest .
```

### 9.2 生产环境配置

```bash
# 必须修改的配置项
JWT_SECRET=<随机生成的强密钥>
DATABASE_URL=<生产数据库连接>
REDIS_URL=<生产 Redis 连接>
APP_ENV=production
```

### 9.3 Docker Compose 生产配置

创建 `docker-compose.prod.yml`：

```yaml
version: '3.8'
services:
  api-gateway:
    image: insightflow/api-gateway:latest
    environment:
      - APP_ENV=production
      - DATABASE_URL=${DATABASE_URL}
    ports:
      - "8080:8080"
    deploy:
      replicas: 3
      resources:
        limits:
          cpus: '2'
          memory: 4G
```

### 9.4 Kubernetes 部署

Helm Charts 位于 `deploy/helm/`（待完善）：

```bash
# 安装
helm install insightflow ./deploy/helm/insightflow \
  --namespace insightflow \
  --create-namespace \
  -f values.prod.yaml
```

---

## 附录 A：端口清单

| 端口 | 服务 | 协议 |
|------|------|------|
| 3000 | 前端开发服务器 | HTTP |
| 5432 | PostgreSQL | TCP |
| 6379 | Redis | TCP |
| 4222 | NATS Client | TCP |
| 8222 | NATS HTTP Monitor | HTTP |
| 8080 | API Gateway | HTTP |
| 8001-8016 | 微服务（分布式模式） | HTTP |
| 8123 | ClickHouse HTTP | HTTP |
| 9000 | ClickHouse Native | TCP |
| 9001 | MinIO Console | HTTP |
| 9002 | MinIO API | HTTP |
| 9090 | Prometheus | HTTP |
| 3001 | Grafana | HTTP |
| 16686 | Jaeger UI | HTTP |
| 4317 | OTLP gRPC | gRPC |
| 4318 | OTLP HTTP | HTTP |

---

## 附录 B：快速命令参考

```bash
# ===== 开发 =====
make dev              # 启动完整开发环境
make dev-backend      # 仅启动后端
make dev-frontend     # 仅启动前端

# ===== Docker =====
make docker-up        # 启动中间件
make docker-down      # 停止中间件
make docker-logs      # 查看日志
make docker-clean     # 清理数据

# ===== 数据库 =====
make db-migrate       # 运行迁移
make db-rollback      # 回滚迁移
make db-reset         # 重置数据库

# ===== 构建 =====
make build            # 构建全部
make build-backend    # 构建后端
make build-frontend   # 构建前端

# ===== 测试 =====
make test             # 运行全部测试
make test-backend     # 后端测试
make test-frontend    # 前端测试

# ===== 代码质量 =====
make lint             # 代码检查
make fmt              # 格式化代码

# ===== 其他 =====
make clean            # 清理构建产物
make setup            # 首次设置
make check-deps       # 检查依赖
```
