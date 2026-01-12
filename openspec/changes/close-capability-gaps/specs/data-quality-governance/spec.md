# Spec: Data Quality & Governance

## Overview

提供数据治理能力的完整 UI，包括数据目录、数据血缘可视化、数据质量仪表板和合规管理界面。

## ADDED Requirements

### Requirement: Data Catalog UI
系统 SHALL 提供此功能。
数据目录界面。

#### Scenario: Browse data catalog
- **Given** 用户进入数据目录页面
- **When** 页面加载
- **Then** 显示数据资产网格视图
- **And** 按类型分类（数据源/数据集/仪表板）

#### Scenario: Search catalog
- **Given** 用户输入搜索词
- **When** 提交搜索
- **Then** 全文搜索名称、描述、标签
- **And** 支持高级过滤

#### Scenario: View asset details
- **Given** 用户点击某个资产
- **When** 打开详情页
- **Then** 显示:
  - 基本信息（名称、描述、所有者）
  - Schema 信息（表/字段）
  - 统计信息（行数、大小）
  - 质量评分
  - 血缘关系
  - 使用情况

#### Scenario: Add/Edit tags
- **Given** 用户查看资产详情
- **When** 编辑标签
- **Then** 可添加预定义或自定义标签
- **And** 标签用于分类和搜索

#### Scenario: Add business glossary
- **Given** 需要业务术语管理
- **When** 进入术语表
- **Then** 可添加业务术语定义
- **And** 关联到数据字段

### Requirement: Data Lineage Visualization
系统 SHALL 提供此功能。
数据血缘可视化。

#### Scenario: View asset lineage
- **Given** 用户选择某个数据资产
- **When** 点击"查看血缘"
- **Then** 显示血缘图
- **And** 显示上游和下游依赖

#### Scenario: Navigate lineage graph
- **Given** 血缘图已显示
- **When** 用户交互
- **Then** 支持缩放和平移
- **And** 点击节点显示详情

#### Scenario: Lineage depth control
- **Given** 血缘关系复杂
- **When** 调整深度设置
- **Then** 可控制显示层数（1-5 层）
- **And** 可选择只显示上游或下游

#### Scenario: Impact analysis
- **Given** 计划修改某个数据源
- **When** 执行影响分析
- **Then** 高亮所有下游受影响资产
- **And** 显示影响程度（直接/间接）

#### Scenario: Column-level lineage
- **Given** 需要细粒度血缘
- **When** 展开到列级别
- **Then** 显示字段之间的转换关系
- **And** 显示转换逻辑

### Requirement: Data Quality Dashboard
系统 SHALL 提供此功能。
数据质量仪表板。

#### Scenario: View quality overview
- **Given** 用户进入质量仪表板
- **When** 页面加载
- **Then** 显示整体质量评分
- **And** 显示 6 维度评分趋势

#### Scenario: Quality dimensions
- **Given** 质量仪表板显示
- **When** 查看维度详情
- **Then** 显示以下维度:
  - 完整性（Completeness）- 非空率
  - 唯一性（Uniqueness）- 重复率
  - 有效性（Validity）- 格式正确率
  - 一致性（Consistency）- 跨源一致
  - 时效性（Timeliness）- 数据新鲜度
  - 准确性（Accuracy）- 业务规则符合

#### Scenario: View quality issues
- **Given** 存在质量问题
- **When** 查看问题列表
- **Then** 按严重程度排序
- **And** 显示问题详情和建议

#### Scenario: Quality trend
- **Given** 质量数据有历史
- **When** 查看趋势图
- **Then** 显示评分变化趋势
- **And** 标记显著变化点

### Requirement: Quality Rules Management
系统 SHALL 提供此功能。
质量规则管理。

#### Scenario: Create quality rule
- **Given** 用户管理质量规则
- **When** 点击"创建规则"
- **Then** 打开规则配置界面
- **And** 选择规则类型

#### Scenario: Rule types
- **Given** 创建质量规则
- **When** 选择规则类型
- **Then** 支持以下规则:
  - 非空检查
  - 唯一性检查
  - 范围检查
  - 正则表达式
  - 枚举值检查
  - 外键引用
  - 自定义 SQL

#### Scenario: Rule execution schedule
- **Given** 规则已配置
- **When** 设置执行计划
- **Then** 可配置执行频率
- **And** 支持 Cron 表达式

#### Scenario: Rule execution history
- **Given** 规则已执行
- **When** 查看历史
- **Then** 显示每次执行结果
- **And** 显示违规记录明细

### Requirement: Data Profiling
系统 SHALL 提供此功能。
数据剖析。

#### Scenario: Profile dataset
- **Given** 用户选择数据集
- **When** 执行数据剖析
- **Then** 分析所有字段特征
- **And** 显示剖析报告

#### Scenario: Column statistics
- **Given** 剖析完成
- **When** 查看列统计
- **Then** 显示:
  - 数据类型分布
  - 空值率
  - 唯一值数
  - 最大/最小/平均值
  - 分布直方图

#### Scenario: Pattern detection
- **Given** 字符串字段剖析
- **When** 检测模式
- **Then** 识别常见模式（邮箱、电话等）
- **And** 检测异常值

### Requirement: Compliance Management
系统 SHALL 提供此功能。
合规管理。

#### Scenario: Configure data classification
- **Given** 需要数据分类
- **When** 配置分类规则
- **Then** 自动识别敏感字段
- **And** 标记 PII/PHI/财务数据

#### Scenario: Access policy
- **Given** 敏感数据已标记
- **When** 配置访问策略
- **Then** 设置角色权限
- **And** 支持行列级权限

#### Scenario: Data masking preview
- **Given** 配置了数据脱敏
- **When** 预览数据
- **Then** 显示脱敏效果
- **And** 支持多种脱敏方式

#### Scenario: Audit log
- **Given** 需要审计追踪
- **When** 查看审计日志
- **Then** 显示数据访问记录
- **And** 支持按用户/资源/时间过滤

### Requirement: Data Retention
系统 SHALL 提供此功能。
数据保留策略。

#### Scenario: Configure retention policy
- **Given** 需要数据保留管理
- **When** 配置保留策略
- **Then** 设置保留期限
- **And** 配置过期操作（归档/删除）

#### Scenario: Retention dashboard
- **Given** 有多个保留策略
- **When** 查看保留仪表板
- **Then** 显示策略执行状态
- **And** 显示即将过期的数据

## Technical Notes

### 组件结构

```
frontend/src/components/governance/
├── catalog/
│   ├── DataCatalog.tsx       # 数据目录主页
│   ├── CatalogSearch.tsx     # 搜索组件
│   ├── AssetCard.tsx         # 资产卡片
│   ├── AssetDetail.tsx       # 资产详情
│   └── BusinessGlossary.tsx  # 业务术语表
├── lineage/
│   ├── LineageGraph.tsx      # 血缘图
│   ├── LineageNode.tsx       # 血缘节点
│   ├── ImpactAnalysis.tsx    # 影响分析
│   └── ColumnLineage.tsx     # 列级血缘
├── quality/
│   ├── QualityDashboard.tsx  # 质量仪表板
│   ├── QualityRules.tsx      # 规则管理
│   ├── RuleEditor.tsx        # 规则编辑器
│   ├── ProfileReport.tsx     # 剖析报告
│   └── IssueList.tsx         # 问题列表
├── compliance/
│   ├── Classification.tsx    # 数据分类
│   ├── AccessPolicy.tsx      # 访问策略
│   ├── DataMasking.tsx       # 数据脱敏
│   └── AuditLog.tsx          # 审计日志
└── hooks/
    ├── useCatalog.ts
    ├── useLineage.ts
    ├── useQuality.ts
    └── useCompliance.ts
```

### 集成后端服务

| UI 功能 | 后端服务 | 完成度 |
|---------|----------|--------|
| 数据目录 | governance-service/catalog | 70% |
| 数据血缘 | governance-service/lineage | 70% |
| 质量规则 | quality-service | 95% |
| 数据剖析 | quality-service/profiling | 95% |
| 合规管理 | governance-service/compliance | 70% |
