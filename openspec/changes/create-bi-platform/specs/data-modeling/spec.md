# Data Modeling Capability

数据建模能力，提供语义层定义、计算字段和 ETL 流程设计。

## ADDED Requirements

### Requirement: Dataset Definition
系统 SHALL 支持基于数据源表创建语义数据集，定义维度和度量。

#### Scenario: Create dataset from table
- **WHEN** 用户选择数据源表创建数据集
- **THEN** 系统自动识别字段并推断维度/度量类型
- **AND** 用户可以调整字段配置

#### Scenario: Define dimension
- **WHEN** 用户将字段标记为维度
- **THEN** 系统记录维度的显示名称、描述、格式
- **AND** 支持层次结构定义（年 > 季度 > 月 > 日）

#### Scenario: Define measure
- **WHEN** 用户将字段标记为度量
- **THEN** 系统记录默认聚合方式（SUM、AVG、COUNT 等）
- **AND** 支持格式化设置（数字、货币、百分比）

### Requirement: Calculated Fields
系统 SHALL 支持使用表达式语言创建计算字段。

#### Scenario: Create calculated column
- **WHEN** 用户编写计算列表达式
- **THEN** 系统验证表达式语法
- **AND** 计算列值在数据加载时计算

#### Scenario: Create measure expression
- **WHEN** 用户编写度量表达式
- **THEN** 系统验证表达式语法
- **AND** 度量值在查询时动态计算

#### Scenario: Expression validation
- **WHEN** 用户输入表达式
- **THEN** 系统实时验证语法正确性
- **AND** 显示语法错误位置和提示
- **AND** 提供自动补全建议

### Requirement: Expression Language (DAX-Like)
系统 SHALL 提供类似 DAX 的表达式语言用于数据计算。

#### Scenario: Mathematical functions
- **WHEN** 用户使用数学函数
- **THEN** 系统支持 ABS, ROUND, FLOOR, CEILING, POWER, SQRT, LOG 等
- **AND** 支持四则运算和比较运算

#### Scenario: Text functions
- **WHEN** 用户使用文本函数
- **THEN** 系统支持 CONCAT, LEFT, RIGHT, MID, LEN, TRIM, UPPER, LOWER 等
- **AND** 支持正则表达式匹配

#### Scenario: Date/Time functions
- **WHEN** 用户使用日期函数
- **THEN** 系统支持 YEAR, MONTH, DAY, HOUR, MINUTE, SECOND 等
- **AND** 支持日期计算 DATEADD, DATEDIFF

#### Scenario: Aggregation functions
- **WHEN** 用户使用聚合函数
- **THEN** 系统支持 SUM, AVERAGE, COUNT, COUNTDISTINCT, MIN, MAX 等
- **AND** 支持条件聚合 SUMIF, COUNTIF

#### Scenario: Time intelligence functions
- **WHEN** 用户使用时间智能函数
- **THEN** 系统支持 YTD, QTD, MTD（年初至今、季初至今、月初至今）
- **AND** 支持 SAMEPERIODLASTYEAR（同比）、PREVIOUSPERIOD（环比）
- **AND** 支持 PARALLELPERIOD（平行周期）

#### Scenario: Conditional functions
- **WHEN** 用户使用条件函数
- **THEN** 系统支持 IF, SWITCH, COALESCE, IFERROR 等
- **AND** 支持逻辑运算 AND, OR, NOT

### Requirement: Data Relationships
系统 SHALL 支持定义数据集之间的关系，实现跨表查询。

#### Scenario: Define relationship
- **WHEN** 用户定义两个表之间的关系
- **THEN** 系统记录关联字段和关系类型（一对一、一对多、多对多）
- **AND** 验证关联字段数据类型兼容

#### Scenario: Auto-detect relationships
- **WHEN** 用户导入多个表
- **THEN** 系统基于字段名和类型自动推荐关系
- **AND** 用户确认后创建关系

#### Scenario: Cross-table calculation
- **WHEN** 用户在表达式中引用关联表字段
- **THEN** 系统自动通过关系路径解析字段
- **AND** 生成正确的 JOIN 查询

### Requirement: Data Lineage
系统 SHALL 追踪数据从源到目标的完整血缘关系。

#### Scenario: View field lineage
- **WHEN** 用户查看字段血缘
- **THEN** 系统显示字段的来源（源表、转换、计算）
- **AND** 可视化展示血缘路径

#### Scenario: Impact analysis
- **WHEN** 用户修改数据源或数据集
- **THEN** 系统分析受影响的下游对象
- **AND** 显示受影响的仪表板和报表列表

### Requirement: Visual ETL Designer
系统 SHALL 提供可视化 ETL 流程设计器。

#### Scenario: Create ETL flow
- **WHEN** 用户创建新 ETL 流程
- **THEN** 系统提供拖拽式画布
- **AND** 支持添加数据源、转换、输出节点

#### Scenario: Data transformation nodes
- **WHEN** 用户添加转换节点
- **THEN** 系统支持过滤、映射、聚合、排序、去重操作
- **AND** 每个节点可配置具体参数

#### Scenario: Data join operations
- **WHEN** 用户添加连接节点
- **THEN** 系统支持 Inner Join, Left Join, Right Join, Full Join, Union
- **AND** 可配置连接条件

#### Scenario: ETL execution
- **WHEN** 用户执行 ETL 流程
- **THEN** 系统按节点顺序执行转换
- **AND** 显示执行进度和结果预览
- **AND** 记录执行日志

#### Scenario: ETL scheduling
- **WHEN** 用户配置 ETL 调度
- **THEN** 系统按计划自动执行流程
- **AND** 支持依赖关系配置
- **AND** 失败时发送告警通知

### Requirement: Materialized Views
系统 SHALL 支持物化视图，预计算和缓存常用查询结果。

#### Scenario: Create materialized view
- **WHEN** 用户定义物化视图
- **THEN** 系统存储查询定义和刷新策略
- **AND** 执行初始计算并存储结果
- **AND** 记录创建时间和数据版本

#### Scenario: Automatic materialization
- **WHEN** 系统检测到高频查询模式
- **THEN** 自动建议创建物化视图
- **AND** 估算存储成本和性能收益
- **AND** 用户确认后自动创建

#### Scenario: Refresh strategy
- **WHEN** 配置物化视图刷新策略
- **THEN** 系统支持定时刷新（每小时、每日）
- **AND** 支持增量刷新（仅更新变化的数据）
- **AND** 支持触发器刷新（源数据变化时）

#### Scenario: Query routing
- **WHEN** 用户查询可以命中物化视图
- **THEN** 系统自动路由到物化视图
- **AND** 显著提升查询性能
- **AND** 对用户透明

#### Scenario: Stale data handling
- **WHEN** 物化视图数据可能过期
- **THEN** 系统标记数据新鲜度
- **AND** 用户可选择实时查询或使用缓存
- **AND** 显示数据最后更新时间

### Requirement: Aggregation Tables
系统 SHALL 支持预聚合表，加速常用聚合查询。

#### Scenario: Define aggregation
- **WHEN** 用户定义预聚合表
- **THEN** 系统配置聚合维度和度量
- **AND** 支持多级聚合（日 > 周 > 月）

#### Scenario: Automatic aggregation selection
- **WHEN** 查询包含聚合操作
- **THEN** 系统自动选择最优的预聚合表
- **AND** 如无匹配则查询原始数据

#### Scenario: Rollup hierarchy
- **WHEN** 用户查询更高级别的聚合
- **THEN** 系统利用低级别聚合表计算
- **AND** 减少扫描数据量

### Requirement: Column Store Integration
系统 SHALL 支持列式存储引擎集成，优化分析查询性能。

#### Scenario: ClickHouse integration
- **WHEN** 租户配置 ClickHouse 作为分析存储
- **THEN** 系统自动将数据同步到 ClickHouse
- **AND** 分析查询路由到 ClickHouse 执行

#### Scenario: Columnar storage optimization
- **WHEN** 数据导入到列式存储
- **THEN** 系统自动选择最优的编码方式
- **AND** 应用压缩算法减少存储空间
- **AND** 创建合适的索引

#### Scenario: Partition management
- **WHEN** 数据量较大
- **THEN** 系统自动按时间或其他维度分区
- **AND** 查询时自动裁剪不相关分区
- **AND** 支持分区级别的数据生命周期管理

### Requirement: Smart Caching
系统 SHALL 实现多级智能缓存策略。

#### Scenario: Multi-level cache
- **WHEN** 查询执行时
- **THEN** 系统依次检查 L1（内存）、L2（Redis）、L3（物化视图）缓存
- **AND** 命中任一级别直接返回结果

#### Scenario: Cache invalidation
- **WHEN** 源数据发生变化
- **THEN** 系统自动失效相关缓存
- **AND** 支持配置缓存 TTL
- **AND** 支持手动刷新缓存

#### Scenario: Cache warming
- **WHEN** 仪表板即将被访问
- **THEN** 系统预热相关查询缓存
- **AND** 用户打开时即可快速响应

#### Scenario: Cache analytics
- **WHEN** 管理员查看缓存统计
- **THEN** 系统显示缓存命中率、大小、热点查询
- **AND** 提供缓存优化建议
