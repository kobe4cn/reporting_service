# InsightFlow BI v0.1.0 发布公告

我们非常高兴地宣布 **InsightFlow BI 平台 v0.1.0** 正式发布！

这是 InsightFlow 的首个公开版本，提供了企业级 BI 分析平台的核心功能。

---

## 功能亮点

### 多数据源支持

连接您的所有数据！InsightFlow 支持 10+ 种数据源类型：

| 类型 | 支持程度 |
|------|----------|
| PostgreSQL | 完整支持 |
| MySQL | 完整支持 |
| ClickHouse | 完整支持 |
| SQL Server | 完整支持 |
| Snowflake | 完整支持 |
| BigQuery | 完整支持 |
| Oracle | 基础支持 |
| 文件 (CSV/JSON/Excel) | 完整支持 |
| REST API | 完整支持 |
| GraphQL | 完整支持 |

### 拖拽式仪表板

无需编码，通过直观的拖拽界面创建专业仪表板：

- 📊 28 种图表类型
- 🎨 自定义主题
- 📱 响应式布局
- 🔗 图表联动
- 📤 一键导出

### 自然语言查询

用自然语言探索数据，无需了解 SQL：

- "过去 30 天销售额最高的 10 个产品"
- "按地区统计本月新增客户数"
- "对比去年同期的收入增长率"

### 实时协作

让团队更高效地协作：

- 👥 灵活的分享机制
- 💬 评论和讨论
- 🔔 实时通知
- 📊 活动追踪

### 嵌入式 SDK

将分析能力嵌入您的应用：

```javascript
import { InsightFlowDashboard } from '@insightflow/embed-sdk';

<InsightFlowDashboard
  token="your-embed-token"
  dashboardId="dashboard-uuid"
  theme="light"
/>
```

---

## 快速开始

### Docker 部署

```bash
# 克隆仓库
git clone https://github.com/your-org/insightflow.git
cd insightflow

# 配置环境变量
cp .env.example .env
# 编辑 .env 文件设置必要的配置

# 启动服务
docker-compose up -d

# 访问
# 前端: http://localhost:3000
# API: http://localhost:8080
```

### 默认账户

- **邮箱**: admin@example.com
- **密码**: admin123

> ⚠️ 请在首次登录后立即修改默认密码！

---

## 系统要求

### 最低配置

- CPU: 4 核
- 内存: 8 GB
- 存储: 100 GB SSD

### 推荐配置

- CPU: 8 核
- 内存: 32 GB
- 存储: 500 GB SSD

### 浏览器支持

| 浏览器 | 最低版本 |
|--------|----------|
| Chrome | 90+ |
| Firefox | 88+ |
| Safari | 14+ |
| Edge | 90+ |

---

## 文档

| 文档 | 说明 |
|------|------|
| [快速开始](./setup.md) | 安装和配置指南 |
| [管理员指南](./admin-guide.md) | 系统管理配置 |
| [部署指南](./deployment.md) | 生产环境部署 |
| [API 参考](./api-reference.md) | REST API 文档 |
| [SDK 指南](./sdk-guide.md) | 嵌入式 SDK 使用 |

---

## 已知问题

1. **大数据集预览**: 超过 100 万行的数据在预览时可能较慢，建议使用 LIMIT 限制

2. **WebSocket 重连**: 网络切换后协作功能可能需要刷新页面

3. **GraphQL 复杂 Schema**: 某些深层嵌套的 GraphQL Schema 内省可能不完整

4. **Safari 拖拽**: Safari 浏览器中某些拖拽操作可能不够流畅

---

## 反馈和支持

- **GitHub Issues**: [报告问题](https://github.com/your-org/insightflow/issues)
- **讨论区**: [功能建议](https://github.com/your-org/insightflow/discussions)
- **邮件**: support@insightflow.io

---

## 下一版本预告 (v0.2.0)

我们正在积极开发以下功能：

- 🔄 ETL 可视化编辑器
- 📈 预测分析和 What-If 分析
- 📚 数据目录和数据治理
- 📱 移动端原生应用
- 🏢 多租户增强

---

## 致谢

感谢所有为 InsightFlow 做出贡献的开发者！

特别感谢以下开源项目：

- [Rust](https://www.rust-lang.org/) - 高性能系统编程语言
- [Axum](https://github.com/tokio-rs/axum) - Rust Web 框架
- [React](https://react.dev/) - UI 库
- [Cloudscape](https://cloudscape.design/) - AWS 设计系统
- [ECharts](https://echarts.apache.org/) - 可视化图表库
- [dnd-kit](https://dndkit.com/) - 拖拽库

---

**InsightFlow Team**

2026-01-13
