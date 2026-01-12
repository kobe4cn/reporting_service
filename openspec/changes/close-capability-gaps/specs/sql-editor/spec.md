# Spec: SQL Editor

## Overview

提供专业级 SQL 查询编辑器，具备语法高亮、自动补全、查询执行、结果可视化等功能，为高级用户提供直接 SQL 操作能力。

## ADDED Requirements

### Requirement: Monaco Editor Integration
系统 SHALL 提供此功能。
集成 Monaco Editor 作为 SQL 编辑器内核。

#### Scenario: Editor initialization
- **Given** 用户进入 SQL 编辑页面
- **When** 编辑器加载完成
- **Then** 显示 Monaco Editor
- **And** 配置 SQL 语言模式
- **And** 支持代码折叠和行号

#### Scenario: Dark/Light theme
- **Given** 用户切换系统主题
- **When** 主题变更
- **Then** 编辑器同步切换主题
- **And** 语法高亮颜色随主题变化

#### Scenario: Multiple tabs
- **Given** 用户打开多个查询
- **When** 点击新建标签
- **Then** 创建新的编辑器标签页
- **And** 支持标签页拖拽排序

### Requirement: Syntax Highlighting
系统 SHALL 提供此功能。
SQL 语法高亮。

#### Scenario: Keyword highlighting
- **Given** 用户输入 SQL 语句
- **When** 包含关键字（SELECT, FROM, WHERE）
- **Then** 关键字显示特殊颜色
- **And** 区分保留字、函数、字符串、数字

#### Scenario: Dialect-specific highlighting
- **Given** 连接不同类型数据源
- **When** 数据源为 PostgreSQL
- **Then** 高亮 PostgreSQL 特有语法
- **And** 如 :: 类型转换、RETURNING 子句

### Requirement: Auto-completion
系统 SHALL 提供此功能。
智能自动补全。

#### Scenario: Table name completion
- **Given** 用户输入 "FROM "
- **When** 触发自动补全
- **Then** 显示可用表名列表
- **And** 按相关性排序

#### Scenario: Column name completion
- **Given** 用户已指定表名
- **When** 输入列名部分
- **Then** 显示该表的列名
- **And** 显示列类型和注释

#### Scenario: Function completion
- **Given** 用户输入函数名开头
- **When** 触发自动补全
- **Then** 显示匹配的函数
- **And** 显示函数签名和说明

#### Scenario: Join completion
- **Given** 用户输入 "JOIN"
- **When** 选择目标表
- **Then** 自动建议关联条件
- **And** 基于外键关系推断

### Requirement: Query Execution
系统 SHALL 提供此功能。
查询执行功能。

#### Scenario: Execute query
- **Given** 用户编写 SQL 查询
- **When** 点击执行或按 Ctrl+Enter
- **Then** 发送查询到后端
- **And** 显示执行进度

#### Scenario: Cancel running query
- **Given** 查询正在执行
- **When** 点击取消按钮
- **Then** 取消查询执行
- **And** 显示已取消状态

#### Scenario: Execute selection
- **Given** 用户选中部分 SQL
- **When** 执行
- **Then** 只执行选中的语句
- **And** 不选中时执行光标所在语句

#### Scenario: Query timeout
- **Given** 查询执行超过阈值（5分钟）
- **When** 超时发生
- **Then** 自动取消查询
- **And** 提示用户优化查询

### Requirement: Query Results
系统 SHALL 提供此功能。
查询结果展示。

#### Scenario: Display tabular results
- **Given** 查询返回数据
- **When** 显示结果
- **Then** 以表格形式展示
- **And** 支持列排序、筛选

#### Scenario: Large result set
- **Given** 结果超过 1000 行
- **When** 显示结果
- **Then** 使用虚拟滚动
- **And** 分页加载更多数据

#### Scenario: Export results
- **Given** 查询结果已显示
- **When** 点击导出
- **Then** 支持导出为 CSV、Excel、JSON
- **And** 可选择导出全部或当前页

#### Scenario: Visualize results
- **Given** 查询结果适合可视化
- **When** 点击"可视化"
- **Then** 切换到图表视图
- **And** 根据数据类型推荐图表

### Requirement: Execution Plan
系统 SHALL 提供此功能。
查询执行计划。

#### Scenario: View explain plan
- **Given** 用户想分析查询性能
- **When** 点击"执行计划"
- **Then** 执行 EXPLAIN ANALYZE
- **And** 以树形结构显示执行计划

#### Scenario: Plan visualization
- **Given** 执行计划已生成
- **When** 切换到图形视图
- **Then** 以流程图形式显示
- **And** 节点显示成本和行数

#### Scenario: Highlight expensive operations
- **Given** 执行计划显示
- **When** 存在高成本操作
- **Then** 用颜色标记（红色=高成本）
- **And** 显示优化建议

### Requirement: Query History
系统 SHALL 提供此功能。
查询历史管理。

#### Scenario: View query history
- **Given** 用户执行过查询
- **When** 打开历史面板
- **Then** 显示最近执行的查询
- **And** 显示执行时间和状态

#### Scenario: Re-run historical query
- **Given** 查看历史查询
- **When** 点击某条记录
- **Then** 将 SQL 加载到编辑器
- **And** 可直接执行

#### Scenario: Clear history
- **Given** 历史记录很多
- **When** 点击清除
- **Then** 可选择时间范围清除
- **And** 确认后清除

### Requirement: Saved Queries
系统 SHALL 提供此功能。
保存查询。

#### Scenario: Save query
- **Given** 用户编写了常用查询
- **When** 点击保存
- **Then** 输入名称和描述
- **And** 保存到个人或共享空间

#### Scenario: Organize with folders
- **Given** 有多个保存的查询
- **When** 管理查询
- **Then** 可创建文件夹组织
- **And** 支持拖拽移动

#### Scenario: Share saved query
- **Given** 用户保存了查询
- **When** 点击分享
- **Then** 可分享给他人
- **And** 设置权限（查看/编辑）

### Requirement: Schema Explorer
系统 SHALL 提供此功能。
Schema 浏览器。

#### Scenario: Browse database schema
- **Given** 已连接数据源
- **When** 打开 Schema 面板
- **Then** 显示数据库、表、列层级
- **And** 支持搜索

#### Scenario: View column details
- **Given** 选中某列
- **When** 查看详情
- **Then** 显示类型、是否可空、默认值
- **And** 显示列注释

#### Scenario: Insert table/column name
- **Given** 用户在 Schema 面板
- **When** 双击表名或列名
- **Then** 名称插入到编辑器光标位置
- **And** 自动添加必要的引号

## Technical Notes

### 组件结构

```
frontend/src/components/sql/
├── SQLEditor.tsx             # 主组件
├── EditorToolbar.tsx         # 工具栏
├── EditorTabs.tsx            # 标签页
├── ResultsPanel.tsx          # 结果面板
├── TableView.tsx             # 表格视图
├── ChartView.tsx             # 图表视图
├── ExecutionPlan.tsx         # 执行计划
├── SchemaExplorer.tsx        # Schema 浏览器
├── QueryHistory.tsx          # 查询历史
├── SavedQueries.tsx          # 保存的查询
└── hooks/
    ├── useMonacoEditor.ts    # Editor Hook
    ├── useSQLCompletion.ts   # 自动补全
    ├── useQueryExecution.ts  # 查询执行
    └── useSchemaContext.ts   # Schema 上下文
```

### 键盘快捷键

| 快捷键 | 功能 |
|--------|------|
| Ctrl+Enter | 执行查询 |
| Ctrl+Shift+Enter | 执行选中 |
| Ctrl+S | 保存查询 |
| Ctrl+Space | 触发补全 |
| Ctrl+/ | 注释行 |
| Ctrl+Shift+F | 格式化 |
| F5 | 刷新 Schema |
