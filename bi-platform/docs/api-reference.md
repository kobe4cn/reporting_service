# InsightFlow BI 平台 - API 参考文档

本文档描述 InsightFlow BI 平台的 RESTful API 接口。

## 目录

1. [概述](#概述)
2. [认证](#认证)
3. [通用响应格式](#通用响应格式)
4. [Auth API](#auth-api)
5. [Dashboard API](#dashboard-api)
6. [DataSource API](#datasource-api)
7. [Dataset API](#dataset-api)
8. [Query API](#query-api)
9. [NLQ API](#nlq-api)
10. [Report API](#report-api)
11. [Embed API](#embed-api)
12. [Admin API](#admin-api)
13. [错误码参考](#错误码参考)

---

## 概述

### 基础 URL

```
生产环境: https://api.example.com/api/v1
开发环境: http://localhost:8080/api/v1
```

### API 版本

当前版本: `v1`

所有 API 请求都需要在 URL 中包含版本号: `/api/v1/...`

### 请求格式

- Content-Type: `application/json`
- 字符编码: UTF-8

### 速率限制

| 用户类型 | 限制 |
|----------|------|
| 普通用户 | 300 请求/分钟 |
| 管理员 | 600 请求/分钟 |
| API 密钥 | 1000 请求/分钟 |

超出限制时返回 `429 Too Many Requests`。

---

## 认证

### Bearer Token

大多数 API 需要 Bearer Token 认证：

```http
Authorization: Bearer <access_token>
```

### 获取 Token

通过登录 API 获取访问令牌和刷新令牌。

### 刷新 Token

访问令牌过期后，使用刷新令牌获取新的访问令牌。

### 嵌入 Token

用于嵌入式场景的特殊令牌，支持有限的权限范围。

---

## 通用响应格式

### 成功响应

```json
{
  "success": true,
  "data": { ... },
  "message": "操作成功"
}
```

### 分页响应

```json
{
  "success": true,
  "data": {
    "items": [ ... ],
    "total": 100,
    "page": 1,
    "pageSize": 20,
    "totalPages": 5
  }
}
```

### 错误响应

```json
{
  "success": false,
  "error": {
    "code": "VALIDATION_ERROR",
    "message": "请求参数无效",
    "details": [
      { "field": "email", "message": "邮箱格式不正确" }
    ]
  }
}
```

---

## Auth API

### 用户登录

```http
POST /auth/login
```

**请求体:**

```json
{
  "email": "user@example.com",
  "password": "password123"
}
```

**响应:**

```json
{
  "success": true,
  "data": {
    "accessToken": "eyJhbGciOiJIUzI1NiIs...",
    "refreshToken": "eyJhbGciOiJIUzI1NiIs...",
    "expiresIn": 3600,
    "user": {
      "id": "uuid",
      "email": "user@example.com",
      "username": "username",
      "displayName": "用户名",
      "roles": ["editor"]
    }
  }
}
```

### 刷新令牌

```http
POST /auth/refresh
```

**请求体:**

```json
{
  "refreshToken": "eyJhbGciOiJIUzI1NiIs..."
}
```

**响应:**

```json
{
  "success": true,
  "data": {
    "accessToken": "eyJhbGciOiJIUzI1NiIs...",
    "expiresIn": 3600
  }
}
```

### 用户登出

```http
POST /auth/logout
Authorization: Bearer <token>
```

**响应:**

```json
{
  "success": true,
  "message": "登出成功"
}
```

### 获取当前用户信息

```http
GET /auth/me
Authorization: Bearer <token>
```

**响应:**

```json
{
  "success": true,
  "data": {
    "id": "uuid",
    "email": "user@example.com",
    "username": "username",
    "displayName": "用户名",
    "avatarUrl": "https://...",
    "roles": ["editor"],
    "permissions": ["dashboard:view", "dashboard:create"],
    "createdAt": "2024-01-01T00:00:00Z"
  }
}
```

### 修改密码

```http
PUT /auth/password
Authorization: Bearer <token>
```

**请求体:**

```json
{
  "currentPassword": "old-password",
  "newPassword": "new-password"
}
```

---

## Dashboard API

### 获取仪表板列表

```http
GET /dashboards
Authorization: Bearer <token>
```

**查询参数:**

| 参数 | 类型 | 说明 |
|------|------|------|
| `page` | int | 页码，默认 1 |
| `pageSize` | int | 每页数量，默认 20，最大 100 |
| `search` | string | 搜索关键词 |
| `sortBy` | string | 排序字段: `name`, `createdAt`, `updatedAt` |
| `sortOrder` | string | 排序方向: `asc`, `desc` |
| `folderId` | uuid | 文件夹 ID |
| `shared` | boolean | 是否只显示共享的 |

**响应:**

```json
{
  "success": true,
  "data": {
    "items": [
      {
        "id": "uuid",
        "name": "销售概览",
        "description": "销售数据仪表板",
        "thumbnail": "https://...",
        "folderId": "uuid",
        "createdBy": {
          "id": "uuid",
          "displayName": "张三"
        },
        "createdAt": "2024-01-01T00:00:00Z",
        "updatedAt": "2024-01-02T00:00:00Z",
        "viewCount": 100,
        "isPublic": false
      }
    ],
    "total": 50,
    "page": 1,
    "pageSize": 20
  }
}
```

### 创建仪表板

```http
POST /dashboards
Authorization: Bearer <token>
```

**请求体:**

```json
{
  "name": "新建仪表板",
  "description": "描述",
  "folderId": "uuid",
  "layout": {
    "type": "grid",
    "columns": 12,
    "rowHeight": 50,
    "widgets": []
  },
  "filters": [],
  "theme": {
    "primaryColor": "#1890ff",
    "backgroundColor": "#f0f2f5"
  }
}
```

**响应:**

```json
{
  "success": true,
  "data": {
    "id": "uuid",
    "name": "新建仪表板",
    "createdAt": "2024-01-01T00:00:00Z"
  }
}
```

### 获取仪表板详情

```http
GET /dashboards/{id}
Authorization: Bearer <token>
```

**响应:**

```json
{
  "success": true,
  "data": {
    "id": "uuid",
    "name": "销售概览",
    "description": "销售数据仪表板",
    "layout": {
      "type": "grid",
      "columns": 12,
      "rowHeight": 50,
      "widgets": [
        {
          "id": "widget-1",
          "type": "chart",
          "x": 0,
          "y": 0,
          "w": 6,
          "h": 4,
          "config": {
            "chartType": "bar",
            "datasetId": "uuid",
            "dimensions": ["category"],
            "measures": ["amount"],
            "options": {}
          }
        }
      ]
    },
    "filters": [
      {
        "id": "filter-1",
        "field": "date",
        "operator": "between",
        "defaultValue": ["2024-01-01", "2024-12-31"]
      }
    ],
    "theme": {},
    "createdBy": {},
    "createdAt": "2024-01-01T00:00:00Z",
    "updatedAt": "2024-01-02T00:00:00Z"
  }
}
```

### 更新仪表板

```http
PUT /dashboards/{id}
Authorization: Bearer <token>
```

**请求体:**

```json
{
  "name": "更新后的名称",
  "description": "更新后的描述",
  "layout": { ... },
  "filters": [ ... ],
  "theme": { ... }
}
```

### 删除仪表板

```http
DELETE /dashboards/{id}
Authorization: Bearer <token>
```

### 复制仪表板

```http
POST /dashboards/{id}/copy
Authorization: Bearer <token>
```

**请求体:**

```json
{
  "name": "副本名称",
  "folderId": "uuid"
}
```

### 分享仪表板

```http
POST /dashboards/{id}/share
Authorization: Bearer <token>
```

**请求体:**

```json
{
  "type": "user",
  "targetId": "user-uuid",
  "permission": "view"
}
```

| type | 说明 |
|------|------|
| `user` | 分享给指定用户 |
| `role` | 分享给指定角色 |
| `public` | 公开访问 |
| `link` | 生成分享链接 |

| permission | 说明 |
|------------|------|
| `view` | 只读 |
| `edit` | 可编辑 |

---

## DataSource API

### 获取数据源列表

```http
GET /datasources
Authorization: Bearer <token>
```

**查询参数:**

| 参数 | 类型 | 说明 |
|------|------|------|
| `type` | string | 数据源类型过滤 |
| `status` | string | 状态过滤: `active`, `error`, `testing` |

**响应:**

```json
{
  "success": true,
  "data": {
    "items": [
      {
        "id": "uuid",
        "name": "生产数据库",
        "type": "postgresql",
        "status": "active",
        "lastTestedAt": "2024-01-01T00:00:00Z",
        "createdAt": "2024-01-01T00:00:00Z"
      }
    ],
    "total": 10
  }
}
```

### 创建数据源

```http
POST /datasources
Authorization: Bearer <token>
```

**请求体 (PostgreSQL):**

```json
{
  "name": "生产数据库",
  "type": "postgresql",
  "config": {
    "host": "db.example.com",
    "port": 5432,
    "database": "production",
    "username": "readonly",
    "password": "password",
    "ssl": true
  },
  "description": "生产环境只读数据库"
}
```

**请求体 (REST API):**

```json
{
  "name": "外部 API",
  "type": "rest",
  "config": {
    "baseUrl": "https://api.example.com",
    "auth": {
      "type": "bearer",
      "token": "xxx"
    },
    "headers": {
      "X-Custom-Header": "value"
    },
    "endpoints": [
      {
        "name": "users",
        "path": "/users",
        "method": "GET"
      }
    ]
  }
}
```

**请求体 (GraphQL):**

```json
{
  "name": "GraphQL API",
  "type": "graphql",
  "config": {
    "endpoint": "https://api.example.com/graphql",
    "auth": {
      "type": "bearer",
      "token": "xxx"
    }
  }
}
```

### 测试数据源连接

```http
POST /datasources/{id}/test
Authorization: Bearer <token>
```

**响应:**

```json
{
  "success": true,
  "data": {
    "connected": true,
    "latencyMs": 45,
    "serverVersion": "PostgreSQL 16.0",
    "databaseName": "production"
  }
}
```

### 获取数据源 Schema

```http
GET /datasources/{id}/schemas
Authorization: Bearer <token>
```

**响应:**

```json
{
  "success": true,
  "data": [
    {
      "name": "public",
      "isSystem": false
    },
    {
      "name": "sales",
      "isSystem": false
    }
  ]
}
```

### 获取表列表

```http
GET /datasources/{id}/schemas/{schema}/tables
Authorization: Bearer <token>
```

**响应:**

```json
{
  "success": true,
  "data": [
    {
      "name": "orders",
      "schema": "public",
      "type": "table",
      "rowCount": 10000,
      "comment": "订单表"
    }
  ]
}
```

### 获取列信息

```http
GET /datasources/{id}/schemas/{schema}/tables/{table}/columns
Authorization: Bearer <token>
```

**响应:**

```json
{
  "success": true,
  "data": [
    {
      "name": "id",
      "dataType": "uuid",
      "nullable": false,
      "isPrimaryKey": true,
      "comment": "主键"
    },
    {
      "name": "amount",
      "dataType": "numeric",
      "nullable": true,
      "numericPrecision": 10,
      "numericScale": 2
    }
  ]
}
```

### 预览数据

```http
GET /datasources/{id}/schemas/{schema}/tables/{table}/preview
Authorization: Bearer <token>
```

**查询参数:**

| 参数 | 类型 | 说明 |
|------|------|------|
| `limit` | int | 预览行数，默认 100，最大 1000 |

---

## Dataset API

### 获取数据集列表

```http
GET /datasets
Authorization: Bearer <token>
```

### 创建数据集

```http
POST /datasets
Authorization: Bearer <token>
```

**请求体:**

```json
{
  "name": "销售数据集",
  "datasourceId": "uuid",
  "definition": {
    "type": "sql",
    "sql": "SELECT * FROM orders WHERE status = 'completed'"
  },
  "fields": [
    {
      "name": "order_date",
      "alias": "订单日期",
      "dataType": "date",
      "role": "dimension",
      "format": "YYYY-MM-DD"
    },
    {
      "name": "amount",
      "alias": "金额",
      "dataType": "number",
      "role": "measure",
      "aggregation": "sum",
      "format": "#,##0.00"
    }
  ],
  "calculatedFields": [
    {
      "name": "profit_rate",
      "alias": "利润率",
      "expression": "(revenue - cost) / revenue * 100",
      "dataType": "number",
      "format": "#0.00%"
    }
  ]
}
```

### 获取数据集详情

```http
GET /datasets/{id}
Authorization: Bearer <token>
```

### 更新数据集

```http
PUT /datasets/{id}
Authorization: Bearer <token>
```

### 删除数据集

```http
DELETE /datasets/{id}
Authorization: Bearer <token>
```

### 刷新数据集元数据

```http
POST /datasets/{id}/refresh
Authorization: Bearer <token>
```

---

## Query API

### 执行查询

```http
POST /query/execute
Authorization: Bearer <token>
```

**请求体:**

```json
{
  "datasetId": "uuid",
  "dimensions": ["category", "region"],
  "measures": [
    {
      "field": "amount",
      "aggregation": "sum",
      "alias": "总金额"
    }
  ],
  "filters": [
    {
      "field": "order_date",
      "operator": "between",
      "value": ["2024-01-01", "2024-12-31"]
    }
  ],
  "orderBy": [
    {
      "field": "总金额",
      "direction": "desc"
    }
  ],
  "limit": 1000,
  "offset": 0
}
```

**响应:**

```json
{
  "success": true,
  "data": {
    "columns": [
      { "name": "category", "dataType": "string" },
      { "name": "region", "dataType": "string" },
      { "name": "总金额", "dataType": "number" }
    ],
    "rows": [
      ["电子产品", "华东", 1500000],
      ["电子产品", "华北", 1200000]
    ],
    "rowCount": 100,
    "executionTime": 150
  }
}
```

### 查询过滤操作符

| 操作符 | 说明 | 示例值 |
|--------|------|--------|
| `eq` | 等于 | `"value"` |
| `ne` | 不等于 | `"value"` |
| `gt` | 大于 | `100` |
| `gte` | 大于等于 | `100` |
| `lt` | 小于 | `100` |
| `lte` | 小于等于 | `100` |
| `between` | 范围 | `[1, 100]` |
| `in` | 在列表中 | `["a", "b", "c"]` |
| `not_in` | 不在列表中 | `["a", "b"]` |
| `like` | 模糊匹配 | `"%keyword%"` |
| `is_null` | 为空 | `true` |
| `is_not_null` | 不为空 | `true` |

### 聚合函数

| 函数 | 说明 |
|------|------|
| `sum` | 求和 |
| `avg` | 平均值 |
| `min` | 最小值 |
| `max` | 最大值 |
| `count` | 计数 |
| `count_distinct` | 去重计数 |

### 执行原始 SQL

```http
POST /query/sql
Authorization: Bearer <token>
```

**请求体:**

```json
{
  "datasourceId": "uuid",
  "sql": "SELECT * FROM orders LIMIT 100",
  "params": []
}
```

> **注意:** 原始 SQL 仅允许 SELECT 语句，会自动添加 LIMIT 限制。

---

## NLQ API

### 创建对话

```http
POST /nlq/conversations
Authorization: Bearer <token>
```

**请求体:**

```json
{
  "datasetId": "uuid",
  "title": "销售分析"
}
```

**响应:**

```json
{
  "success": true,
  "data": {
    "id": "uuid",
    "title": "销售分析",
    "datasetId": "uuid",
    "createdAt": "2024-01-01T00:00:00Z"
  }
}
```

### 发送查询

```http
POST /nlq/conversations/{id}/messages
Authorization: Bearer <token>
```

**请求体:**

```json
{
  "message": "过去一年销售额最高的前10个产品是什么？"
}
```

**响应:**

```json
{
  "success": true,
  "data": {
    "id": "uuid",
    "conversationId": "uuid",
    "role": "assistant",
    "content": "以下是过去一年销售额最高的前10个产品：\n\n| 产品名称 | 销售额 |\n|----------|--------|\n| 产品A | ¥1,500,000 |\n...",
    "query": {
      "sql": "SELECT product_name, SUM(amount) as total_sales FROM orders WHERE order_date >= '2023-01-01' GROUP BY product_name ORDER BY total_sales DESC LIMIT 10",
      "result": {
        "columns": [...],
        "rows": [...]
      }
    },
    "suggestions": [
      "这些产品的销售趋势如何？",
      "按地区分析这些产品的销售情况"
    ],
    "createdAt": "2024-01-01T00:00:00Z"
  }
}
```

### 获取对话历史

```http
GET /nlq/conversations/{id}/messages
Authorization: Bearer <token>
```

### 获取业务术语表

```http
GET /nlq/glossary
Authorization: Bearer <token>
```

**响应:**

```json
{
  "success": true,
  "data": [
    {
      "term": "GMV",
      "definition": "商品交易总额",
      "synonyms": ["交易额", "销售总额"],
      "mappedField": "gross_merchandise_value"
    }
  ]
}
```

### 添加业务术语

```http
POST /nlq/glossary
Authorization: Bearer <token>
```

**请求体:**

```json
{
  "term": "DAU",
  "definition": "日活跃用户数",
  "synonyms": ["日活", "每日活跃用户"],
  "mappedField": "daily_active_users"
}
```

---

## Report API

### 获取报表列表

```http
GET /reports
Authorization: Bearer <token>
```

### 创建报表

```http
POST /reports
Authorization: Bearer <token>
```

**请求体:**

```json
{
  "name": "月度销售报表",
  "dashboardId": "uuid",
  "format": "pdf",
  "options": {
    "pageSize": "A4",
    "orientation": "landscape",
    "includeFilters": true,
    "includeTimestamp": true
  }
}
```

### 生成报表

```http
POST /reports/{id}/generate
Authorization: Bearer <token>
```

**响应:**

```json
{
  "success": true,
  "data": {
    "jobId": "uuid",
    "status": "pending"
  }
}
```

### 获取报表生成状态

```http
GET /reports/{id}/jobs/{jobId}
Authorization: Bearer <token>
```

**响应:**

```json
{
  "success": true,
  "data": {
    "id": "uuid",
    "status": "completed",
    "downloadUrl": "https://...",
    "expiresAt": "2024-01-02T00:00:00Z"
  }
}
```

### 下载报表

```http
GET /reports/{id}/download/{jobId}
Authorization: Bearer <token>
```

### 配置报表调度

```http
PUT /reports/{id}/schedule
Authorization: Bearer <token>
```

**请求体:**

```json
{
  "enabled": true,
  "cron": "0 8 * * 1",
  "timezone": "Asia/Shanghai",
  "recipients": [
    {
      "type": "email",
      "address": "user@example.com"
    }
  ],
  "options": {
    "format": "pdf",
    "subject": "周度销售报表",
    "body": "请查收本周销售报表"
  }
}
```

---

## Embed API

### 生成嵌入令牌

```http
POST /embed/token
Authorization: Bearer <token>
```

**请求体:**

```json
{
  "resourceType": "dashboard",
  "resourceId": "uuid",
  "expiresIn": 3600,
  "filters": {
    "region": "华东"
  },
  "permissions": ["view"]
}
```

**响应:**

```json
{
  "success": true,
  "data": {
    "token": "eyJhbGciOiJIUzI1NiIs...",
    "expiresAt": "2024-01-01T01:00:00Z"
  }
}
```

### 验证嵌入令牌

```http
POST /embed/verify
```

**请求体:**

```json
{
  "token": "eyJhbGciOiJIUzI1NiIs..."
}
```

### 嵌入式仪表板数据

```http
GET /embed/dashboards/{id}
X-Embed-Token: <embed_token>
```

### 嵌入式图表数据

```http
GET /embed/charts/{id}/data
X-Embed-Token: <embed_token>
```

---

## Admin API

### 获取用户列表

```http
GET /admin/users
Authorization: Bearer <token>
```

**需要权限:** `admin:users`

### 创建用户

```http
POST /admin/users
Authorization: Bearer <token>
```

**需要权限:** `admin:users`

**请求体:**

```json
{
  "email": "newuser@example.com",
  "username": "newuser",
  "password": "SecurePassword123!",
  "displayName": "新用户",
  "roles": ["viewer"]
}
```

### 更新用户

```http
PUT /admin/users/{id}
Authorization: Bearer <token>
```

**需要权限:** `admin:users`

### 删除用户

```http
DELETE /admin/users/{id}
Authorization: Bearer <token>
```

**需要权限:** `admin:users`

### 获取角色列表

```http
GET /admin/roles
Authorization: Bearer <token>
```

**需要权限:** `admin:roles`

### 创建角色

```http
POST /admin/roles
Authorization: Bearer <token>
```

**需要权限:** `admin:roles`

**请求体:**

```json
{
  "name": "report_manager",
  "displayName": "报表管理员",
  "description": "管理报表和调度任务",
  "permissions": [
    "report:view",
    "report:create",
    "report:edit",
    "report:delete"
  ]
}
```

### 获取系统设置

```http
GET /admin/settings
Authorization: Bearer <token>
```

**需要权限:** `admin:settings`

### 更新系统设置

```http
PUT /admin/settings
Authorization: Bearer <token>
```

**需要权限:** `admin:settings`

### 获取审计日志

```http
GET /admin/audit
Authorization: Bearer <token>
```

**需要权限:** `admin:audit`

**查询参数:**

| 参数 | 类型 | 说明 |
|------|------|------|
| `userId` | uuid | 按用户筛选 |
| `action` | string | 按操作类型筛选 |
| `startDate` | date | 开始日期 |
| `endDate` | date | 结束日期 |

---

## 错误码参考

### HTTP 状态码

| 状态码 | 说明 |
|--------|------|
| 200 | 成功 |
| 201 | 创建成功 |
| 204 | 删除成功（无内容） |
| 400 | 请求参数错误 |
| 401 | 未认证 |
| 403 | 无权限 |
| 404 | 资源不存在 |
| 409 | 资源冲突 |
| 422 | 业务逻辑错误 |
| 429 | 请求过于频繁 |
| 500 | 服务器内部错误 |
| 503 | 服务暂不可用 |

### 业务错误码

| 错误码 | 说明 |
|--------|------|
| `AUTH_INVALID_CREDENTIALS` | 用户名或密码错误 |
| `AUTH_TOKEN_EXPIRED` | 令牌已过期 |
| `AUTH_TOKEN_INVALID` | 令牌无效 |
| `AUTH_INSUFFICIENT_PERMISSIONS` | 权限不足 |
| `RESOURCE_NOT_FOUND` | 资源不存在 |
| `RESOURCE_ALREADY_EXISTS` | 资源已存在 |
| `VALIDATION_ERROR` | 参数验证失败 |
| `DATASOURCE_CONNECTION_FAILED` | 数据源连接失败 |
| `QUERY_EXECUTION_FAILED` | 查询执行失败 |
| `QUERY_TIMEOUT` | 查询超时 |
| `RATE_LIMIT_EXCEEDED` | 请求频率超限 |
| `SERVICE_UNAVAILABLE` | 服务暂不可用 |

---

## SDK 参考

详细的 SDK 使用文档请参考 [SDK 指南](./sdk-guide.md)。

---

## 相关文档

- [快速开始指南](./setup.md)
- [管理员配置指南](./admin-guide.md)
- [部署指南](./deployment.md)
- [SDK 指南](./sdk-guide.md)
