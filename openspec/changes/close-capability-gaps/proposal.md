# Proposal: Close Capability Gaps

## Change ID
`close-capability-gaps`

## Summary

基于 gap-analysis.md 差距分析报告，本提案旨在系统性地补齐 InsightFlow BI 平台当前实现与设计目标之间的能力差距。通过分阶段实施，将平台能力从当前约 60% 提升至 95%+ 的目标覆盖率。

## Background

### 当前实现状态

根据对前后端代码的全面分析：

**前端 (已完成)**:
- 36 种图表类型（覆盖率 72%）
- 完整的仪表板编辑器（拖拽、钻取、联动）
- NLQ/AI Copilot 界面和服务层
- 实时流数据组件和 Hooks
- 9 个页面，8 个服务，142 个 Hooks

**后端 (部分完成)**:
- 17 个微服务架构
- NLQ 服务 80% 完成
- 数据源连接器仅支持 PostgreSQL/MySQL
- 认证服务仅 30% 完成
- 协作服务框架完成但需集成
- 嵌入式服务框架完成

### 关键差距

| 差距项 | 优先级 | 当前状态 | 目标状态 |
|--------|--------|----------|----------|
| 数据源连接器 | P0 | 2 种 | 10+ 种 |
| 可视化建模 UI | P0 | 无 | 完整 ER 图编辑器 |
| NLQ 后端集成 | P0 | 框架有 | 端到端打通 |
| 协作功能 UI | P1 | 无 | 完整协作界面 |
| 嵌入式 SDK | P1 | 后端有 | 前端 SDK 完整 |
| SQL 编辑器 | P1 | 无 | 完整 IDE 体验 |
| 实时流后端 | P1 | 75% | 100% |
| 认证服务 | P0 | 30% | 100% |

## Goals

1. **数据连接能力**: 支持 10+ 种数据源，包括列式数据库和云数仓
2. **可视化建模**: 提供拖拽式 ER 图数据建模界面
3. **NLQ/AI 能力**: 端到端打通 Text-to-SQL，达到 ≥85% 准确率
4. **协作能力**: 完整的分享、评论、通知功能
5. **嵌入式能力**: 提供完整的前端 SDK 供第三方集成
6. **实时分析**: 完整的 Kafka/WebSocket 流处理能力
7. **数据治理**: 数据质量、血缘、合规的完整 UI

## Non-Goals

- 移动端原生应用（本期仅 Web 响应式）
- 自建 LLM 模型（使用第三方 API）
- 数据湖集成（后续规划）
- 多语言国际化（本期仅中英文）

## Approach

### 实施阶段

#### Phase A: 核心能力补齐 (4 周)

**A1. 认证服务完善**
- 完成用户认证流程
- OAuth2/OIDC 集成
- RBAC 权限完善

**A2. 数据源连接器扩展**
- ClickHouse 连接器
- SQL Server 连接器
- Snowflake 连接器
- BigQuery 连接器

**A3. NLQ 端到端集成**
- 前后端 API 对接
- LLM 提供商配置
- 智能洞察生成

#### Phase B: 数据建模与编辑器 (3 周)

**B1. 可视化建模 UI**
- ER 图拖拽编辑器
- 关系配置界面
- 计算字段编辑器

**B2. SQL 编辑器**
- Monaco Editor 集成
- 语法高亮和自动补全
- 查询历史和保存

#### Phase C: 协作与分享 (2 周)

**C1. 协作功能 UI**
- 分享对话框
- 评论系统界面
- 通知中心

**C2. 权限管理 UI**
- 角色管理界面
- 资源权限配置

#### Phase D: 嵌入式分析 (2 周)

**D1. 前端 SDK**
- React 组件 SDK
- 嵌入式仪表板
- 配置和主题定制

**D2. SDK 文档和示例**
- API 文档
- 集成示例

#### Phase E: 实时流与数据治理 (2 周)

**E1. 实时流完善**
- Kafka 连接器完善
- 流处理 UI 管理

**E2. 数据治理 UI**
- 数据目录界面
- 血缘可视化
- 质量仪表板

## Spec Deltas

本提案包含以下规格变更：

1. `specs/datasource-connectors/spec.md` - 数据源连接器扩展
2. `specs/visual-modeling/spec.md` - 可视化建模能力
3. `specs/nlq-ai-integration/spec.md` - NLQ/AI 端到端集成
4. `specs/collaboration/spec.md` - 协作功能
5. `specs/embedded-analytics/spec.md` - 嵌入式分析 SDK
6. `specs/realtime-streaming/spec.md` - 实时流处理
7. `specs/data-quality-governance/spec.md` - 数据质量与治理
8. `specs/sql-editor/spec.md` - SQL 编辑器

## Risks and Mitigations

| 风险 | 影响 | 缓解措施 |
|------|------|----------|
| LLM API 延迟 | 用户体验 | 流式响应 + 缓存 |
| 连接器兼容性 | 功能可用性 | 分阶段发布 + 回退机制 |
| 嵌入式安全 | 数据安全 | JWT + 域名白名单 |
| 实时流性能 | 系统稳定 | 背压控制 + 限流 |

## Success Criteria

1. 数据源连接器数量达到 10+
2. NLQ 准确率达到 ≥85%
3. 协作功能用户测试满意度 ≥4.0/5.0
4. 嵌入式 SDK 集成时间 <1 天
5. 实时流延迟 <100ms (p99)
6. Power BI 功能覆盖率达到 ≥80%

## Timeline

| 阶段 | 内容 | 持续时间 | 预计完成 |
|------|------|----------|----------|
| Phase A | 核心能力 | 4 周 | Week 4 |
| Phase B | 建模与编辑器 | 3 周 | Week 7 |
| Phase C | 协作与分享 | 2 周 | Week 9 |
| Phase D | 嵌入式分析 | 2 周 | Week 11 |
| Phase E | 实时与治理 | 2 周 | Week 13 |

总计: 13 周

## Related Changes

- `create-bi-platform` - 原始平台创建提案
