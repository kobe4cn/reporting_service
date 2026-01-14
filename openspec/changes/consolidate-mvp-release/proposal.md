# Proposal: Consolidate MVP Release

## Change ID
`consolidate-mvp-release`

## Summary

整合 `create-bi-platform` 和 `close-capability-gaps` 两个变更的未完成任务，结合项目分析报告识别的差距，制定一个统一的 MVP 发布实施计划。目标是在 **6 周内** 完成所有阻断项，达到可交付的 MVP 状态。

## Motivation

### 当前状态

两个已有变更的完成情况：

| 变更 | 完成度 | 已完成/总数 |
|------|--------|-------------|
| create-bi-platform | 64% | 222/347 |
| close-capability-gaps | 59% | 35/59 |
| **合计** | **63%** | **257/406** |

### 问题分析

1. **分散的任务管理**：两个变更存在任务重叠和依赖关系不清晰
2. **前后端不平衡**：后端服务 85% 完成，前端仅 70%，协作/治理模块前端严重滞后
3. **阻断项未解决**：REST API 连接器（0%）、嵌入式 SDK（40%）阻断关键使用场景
4. **质量保证不足**：测试覆盖率 40%，低于目标 80%

### 行业差距

对标 PowerBI/Tableau/Looker 的核心差距：

| 优先级 | 差距项 | 当前状态 | 影响 |
|--------|--------|----------|------|
| P0 | REST/GraphQL 数据源 | 0% | 阻断企业 API 集成 |
| P0 | 协作功能前端 | 后端 100%, 前端 40% | 无法分享/评论 |
| P0 | 嵌入式 SDK | 40% | 无法嵌入第三方应用 |
| P0 | 权限管理 UI | 后端 100%, 前端 30% | 管理员无法配置 |
| P1 | 预测分析 | 30% | 竞争力不足 |
| P1 | ETL 可视化 | 30% | 数据准备能力弱 |

## Proposed Solution

### 目标

1. **6 周内达到 MVP 发布标准**
2. **消除所有 P0 阻断项**
3. **测试覆盖率提升至 60%**
4. **完成核心文档**

### 实施策略

采用 **Sprint 驱动** 的开发模式，每个 Sprint 2 周：

```
Sprint 1 (Week 1-2): 协作与权限前端
Sprint 2 (Week 3-4): 数据源连接器 + SDK
Sprint 3 (Week 5-6): 质量保证 + 文档
```

### 范围定义

**包含（In Scope）**：
- P0 阻断项全部完成
- P1 功能的核心部分（预测分析基础、ETL 基础节点）
- 测试覆盖率提升
- 核心用户文档

**排除（Out of Scope）**：
- P2 增强功能（国际化、自定义可视化插件）
- Kubernetes/Terraform 生产部署
- 性能优化的高级特性

## Impact Analysis

### 代码变更

| 目录 | 变更类型 | 预估 LoC |
|------|----------|----------|
| frontend/src/components/collaboration/ | 新增 | ~1500 |
| frontend/src/components/permissions/ | 新增 | ~800 |
| frontend/src/sdk/ | 完善 | ~1200 |
| backend/datasource-service/src/connectors/ | 新增 | ~1500 |
| frontend/src/components/etl/ | 完善 | ~600 |
| **总计** | | **~5600** |

### 风险评估

| 风险 | 可能性 | 影响 | 缓解措施 |
|------|--------|------|----------|
| REST 连接器认证复杂度 | 中 | 高 | 先实现 Basic/API Key，OAuth2 后续迭代 |
| SDK 浏览器兼容性 | 低 | 中 | 优先支持现代浏览器，IE 不支持 |
| 测试覆盖率目标 | 中 | 中 | 优先核心流程，边缘场景后续补充 |
| 前端组件复用性 | 低 | 低 | 使用 Cloudscape 组件库 |

## Success Criteria

### 功能验收

- [ ] 协作功能：分享/评论/通知全流程可用
- [ ] 权限管理：角色配置和资源授权可操作
- [ ] REST 连接器：支持 Basic Auth 和 API Key
- [ ] 嵌入式 SDK：npm 发布，示例项目可运行
- [ ] ETL：基础节点（过滤、映射、聚合）可用

### 质量验收

- [ ] 后端测试覆盖率 ≥ 60%
- [ ] 前端测试覆盖率 ≥ 50%
- [ ] E2E 测试覆盖 5 个核心流程
- [ ] 0 个严重 (Critical) 安全漏洞

### 文档验收

- [ ] API 文档（OpenAPI）发布
- [ ] 用户快速入门指南
- [ ] SDK 集成文档

## Dependencies

### 内部依赖

- create-bi-platform Phase 2.3（权限服务后端）✅ 已完成
- close-capability-gaps Phase A1（认证服务）✅ 已完成
- close-capability-gaps Phase B2（SQL 编辑器）✅ 已完成

### 外部依赖

- OpenAI/Anthropic API（NLQ 功能）✅ 已集成
- Cloudscape Design System（前端 UI）✅ 已集成
- ECharts（图表库）✅ 已集成

## Alternatives Considered

### Alternative 1: 继续分散执行两个变更

**优点**：无需重新规划
**缺点**：任务优先级不清晰，可能延迟 MVP 发布
**结论**：不采用

### Alternative 2: 仅完成 P0 阻断项

**优点**：最小工作量
**缺点**：产品竞争力不足，用户体验差
**结论**：不采用

### Alternative 3: 延长至 8 周包含所有 P1 功能（当前方案）

**优点**：产品功能更完整
**缺点**：发布时间延后
**结论**：备选方案，如资源充足可考虑

## Timeline

```
Week 1-2 (Sprint 1): 协作与权限
├── 协作前端组件（分享、评论、通知）
├── 权限管理 UI（角色、资源授权）
└── 单元测试补充

Week 3-4 (Sprint 2): 连接器与 SDK
├── REST API 数据源连接器
├── 嵌入式 SDK 完善
├── SDK 文档和示例
└── 集成测试

Week 5-6 (Sprint 3): 质量与文档
├── E2E 测试
├── 性能测试
├── API 文档生成
├── 用户指南
└── MVP 发布准备
```

## Stakeholders

- **Owner**: 产品负责人
- **Reviewers**: 技术负责人、前端负责人、后端负责人
- **Implementers**: 前端工程师 x2、后端工程师 x1、QA 工程师 x1

## References

- [create-bi-platform 任务列表](/openspec/changes/create-bi-platform/tasks.md)
- [close-capability-gaps 任务列表](/openspec/changes/close-capability-gaps/tasks.md)
- [项目完成度分析报告](/bi-platform/docs/project-analysis.md)
- [开发环境指南](/bi-platform/docs/DEVELOPMENT.md)
