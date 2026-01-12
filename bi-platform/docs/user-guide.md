# InsightFlow BI 平台 - 使用手册

## API 概览

所有 API 通过 API Gateway 访问，基础 URL：`http://localhost:8000/api/v1`

### 认证

大多数 API 需要 JWT Token 认证：

```http
Authorization: Bearer <your-jwt-token>
```

获取 Token：

```http
POST /api/v1/auth/login
Content-Type: application/json

{
  "email": "user@example.com",
  "password": "your-password"
}
```

响应：

```json
{
  "access_token": "eyJ...",
  "refresh_token": "eyJ...",
  "expires_in": 3600
}
```

## 租户管理

### 创建租户

```http
POST /api/v1/tenants
Content-Type: application/json

{
  "name": "My Company",
  "slug": "my-company",
  "plan": "professional",
  "settings": {
    "timezone": "Asia/Shanghai",
    "locale": "zh-CN"
  }
}
```

### 获取租户列表

```http
GET /api/v1/tenants
```

### 更新租户

```http
PUT /api/v1/tenants/{tenant_id}
Content-Type: application/json

{
  "name": "Updated Company Name",
  "settings": {
    "timezone": "UTC"
  }
}
```

## 用户管理

### 创建用户

```http
POST /api/v1/tenants/{tenant_id}/users
Content-Type: application/json

{
  "email": "newuser@example.com",
  "name": "New User",
  "role": "analyst",
  "password": "secure-password"
}
```

### 获取用户列表

```http
GET /api/v1/tenants/{tenant_id}/users
```

## 数据源管理

### 添加数据源

```http
POST /api/v1/datasources
Content-Type: application/json

{
  "name": "Production Database",
  "type": "postgresql",
  "connection": {
    "host": "db.example.com",
    "port": 5432,
    "database": "analytics",
    "username": "readonly",
    "password": "password"
  },
  "ssl_mode": "require"
}
```

### 测试连接

```http
POST /api/v1/datasources/{datasource_id}/test
```

### 同步元数据

```http
POST /api/v1/datasources/{datasource_id}/sync
```

## 数据建模

### 创建数据集

```http
POST /api/v1/datasets
Content-Type: application/json

{
  "name": "Sales Analysis",
  "datasource_id": "ds-123",
  "tables": [
    {
      "name": "orders",
      "alias": "o"
    },
    {
      "name": "customers",
      "alias": "c"
    }
  ],
  "joins": [
    {
      "left_table": "orders",
      "right_table": "customers",
      "type": "left",
      "condition": "o.customer_id = c.id"
    }
  ],
  "dimensions": [
    {
      "name": "order_date",
      "expression": "DATE(o.created_at)",
      "type": "date"
    },
    {
      "name": "customer_name",
      "expression": "c.name",
      "type": "string"
    }
  ],
  "measures": [
    {
      "name": "total_sales",
      "expression": "SUM(o.amount)",
      "type": "currency",
      "aggregation": "sum"
    },
    {
      "name": "order_count",
      "expression": "COUNT(*)",
      "type": "number",
      "aggregation": "count"
    }
  ]
}
```

### 获取数据集架构

```http
GET /api/v1/datasets/{dataset_id}/schema
```

## 查询执行

### 执行查询

```http
POST /api/v1/query
Content-Type: application/json

{
  "dataset_id": "dataset-123",
  "dimensions": ["order_date", "customer_name"],
  "measures": ["total_sales", "order_count"],
  "filters": [
    {
      "dimension": "order_date",
      "operator": "between",
      "values": ["2024-01-01", "2024-12-31"]
    }
  ],
  "sort": [
    {
      "field": "total_sales",
      "direction": "desc"
    }
  ],
  "limit": 100
}
```

响应：

```json
{
  "columns": [
    {"name": "order_date", "type": "date"},
    {"name": "customer_name", "type": "string"},
    {"name": "total_sales", "type": "number"},
    {"name": "order_count", "type": "number"}
  ],
  "rows": [
    ["2024-01-15", "Acme Corp", 15000.00, 5],
    ["2024-01-14", "TechStart", 12500.00, 3]
  ],
  "total_rows": 250,
  "execution_time_ms": 45
}
```

## 可视化

### 创建图表

```http
POST /api/v1/charts
Content-Type: application/json

{
  "name": "Monthly Sales Trend",
  "type": "line",
  "dataset_id": "dataset-123",
  "config": {
    "x_axis": "order_date",
    "y_axis": ["total_sales"],
    "series_by": "customer_name",
    "aggregation": "month"
  },
  "style": {
    "colors": ["#5470c6", "#91cc75", "#fac858"],
    "show_legend": true,
    "show_labels": false
  }
}
```

### 创建仪表板

```http
POST /api/v1/dashboards
Content-Type: application/json

{
  "name": "Sales Overview",
  "description": "Company-wide sales metrics",
  "layout": {
    "columns": 12,
    "row_height": 100
  },
  "widgets": [
    {
      "id": "w1",
      "chart_id": "chart-123",
      "position": {"x": 0, "y": 0, "w": 6, "h": 3}
    },
    {
      "id": "w2",
      "chart_id": "chart-456",
      "position": {"x": 6, "y": 0, "w": 6, "h": 3}
    }
  ]
}
```

## 自然语言查询

### 执行 NL 查询

```http
POST /api/v1/nlq
Content-Type: application/json

{
  "question": "去年销售额最高的前10个客户是谁？",
  "dataset_id": "dataset-123",
  "options": {
    "include_explanation": true,
    "include_visualization_suggestion": true,
    "enable_follow_up": true
  }
}
```

响应：

```json
{
  "sql": "SELECT customer_name, SUM(amount) as total_sales FROM orders WHERE YEAR(created_at) = 2023 GROUP BY customer_name ORDER BY total_sales DESC LIMIT 10",
  "confidence": 0.95,
  "interpretation": "查找2023年销售额最高的前10个客户",
  "explanation": "我理解您想要查看去年销售业绩最好的客户...",
  "visualization_suggestion": {
    "type": "bar",
    "config": {
      "x_axis": "customer_name",
      "y_axis": "total_sales"
    }
  },
  "follow_up_questions": [
    "这些客户的订单数量是多少？",
    "与前年相比增长了多少？"
  ]
}
```

## 报表

### 创建报表模板

```http
POST /api/v1/reports/templates
Content-Type: application/json

{
  "name": "Weekly Sales Report",
  "format": "pdf",
  "components": [
    {
      "type": "header",
      "content": "Weekly Sales Report - {{date_range}}"
    },
    {
      "type": "chart",
      "chart_id": "chart-123"
    },
    {
      "type": "table",
      "query": {
        "dataset_id": "dataset-123",
        "dimensions": ["product_name"],
        "measures": ["total_sales", "quantity"]
      }
    }
  ]
}
```

### 调度报表

```http
POST /api/v1/reports/schedules
Content-Type: application/json

{
  "template_id": "template-123",
  "schedule": {
    "type": "cron",
    "expression": "0 9 * * MON"
  },
  "distribution": {
    "type": "email",
    "recipients": ["team@example.com"],
    "subject": "Weekly Sales Report"
  }
}
```

## 数据治理

### 添加数据资产

```http
POST /api/v1/catalog/assets
Content-Type: application/json

{
  "name": "orders",
  "type": "table",
  "datasource_id": "ds-123",
  "description": "Customer orders table",
  "owner": "data-team",
  "tags": ["sales", "core"],
  "classification": {
    "sensitivity": "internal",
    "pii": false
  }
}
```

### 查看数据血缘

```http
GET /api/v1/lineage/upstream/{asset_id}?depth=3
```

### 创建访问策略

```http
POST /api/v1/policies
Content-Type: application/json

{
  "name": "Finance Data Access",
  "description": "Restrict access to financial data",
  "rules": [
    {
      "resource_type": "dataset",
      "resource_pattern": "finance_*",
      "actions": ["read"],
      "conditions": {
        "roles": ["finance_analyst", "admin"]
      }
    }
  ],
  "data_masking": {
    "fields": ["salary", "account_number"],
    "method": "partial_mask"
  }
}
```

## 错误处理

所有 API 错误返回统一格式：

```json
{
  "error": {
    "code": "VALIDATION_ERROR",
    "message": "Invalid request parameters",
    "details": [
      {"field": "email", "message": "Invalid email format"}
    ]
  }
}
```

常见错误码：

| 代码 | HTTP 状态 | 说明 |
|------|-----------|------|
| UNAUTHORIZED | 401 | 未认证 |
| FORBIDDEN | 403 | 无权限 |
| NOT_FOUND | 404 | 资源不存在 |
| VALIDATION_ERROR | 400 | 参数验证失败 |
| INTERNAL_ERROR | 500 | 服务器内部错误 |

## 分页

列表 API 支持分页：

```http
GET /api/v1/datasets?page=1&page_size=20
```

响应包含分页信息：

```json
{
  "data": [...],
  "pagination": {
    "page": 1,
    "page_size": 20,
    "total": 150,
    "total_pages": 8
  }
}
```

## WebSocket 实时更新

连接实时数据流：

```javascript
const ws = new WebSocket('ws://localhost:8000/ws/stream');

ws.onmessage = (event) => {
  const data = JSON.parse(event.data);
  console.log('Received:', data);
};

// 订阅仪表板更新
ws.send(JSON.stringify({
  type: 'subscribe',
  channel: 'dashboard',
  dashboard_id: 'dashboard-123'
}));
```
