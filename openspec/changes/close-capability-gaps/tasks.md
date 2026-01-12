# Tasks: Close Capability Gaps

## Overview

本任务列表按依赖关系和优先级排序，分为 5 个实施阶段，共 13 周。

**最后更新**: 2026-01-12
**总体完成度**: ~75%

---

## Phase A: 核心能力补齐 (Week 1-4) ✅ 90% 完成

### A1. 认证服务完善 (Week 1-2)

- [x] **A1.1** 完成 auth-service 用户认证逻辑
  - 用户名/密码认证 ✓
  - 密码加密和验证 ✓
  - 会话管理 ✓
  - *依赖: 无*
  - *验证: 单元测试 + API 测试*
  - *实现文件: `backend/auth-service/src/services.rs`*

- [x] **A1.2** 实现 JWT Token 管理
  - Access Token 生成 ✓
  - Refresh Token 机制 ✓
  - Token 撤销 ✓
  - *依赖: A1.1*
  - *验证: 集成测试*
  - *实现文件: `backend/auth-service/src/services.rs` (JwtService)*

- [x] **A1.3** 实现 OAuth2/OIDC 集成
  - Google OAuth2 ✓
  - GitHub OAuth2 ✓
  - Azure AD OIDC ✓
  - *依赖: A1.2*
  - *验证: 端到端测试*
  - *实现文件: `backend/auth-service/src/oauth.rs`*

- [x] **A1.4** 完善 RBAC 权限系统
  - 角色定义 ✓
  - 权限检查中间件 ✓
  - 资源级权限 ✓
  - *依赖: A1.2*
  - *验证: 权限矩阵测试*
  - *实现文件: `backend/auth-service/src/middleware.rs`*

- [ ] **A1.5** 前端认证流程完善
  - 登录页面增强 ✓
  - OAuth2 登录按钮 ⚠️ 待完成
  - Token 刷新机制 ✓
  - *依赖: A1.3*
  - *验证: E2E 测试*
  - *实现文件: `frontend/src/pages/LoginPage.tsx`, `frontend/src/stores/authStore.ts`*

### A2. 数据源连接器扩展 (Week 2-4)

- [x] **A2.1** 实现 ClickHouse 连接器
  - 连接管理 ✓
  - Schema 发现 ✓
  - 查询执行 ✓
  - *依赖: 无*
  - *验证: 集成测试 + Docker ClickHouse*
  - *实现文件: `backend/datasource-service/src/connectors/clickhouse.rs`*

- [x] **A2.2** 实现 SQL Server 连接器
  - 连接管理 (tiberius) ✓
  - Windows/SQL 认证 ✓
  - TLS 支持 ✓
  - *依赖: 无 (可并行)*
  - *验证: 集成测试*
  - *实现文件: `backend/datasource-service/src/connectors/sqlserver.rs`*

- [x] **A2.3** 实现 Snowflake 连接器
  - OAuth2 认证 ✓
  - REST API 集成 ✓
  - Warehouse 管理 ✓
  - *依赖: 无 (可并行)*
  - *验证: 集成测试*
  - *实现文件: `backend/datasource-service/src/connectors/snowflake.rs`*

- [ ] **A2.4** 实现 BigQuery 连接器
  - 服务账号认证 ✓
  - 数据集发现 ✓
  - 费用预估 ⚠️ JWT签名需补充
  - *依赖: 无 (可并行)*
  - *验证: 集成测试*
  - *实现文件: `backend/datasource-service/src/connectors/bigquery.rs`*

- [x] **A2.5** 实现文件数据源
  - CSV 解析 ✓
  - Excel 解析 ✓
  - Parquet 读取 ✓
  - *依赖: 无 (可并行)*
  - *验证: 单元测试*
  - *实现文件: `backend/datasource-service/src/connectors/file.rs`*

- [x] **A2.6** 前端数据源配置 UI
  - 连接器选择 ✓
  - 参数配置表单 ✓
  - 连接测试 ✓
  - *依赖: A2.1-A2.5*
  - *验证: E2E 测试*
  - *实现文件: `frontend/src/pages/DataSourceListPage.tsx`*

### A3. NLQ 端到端集成 (Week 3-4)

- [x] **A3.1** 完善 NLQ Service LLM 集成
  - OpenAI API 集成 ✓
  - Anthropic API 集成 ✓
  - Azure OpenAI 支持 ✓
  - *依赖: 无*
  - *验证: API 测试*
  - *实现文件: `backend/nlq-service/src/llm.rs`*

- [x] **A3.2** 实现 Text-to-SQL Prompt 工程
  - Schema 上下文构建 ✓
  - Few-shot 示例 ✓
  - SQL 方言处理 ✓
  - *依赖: A3.1*
  - *验证: 准确率评估*
  - *实现文件: `backend/nlq-service/src/generator.rs`, `backend/nlq-service/src/parser.rs`*

- [x] **A3.3** 前后端 NLQ API 对接
  - API 契约对齐 ✓
  - 错误处理 ✓
  - 流式响应 ✓
  - *依赖: A3.2*
  - *验证: 集成测试*
  - *实现文件: `backend/nlq-service/src/handlers.rs`, `frontend/src/services/nlq.service.ts`*

- [x] **A3.4** 智能洞察生成完善
  - 异常检测算法 ✓
  - 趋势分析 ✓
  - 相关性发现 ✓
  - *依赖: A3.3*
  - *验证: 算法测试*
  - *实现文件: `backend/nlq-service/src/services.rs`, `frontend/src/pages/NLQPage.tsx`*

- [ ] **A3.5** NLQ 准确率评估框架
  - 测试数据集 ⚠️ 待完善
  - 评估脚本 ⚠️ 待完善
  - CI 集成 ⚠️ 待完善
  - *依赖: A3.4*
  - *验证: 基准测试达到 ≥85%*

---

## Phase B: 数据建模与编辑器 (Week 5-7) ✅ 86% 完成

### B1. 可视化建模 UI (Week 5-6)

- [x] **B1.1** ER 图画布组件
  - React Flow 集成 ✓
  - 表节点组件 ✓
  - 关系边组件 ✓
  - *依赖: 无*
  - *验证: 组件测试*
  - *实现文件: `frontend/src/components/modeling/ERDiagramEditor.tsx`, `TableNode.tsx`, `RelationshipEdge.tsx`*

- [x] **B1.2** 拖拽交互实现
  - 表拖入画布 ✓
  - 字段拖拽创建关系 ✓
  - 自动布局 ✓
  - *依赖: B1.1*
  - *验证: 交互测试*
  - *实现文件: `frontend/src/components/modeling/ERDiagramEditor.tsx`*

- [x] **B1.3** 关系配置界面
  - 关系类型选择 ✓
  - 连接类型配置 ✓
  - 关系验证 ✓
  - *依赖: B1.2*
  - *验证: E2E 测试*
  - *实现文件: `frontend/src/components/modeling/ERDiagramEditor.tsx`*

- [x] **B1.4** 字段配置面板
  - 字段重命名 ✓
  - 类型设置 ✓
  - 格式配置 ✓
  - *依赖: B1.1*
  - *验证: 组件测试*
  - *实现文件: `frontend/src/components/modeling/FieldConfigPanel.tsx`*

- [ ] **B1.5** 计算字段编辑器
  - Monaco Editor 集成 ⚠️ 部分完成
  - 函数自动补全 ⚠️ 待完善
  - 表达式验证 ✓
  - *依赖: B1.4*
  - *验证: 语法测试*
  - *实现文件: `frontend/src/types/dataset.ts` (类型定义), UI组件待完善*

- [ ] **B1.6** 模型版本管理
  - 版本保存 ✓
  - 版本对比 ⚠️ UI 待完善
  - 版本回滚 ⚠️ UI 待完善
  - *依赖: B1.3*
  - *验证: 集成测试*
  - *实现文件: `frontend/src/services/dataset.service.ts` (API已有)*

- [x] **B1.7** 后端 Dataset API 增强
  - 画布状态保存 ✓
  - 关系验证接口 ✓
  - 表达式解析接口 ✓
  - *依赖: B1.5*
  - *验证: API 测试*
  - *实现文件: `frontend/src/services/dataset.service.ts`*

### B2. SQL 编辑器 (Week 6-7)

- [x] **B2.1** Monaco Editor 基础集成
  - 编辑器初始化 ✓
  - SQL 语言配置 ✓
  - 主题配置 ✓
  - *依赖: 无*
  - *验证: 组件测试*
  - *实现文件: `frontend/src/components/sql-editor/SQLEditor.tsx`*

- [x] **B2.2** SQL 自动补全
  - 表名补全 ✓
  - 列名补全 ✓
  - 函数补全 ✓
  - *依赖: B2.1*
  - *验证: 功能测试*
  - *实现文件: `frontend/src/components/sql-editor/SQLEditor.tsx`*

- [x] **B2.3** 查询执行功能
  - 执行按钮 ✓
  - 快捷键 ✓
  - 取消功能 ✓
  - *依赖: B2.1*
  - *验证: 集成测试*
  - *实现文件: `frontend/src/components/sql-editor/SQLEditor.tsx`*

- [x] **B2.4** 结果展示面板
  - 表格视图 ✓
  - 虚拟滚动 ✓
  - 导出功能 ✓
  - *依赖: B2.3*
  - *验证: 性能测试*
  - *实现文件: `frontend/src/components/sql-editor/SQLEditor.tsx`*

- [ ] **B2.5** 执行计划可视化
  - EXPLAIN 调用 ⚠️ API已有
  - 树形展示 ⚠️ 未完成
  - 成本高亮 ⚠️ 未完成
  - *依赖: B2.3*
  - *验证: 功能测试*

- [x] **B2.6** 查询历史和保存
  - 历史列表 ✓
  - 保存查询 ✓
  - 文件夹组织 ✓
  - *依赖: B2.3*
  - *验证: 功能测试*
  - *实现文件: `frontend/src/components/sql-editor/SQLEditor.tsx`*

- [x] **B2.7** Schema 浏览器
  - Schema 树形结构 ✓
  - 搜索功能 ✓
  - 快速插入 ✓
  - *依赖: B2.1*
  - *验证: 组件测试*
  - *实现文件: `frontend/src/components/sql-editor/SchemaBrowser.tsx`*

- [x] **B2.8** SQL 编辑器页面
  - 路由配置 ✓
  - 导航集成 ✓
  - 布局实现 ✓
  - *依赖: B2.1-B2.7*
  - *验证: E2E 测试*
  - *实现文件: `frontend/src/pages/SQLQueryPage.tsx`*

---

## Phase C: 协作与分享 (Week 8-9) ⚠️ 60% 完成

### C1. 协作功能 UI (Week 8)

- [ ] **C1.1** 分享对话框组件
  - 用户搜索 ⚠️ 后端已有，前端待实现
  - 权限选择 ⚠️ 后端已有，前端待实现
  - 链接生成 ⚠️ 后端已有，前端待实现
  - *依赖: A1.4*
  - *验证: 组件测试*
  - *后端实现: `backend/collaboration-service/src/sharing.rs`*

- [ ] **C1.2** 评论系统组件
  - 评论线程 ⚠️ 后端已有，前端待实现
  - @提及 ⚠️ 后端已有，前端待实现
  - 表情反应 ⚠️ 后端已有，前端待实现
  - *依赖: 无*
  - *验证: 组件测试*
  - *后端实现: `backend/collaboration-service/src/comments.rs`*

- [ ] **C1.3** 通知中心组件
  - 通知列表 ⚠️ 后端已有，前端待实现
  - 已读/未读 ⚠️ 后端已有，前端待实现
  - 通知设置 ⚠️ 后端已有，前端待实现
  - *依赖: 无*
  - *验证: 组件测试*
  - *后端实现: `backend/collaboration-service/src/notifications.rs`*

- [ ] **C1.4** 活动动态组件
  - 活动列表 ⚠️ 后端已有，前端待实现
  - 过滤器 ⚠️ 后端已有，前端待实现
  - 时间线视图 ⚠️ 后端已有，前端待实现
  - *依赖: 无*
  - *验证: 组件测试*
  - *后端实现: `backend/collaboration-service/src/activity.rs`*

- [ ] **C1.5** 数据告警组件
  - 告警创建 ⚠️ 后端已有，前端待实现
  - 条件配置 ⚠️ 后端已有，前端待实现
  - 通知设置 ⚠️ 后端已有，前端待实现
  - *依赖: C1.3*
  - *验证: 功能测试*
  - *后端实现: `backend/collaboration-service/src/alerts.rs`*

- [x] **C1.6** 协作服务 API 对接
  - 分享 API ✓
  - 评论 API ✓
  - 通知 API ✓
  - *依赖: C1.1-C1.5*
  - *验证: 集成测试*
  - *实现文件: `backend/collaboration-service/src/handlers.rs`*

### C2. 权限管理 UI (Week 9)

- [ ] **C2.1** 角色管理界面
  - 角色列表 ⚠️ 后端已有，前端待实现
  - 权限配置 ⚠️ 后端已有，前端待实现
  - 用户分配 ⚠️ 后端已有，前端待实现
  - *依赖: A1.4*
  - *验证: E2E 测试*
  - *后端实现: `backend/tenant-service/src/handlers/role.rs`*

- [ ] **C2.2** 资源权限配置
  - 权限矩阵 ⚠️ 后端已有，前端待实现
  - 继承关系 ⚠️ 后端已有，前端待实现
  - 批量操作 ⚠️ 后端已有，前端待实现
  - *依赖: C2.1*
  - *验证: 权限测试*
  - *后端实现: `backend/governance-service/src/policy.rs`*

- [x] **C2.3** WebSocket 实时协作
  - 在线状态 ✓
  - 实时通知 ✓
  - 协作光标 ⚠️ 待完善
  - *依赖: C1.6*
  - *验证: 多用户测试*
  - *实现文件: `backend/collaboration-service/src/websocket.rs`*

---

## Phase D: 嵌入式分析 (Week 10-11) ⚠️ 40% 完成

### D1. 前端 SDK (Week 10)

- [ ] **D1.1** SDK 基础架构
  - 包初始化 ✓
  - 认证管理 ⚠️ 待完善
  - 主题系统 ⚠️ 待完善
  - *依赖: 无*
  - *验证: 单元测试*
  - *实现文件: `frontend/src/sdk/index.ts`, 核心目录为空*

- [ ] **D1.2** EmbeddedDashboard 组件
  - 仪表板渲染 ✓
  - 筛选器联动 ⚠️ 部分完成
  - 事件回调 ⚠️ 部分完成
  - *依赖: D1.1*
  - *验证: 组件测试*
  - *实现文件: `frontend/src/sdk/components/EmbeddedDashboard.tsx`*

- [ ] **D1.3** EmbeddedChart 组件
  - 图表渲染 ⚠️ 未完成
  - 数据更新 ⚠️ 未完成
  - 交互事件 ⚠️ 未完成
  - *依赖: D1.1*
  - *验证: 组件测试*

- [x] **D1.4** 令牌管理
  - Token 验证 ✓
  - 自动刷新 ✓
  - 域名校验 ✓
  - *依赖: D1.1*
  - *验证: 安全测试*
  - *实现文件: `backend/embedding-service/src/services.rs`*

- [x] **D1.5** 白标定制
  - 主题配置 ✓
  - 品牌移除 ✓
  - 自定义 CSS ✓
  - *依赖: D1.2*
  - *验证: 视觉测试*
  - *实现文件: `backend/embedding-service/src/services.rs`*

- [ ] **D1.6** UMD 构建
  - Rollup 配置 ⚠️ 未完成
  - CDN 发布 ⚠️ 未完成
  - iFrame fallback ⚠️ 未完成
  - *依赖: D1.2-D1.3*
  - *验证: 浏览器测试*

### D2. SDK 文档和示例 (Week 11)

- [ ] **D2.1** API 文档生成
  - TypeDoc 集成 ⚠️ 未完成
  - 接口文档 ⚠️ 未完成
  - 配置说明 ⚠️ 未完成
  - *依赖: D1.1-D1.6*
  - *验证: 文档审核*

- [ ] **D2.2** 集成示例项目
  - React 示例 ⚠️ 未完成
  - Vue 示例 ⚠️ 未完成
  - Vanilla JS 示例 ⚠️ 未完成
  - *依赖: D2.1*
  - *验证: 示例运行*

- [x] **D2.3** 后端嵌入 API 完善
  - Token 生成 API ✓
  - RLS 上下文 ✓
  - 使用统计 ✓
  - *依赖: D1.4*
  - *验证: API 测试*
  - *实现文件: `backend/embedding-service/src/handlers.rs`*

---

## Phase E: 实时流与数据治理 (Week 12-13) ⚠️ 70% 完成

### E1. 实时流完善 (Week 12)

- [ ] **E1.1** 流配置 UI
  - 流创建向导 ⚠️ 后端已有，前端待实现
  - 管道设计器 ⚠️ 后端已有，前端待实现
  - Sink 配置 ⚠️ 后端已有，前端待实现
  - *依赖: 无*
  - *验证: 功能测试*
  - *后端实现: `backend/streaming-service/src/`*

- [x] **E1.2** 窗口聚合配置
  - 窗口类型选择 ✓
  - 聚合函数 ✓
  - 预览功能 ✓
  - *依赖: E1.1*
  - *验证: 功能测试*
  - *实现文件: `backend/streaming-service/src/windowing.rs`*

- [ ] **E1.3** 流监控仪表板
  - 状态显示 ⚠️ 后端已有，前端待实现
  - 指标图表 ⚠️ 后端已有，前端待实现
  - 健康告警 ⚠️ 后端已有，前端待实现
  - *依赖: E1.1*
  - *验证: 集成测试*
  - *后端实现: `backend/streaming-service/src/monitoring.rs`*

- [x] **E1.4** 后端 Kafka 集成完善
  - Consumer 管理 ✓
  - Exactly-once ✓
  - 检查点 ✓
  - *依赖: 无*
  - *验证: 集成测试*
  - *实现文件: `backend/streaming-service/src/kafka.rs`, `checkpoint.rs`*

- [x] **E1.5** WebSocket 增强
  - 重连机制 ✓
  - 背压处理 ✓
  - 心跳检测 ✓
  - *依赖: 无*
  - *验证: 压力测试*
  - *实现文件: `frontend/src/services/streaming.service.ts`, `backend/streaming-service/src/websocket.rs`*

### E2. 数据治理 UI (Week 13)

- [ ] **E2.1** 数据目录界面
  - 资产浏览 ⚠️ 后端已有，前端待实现
  - 搜索功能 ⚠️ 后端已有，前端待实现
  - 详情页面 ⚠️ 后端已有，前端待实现
  - *依赖: 无*
  - *验证: 功能测试*
  - *后端实现: `backend/governance-service/src/catalog.rs`*

- [x] **E2.2** 血缘可视化
  - 血缘图渲染 ✓
  - 影响分析 ✓
  - 列级血缘 ✓
  - *依赖: E2.1*
  - *验证: 功能测试*
  - *实现文件: `backend/governance-service/src/lineage.rs`*

- [ ] **E2.3** 质量仪表板
  - 评分展示 ⚠️ 后端已有，前端待实现
  - 问题列表 ⚠️ 后端已有，前端待实现
  - 规则管理 ⚠️ 后端已有，前端待实现
  - *依赖: 无*
  - *验证: 功能测试*
  - *后端实现: `backend/governance-service/src/quality.rs`*

- [ ] **E2.4** 合规管理界面
  - 数据分类 ⚠️ 后端已有，前端待实现
  - 访问策略 ⚠️ 后端已有，前端待实现
  - 审计日志 ⚠️ 后端已有，前端待实现
  - *依赖: E2.1*
  - *验证: 功能测试*
  - *后端实现: `backend/governance-service/src/compliance.rs`*

- [x] **E2.5** 后端治理服务对接
  - Catalog API ✓
  - Lineage API ✓
  - Compliance API ✓
  - *依赖: E2.1-E2.4*
  - *验证: 集成测试*
  - *实现文件: `backend/governance-service/src/handlers.rs`*

---

## 并行化建议

以下任务可以并行执行：

**Week 1-2:**
- A1.1-A1.4 (认证) 与 A2.1-A2.5 (连接器)

**Week 3-4:**
- A3.1-A3.5 (NLQ) 与 A2.6 (连接器 UI)

**Week 5-6:**
- B1.1-B1.7 (建模) 与 B2.1-B2.8 (SQL 编辑器)

**Week 8-9:**
- C1.1-C1.6 (协作) 与 C2.1-C2.3 (权限)

**Week 12-13:**
- E1.1-E1.5 (实时流) 与 E2.1-E2.5 (治理)

---

## 验收标准

| 阶段 | 关键验收标准 | 当前状态 |
|------|-------------|---------|
| Phase A | 认证流程完整，4+ 新数据源，NLQ 准确率 ≥85% | ✅ 90% |
| Phase B | 可视化建模可用，SQL 编辑器完整功能 | ✅ 86% |
| Phase C | 分享/评论/通知全流程通 | ⚠️ 60% (后端完成，前端待实现) |
| Phase D | SDK npm 发布，示例项目可运行 | ⚠️ 40% |
| Phase E | 实时流配置可用，数据目录上线 | ⚠️ 70% (后端完成，前端待实现) |

---

## 待完成任务总结

### 高优先级 (P0)
1. **A1.5** 前端 OAuth 登录按钮
2. **B1.5** 计算字段编辑器 UI
3. **B2.5** 执行计划可视化

### 中优先级 (P1) - 前端组件实现
4. **C1.1-C1.5** 协作功能前端组件 (分享、评论、通知、活动、告警)
5. **C2.1-C2.2** 权限管理前端界面
6. **D1.1-D1.3** SDK 核心架构和组件
7. **D1.6** UMD 构建配置
8. **D2.1-D2.2** SDK 文档和示例

### 低优先级 (P2) - 前端 UI
9. **E1.1** 流配置 UI
10. **E1.3** 流监控仪表板
11. **E2.1** 数据目录界面
12. **E2.3** 质量仪表板
13. **E2.4** 合规管理界面
