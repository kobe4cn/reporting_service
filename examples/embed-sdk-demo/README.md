# InsightFlow SDK 嵌入示例

这是一个演示如何在您的应用中使用 InsightFlow SDK 嵌入仪表板和图表的示例项目。

## 快速开始

```bash
# 安装依赖
npm install

# 启动开发服务器
npm run dev

# 访问 http://localhost:3001
```

## 目录结构

```
embed-sdk-demo/
├── src/
│   ├── main.tsx      # 应用入口
│   ├── App.tsx       # 主应用组件
│   └── index.css     # 样式文件
├── package.json
└── README.md
```

## 示例内容

### React 示例
- 嵌入式仪表板 (`InsightFlowDashboard`)
- 嵌入式图表 (`InsightFlowChart`)
- 交互事件处理

### Vanilla JS 示例
- CDN 引入方式
- UMD/ESM 模块使用
- npm 安装方式

### 高级配置
- 主题自定义
- 行级安全 (RLS)
- 白标配置
- 事件处理

## 获取嵌入令牌

在生产环境中，您需要从后端获取嵌入令牌：

```typescript
// 后端 API
POST /api/v1/embed/tokens
{
  "resourceType": "dashboard",
  "resourceId": "dash-123",
  "permissions": ["view"],
  "expiresIn": 3600,
  "rls": {
    "enabled": true,
    "policies": [
      { "datasetId": "sales", "field": "region", "value": "APAC" }
    ]
  }
}

// 响应
{
  "token": "eyJhbGciOiJIUzI1NiIs...",
  "expiresAt": "2024-01-01T12:00:00Z"
}
```

## 了解更多

- [SDK 完整文档](../../bi-platform/docs/sdk-guide.md)
- [API 参考](../../bi-platform/docs/api-reference.md)
- [示例画廊](https://insightflow.example.com/examples)
