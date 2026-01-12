# Spec: DataSource Connectors Extension

## Overview

扩展数据源连接器支持，从当前 2 种（PostgreSQL、MySQL）扩展到 10+ 种，覆盖主流关系型数据库、列式数据库、云数仓和文件格式。

## ADDED Requirements

### Requirement: ClickHouse Connector
系统 SHALL 提供此功能。
支持 ClickHouse 列式数据库连接，适用于大规模分析场景。

#### Scenario: Connect to ClickHouse cluster
- **Given** 用户配置了 ClickHouse 连接信息（主机、端口、数据库、用户名、密码）
- **When** 用户点击"测试连接"
- **Then** 系统验证连接并返回连接状态
- **And** 成功时显示可用的数据库和表列表

#### Scenario: Execute analytical query on ClickHouse
- **Given** 已建立 ClickHouse 连接
- **When** 执行包含聚合的大数据量查询
- **Then** 系统利用 ClickHouse 的列式存储优化查询性能
- **And** 返回查询结果在 5 秒内（百万级数据）

### Requirement: SQL Server Connector
系统 SHALL 提供此功能。
支持 Microsoft SQL Server 连接，包括 Azure SQL Database。

#### Scenario: Connect with Windows Authentication
- **Given** 用户选择 Windows 身份验证
- **When** 配置 SQL Server 连接
- **Then** 系统使用 NTLM/Kerberos 进行身份验证
- **And** 成功连接并获取 Schema 信息

#### Scenario: Connect with SQL Authentication
- **Given** 用户选择 SQL Server 身份验证
- **When** 提供用户名和密码
- **Then** 系统建立安全连接
- **And** 支持 TLS 加密传输

### Requirement: Snowflake Connector
系统 SHALL 提供此功能。
支持 Snowflake 云数仓连接。

#### Scenario: OAuth authentication to Snowflake
- **Given** 用户配置 Snowflake 账户和 OAuth 凭证
- **When** 发起连接请求
- **Then** 系统通过 OAuth2 获取访问令牌
- **And** 自动管理 Warehouse 启动和暂停

#### Scenario: Query with role switching
- **Given** 已连接 Snowflake
- **When** 用户选择不同的角色执行查询
- **Then** 系统在查询前切换角色
- **And** 应用相应的权限策略

### Requirement: BigQuery Connector
系统 SHALL 提供此功能。
支持 Google BigQuery 连接。

#### Scenario: Service account authentication
- **Given** 用户上传 GCP 服务账号 JSON 密钥
- **When** 配置 BigQuery 连接
- **Then** 系统验证服务账号权限
- **And** 获取可访问的数据集和表

#### Scenario: Query with cost estimation
- **Given** 用户准备执行查询
- **When** 查看查询详情
- **Then** 系统显示预估扫描数据量和费用
- **And** 用户确认后执行查询

### Requirement: Oracle Connector
系统 SHALL 提供此功能。
支持 Oracle Database 连接。

#### Scenario: Connect with TNS configuration
- **Given** 用户配置 Oracle TNS 连接字符串
- **When** 建立连接
- **Then** 系统解析 TNS 并建立连接
- **And** 支持 Oracle 特有的数据类型

### Requirement: Druid Connector
系统 SHALL 提供此功能。
支持 Apache Druid 实时分析数据库。

#### Scenario: Query Druid datasource
- **Given** 已配置 Druid 连接
- **When** 执行时间序列查询
- **Then** 系统生成优化的 Druid Native Query
- **And** 利用 Druid 的实时能力返回结果

### Requirement: File Data Sources
系统 SHALL 提供此功能。
支持 CSV、Excel、Parquet 文件作为数据源。

#### Scenario: Upload and parse CSV file
- **Given** 用户上传 CSV 文件（最大 100MB）
- **When** 系统解析文件
- **Then** 自动检测分隔符、编码、数据类型
- **And** 显示数据预览和 Schema 推断结果

#### Scenario: Parse Excel with multiple sheets
- **Given** 用户上传包含多个工作表的 Excel 文件
- **When** 系统解析文件
- **Then** 列出所有工作表供用户选择
- **And** 支持选择特定范围的单元格

#### Scenario: Read Parquet file from S3
- **Given** 用户配置 S3 路径和凭证
- **When** 选择 Parquet 文件
- **Then** 系统读取 Parquet 元数据
- **And** 支持分区裁剪和列投影优化

### Requirement: REST API Data Source
系统 SHALL 提供此功能。
支持 REST API 作为数据源。

#### Scenario: Configure REST API endpoint
- **Given** 用户配置 API 端点 URL、认证方式、请求模板
- **When** 测试连接
- **Then** 系统发送测试请求并解析响应
- **And** 根据 JSON 响应推断 Schema

#### Scenario: Paginated API data fetch
- **Given** API 返回分页数据
- **When** 执行数据查询
- **Then** 系统自动处理分页逻辑
- **And** 合并所有页面数据返回

### Requirement: GraphQL Data Source
系统 SHALL 提供此功能。
支持 GraphQL API 作为数据源。

#### Scenario: Introspect GraphQL schema
- **Given** 用户配置 GraphQL 端点
- **When** 连接成功
- **Then** 系统执行 introspection 查询
- **And** 展示可用的 Types 和 Fields

## MODIFIED Requirements

### REQ-DSC-M01: Connection Pool Management
增强连接池管理，支持更多数据源类型的连接池。

#### Scenario: Pool sizing based on datasource type
- **Given** 不同类型的数据源有不同的连接特性
- **When** 系统初始化连接池
- **Then** 根据数据源类型自动调整池大小
- **And** 列式数据库使用较大池，云数仓使用较小池

### REQ-DSC-M02: Metadata Caching
统一元数据缓存策略。

#### Scenario: Cache invalidation on schema change
- **Given** 数据源 Schema 发生变更
- **When** 用户触发元数据刷新
- **Then** 系统清除相关缓存
- **And** 重新获取最新 Schema 信息

## Technical Notes

### 连接器实现优先级

| 优先级 | 连接器 | 预估工作量 |
|--------|--------|-----------|
| P0 | ClickHouse | 3 天 |
| P0 | SQL Server | 3 天 |
| P0 | Snowflake | 4 天 |
| P0 | BigQuery | 4 天 |
| P1 | Oracle | 3 天 |
| P1 | Druid | 3 天 |
| P1 | File (CSV/Excel/Parquet) | 4 天 |
| P2 | REST API | 3 天 |
| P2 | GraphQL | 3 天 |

### 依赖库

- **ClickHouse**: `clickhouse-rs`
- **SQL Server**: `tiberius`
- **Snowflake**: REST API + `reqwest`
- **BigQuery**: `gcp-bigquery-client`
- **Oracle**: `oracle`
- **Druid**: REST API
- **Parquet**: `parquet`
- **Excel**: `calamine`
