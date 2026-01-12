# Spec: Visual Data Modeling

## Overview

提供可视化数据建模能力，包括拖拽式 ER 图编辑器、关系配置界面、计算字段编辑器，让用户无需编写 SQL 即可定义语义数据模型。

## ADDED Requirements

### Requirement: ER Diagram Canvas
系统 SHALL 提供此功能。
提供交互式 ER 图画布，支持表的拖拽布局。

#### Scenario: Add table to canvas
- **Given** 用户在数据建模页面
- **When** 从数据源面板拖拽表到画布
- **Then** 表以卡片形式显示在画布上
- **And** 显示表名和字段列表
- **And** 字段显示类型图标和名称

#### Scenario: Arrange tables with auto-layout
- **Given** 画布上有多个表
- **When** 用户点击"自动布局"按钮
- **Then** 系统根据关系自动排列表位置
- **And** 有关系的表靠近放置
- **And** 避免连线交叉

#### Scenario: Zoom and pan canvas
- **Given** 画布上有多个表
- **When** 用户使用滚轮或触控板
- **Then** 画布支持缩放（10%-200%）
- **And** 支持平移查看不同区域
- **And** 提供迷你地图导航

### Requirement: Relationship Editor
系统 SHALL 提供此功能。
可视化创建和编辑表间关系。

#### Scenario: Create relationship by drag
- **Given** 画布上有两个表
- **When** 用户从源表字段拖拽到目标表字段
- **Then** 显示关系配置对话框
- **And** 自动检测关系类型（1:1, 1:N, N:M）

#### Scenario: Configure join type
- **Given** 已创建表间关系
- **When** 用户双击关系线
- **Then** 显示关系配置面板
- **And** 可选择 Inner/Left/Right/Full 连接类型

#### Scenario: Validate relationship
- **Given** 用户配置关系
- **When** 点击"验证"按钮
- **Then** 系统检查字段类型兼容性
- **And** 检查是否存在循环依赖
- **And** 显示验证结果

### Requirement: Field Configuration
系统 SHALL 提供此功能。
字段属性配置界面。

#### Scenario: Rename field alias
- **Given** 用户选中某个字段
- **When** 在属性面板修改别名
- **Then** 字段显示新别名
- **And** 生成的 SQL 使用别名

#### Scenario: Set field as dimension or measure
- **Given** 用户选中数值类型字段
- **When** 选择字段角色
- **Then** 可设置为维度或度量
- **And** 度量可配置默认聚合方式（SUM/AVG/COUNT/MIN/MAX）

#### Scenario: Configure field format
- **Given** 用户选中日期或数值字段
- **When** 配置格式
- **Then** 可选择预定义格式（日期格式、数字精度、百分比等）
- **And** 支持自定义格式字符串

### Requirement: Calculated Field Editor
系统 SHALL 提供此功能。
计算字段表达式编辑器。

#### Scenario: Create calculated field
- **Given** 用户在字段面板点击"添加计算字段"
- **When** 打开计算字段编辑器
- **Then** 显示 Monaco Editor 编辑界面
- **And** 左侧显示可用字段列表
- **And** 右侧显示函数列表

#### Scenario: Expression auto-completion
- **Given** 用户在编辑器中输入表达式
- **When** 输入字段名或函数名
- **Then** 显示自动补全建议
- **And** 显示函数签名和说明
- **And** 支持 Tab 键补全

#### Scenario: Validate and preview expression
- **Given** 用户完成表达式编写
- **When** 点击"预览"按钮
- **Then** 系统验证表达式语法
- **And** 显示示例数据的计算结果
- **And** 错误时高亮问题位置

#### Scenario: Supported functions
- **Given** 用户编写计算字段
- **When** 选择函数类别
- **Then** 支持以下函数类别:
  - 聚合: SUM, AVG, COUNT, MIN, MAX, DISTINCT_COUNT
  - 字符串: CONCAT, UPPER, LOWER, TRIM, SUBSTRING, LENGTH, REPLACE
  - 日期: YEAR, MONTH, DAY, WEEK, QUARTER, DATEADD, DATEDIFF, NOW
  - 逻辑: IF, CASE, COALESCE, NULLIF, AND, OR, NOT
  - 数学: ABS, ROUND, FLOOR, CEIL, POWER, SQRT, LOG, EXP
  - 类型转换: CAST, TO_DATE, TO_NUMBER, TO_STRING

### Requirement: Model Versioning
系统 SHALL 提供此功能。
数据模型版本管理。

#### Scenario: Save model version
- **Given** 用户修改了数据模型
- **When** 点击"保存版本"
- **Then** 系统创建新版本快照
- **And** 可输入版本描述
- **And** 记录修改时间和用户

#### Scenario: Compare model versions
- **Given** 数据模型有多个版本
- **When** 用户选择两个版本进行对比
- **Then** 显示差异视图
- **And** 高亮新增、修改、删除的元素

#### Scenario: Rollback to previous version
- **Given** 用户查看历史版本
- **When** 点击"恢复此版本"
- **Then** 系统将模型恢复到该版本状态
- **And** 当前版本保存为新版本（不丢失）

### Requirement: Model Preview and SQL Generation
系统 SHALL 提供此功能。
模型预览和 SQL 生成。

#### Scenario: Preview generated SQL
- **Given** 用户完成模型配置
- **When** 点击"预览 SQL"
- **Then** 显示生成的 SQL 查询
- **And** SQL 包含所有配置的关系和计算字段
- **And** 支持复制 SQL 到剪贴板

#### Scenario: Data preview with filters
- **Given** 用户在建模界面
- **When** 点击"数据预览"
- **Then** 显示前 1000 行数据
- **And** 可添加临时过滤条件
- **And** 显示数据类型和统计信息

## MODIFIED Requirements

### REQ-VM-M01: Dataset API Enhancement
增强数据集 API 以支持可视化建模。

#### Scenario: Save model from canvas
- **Given** 用户在画布上完成建模
- **When** 点击保存
- **Then** 系统将画布状态转换为 Dataset 配置
- **And** 包含表位置、关系、计算字段等信息

## Technical Notes

### 前端技术选型

- **画布库**: React Flow (reactflow)
- **表达式编辑器**: Monaco Editor
- **布局算法**: dagre (自动布局)

### 组件结构

```
frontend/src/components/modeling/
├── DataModeler.tsx           # 主组件
├── ModelingCanvas.tsx        # 画布组件
├── TableNode.tsx             # 表节点
├── RelationshipEdge.tsx      # 关系边
├── FieldList.tsx             # 字段列表
├── PropertyPanel.tsx         # 属性面板
├── CalculatedFieldEditor.tsx # 计算字段编辑器
├── FunctionReference.tsx     # 函数参考
├── ModelVersions.tsx         # 版本管理
└── hooks/
    ├── useModelingState.ts   # 状态管理
    ├── useAutoLayout.ts      # 自动布局
    └── useExpressionParser.ts # 表达式解析
```
