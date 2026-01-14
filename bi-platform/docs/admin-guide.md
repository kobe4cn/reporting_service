# InsightFlow BI 平台 - 管理员配置指南

本指南面向系统管理员，介绍如何配置和管理 InsightFlow BI 平台。

## 目录

1. [用户管理](#用户管理)
2. [角色和权限配置](#角色和权限配置)
3. [数据源管理](#数据源管理)
4. [系统设置](#系统设置)
5. [安全配置](#安全配置)
6. [监控和日志](#监控和日志)

---

## 用户管理

### 创建用户

通过 API 创建用户：

```bash
POST /api/v1/admin/users
Content-Type: application/json
Authorization: Bearer <admin-token>

{
  "email": "user@example.com",
  "username": "newuser",
  "password": "SecurePassword123!",
  "displayName": "新用户",
  "roles": ["viewer"]
}
```

### 用户状态管理

| 状态 | 说明 |
|------|------|
| `active` | 正常使用 |
| `inactive` | 已禁用，无法登录 |
| `pending` | 待激活（邮箱验证） |
| `locked` | 已锁定（登录失败过多） |

### 批量导入用户

支持通过 CSV 文件批量导入用户：

```csv
email,username,displayName,roles
user1@example.com,user1,用户一,viewer
user2@example.com,user2,用户二,editor
```

```bash
POST /api/v1/admin/users/import
Content-Type: multipart/form-data
Authorization: Bearer <admin-token>

file: users.csv
```

### 密码策略

默认密码策略：

```yaml
password_policy:
  min_length: 8
  require_uppercase: true
  require_lowercase: true
  require_number: true
  require_special: false
  max_age_days: 90
  history_count: 5  # 不能重复最近 5 个密码
```

通过环境变量配置：

```bash
PASSWORD_MIN_LENGTH=12
PASSWORD_REQUIRE_SPECIAL=true
PASSWORD_MAX_AGE_DAYS=60
```

---

## 角色和权限配置

### 内置角色

| 角色 | 说明 | 权限 |
|------|------|------|
| `super_admin` | 超级管理员 | 所有权限 |
| `admin` | 管理员 | 用户管理、数据源管理、系统设置 |
| `editor` | 编辑者 | 创建/编辑仪表板、数据集 |
| `viewer` | 查看者 | 查看仪表板和报表 |
| `analyst` | 分析师 | SQL 查询、NLQ、数据探索 |

### 创建自定义角色

```bash
POST /api/v1/admin/roles
Content-Type: application/json
Authorization: Bearer <admin-token>

{
  "name": "report_manager",
  "displayName": "报表管理员",
  "description": "管理报表和调度任务",
  "permissions": [
    "report:view",
    "report:create",
    "report:edit",
    "report:delete",
    "report:schedule",
    "dashboard:view"
  ]
}
```

### 权限列表

#### 仪表板权限

| 权限 | 说明 |
|------|------|
| `dashboard:view` | 查看仪表板 |
| `dashboard:create` | 创建仪表板 |
| `dashboard:edit` | 编辑仪表板 |
| `dashboard:delete` | 删除仪表板 |
| `dashboard:share` | 分享仪表板 |
| `dashboard:export` | 导出仪表板 |

#### 数据源权限

| 权限 | 说明 |
|------|------|
| `datasource:view` | 查看数据源 |
| `datasource:create` | 创建数据源 |
| `datasource:edit` | 编辑数据源 |
| `datasource:delete` | 删除数据源 |
| `datasource:test` | 测试连接 |

#### 数据集权限

| 权限 | 说明 |
|------|------|
| `dataset:view` | 查看数据集 |
| `dataset:create` | 创建数据集 |
| `dataset:edit` | 编辑数据集 |
| `dataset:delete` | 删除数据集 |
| `dataset:query` | 执行查询 |

#### 报表权限

| 权限 | 说明 |
|------|------|
| `report:view` | 查看报表 |
| `report:create` | 创建报表 |
| `report:edit` | 编辑报表 |
| `report:delete` | 删除报表 |
| `report:schedule` | 管理调度 |
| `report:export` | 导出报表 |

#### 管理权限

| 权限 | 说明 |
|------|------|
| `admin:users` | 用户管理 |
| `admin:roles` | 角色管理 |
| `admin:settings` | 系统设置 |
| `admin:audit` | 审计日志 |

### 分配权限到角色

```bash
PUT /api/v1/admin/roles/{roleId}/permissions
Content-Type: application/json
Authorization: Bearer <admin-token>

{
  "permissions": [
    "dashboard:view",
    "dashboard:create",
    "dashboard:edit",
    "dataset:view",
    "dataset:query"
  ]
}
```

### 分配角色到用户

```bash
PUT /api/v1/admin/users/{userId}/roles
Content-Type: application/json
Authorization: Bearer <admin-token>

{
  "roles": ["editor", "analyst"]
}
```

---

## 数据源管理

### 支持的数据源类型

| 类型 | 配置参数 |
|------|----------|
| PostgreSQL | host, port, database, username, password, ssl |
| MySQL | host, port, database, username, password, ssl |
| ClickHouse | host, port, database, username, password |
| SQL Server | host, port, database, username, password, encrypt |
| Snowflake | account, warehouse, database, schema, username, password |
| BigQuery | project_id, credentials_json |
| Oracle | host, port, service_name, username, password |
| REST API | base_url, auth, headers, endpoints |
| GraphQL | endpoint, auth, headers |
| 文件 | file_path, file_type, delimiter |

### 创建数据源

```bash
POST /api/v1/datasources
Content-Type: application/json
Authorization: Bearer <admin-token>

{
  "name": "生产数据库",
  "type": "postgresql",
  "config": {
    "host": "db.example.com",
    "port": 5432,
    "database": "production",
    "username": "readonly_user",
    "password": "encrypted:xxx",
    "ssl": true,
    "pool_size": 10
  },
  "description": "生产环境只读数据库"
}
```

### 连接池配置

```yaml
datasource:
  pool:
    min_connections: 2
    max_connections: 20
    idle_timeout_seconds: 300
    connection_timeout_seconds: 30
    max_lifetime_seconds: 3600
```

### 数据源访问控制

限制数据源访问范围：

```bash
PUT /api/v1/datasources/{id}/access
Content-Type: application/json
Authorization: Bearer <admin-token>

{
  "allowedUsers": ["user-id-1", "user-id-2"],
  "allowedRoles": ["analyst", "admin"],
  "allowedSchemas": ["public", "sales"],
  "deniedTables": ["users", "audit_log"]
}
```

---

## 系统设置

### 通用设置

```bash
PUT /api/v1/admin/settings
Content-Type: application/json
Authorization: Bearer <admin-token>

{
  "general": {
    "siteName": "InsightFlow BI",
    "logo": "https://example.com/logo.png",
    "defaultLanguage": "zh-CN",
    "timezone": "Asia/Shanghai",
    "dateFormat": "YYYY-MM-DD",
    "numberFormat": {
      "decimalSeparator": ".",
      "thousandsSeparator": ","
    }
  }
}
```

### 邮件配置

```bash
PUT /api/v1/admin/settings/email
Content-Type: application/json
Authorization: Bearer <admin-token>

{
  "smtp": {
    "host": "smtp.example.com",
    "port": 587,
    "username": "noreply@example.com",
    "password": "encrypted:xxx",
    "encryption": "tls",
    "from": "InsightFlow <noreply@example.com>"
  },
  "templates": {
    "welcome": "欢迎使用 InsightFlow BI 平台",
    "passwordReset": "密码重置请求",
    "reportDelivery": "您的报表已生成"
  }
}
```

### 缓存配置

```yaml
cache:
  # 查询结果缓存
  query:
    enabled: true
    ttl_seconds: 300
    max_size_mb: 512

  # 元数据缓存
  metadata:
    enabled: true
    ttl_seconds: 3600
    max_size_mb: 128

  # 仪表板缓存
  dashboard:
    enabled: true
    ttl_seconds: 60
    max_size_mb: 256
```

### 限流配置

```yaml
rate_limit:
  # 全局限流
  global:
    requests_per_second: 1000
    burst: 2000

  # 用户限流
  per_user:
    requests_per_minute: 300
    burst: 50

  # API 限流
  api:
    query:
      requests_per_minute: 60
      burst: 10
    export:
      requests_per_minute: 10
      burst: 3
```

---

## 安全配置

### JWT 配置

```bash
# 生产环境必须修改！
JWT_SECRET=your-256-bit-secret-key
JWT_EXPIRATION=3600        # 访问令牌有效期（秒）
JWT_REFRESH_EXPIRATION=604800  # 刷新令牌有效期（7天）
JWT_ISSUER=insightflow
JWT_AUDIENCE=insightflow-api
```

### 嵌入令牌配置

```yaml
embed:
  # 令牌签名密钥
  secret: ${EMBED_SECRET}

  # 默认有效期
  default_expiration: 3600

  # 最大有效期
  max_expiration: 86400

  # 允许的来源
  allowed_origins:
    - https://app.example.com
    - https://portal.example.com
```

### CORS 配置

```yaml
cors:
  allowed_origins:
    - https://app.example.com
    - https://admin.example.com
  allowed_methods:
    - GET
    - POST
    - PUT
    - DELETE
    - OPTIONS
  allowed_headers:
    - Authorization
    - Content-Type
    - X-Tenant-ID
  max_age: 3600
  allow_credentials: true
```

### SSL/TLS 配置

```yaml
tls:
  enabled: true
  cert_file: /etc/ssl/certs/server.crt
  key_file: /etc/ssl/private/server.key
  min_version: TLS1.2
  ciphers:
    - TLS_AES_256_GCM_SHA384
    - TLS_CHACHA20_POLY1305_SHA256
    - TLS_AES_128_GCM_SHA256
```

### 审计日志

```yaml
audit:
  enabled: true
  # 记录的事件类型
  events:
    - login
    - logout
    - user_create
    - user_delete
    - permission_change
    - datasource_access
    - query_execution
    - export
  # 保留期限
  retention_days: 90
  # 存储位置
  storage: postgresql  # postgresql | elasticsearch | file
```

---

## 监控和日志

### Prometheus 指标

默认暴露端口：`/metrics`

关键指标：

| 指标 | 说明 |
|------|------|
| `insightflow_http_requests_total` | HTTP 请求总数 |
| `insightflow_http_request_duration_seconds` | 请求延迟 |
| `insightflow_query_execution_duration_seconds` | 查询执行时间 |
| `insightflow_active_connections` | 活动连接数 |
| `insightflow_cache_hit_ratio` | 缓存命中率 |
| `insightflow_active_users` | 活动用户数 |

### 日志配置

```yaml
logging:
  level: info  # trace, debug, info, warn, error
  format: json  # json | text

  # 输出配置
  outputs:
    - type: stdout
    - type: file
      path: /var/log/insightflow/app.log
      rotation:
        max_size_mb: 100
        max_files: 10
        compress: true

  # 字段配置
  fields:
    - timestamp
    - level
    - message
    - request_id
    - user_id
    - tenant_id
```

### 分布式追踪

```yaml
tracing:
  enabled: true
  exporter: jaeger  # jaeger | otlp | zipkin

  jaeger:
    endpoint: http://jaeger:14268/api/traces

  otlp:
    endpoint: http://otel-collector:4317

  sampling:
    type: probabilistic
    param: 0.1  # 采样 10% 的请求
```

### 健康检查

```bash
# 存活检查
GET /health/live

# 就绪检查
GET /health/ready

# 详细状态
GET /health/status
```

响应示例：

```json
{
  "status": "healthy",
  "version": "0.1.0",
  "uptime": "3d 2h 15m",
  "checks": {
    "database": { "status": "up", "latency_ms": 5 },
    "redis": { "status": "up", "latency_ms": 2 },
    "nats": { "status": "up", "latency_ms": 1 }
  }
}
```

### 告警规则（Prometheus）

```yaml
groups:
  - name: insightflow
    rules:
      # 高延迟告警
      - alert: HighLatency
        expr: histogram_quantile(0.95, rate(insightflow_http_request_duration_seconds_bucket[5m])) > 3
        for: 5m
        labels:
          severity: warning
        annotations:
          summary: "API 延迟过高"
          description: "P95 延迟超过 3 秒"

      # 错误率告警
      - alert: HighErrorRate
        expr: rate(insightflow_http_requests_total{status=~"5.."}[5m]) / rate(insightflow_http_requests_total[5m]) > 0.05
        for: 5m
        labels:
          severity: critical
        annotations:
          summary: "错误率过高"
          description: "5xx 错误率超过 5%"

      # 数据库连接告警
      - alert: DatabaseConnectionPoolExhausted
        expr: insightflow_database_connections_available < 5
        for: 2m
        labels:
          severity: critical
        annotations:
          summary: "数据库连接池即将耗尽"
```

---

## 备份和恢复

### 数据库备份

```bash
# 手动备份
pg_dump -h localhost -U insightflow -d insightflow > backup.sql

# 自动备份脚本
0 2 * * * /opt/insightflow/scripts/backup.sh
```

### 配置备份

```bash
# 导出配置
insightflow-cli config export > config-backup.yaml

# 导入配置
insightflow-cli config import < config-backup.yaml
```

### 恢复流程

1. 停止服务
2. 恢复数据库：`psql -h localhost -U insightflow -d insightflow < backup.sql`
3. 恢复配置：`insightflow-cli config import < config-backup.yaml`
4. 启动服务
5. 验证功能

---

## 常见问题

### 忘记管理员密码

```bash
# 重置管理员密码
insightflow-cli admin reset-password --email admin@example.com
```

### 清理缓存

```bash
# 清理所有缓存
redis-cli FLUSHDB

# 清理特定缓存
redis-cli DEL "insightflow:cache:*"
```

### 数据库连接问题

1. 检查连接字符串
2. 检查防火墙规则
3. 检查用户权限
4. 检查 SSL 配置

### 性能问题排查

1. 查看慢查询日志
2. 检查缓存命中率
3. 分析 Prometheus 指标
4. 查看分布式追踪

---

## 相关文档

- [快速开始指南](./setup.md)
- [部署指南](./deployment.md)
- [API 参考](./api-reference.md)
- [问题排查](./troubleshooting.md)
