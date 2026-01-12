# NLQ & AI Analytics Capability

自然语言查询和 AI 分析能力，提供 Text-to-SQL、智能洞察、预测分析等 AI 驱动的分析功能。

## ADDED Requirements

### Requirement: Natural Language Query (Text-to-SQL)
系统 SHALL 支持用户使用自然语言查询数据，自动转换为 SQL 执行。

#### Scenario: Simple query
- **WHEN** 用户输入 "上个月销售额是多少"
- **THEN** 系统识别查询意图（聚合）和时间范围（上个月）
- **AND** 生成对应的 SQL 查询
- **AND** 返回查询结果和自动推荐的可视化图表

#### Scenario: Complex query with conditions
- **WHEN** 用户输入 "华东区域销售额最高的前 10 个产品"
- **THEN** 系统识别过滤条件（华东区域）、排序（最高）和限制（前 10）
- **AND** 生成包含 WHERE、ORDER BY、LIMIT 的 SQL
- **AND** 返回结果并推荐柱状图展示

#### Scenario: Multi-turn conversation
- **WHEN** 用户追问 "再按月份拆分看看"
- **THEN** 系统理解上下文（保留之前的查询条件）
- **AND** 添加月份维度到查询
- **AND** 返回按月份分组的结果

#### Scenario: Ambiguity clarification
- **WHEN** 用户输入的问题存在歧义
- **THEN** 系统提出澄清问题
- **AND** 提供可能的选项供用户选择
- **AND** 用户选择后继续执行查询

#### Scenario: Query validation
- **WHEN** 生成的 SQL 可能存在问题
- **THEN** 系统验证 SQL 语法和语义正确性
- **AND** 自动修复常见错误
- **AND** 对于无法自动修复的问题提示用户

### Requirement: Semantic Understanding
系统 SHALL 理解业务语义，将自然语言映射到数据模型。

#### Scenario: Synonym recognition
- **WHEN** 用户使用不同词汇表达相同概念
- **THEN** 系统识别同义词（如"销售额"="营收"="GMV"）
- **AND** 正确映射到对应的度量字段

#### Scenario: Business term mapping
- **WHEN** 用户使用业务术语
- **THEN** 系统查询语义层定义
- **AND** 将业务术语转换为技术字段和计算逻辑

#### Scenario: Context awareness
- **WHEN** 用户的查询依赖当前上下文
- **THEN** 系统识别仪表板当前的过滤器状态
- **AND** 将上下文条件自动应用到查询

### Requirement: Smart Insights
系统 SHALL 自动发现数据中的洞察和模式。

#### Scenario: Automatic anomaly detection
- **WHEN** 系统分析数据集
- **THEN** 自动识别异常值和离群点
- **AND** 生成异常说明（如"本周销售额比历史均值低 30%"）
- **AND** 提供可能的原因分析

#### Scenario: Trend discovery
- **WHEN** 系统分析时间序列数据
- **THEN** 自动识别趋势（上升、下降、平稳）
- **AND** 识别季节性模式
- **AND** 生成趋势描述文本

#### Scenario: Key driver analysis
- **WHEN** 用户请求分析某指标变化原因
- **THEN** 系统自动进行归因分析
- **AND** 识别主要影响因素
- **AND** 量化各因素的贡献度

#### Scenario: Correlation discovery
- **WHEN** 系统分析多个指标
- **THEN** 自动发现指标间的相关性
- **AND** 计算相关系数
- **AND** 生成相关性解释

### Requirement: Predictive Analytics
系统 SHALL 提供预测分析能力。

#### Scenario: Time series forecast
- **WHEN** 用户请求预测未来趋势
- **THEN** 系统选择合适的预测模型（ARIMA、Prophet 等）
- **AND** 生成未来 N 期的预测值
- **AND** 提供预测置信区间

#### Scenario: What-If analysis
- **WHEN** 用户设置假设条件（如"如果价格上涨 10%"）
- **THEN** 系统基于历史数据和模型计算影响
- **AND** 展示假设情景下的指标变化
- **AND** 支持多个假设条件组合

#### Scenario: Goal seeking
- **WHEN** 用户设定目标值
- **THEN** 系统反向计算达成目标所需的条件
- **AND** 提供可行性分析
- **AND** 建议实现路径

### Requirement: Smart Recommendations
系统 SHALL 提供智能推荐功能。

#### Scenario: Chart recommendation
- **WHEN** 用户选择数据字段
- **THEN** 系统分析数据特征（类型、分布、基数）
- **AND** 推荐最适合的图表类型
- **AND** 按适合度排序展示推荐列表

#### Scenario: Dimension recommendation
- **WHEN** 用户分析某个度量
- **THEN** 系统推荐相关的分析维度
- **AND** 基于数据相关性和业务语义排序

#### Scenario: Dashboard suggestion
- **WHEN** 用户创建新仪表板
- **THEN** 系统基于数据集推荐常用分析视角
- **AND** 提供一键生成基础仪表板

### Requirement: Natural Language Generation
系统 SHALL 使用自然语言解释分析结果。

#### Scenario: Result narration
- **WHEN** 查询返回结果
- **THEN** 系统生成自然语言描述
- **AND** 突出关键数据点和变化

#### Scenario: Insight explanation
- **WHEN** 系统发现洞察
- **THEN** 自动生成洞察描述
- **AND** 使用业务术语而非技术术语
- **AND** 支持中英文生成

#### Scenario: Report summary
- **WHEN** 用户请求报告摘要
- **THEN** 系统汇总仪表板关键指标
- **AND** 生成执行摘要文本
- **AND** 突出重要变化和异常

### Requirement: AI Model Management
系统 SHALL 支持 AI 模型的配置和管理。

#### Scenario: LLM provider configuration
- **WHEN** 管理员配置 LLM 服务
- **THEN** 系统支持多种 LLM 提供商（OpenAI、Claude、本地部署）
- **AND** 支持 API 密钥管理
- **AND** 支持模型切换和回退

#### Scenario: Custom model training
- **WHEN** 租户有特定业务术语
- **THEN** 系统支持上传业务词典
- **AND** 微调语义理解模型
- **AND** 提升特定领域的识别准确率

#### Scenario: Model performance monitoring
- **WHEN** AI 功能运行时
- **THEN** 系统记录查询准确率
- **AND** 收集用户反馈
- **AND** 提供模型性能报告

### Requirement: AI Alerts
系统 SHALL 支持 AI 驱动的智能告警。

#### Scenario: Anomaly alert
- **WHEN** 系统检测到数据异常
- **THEN** 自动触发告警
- **AND** 生成异常描述和可能原因
- **AND** 通过配置的渠道通知

#### Scenario: Forecast alert
- **WHEN** 预测结果触发告警条件
- **THEN** 提前通知用户
- **AND** 提供预警时间窗口
- **AND** 建议应对措施

#### Scenario: Smart notification
- **WHEN** 数据发生显著变化
- **THEN** 系统判断变化的重要性
- **AND** 仅推送重要变化
- **AND** 避免告警疲劳
