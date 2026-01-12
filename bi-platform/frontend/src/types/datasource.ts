/**
 * 数据源相关类型定义
 * 对应后端: backend/shared/domain/src/entities/datasource.rs
 */

import type { BaseEntity, ConnectionStatus } from './common';

// 数据源类型
export type DataSourceType =
  // 关系型数据库
  | 'postgresql'
  | 'mysql'
  | 'sqlserver'
  | 'oracle'
  | 'sqlite'
  // 云数据仓库
  | 'bigquery'
  | 'snowflake'
  | 'redshift'
  | 'databricks'
  | 'clickhouse'
  // 文件格式
  | 'csv'
  | 'excel'
  | 'json'
  | 'parquet'
  // API
  | 'rest_api'
  | 'graphql'
  // 流数据
  | 'kafka'
  | 'kinesis';

// 数据源类别
export type DataSourceCategory =
  | 'database'
  | 'warehouse'
  | 'file'
  | 'api'
  | 'stream';

// SSL 模式
export type SslMode =
  | 'disable'
  | 'prefer'
  | 'require'
  | 'verify_ca'
  | 'verify_full';

// 凭证类型
export type CredentialType =
  | 'service_account'
  | 'oauth'
  | 'api_key'
  | 'basic';

// 文件存储类型
export type FileStorageType = 'local' | 's3' | 'azure' | 'gcs';

// 偏移重置策略
export type OffsetReset = 'latest' | 'earliest' | 'none';

// 数据源实体
export interface DataSource extends BaseEntity {
  name: string;
  description?: string;
  sourceType: DataSourceType;
  connectionConfig: ConnectionConfig;
  status: ConnectionStatus;
  lastSyncAt?: string;
  lastHealthCheckAt?: string;
  metadata?: DataSourceMetadata;
  config?: Record<string, any>;
}

// 连接配置联合类型
export type ConnectionConfig =
  | DatabaseConnectionConfig
  | CloudWarehouseConfig
  | FileSourceConfig
  | ApiSourceConfig
  | StreamSourceConfig;

// 数据库连接配置
export interface DatabaseConnectionConfig {
  type: 'database';
  host: string;
  port: number;
  database: string;
  username: string;
  password?: string;
  sslMode?: SslMode;
  extraParams?: Record<string, string>;
}

// 云数据仓库配置
export interface CloudWarehouseConfig {
  type: 'warehouse';
  projectId?: string;
  account?: string;
  warehouse?: string;
  database: string;
  schema?: string;
  credentials: CredentialConfig;
}

// 凭证配置
export interface CredentialConfig {
  type: CredentialType;
  value: string;
  secretKey?: string;
}

// 文件源配置
export interface FileSourceConfig {
  type: 'file';
  storageType: FileStorageType;
  path: string;
  delimiter?: string;
  encoding?: string;
  hasHeader?: boolean;
  // S3/Azure/GCS 相关
  bucket?: string;
  accessKey?: string;
  secretKey?: string;
  region?: string;
}

// API 源配置
export interface ApiSourceConfig {
  type: 'api';
  baseUrl: string;
  authType: 'none' | 'basic' | 'bearer' | 'api_key' | 'oauth2';
  headers?: Record<string, string>;
  queryParams?: Record<string, string>;
  // 认证相关
  username?: string;
  password?: string;
  token?: string;
  apiKey?: string;
  apiKeyHeader?: string;
}

// 流数据源配置
export interface StreamSourceConfig {
  type: 'stream';
  bootstrapServers: string;
  topic: string;
  consumerGroup?: string;
  offsetReset?: OffsetReset;
  // Kinesis 相关
  streamName?: string;
  region?: string;
}

// 数据源元数据
export interface DataSourceMetadata {
  tablesCount?: number;
  lastSchemaSync?: string;
  version?: string;
  capabilities?: DataSourceCapabilities;
}

// 数据源能力
export interface DataSourceCapabilities {
  supportsTransactions: boolean;
  supportsStreaming: boolean;
  supportsFullTextSearch: boolean;
  supportsSchemaBrowsing: boolean;
  supportsQueryCancellation: boolean;
}

// 数据源 Schema
export interface DataSourceSchema {
  tables: TableSchema[];
  views?: TableSchema[];
}

// 表 Schema
export interface TableSchema {
  name: string;
  schema?: string;
  catalog?: string;
  type: 'table' | 'view' | 'materialized_view';
  columns: ColumnSchema[];
  primaryKey?: string[];
  foreignKeys?: ForeignKeySchema[];
  rowCount?: number;
  sizeBytes?: number;
}

// 列 Schema
export interface ColumnSchema {
  name: string;
  dataType: string;
  nullable: boolean;
  defaultValue?: string;
  isPrimaryKey: boolean;
  isForeignKey: boolean;
  comment?: string;
}

// 外键 Schema
export interface ForeignKeySchema {
  name: string;
  columns: string[];
  referencedTable: string;
  referencedColumns: string[];
}

// 测试连接请求
export interface TestConnectionRequest {
  sourceType: DataSourceType;
  connectionConfig: ConnectionConfig;
}

// 测试连接结果
export interface TestConnectionResult {
  success: boolean;
  message: string;
  latencyMs?: number;
  serverVersion?: string;
  details?: Record<string, unknown>;
}

// 创建数据源请求
export interface CreateDataSourceRequest {
  name: string;
  description?: string;
  sourceType: DataSourceType;
  connectionConfig: ConnectionConfig;
}

// 更新数据源请求
export interface UpdateDataSourceRequest {
  name?: string;
  description?: string;
  connectionConfig?: Partial<ConnectionConfig>;
}

// 同步元数据结果
export interface SyncMetadataResult {
  status: 'completed' | 'failed';
  tablesSynced: number;
  columnsSynced: number;
  durationMs: number;
  errors?: string[];
}

// 数据源类型信息
export interface DataSourceTypeInfo {
  type: DataSourceType;
  category: DataSourceCategory;
  name: string;
  description: string;
  icon: string;
  defaultPort?: number;
  configFields: DataSourceConfigField[];
}

// 配置字段定义
export interface DataSourceConfigField {
  name: string;
  label: string;
  type: 'text' | 'password' | 'number' | 'select' | 'checkbox' | 'textarea';
  required: boolean;
  placeholder?: string;
  defaultValue?: string | number | boolean;
  options?: Array<{ label: string; value: string }>;
  validation?: {
    pattern?: string;
    min?: number;
    max?: number;
  };
}

// 获取数据源类型信息
export function getDataSourceTypeInfo(type: DataSourceType): DataSourceTypeInfo {
  const typeInfoMap: Record<DataSourceType, Omit<DataSourceTypeInfo, 'type'>> = {
    postgresql: {
      category: 'database',
      name: 'PostgreSQL',
      description: '开源关系型数据库',
      icon: 'postgresql',
      defaultPort: 5432,
      configFields: [],
    },
    mysql: {
      category: 'database',
      name: 'MySQL',
      description: '流行的开源关系型数据库',
      icon: 'mysql',
      defaultPort: 3306,
      configFields: [],
    },
    sqlserver: {
      category: 'database',
      name: 'SQL Server',
      description: 'Microsoft SQL Server',
      icon: 'sqlserver',
      defaultPort: 1433,
      configFields: [],
    },
    oracle: {
      category: 'database',
      name: 'Oracle',
      description: 'Oracle Database',
      icon: 'oracle',
      defaultPort: 1521,
      configFields: [],
    },
    sqlite: {
      category: 'database',
      name: 'SQLite',
      description: '轻量级嵌入式数据库',
      icon: 'sqlite',
      configFields: [],
    },
    bigquery: {
      category: 'warehouse',
      name: 'Google BigQuery',
      description: 'Google 云数据仓库',
      icon: 'bigquery',
      configFields: [],
    },
    snowflake: {
      category: 'warehouse',
      name: 'Snowflake',
      description: '云原生数据仓库',
      icon: 'snowflake',
      configFields: [],
    },
    redshift: {
      category: 'warehouse',
      name: 'Amazon Redshift',
      description: 'AWS 数据仓库',
      icon: 'redshift',
      defaultPort: 5439,
      configFields: [],
    },
    databricks: {
      category: 'warehouse',
      name: 'Databricks',
      description: '统一数据分析平台',
      icon: 'databricks',
      configFields: [],
    },
    clickhouse: {
      category: 'warehouse',
      name: 'ClickHouse',
      description: '列式数据库',
      icon: 'clickhouse',
      defaultPort: 8123,
      configFields: [],
    },
    csv: {
      category: 'file',
      name: 'CSV',
      description: 'CSV 文件',
      icon: 'file-csv',
      configFields: [],
    },
    excel: {
      category: 'file',
      name: 'Excel',
      description: 'Excel 文件',
      icon: 'file-excel',
      configFields: [],
    },
    json: {
      category: 'file',
      name: 'JSON',
      description: 'JSON 文件',
      icon: 'file-json',
      configFields: [],
    },
    parquet: {
      category: 'file',
      name: 'Parquet',
      description: 'Apache Parquet 文件',
      icon: 'file-parquet',
      configFields: [],
    },
    rest_api: {
      category: 'api',
      name: 'REST API',
      description: 'RESTful API',
      icon: 'api',
      configFields: [],
    },
    graphql: {
      category: 'api',
      name: 'GraphQL',
      description: 'GraphQL API',
      icon: 'graphql',
      configFields: [],
    },
    kafka: {
      category: 'stream',
      name: 'Apache Kafka',
      description: '分布式流处理平台',
      icon: 'kafka',
      defaultPort: 9092,
      configFields: [],
    },
    kinesis: {
      category: 'stream',
      name: 'Amazon Kinesis',
      description: 'AWS 流数据服务',
      icon: 'kinesis',
      configFields: [],
    },
  };

  return { type, ...typeInfoMap[type] };
}
