# Spec: NLQ/AI End-to-End Integration

## Overview

完成 NLQ（自然语言查询）和 AI 能力的端到端集成，实现从用户输入自然语言问题到返回数据可视化的完整流程，目标准确率 ≥85%。

## ADDED Requirements

### Requirement: Text-to-SQL Core Pipeline
系统 SHALL 提供此功能。
核心 Text-to-SQL 处理管道。

#### Scenario: Simple aggregation query
- **Given** 用户连接了销售数据集
- **When** 用户问"上个月的总销售额是多少"
- **Then** 系统生成正确的 SQL 查询
- **And** 自动识别"上个月"为时间范围
- **And** 识别"总销售额"为 SUM 聚合

#### Scenario: Multi-dimension analysis
- **Given** 用户连接了销售数据集
- **When** 用户问"各地区按月份的销售趋势"
- **Then** 系统生成包含 GROUP BY 地区和月份的查询
- **And** 自动建议折线图可视化

#### Scenario: Comparison query
- **Given** 用户连接了销售数据集
- **When** 用户问"今年销售额比去年增长了多少"
- **Then** 系统生成同比计算的 SQL
- **And** 返回增长率和绝对值

#### Scenario: Ranking query
- **Given** 用户连接了产品数据集
- **When** 用户问"销量最高的前10个产品"
- **Then** 系统生成 ORDER BY + LIMIT 查询
- **And** 自动建议柱状图可视化

### Requirement: LLM Provider Integration
系统 SHALL 提供此功能。
支持多个 LLM 提供商。

#### Scenario: Configure OpenAI provider
- **Given** 管理员配置 OpenAI API
- **When** 设置 API Key 和模型（gpt-4, gpt-3.5-turbo）
- **Then** 系统验证 API 可用性
- **And** 保存加密的凭证

#### Scenario: Configure Anthropic provider
- **Given** 管理员配置 Anthropic API
- **When** 设置 API Key 和模型（claude-3-sonnet, claude-3-haiku）
- **Then** 系统验证 API 可用性
- **And** 支持流式响应

#### Scenario: Configure Azure OpenAI
- **Given** 企业使用 Azure OpenAI 服务
- **When** 配置端点、部署名称和 API Key
- **Then** 系统使用 Azure 端点
- **And** 符合企业合规要求

#### Scenario: Fallback between providers
- **Given** 配置了多个 LLM 提供商
- **When** 主提供商不可用
- **Then** 系统自动切换到备用提供商
- **And** 记录故障转移日志

### Requirement: Context-Aware Query Generation
系统 SHALL 提供此功能。
上下文感知的查询生成。

#### Scenario: Use dataset metadata
- **Given** 数据集有完整的字段描述和业务术语
- **When** 用户使用业务术语提问
- **Then** 系统正确映射术语到字段名
- **And** 例如"客户流失率"映射到 churn_rate 字段

#### Scenario: Follow-up questions
- **Given** 用户已问过"上月销售额"
- **When** 用户追问"按产品类别细分"
- **Then** 系统理解上下文，保留原有条件
- **And** 添加产品类别的 GROUP BY

#### Scenario: Clarification handling
- **Given** 用户问题存在歧义
- **When** 系统无法确定用户意图
- **Then** 返回澄清问题
- **And** 提供可能的解释选项

### Requirement: Smart Insights Generation
系统 SHALL 提供此功能。
智能洞察自动生成。

#### Scenario: Anomaly detection
- **Given** 用户查询某指标的时序数据
- **When** 数据中存在异常值
- **Then** 系统自动检测并标记异常点
- **And** 提供可能的原因解释

#### Scenario: Trend analysis
- **Given** 用户查询时序数据
- **When** 数据呈现明显趋势
- **Then** 系统识别趋势方向（上升/下降/平稳）
- **And** 计算趋势斜率和置信度

#### Scenario: Correlation discovery
- **Given** 数据集包含多个指标
- **When** 用户探索数据
- **Then** 系统自动发现指标间的相关性
- **And** 按相关性强度排序

#### Scenario: Distribution analysis
- **Given** 用户查询分类数据
- **When** 返回结果
- **Then** 系统分析分布特征
- **And** 识别长尾、集中度等特征

### Requirement: Visualization Suggestion
系统 SHALL 提供此功能。
智能可视化建议。

#### Scenario: Auto-suggest chart type
- **Given** NLQ 返回查询结果
- **When** 分析数据特征
- **Then** 根据数据类型和维度建议最佳图表
- **And** 时序数据建议折线图，分类比较建议柱状图

#### Scenario: Multiple visualization options
- **Given** 查询结果适合多种可视化
- **When** 生成建议
- **Then** 提供 2-3 种可视化选项
- **And** 说明每种选项的适用场景

#### Scenario: One-click chart creation
- **Given** 用户选择了可视化建议
- **When** 点击"创建图表"
- **Then** 自动创建配置完整的图表
- **And** 可添加到仪表板

### Requirement: Forecasting Capability
系统 SHALL 提供此功能。
预测分析能力。

#### Scenario: Time series forecast
- **Given** 用户有历史时序数据
- **When** 用户问"预测下个季度的销售额"
- **Then** 系统应用时序预测算法
- **And** 返回预测值和置信区间

#### Scenario: Configure forecast parameters
- **Given** 用户执行预测分析
- **When** 打开高级设置
- **Then** 可配置预测周期、置信水平、算法选择
- **And** 支持 Prophet、ARIMA、指数平滑等算法

### Requirement: Query Caching and Optimization
系统 SHALL 提供此功能。
查询缓存和优化。

#### Scenario: Cache identical queries
- **Given** 用户执行相同的 NLQ 问题
- **When** 数据未变化
- **Then** 系统从缓存返回结果
- **And** 显示"从缓存加载"提示

#### Scenario: Query normalization
- **Given** 用户用不同方式问相同问题
- **When** 语义相同
- **Then** 系统规范化为相同的查询
- **And** 复用缓存结果

## MODIFIED Requirements

### REQ-NLQ-M01: Frontend NLQ Service Integration
完善前端 NLQ 服务与后端的集成。

#### Scenario: Streaming response display
- **Given** LLM 生成流式响应
- **When** 用户等待结果
- **Then** 前端逐字显示生成的解释
- **And** SQL 生成后立即执行查询

### REQ-NLQ-M02: Error Handling Enhancement
增强错误处理。

#### Scenario: SQL execution error
- **Given** 生成的 SQL 执行失败
- **When** 数据库返回错误
- **Then** 系统尝试修复 SQL（最多 3 次）
- **And** 失败时返回友好错误信息

#### Scenario: LLM timeout handling
- **Given** LLM 响应超时
- **When** 超过 30 秒未响应
- **Then** 系统取消请求
- **And** 建议用户简化问题或稍后重试

## Technical Notes

### 准确率目标

| 查询类型 | 目标准确率 |
|----------|-----------|
| 简单聚合 | 95% |
| 多维分析 | 90% |
| 时间过滤 | 90% |
| 比较分析 | 85% |
| 复杂嵌套 | 75% |
| **总体** | **≥85%** |

### Prompt 工程

```
System Prompt 结构:
1. 角色定义 - Text-to-SQL 专家
2. 数据集上下文 - Schema、字段描述、示例数据
3. 业务术语表 - 术语到字段映射
4. SQL 方言 - 目标数据库特性
5. 输出格式 - JSON 结构化输出
6. Few-shot 示例 - 典型问题示例
```

### 评估机制

- **离线评估**: 标准测试集，定期评估
- **在线评估**: 用户反馈（👍/👎）
- **A/B 测试**: 不同 Prompt 版本对比
