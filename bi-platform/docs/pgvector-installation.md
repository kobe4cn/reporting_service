# pgvector 扩展安装指南

本文档说明如何在 Docker/Podman 环境中安装和使用 pgvector 扩展。

## 方法一：使用包含 pgvector 的 Docker 镜像（推荐）

### 1. 更新 docker-compose.yml

使用 `pgvector/pgvector` 官方镜像替代标准 PostgreSQL 镜像：

```yaml
postgres:
  image: pgvector/pgvector:pg16-alpine  # 或 pg15, pg14 等
  # ... 其他配置
```

### 2. 重启容器

```bash
docker-compose down
docker-compose up -d postgres
```

### 3. 验证安装

```bash
# 进入容器
docker exec -it insightflow-postgres psql -U insightflow -d insightflow

# 在 psql 中执行
CREATE EXTENSION IF NOT EXISTS vector;
\dx vector
```

---

## 方法二：在现有 PostgreSQL 容器中手工安装

如果已经使用了标准 PostgreSQL 镜像，可以通过以下方式安装 pgvector：

### 步骤 1：进入容器

**Docker:**
```bash
docker exec -it insightflow-postgres sh
```

**Podman:**
```bash
podman exec -it <container_id> sh
# 或使用容器名
podman exec -it insightflow-postgres sh
```

### 步骤 2：安装编译依赖

**Alpine 镜像 (PostgreSQL 16/17):**
```bash
# 更新包索引
apk update

# 安装编译工具和依赖
apk add --no-cache \
    git \
    build-base \
    postgresql17-dev \
    clang \
    llvm \
    make
```

**Debian/Ubuntu 镜像:**
```bash
apt-get update
apt-get install -y \
    git \
    build-essential \
    postgresql-server-dev-17 \
    make \
    gcc
```

### 步骤 3：下载并编译 pgvector

```bash
# 克隆 pgvector 仓库（使用最新稳定版本）
cd /tmp
git clone --branch v0.7.1 https://github.com/pgvector/pgvector.git
cd pgvector

# 编译安装
make
make install

# 清理
cd /
rm -rf /tmp/pgvector
```

### 步骤 4：创建扩展

```bash
# 退出容器，回到宿主机
exit

# 连接到数据库
# Docker:
docker exec -it insightflow-postgres psql -U postgres -d insightflow

# Podman:
podman exec -it <container_id> psql -U postgres -d insightflow

# 创建扩展
CREATE EXTENSION IF NOT EXISTS vector;

# 验证
\dx vector
```

### Podman 特定说明

如果使用 Podman，确保容器有足够的权限：

```bash
# 检查容器是否以 root 运行（编译需要）
podman exec -it <container_id> whoami

# 如果需要，可以以 root 用户进入
podman exec -it --user root <container_id> sh
```

---

## 方法三：使用 Dockerfile 自定义镜像

创建一个自定义 Dockerfile 来构建包含 pgvector 的镜像：

### Dockerfile.pgvector

```dockerfile
FROM postgres:16-alpine

# 安装编译依赖
RUN apk add --no-cache \
    git \
    build-base \
    postgresql-dev \
    clang \
    llvm

# 下载并编译 pgvector
RUN cd /tmp && \
    git clone --branch v0.5.1 https://github.com/pgvector/pgvector.git && \
    cd pgvector && \
    make && \
    make install && \
    cd / && \
    rm -rf /tmp/pgvector && \
    apk del git build-base clang llvm

# 清理缓存
RUN rm -rf /var/cache/apk/*
```

### 构建和使用

```bash
# 构建镜像
docker build -f Dockerfile.pgvector -t insightflow-postgres:16-pgvector .

# 在 docker-compose.yml 中使用
# image: insightflow-postgres:16-pgvector
```

---

## 方法四：使用多阶段构建（优化镜像大小）

```dockerfile
# 构建阶段
FROM postgres:16-alpine AS builder

RUN apk add --no-cache \
    git \
    build-base \
    postgresql-dev \
    clang \
    llvm

RUN cd /tmp && \
    git clone --branch v0.5.1 https://github.com/pgvector/pgvector.git && \
    cd pgvector && \
    make && \
    make install

# 运行阶段
FROM postgres:16-alpine

# 从构建阶段复制已编译的扩展
COPY --from=builder /usr/local/share/postgresql/extension/vector* /usr/local/share/postgresql/extension/
COPY --from=builder /usr/local/lib/postgresql/vector.so /usr/local/lib/postgresql/

# 确保目录存在
RUN mkdir -p /usr/local/share/postgresql/extension && \
    mkdir -p /usr/local/lib/postgresql
```

---

## 验证安装

无论使用哪种方法，都可以通过以下方式验证：

```sql
-- 连接到数据库
docker exec -it insightflow-postgres psql -U insightflow -d insightflow

-- 创建扩展
CREATE EXTENSION IF NOT EXISTS vector;

-- 查看已安装的扩展
\dx

-- 测试向量类型
CREATE TABLE test_vectors (id serial PRIMARY KEY, embedding vector(1536));
INSERT INTO test_vectors (embedding) VALUES ('[1,2,3]'::vector);
SELECT * FROM test_vectors;
DROP TABLE test_vectors;
```

---

## 常见问题

### Q: 迁移时提示 "extension vector is not available"

**A:** 确保：
1. 使用了包含 pgvector 的镜像（如 `pgvector/pgvector:pg16-alpine`）
2. 或者已手工安装 pgvector 扩展
3. 扩展已正确创建：`CREATE EXTENSION IF NOT EXISTS vector;`

### Q: 编译时出错 "fatal error: 'postgres.h' file not found"

**A:** 需要安装 `postgresql-dev` 包：
```bash
apk add postgresql-dev  # Alpine
apt-get install postgresql-server-dev-16  # Debian/Ubuntu
```

### Q: 如何查看 pgvector 版本？

**A:** 
```sql
SELECT extversion FROM pg_extension WHERE extname = 'vector';
```

### Q: 支持哪些 PostgreSQL 版本？

**A:** pgvector 支持 PostgreSQL 11+。推荐使用 PostgreSQL 14+ 以获得最佳性能。

---

## 参考资源

- [pgvector GitHub](https://github.com/pgvector/pgvector)
- [pgvector Docker Hub](https://hub.docker.com/r/pgvector/pgvector)
- [pgvector 文档](https://github.com/pgvector/pgvector#installation)
