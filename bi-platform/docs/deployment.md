# InsightFlow BI 平台 - 部署指南

本指南介绍如何在生产环境中部署 InsightFlow BI 平台。

## 目录

1. [系统要求](#系统要求)
2. [部署架构](#部署架构)
3. [Docker 部署](#docker-部署)
4. [Kubernetes 部署](#kubernetes-部署)
5. [环境配置](#环境配置)
6. [数据库配置](#数据库配置)
7. [反向代理配置](#反向代理配置)
8. [SSL/TLS 配置](#ssltls-配置)
9. [监控部署](#监控部署)
10. [扩展和高可用](#扩展和高可用)

---

## 系统要求

### 最低配置

| 组件 | CPU | 内存 | 存储 |
|------|-----|------|------|
| API Gateway | 2 核 | 4 GB | 20 GB |
| 各微服务 | 1 核 | 2 GB | 10 GB |
| PostgreSQL | 2 核 | 4 GB | 100 GB SSD |
| Redis | 1 核 | 2 GB | 10 GB |
| NATS | 1 核 | 1 GB | 5 GB |

### 推荐配置（生产环境）

| 组件 | CPU | 内存 | 存储 |
|------|-----|------|------|
| API Gateway | 4 核 | 8 GB | 50 GB SSD |
| 各微服务 | 2 核 | 4 GB | 20 GB SSD |
| PostgreSQL | 8 核 | 32 GB | 500 GB SSD |
| Redis | 4 核 | 16 GB | 50 GB SSD |
| NATS | 2 核 | 4 GB | 20 GB SSD |

### 软件依赖

- Docker 24.0+
- Docker Compose 2.20+ (可选)
- Kubernetes 1.28+ (可选)
- Helm 3.12+ (可选)

---

## 部署架构

### 单机部署

适合开发、测试和小型部署：

```
┌─────────────────────────────────────────────────────┐
│                    Docker Host                       │
│  ┌─────────────────────────────────────────────────┐│
│  │                 Nginx (反向代理)                  ││
│  │                    :80/:443                      ││
│  └───────────────────────┬─────────────────────────┘│
│                          │                           │
│  ┌───────────────────────┼─────────────────────────┐│
│  │              API Gateway :8080                   ││
│  └───────────────────────┬─────────────────────────┘│
│                          │                           │
│  ┌─────────┬─────────┬───┴───┬─────────┬─────────┐  │
│  │Dashboard│DataSource│Query │  NLQ    │ Report  │  │
│  │ :8001   │  :8002   │:8003 │ :8004   │ :8005   │  │
│  └────┬────┴────┬────┴───┬──┴────┬────┴────┬────┘  │
│       │         │        │       │         │        │
│  ┌────┴─────────┴────────┴───────┴─────────┴────┐  │
│  │            PostgreSQL :5432                   │  │
│  │            Redis :6379                        │  │
│  │            NATS :4222                         │  │
│  └──────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────┘
```

### 分布式部署

适合大型生产环境：

```
┌─────────────────────────────────────────────────────────────────┐
│                        Load Balancer                             │
│                      (AWS ALB / Nginx)                           │
└─────────────────────────────┬───────────────────────────────────┘
                              │
        ┌─────────────────────┼─────────────────────┐
        │                     │                     │
┌───────┴───────┐     ┌───────┴───────┐     ┌──────┴────────┐
│  API Gateway  │     │  API Gateway  │     │  API Gateway  │
│   Node 1      │     │   Node 2      │     │   Node 3      │
└───────┬───────┘     └───────┬───────┘     └──────┬────────┘
        │                     │                     │
        └─────────────────────┼─────────────────────┘
                              │
        ┌─────────────────────┼─────────────────────┐
        │                     │                     │
┌───────┴───────┐     ┌───────┴───────┐     ┌──────┴────────┐
│  Microservice │     │  Microservice │     │  Microservice │
│   Pool 1      │     │   Pool 2      │     │   Pool 3      │
└───────┬───────┘     └───────┬───────┘     └──────┬────────┘
        │                     │                     │
        └─────────────────────┼─────────────────────┘
                              │
┌─────────────────────────────┼─────────────────────────────────┐
│                         数据层                                  │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐         │
│  │  PostgreSQL  │  │    Redis     │  │    NATS      │         │
│  │   Primary    │  │   Cluster    │  │   Cluster    │         │
│  │   + Replica  │  │              │  │              │         │
│  └──────────────┘  └──────────────┘  └──────────────┘         │
└───────────────────────────────────────────────────────────────┘
```

---

## Docker 部署

### 创建 Docker 网络

```bash
docker network create insightflow-net
```

### docker-compose.yml

```yaml
version: '3.8'

services:
  # 基础设施
  postgres:
    image: postgres:16-alpine
    container_name: insightflow-postgres
    environment:
      POSTGRES_USER: insightflow
      POSTGRES_PASSWORD: ${POSTGRES_PASSWORD:-changeme}
      POSTGRES_DB: insightflow
    volumes:
      - postgres_data:/var/lib/postgresql/data
      - ./init.sql:/docker-entrypoint-initdb.d/init.sql
    ports:
      - "5432:5432"
    networks:
      - insightflow-net
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U insightflow"]
      interval: 10s
      timeout: 5s
      retries: 5

  redis:
    image: redis:7-alpine
    container_name: insightflow-redis
    command: redis-server --appendonly yes --requirepass ${REDIS_PASSWORD:-changeme}
    volumes:
      - redis_data:/data
    ports:
      - "6379:6379"
    networks:
      - insightflow-net
    healthcheck:
      test: ["CMD", "redis-cli", "ping"]
      interval: 10s
      timeout: 5s
      retries: 5

  nats:
    image: nats:2.10-alpine
    container_name: insightflow-nats
    command:
      - "--jetstream"
      - "--store_dir=/data"
    volumes:
      - nats_data:/data
    ports:
      - "4222:4222"
      - "8222:8222"
    networks:
      - insightflow-net
    healthcheck:
      test: ["CMD", "wget", "-q", "--spider", "http://localhost:8222/healthz"]
      interval: 10s
      timeout: 5s
      retries: 5

  # API Gateway
  api-gateway:
    image: insightflow/api-gateway:${VERSION:-latest}
    container_name: insightflow-api-gateway
    environment:
      - RUST_LOG=info
      - DATABASE_URL=postgres://insightflow:${POSTGRES_PASSWORD:-changeme}@postgres:5432/insightflow
      - REDIS_URL=redis://:${REDIS_PASSWORD:-changeme}@redis:6379
      - NATS_URL=nats://nats:4222
      - JWT_SECRET=${JWT_SECRET}
    ports:
      - "8080:8080"
    depends_on:
      postgres:
        condition: service_healthy
      redis:
        condition: service_healthy
      nats:
        condition: service_healthy
    networks:
      - insightflow-net
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:8080/health/live"]
      interval: 30s
      timeout: 10s
      retries: 3

  # Dashboard Service
  dashboard-service:
    image: insightflow/dashboard-service:${VERSION:-latest}
    container_name: insightflow-dashboard
    environment:
      - RUST_LOG=info
      - DATABASE_URL=postgres://insightflow:${POSTGRES_PASSWORD:-changeme}@postgres:5432/insightflow
      - REDIS_URL=redis://:${REDIS_PASSWORD:-changeme}@redis:6379
      - NATS_URL=nats://nats:4222
    depends_on:
      postgres:
        condition: service_healthy
    networks:
      - insightflow-net

  # DataSource Service
  datasource-service:
    image: insightflow/datasource-service:${VERSION:-latest}
    container_name: insightflow-datasource
    environment:
      - RUST_LOG=info
      - DATABASE_URL=postgres://insightflow:${POSTGRES_PASSWORD:-changeme}@postgres:5432/insightflow
      - REDIS_URL=redis://:${REDIS_PASSWORD:-changeme}@redis:6379
    depends_on:
      postgres:
        condition: service_healthy
    networks:
      - insightflow-net

  # Query Service
  query-service:
    image: insightflow/query-service:${VERSION:-latest}
    container_name: insightflow-query
    environment:
      - RUST_LOG=info
      - DATABASE_URL=postgres://insightflow:${POSTGRES_PASSWORD:-changeme}@postgres:5432/insightflow
      - REDIS_URL=redis://:${REDIS_PASSWORD:-changeme}@redis:6379
    depends_on:
      postgres:
        condition: service_healthy
    networks:
      - insightflow-net

  # NLQ Service
  nlq-service:
    image: insightflow/nlq-service:${VERSION:-latest}
    container_name: insightflow-nlq
    environment:
      - RUST_LOG=info
      - DATABASE_URL=postgres://insightflow:${POSTGRES_PASSWORD:-changeme}@postgres:5432/insightflow
      - OPENAI_API_KEY=${OPENAI_API_KEY}
      - ANTHROPIC_API_KEY=${ANTHROPIC_API_KEY}
    depends_on:
      postgres:
        condition: service_healthy
    networks:
      - insightflow-net

  # Report Service
  report-service:
    image: insightflow/report-service:${VERSION:-latest}
    container_name: insightflow-report
    environment:
      - RUST_LOG=info
      - DATABASE_URL=postgres://insightflow:${POSTGRES_PASSWORD:-changeme}@postgres:5432/insightflow
      - REDIS_URL=redis://:${REDIS_PASSWORD:-changeme}@redis:6379
      - NATS_URL=nats://nats:4222
    volumes:
      - report_output:/app/output
    depends_on:
      postgres:
        condition: service_healthy
    networks:
      - insightflow-net

  # Frontend
  frontend:
    image: insightflow/frontend:${VERSION:-latest}
    container_name: insightflow-frontend
    ports:
      - "3000:80"
    depends_on:
      - api-gateway
    networks:
      - insightflow-net

  # Nginx 反向代理
  nginx:
    image: nginx:alpine
    container_name: insightflow-nginx
    volumes:
      - ./nginx.conf:/etc/nginx/nginx.conf:ro
      - ./ssl:/etc/nginx/ssl:ro
    ports:
      - "80:80"
      - "443:443"
    depends_on:
      - api-gateway
      - frontend
    networks:
      - insightflow-net

volumes:
  postgres_data:
  redis_data:
  nats_data:
  report_output:

networks:
  insightflow-net:
    driver: bridge
```

### 启动服务

```bash
# 创建环境变量文件
cat > .env << EOF
POSTGRES_PASSWORD=your-secure-password
REDIS_PASSWORD=your-redis-password
JWT_SECRET=your-256-bit-jwt-secret
OPENAI_API_KEY=sk-xxx
ANTHROPIC_API_KEY=sk-ant-xxx
VERSION=0.1.0
EOF

# 启动所有服务
docker-compose up -d

# 查看日志
docker-compose logs -f

# 检查健康状态
docker-compose ps
```

### 构建镜像

如果需要本地构建镜像：

```bash
# 构建所有服务
docker-compose build

# 构建单个服务
docker-compose build api-gateway

# 使用 BuildKit 加速构建
DOCKER_BUILDKIT=1 docker-compose build
```

---

## Kubernetes 部署

### Helm Chart 结构

```
charts/insightflow/
├── Chart.yaml
├── values.yaml
├── templates/
│   ├── _helpers.tpl
│   ├── configmap.yaml
│   ├── secret.yaml
│   ├── deployment-gateway.yaml
│   ├── deployment-dashboard.yaml
│   ├── deployment-datasource.yaml
│   ├── deployment-query.yaml
│   ├── deployment-nlq.yaml
│   ├── deployment-report.yaml
│   ├── deployment-frontend.yaml
│   ├── service.yaml
│   ├── ingress.yaml
│   ├── hpa.yaml
│   └── pdb.yaml
└── charts/
    ├── postgresql/
    ├── redis/
    └── nats/
```

### values.yaml

```yaml
# 全局配置
global:
  imageRegistry: ""
  imagePullSecrets: []
  storageClass: ""

# 镜像配置
image:
  repository: insightflow
  tag: "0.1.0"
  pullPolicy: IfNotPresent

# API Gateway
apiGateway:
  replicas: 3
  resources:
    requests:
      cpu: "500m"
      memory: "512Mi"
    limits:
      cpu: "2000m"
      memory: "2Gi"
  autoscaling:
    enabled: true
    minReplicas: 2
    maxReplicas: 10
    targetCPUUtilization: 70

# Dashboard Service
dashboardService:
  replicas: 2
  resources:
    requests:
      cpu: "250m"
      memory: "256Mi"
    limits:
      cpu: "1000m"
      memory: "1Gi"

# DataSource Service
datasourceService:
  replicas: 2
  resources:
    requests:
      cpu: "250m"
      memory: "256Mi"
    limits:
      cpu: "1000m"
      memory: "1Gi"

# Query Service
queryService:
  replicas: 3
  resources:
    requests:
      cpu: "500m"
      memory: "512Mi"
    limits:
      cpu: "2000m"
      memory: "2Gi"

# NLQ Service
nlqService:
  replicas: 2
  resources:
    requests:
      cpu: "250m"
      memory: "512Mi"
    limits:
      cpu: "1000m"
      memory: "2Gi"

# Report Service
reportService:
  replicas: 2
  resources:
    requests:
      cpu: "500m"
      memory: "512Mi"
    limits:
      cpu: "2000m"
      memory: "2Gi"
  persistence:
    enabled: true
    size: 50Gi
    storageClass: ""

# Frontend
frontend:
  replicas: 2
  resources:
    requests:
      cpu: "100m"
      memory: "128Mi"
    limits:
      cpu: "500m"
      memory: "512Mi"

# Ingress
ingress:
  enabled: true
  className: nginx
  annotations:
    nginx.ingress.kubernetes.io/proxy-body-size: "100m"
    nginx.ingress.kubernetes.io/proxy-read-timeout: "300"
    cert-manager.io/cluster-issuer: letsencrypt-prod
  hosts:
    - host: bi.example.com
      paths:
        - path: /api
          pathType: Prefix
          service: api-gateway
        - path: /
          pathType: Prefix
          service: frontend
  tls:
    - secretName: insightflow-tls
      hosts:
        - bi.example.com

# PostgreSQL (使用 Bitnami chart)
postgresql:
  enabled: true
  auth:
    username: insightflow
    database: insightflow
    existingSecret: insightflow-db-secret
  primary:
    persistence:
      size: 100Gi
    resources:
      requests:
        cpu: "500m"
        memory: "1Gi"
      limits:
        cpu: "2000m"
        memory: "4Gi"
  readReplicas:
    replicaCount: 1

# Redis (使用 Bitnami chart)
redis:
  enabled: true
  auth:
    existingSecret: insightflow-redis-secret
  master:
    persistence:
      size: 10Gi
  replica:
    replicaCount: 1

# NATS
nats:
  enabled: true
  nats:
    jetstream:
      enabled: true
      memStorage:
        size: 1Gi
      fileStorage:
        size: 10Gi
```

### 部署到 Kubernetes

```bash
# 添加依赖 Helm 仓库
helm repo add bitnami https://charts.bitnami.com/bitnami
helm repo add nats https://nats-io.github.io/k8s/helm/charts/
helm repo update

# 创建命名空间
kubectl create namespace insightflow

# 创建 Secret
kubectl create secret generic insightflow-db-secret \
  --from-literal=postgres-password=your-db-password \
  --from-literal=password=your-db-password \
  -n insightflow

kubectl create secret generic insightflow-redis-secret \
  --from-literal=redis-password=your-redis-password \
  -n insightflow

kubectl create secret generic insightflow-secrets \
  --from-literal=jwt-secret=your-jwt-secret \
  --from-literal=openai-api-key=sk-xxx \
  --from-literal=anthropic-api-key=sk-ant-xxx \
  -n insightflow

# 安装
helm install insightflow ./charts/insightflow \
  -n insightflow \
  -f values-production.yaml

# 升级
helm upgrade insightflow ./charts/insightflow \
  -n insightflow \
  -f values-production.yaml

# 查看状态
kubectl get pods -n insightflow
kubectl get svc -n insightflow
kubectl get ingress -n insightflow
```

### HPA 配置示例

```yaml
# templates/hpa.yaml
{{- if .Values.apiGateway.autoscaling.enabled }}
apiVersion: autoscaling/v2
kind: HorizontalPodAutoscaler
metadata:
  name: {{ include "insightflow.fullname" . }}-api-gateway
  labels:
    {{- include "insightflow.labels" . | nindent 4 }}
spec:
  scaleTargetRef:
    apiVersion: apps/v1
    kind: Deployment
    name: {{ include "insightflow.fullname" . }}-api-gateway
  minReplicas: {{ .Values.apiGateway.autoscaling.minReplicas }}
  maxReplicas: {{ .Values.apiGateway.autoscaling.maxReplicas }}
  metrics:
    - type: Resource
      resource:
        name: cpu
        target:
          type: Utilization
          averageUtilization: {{ .Values.apiGateway.autoscaling.targetCPUUtilization }}
    - type: Resource
      resource:
        name: memory
        target:
          type: Utilization
          averageUtilization: 80
{{- end }}
```

---

## 环境配置

### 环境变量参考

| 变量 | 必需 | 默认值 | 说明 |
|------|------|--------|------|
| `DATABASE_URL` | 是 | - | PostgreSQL 连接字符串 |
| `REDIS_URL` | 是 | - | Redis 连接字符串 |
| `NATS_URL` | 是 | - | NATS 连接字符串 |
| `JWT_SECRET` | 是 | - | JWT 签名密钥（至少 32 字符） |
| `JWT_EXPIRATION` | 否 | 3600 | 访问令牌有效期（秒） |
| `RUST_LOG` | 否 | info | 日志级别 |
| `OPENAI_API_KEY` | 条件 | - | OpenAI API 密钥（NLQ 功能需要） |
| `ANTHROPIC_API_KEY` | 条件 | - | Anthropic API 密钥（NLQ 功能需要） |
| `EMBED_SECRET` | 否 | - | 嵌入令牌签名密钥 |
| `CORS_ORIGINS` | 否 | * | 允许的 CORS 来源 |
| `MAX_POOL_SIZE` | 否 | 20 | 数据库连接池最大连接数 |

### 配置文件

`config/production.yaml`:

```yaml
server:
  host: 0.0.0.0
  port: 8080
  workers: 0  # 0 表示使用 CPU 核心数

database:
  url: ${DATABASE_URL}
  max_connections: 20
  min_connections: 2
  connect_timeout_seconds: 30
  idle_timeout_seconds: 300

redis:
  url: ${REDIS_URL}
  pool_size: 10

nats:
  url: ${NATS_URL}
  client_name: insightflow

auth:
  jwt_secret: ${JWT_SECRET}
  jwt_expiration: 3600
  refresh_expiration: 604800

logging:
  level: info
  format: json

metrics:
  enabled: true
  port: 9090

tracing:
  enabled: true
  service_name: insightflow
  exporter: otlp
  endpoint: ${OTEL_EXPORTER_OTLP_ENDPOINT}
```

---

## 数据库配置

### 初始化脚本

`init.sql`:

```sql
-- 创建扩展
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";
CREATE EXTENSION IF NOT EXISTS "pg_trgm";

-- 创建 schema
CREATE SCHEMA IF NOT EXISTS insightflow;

-- 设置默认 schema
SET search_path TO insightflow, public;

-- 用户表
CREATE TABLE IF NOT EXISTS users (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    email VARCHAR(255) UNIQUE NOT NULL,
    username VARCHAR(100) UNIQUE NOT NULL,
    password_hash VARCHAR(255) NOT NULL,
    display_name VARCHAR(200),
    avatar_url TEXT,
    status VARCHAR(20) DEFAULT 'active',
    roles TEXT[] DEFAULT ARRAY['viewer'],
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

-- 创建索引
CREATE INDEX IF NOT EXISTS idx_users_email ON users(email);
CREATE INDEX IF NOT EXISTS idx_users_username ON users(username);

-- 创建默认管理员用户 (密码: admin123)
INSERT INTO users (email, username, password_hash, display_name, roles)
VALUES (
    'admin@example.com',
    'admin',
    '$argon2id$v=19$m=65536,t=3,p=4$...',  -- 替换为实际哈希
    '系统管理员',
    ARRAY['super_admin']
) ON CONFLICT (email) DO NOTHING;
```

### 数据库备份策略

```bash
#!/bin/bash
# backup.sh

DATE=$(date +%Y%m%d_%H%M%S)
BACKUP_DIR=/backups
DB_HOST=${DB_HOST:-localhost}
DB_NAME=${DB_NAME:-insightflow}
DB_USER=${DB_USER:-insightflow}

# 创建备份目录
mkdir -p $BACKUP_DIR

# 执行备份
pg_dump -h $DB_HOST -U $DB_USER -d $DB_NAME -F c -f $BACKUP_DIR/insightflow_$DATE.dump

# 上传到 S3 (可选)
# aws s3 cp $BACKUP_DIR/insightflow_$DATE.dump s3://your-bucket/backups/

# 清理旧备份 (保留 7 天)
find $BACKUP_DIR -name "*.dump" -mtime +7 -delete
```

---

## 反向代理配置

### Nginx 配置

`nginx.conf`:

```nginx
user nginx;
worker_processes auto;
error_log /var/log/nginx/error.log warn;
pid /var/run/nginx.pid;

events {
    worker_connections 4096;
    use epoll;
    multi_accept on;
}

http {
    include /etc/nginx/mime.types;
    default_type application/octet-stream;

    log_format main '$remote_addr - $remote_user [$time_local] "$request" '
                    '$status $body_bytes_sent "$http_referer" '
                    '"$http_user_agent" "$http_x_forwarded_for" '
                    'rt=$request_time uct="$upstream_connect_time" '
                    'uht="$upstream_header_time" urt="$upstream_response_time"';

    access_log /var/log/nginx/access.log main;

    sendfile on;
    tcp_nopush on;
    tcp_nodelay on;
    keepalive_timeout 65;
    types_hash_max_size 2048;

    # Gzip 压缩
    gzip on;
    gzip_vary on;
    gzip_proxied any;
    gzip_comp_level 6;
    gzip_types text/plain text/css text/xml application/json application/javascript
               application/xml application/xml+rss text/javascript application/x-javascript;

    # 上游服务
    upstream api_gateway {
        least_conn;
        server api-gateway:8080 weight=1 max_fails=3 fail_timeout=30s;
        keepalive 32;
    }

    upstream frontend {
        server frontend:80;
        keepalive 16;
    }

    # 限流配置
    limit_req_zone $binary_remote_addr zone=api_limit:10m rate=100r/s;
    limit_conn_zone $binary_remote_addr zone=conn_limit:10m;

    # HTTP 重定向到 HTTPS
    server {
        listen 80;
        server_name bi.example.com;
        return 301 https://$server_name$request_uri;
    }

    # HTTPS 服务器
    server {
        listen 443 ssl http2;
        server_name bi.example.com;

        # SSL 配置
        ssl_certificate /etc/nginx/ssl/fullchain.pem;
        ssl_certificate_key /etc/nginx/ssl/privkey.pem;
        ssl_session_timeout 1d;
        ssl_session_cache shared:SSL:50m;
        ssl_session_tickets off;

        # 现代 SSL 配置
        ssl_protocols TLSv1.2 TLSv1.3;
        ssl_ciphers ECDHE-ECDSA-AES128-GCM-SHA256:ECDHE-RSA-AES128-GCM-SHA256:ECDHE-ECDSA-AES256-GCM-SHA384:ECDHE-RSA-AES256-GCM-SHA384;
        ssl_prefer_server_ciphers off;

        # HSTS
        add_header Strict-Transport-Security "max-age=63072000" always;

        # 安全头
        add_header X-Frame-Options "SAMEORIGIN" always;
        add_header X-Content-Type-Options "nosniff" always;
        add_header X-XSS-Protection "1; mode=block" always;
        add_header Referrer-Policy "strict-origin-when-cross-origin" always;

        # 请求体大小限制
        client_max_body_size 100m;

        # API 请求
        location /api/ {
            limit_req zone=api_limit burst=50 nodelay;
            limit_conn conn_limit 100;

            proxy_pass http://api_gateway;
            proxy_http_version 1.1;
            proxy_set_header Host $host;
            proxy_set_header X-Real-IP $remote_addr;
            proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
            proxy_set_header X-Forwarded-Proto $scheme;
            proxy_set_header Connection "";

            proxy_connect_timeout 30s;
            proxy_send_timeout 60s;
            proxy_read_timeout 300s;  # 查询可能需要较长时间

            proxy_buffering on;
            proxy_buffer_size 4k;
            proxy_buffers 8 16k;
        }

        # WebSocket (实时协作)
        location /ws/ {
            proxy_pass http://api_gateway;
            proxy_http_version 1.1;
            proxy_set_header Upgrade $http_upgrade;
            proxy_set_header Connection "upgrade";
            proxy_set_header Host $host;
            proxy_set_header X-Real-IP $remote_addr;
            proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
            proxy_read_timeout 3600s;
        }

        # 健康检查
        location /health {
            proxy_pass http://api_gateway/health/live;
            proxy_http_version 1.1;
        }

        # 前端静态资源
        location / {
            proxy_pass http://frontend;
            proxy_http_version 1.1;
            proxy_set_header Host $host;

            # 缓存静态资源
            location ~* \.(js|css|png|jpg|jpeg|gif|ico|svg|woff|woff2)$ {
                proxy_pass http://frontend;
                expires 1y;
                add_header Cache-Control "public, immutable";
            }
        }

        # 错误页面
        error_page 500 502 503 504 /50x.html;
        location = /50x.html {
            root /usr/share/nginx/html;
        }
    }
}
```

---

## SSL/TLS 配置

### 使用 Let's Encrypt

```bash
# 安装 certbot
apt-get install certbot python3-certbot-nginx

# 获取证书
certbot certonly --nginx -d bi.example.com

# 自动续期
certbot renew --dry-run

# 配置 cron 自动续期
echo "0 12 * * * /usr/bin/certbot renew --quiet" | crontab -
```

### 使用 cert-manager (Kubernetes)

```yaml
# cluster-issuer.yaml
apiVersion: cert-manager.io/v1
kind: ClusterIssuer
metadata:
  name: letsencrypt-prod
spec:
  acme:
    server: https://acme-v02.api.letsencrypt.org/directory
    email: admin@example.com
    privateKeySecretRef:
      name: letsencrypt-prod
    solvers:
      - http01:
          ingress:
            class: nginx
```

---

## 监控部署

### Prometheus + Grafana

```yaml
# docker-compose.monitoring.yml
version: '3.8'

services:
  prometheus:
    image: prom/prometheus:v2.47.0
    container_name: prometheus
    volumes:
      - ./prometheus.yml:/etc/prometheus/prometheus.yml
      - ./alert.rules.yml:/etc/prometheus/alert.rules.yml
      - prometheus_data:/prometheus
    command:
      - '--config.file=/etc/prometheus/prometheus.yml'
      - '--storage.tsdb.path=/prometheus'
      - '--storage.tsdb.retention.time=15d'
    ports:
      - "9090:9090"
    networks:
      - insightflow-net

  grafana:
    image: grafana/grafana:10.1.0
    container_name: grafana
    environment:
      - GF_SECURITY_ADMIN_PASSWORD=${GRAFANA_PASSWORD:-admin}
      - GF_USERS_ALLOW_SIGN_UP=false
    volumes:
      - grafana_data:/var/lib/grafana
      - ./grafana/provisioning:/etc/grafana/provisioning
      - ./grafana/dashboards:/var/lib/grafana/dashboards
    ports:
      - "3001:3000"
    networks:
      - insightflow-net

  alertmanager:
    image: prom/alertmanager:v0.26.0
    container_name: alertmanager
    volumes:
      - ./alertmanager.yml:/etc/alertmanager/alertmanager.yml
    ports:
      - "9093:9093"
    networks:
      - insightflow-net

volumes:
  prometheus_data:
  grafana_data:

networks:
  insightflow-net:
    external: true
```

### prometheus.yml

```yaml
global:
  scrape_interval: 15s
  evaluation_interval: 15s

alerting:
  alertmanagers:
    - static_configs:
        - targets:
            - alertmanager:9093

rule_files:
  - "alert.rules.yml"

scrape_configs:
  - job_name: 'insightflow-api-gateway'
    static_configs:
      - targets: ['api-gateway:9090']
    metrics_path: /metrics

  - job_name: 'insightflow-dashboard'
    static_configs:
      - targets: ['dashboard-service:9090']

  - job_name: 'insightflow-datasource'
    static_configs:
      - targets: ['datasource-service:9090']

  - job_name: 'insightflow-query'
    static_configs:
      - targets: ['query-service:9090']

  - job_name: 'insightflow-nlq'
    static_configs:
      - targets: ['nlq-service:9090']

  - job_name: 'insightflow-report'
    static_configs:
      - targets: ['report-service:9090']

  - job_name: 'postgres'
    static_configs:
      - targets: ['postgres-exporter:9187']

  - job_name: 'redis'
    static_configs:
      - targets: ['redis-exporter:9121']
```

---

## 扩展和高可用

### 水平扩展策略

| 服务 | 可扩展性 | 扩展指标 | 建议副本数 |
|------|----------|----------|------------|
| API Gateway | 高 | CPU、请求数 | 3-10 |
| Dashboard | 高 | CPU、内存 | 2-5 |
| DataSource | 高 | 连接数、CPU | 2-5 |
| Query | 高 | CPU、查询时间 | 3-10 |
| NLQ | 中 | 请求数 | 2-5 |
| Report | 中 | 队列长度 | 2-5 |
| Frontend | 高 | CPU | 2-5 |

### 数据库高可用

PostgreSQL 主从配置：

```yaml
# values-ha.yaml
postgresql:
  architecture: replication
  primary:
    resources:
      requests:
        cpu: "1000m"
        memory: "2Gi"
      limits:
        cpu: "4000m"
        memory: "8Gi"
  readReplicas:
    replicaCount: 2
    resources:
      requests:
        cpu: "500m"
        memory: "1Gi"
      limits:
        cpu: "2000m"
        memory: "4Gi"
```

### Redis 集群

```yaml
redis:
  architecture: replication
  sentinel:
    enabled: true
    quorum: 2
  master:
    persistence:
      size: 20Gi
  replica:
    replicaCount: 2
    persistence:
      size: 20Gi
```

### 故障转移配置

```yaml
# PodDisruptionBudget
apiVersion: policy/v1
kind: PodDisruptionBudget
metadata:
  name: insightflow-api-gateway-pdb
spec:
  minAvailable: 2
  selector:
    matchLabels:
      app: insightflow-api-gateway
```

---

## 故障排查

### 常见问题

1. **服务无法启动**
   - 检查数据库连接
   - 检查环境变量
   - 查看容器日志：`docker logs <container>`

2. **API 响应慢**
   - 检查数据库连接池
   - 检查缓存命中率
   - 分析慢查询日志

3. **内存不足**
   - 调整连接池大小
   - 增加资源限制
   - 检查内存泄漏

4. **证书问题**
   - 检查证书有效期
   - 验证证书链完整性
   - 确认域名匹配

### 诊断命令

```bash
# 检查服务状态
docker-compose ps

# 查看实时日志
docker-compose logs -f api-gateway

# 进入容器
docker exec -it insightflow-api-gateway /bin/sh

# 检查网络连通性
docker exec insightflow-api-gateway ping postgres

# 检查数据库连接
docker exec insightflow-postgres psql -U insightflow -c "SELECT 1"

# 检查 Redis
docker exec insightflow-redis redis-cli ping

# 查看资源使用
docker stats
```

---

## 相关文档

- [快速开始指南](./setup.md)
- [管理员配置指南](./admin-guide.md)
- [API 参考](./api-reference.md)
- [问题排查](./troubleshooting.md)
