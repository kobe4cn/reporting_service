/**
 * 数据源连接器表单组件
 * 根据数据源类型动态渲染不同的配置表单，支持 SSL、认证配置和连接测试
 */

import React, { useState, useCallback, useMemo } from 'react';
import {
  Box,
  Button,
  Container,
  SpaceBetween,
  FormField,
  Input,
  Select,
  Toggle,
  Header,
  ColumnLayout,
  Alert,
  ExpandableSection,
  Textarea,
  Tabs,
  StatusIndicator,
  AttributeEditor,
} from '@cloudscape-design/components';
import type { SelectProps } from '@cloudscape-design/components';
import type {
  DataSourceType,
  ConnectionConfig,
  DatabaseConnectionConfig,
  CloudWarehouseConfig,
  FileSourceConfig,
  ApiSourceConfig,
  SslMode,
  CredentialType,
  FileStorageType,
  OffsetReset,
  TestConnectionResult,
} from '@/types';
// 直接从 datasource.ts 导入以避免与 streaming.ts 的 StreamSourceConfig 冲突
import type { StreamSourceConfig as DataSourceStreamConfig } from '@/types/datasource';
import { getDataSourceTypeInfo } from '@/types';

// ============================================================================
// 类型定义
// ============================================================================

export interface DataSourceConnectorFormProps {
  /** 数据源类型 */
  sourceType: DataSourceType;
  /** 连接配置 */
  config: ConnectionConfig;
  /** 配置变更回调 */
  onChange: (config: ConnectionConfig) => void;
  /** 测试连接回调 */
  onTest?: () => void;
  /** 测试结果 */
  testResult?: TestConnectionResult | null;
  /** 是否加载中 */
  isLoading?: boolean;
  /** 只读模式 */
  readOnly?: boolean;
}

// ============================================================================
// 常量定义
// ============================================================================

// SSL 模式选项
const SSL_MODE_OPTIONS: SelectProps.Option[] = [
  { label: '禁用', value: 'disable', description: '不使用 SSL' },
  { label: '偏好', value: 'prefer', description: '优先使用 SSL，但不强制' },
  { label: '要求', value: 'require', description: '必须使用 SSL' },
  { label: '验证 CA', value: 'verify_ca', description: '验证服务器证书' },
  { label: '完全验证', value: 'verify_full', description: '验证证书和主机名' },
];

// 凭证类型选项
const CREDENTIAL_TYPE_OPTIONS: SelectProps.Option[] = [
  { label: '服务账号', value: 'service_account' },
  { label: 'OAuth', value: 'oauth' },
  { label: 'API 密钥', value: 'api_key' },
  { label: '基本认证', value: 'basic' },
];

// 文件存储类型选项
const FILE_STORAGE_OPTIONS: SelectProps.Option[] = [
  { label: '本地文件', value: 'local' },
  { label: 'Amazon S3', value: 's3' },
  { label: 'Azure Blob', value: 'azure' },
  { label: 'Google Cloud Storage', value: 'gcs' },
];

// API 认证类型选项
const API_AUTH_TYPE_OPTIONS: SelectProps.Option[] = [
  { label: '无认证', value: 'none' },
  { label: '基本认证', value: 'basic' },
  { label: 'Bearer Token', value: 'bearer' },
  { label: 'API Key', value: 'api_key' },
  { label: 'OAuth 2.0', value: 'oauth2' },
];

// 偏移重置选项
const OFFSET_RESET_OPTIONS: SelectProps.Option[] = [
  { label: '最新', value: 'latest', description: '从最新消息开始消费' },
  { label: '最早', value: 'earliest', description: '从最早消息开始消费' },
  { label: '无', value: 'none', description: '不自动重置' },
];

// 数据库类型对应的默认端口
const DEFAULT_PORTS: Partial<Record<DataSourceType, number>> = {
  postgresql: 5432,
  mysql: 3306,
  sqlserver: 1433,
  oracle: 1521,
  clickhouse: 8123,
  redshift: 5439,
  kafka: 9092,
};

// ============================================================================
// 工具函数
// ============================================================================

// 获取数据源分类
function getSourceCategory(sourceType: DataSourceType): string {
  const databaseTypes: DataSourceType[] = ['postgresql', 'mysql', 'sqlserver', 'oracle', 'sqlite'];
  const warehouseTypes: DataSourceType[] = ['bigquery', 'snowflake', 'redshift', 'databricks', 'clickhouse'];
  const fileTypes: DataSourceType[] = ['csv', 'excel', 'json', 'parquet'];
  const apiTypes: DataSourceType[] = ['rest_api', 'graphql'];
  const streamTypes: DataSourceType[] = ['kafka', 'kinesis'];

  if (databaseTypes.includes(sourceType)) return 'database';
  if (warehouseTypes.includes(sourceType)) return 'warehouse';
  if (fileTypes.includes(sourceType)) return 'file';
  if (apiTypes.includes(sourceType)) return 'api';
  if (streamTypes.includes(sourceType)) return 'stream';
  return 'database';
}

// 创建默认数据库配置
function createDefaultDatabaseConfig(): DatabaseConnectionConfig {
  return {
    type: 'database',
    host: '',
    port: 5432,
    database: '',
    username: '',
    password: '',
    sslMode: 'prefer',
  };
}

// 创建默认数据仓库配置
function createDefaultWarehouseConfig(): CloudWarehouseConfig {
  return {
    type: 'warehouse',
    database: '',
    credentials: {
      type: 'service_account',
      value: '',
    },
  };
}

// 创建默认文件配置
function createDefaultFileConfig(): FileSourceConfig {
  return {
    type: 'file',
    storageType: 'local',
    path: '',
    hasHeader: true,
    encoding: 'utf-8',
  };
}

// 创建默认 API 配置
function createDefaultApiConfig(): ApiSourceConfig {
  return {
    type: 'api',
    baseUrl: '',
    authType: 'none',
  };
}

// 创建默认流配置
function createDefaultStreamConfig(): DataSourceStreamConfig {
  return {
    type: 'stream',
    bootstrapServers: '',
    topic: '',
    offsetReset: 'latest',
  };
}

// ============================================================================
// 子表单组件
// ============================================================================

/**
 * 数据库连接配置表单
 */
function DatabaseConnectionForm({
  sourceType,
  config,
  onChange,
  readOnly = false,
}: {
  sourceType: DataSourceType;
  config: DatabaseConnectionConfig;
  onChange: (config: DatabaseConnectionConfig) => void;
  readOnly?: boolean;
}) {
  const typeInfo = getDataSourceTypeInfo(sourceType);
  const defaultPort = DEFAULT_PORTS[sourceType] || 5432;

  // SQLite 只需要文件路径
  if (sourceType === 'sqlite') {
    return (
      <SpaceBetween size="m">
        <FormField
          label="数据库文件路径"
          description="SQLite 数据库文件的完整路径"
        >
          <Input
            value={config.database}
            onChange={({ detail }) => onChange({ ...config, database: detail.value })}
            placeholder="/path/to/database.db"
            disabled={readOnly}
          />
        </FormField>
      </SpaceBetween>
    );
  }

  return (
    <SpaceBetween size="l">
      {/* 基本连接信息 */}
      <ColumnLayout columns={2}>
        <FormField label="主机地址" constraintText="数据库服务器的 IP 或域名">
          <Input
            value={config.host}
            onChange={({ detail }) => onChange({ ...config, host: detail.value })}
            placeholder="localhost"
            disabled={readOnly}
          />
        </FormField>
        <FormField label="端口" constraintText={`默认端口: ${defaultPort}`}>
          <Input
            value={String(config.port || defaultPort)}
            onChange={({ detail }) =>
              onChange({ ...config, port: parseInt(detail.value) || defaultPort })
            }
            type="number"
            disabled={readOnly}
          />
        </FormField>
      </ColumnLayout>

      <FormField label="数据库名称" constraintText="要连接的数据库名称">
        <Input
          value={config.database}
          onChange={({ detail }) => onChange({ ...config, database: detail.value })}
          placeholder="my_database"
          disabled={readOnly}
        />
      </FormField>

      {/* 认证信息 */}
      <ColumnLayout columns={2}>
        <FormField label="用户名">
          <Input
            value={config.username}
            onChange={({ detail }) => onChange({ ...config, username: detail.value })}
            placeholder="admin"
            disabled={readOnly}
          />
        </FormField>
        <FormField label="密码">
          <Input
            value={config.password || ''}
            onChange={({ detail }) => onChange({ ...config, password: detail.value })}
            type="password"
            disabled={readOnly}
          />
        </FormField>
      </ColumnLayout>

      {/* SSL 配置 */}
      <ExpandableSection headerText="SSL 配置" variant="footer">
        <SpaceBetween size="m">
          <FormField label="SSL 模式" description="选择与数据库的 SSL 连接模式">
            <Select
              selectedOption={
                SSL_MODE_OPTIONS.find((o) => o.value === config.sslMode) || null
              }
              onChange={({ detail }) =>
                onChange({ ...config, sslMode: detail.selectedOption.value as SslMode })
              }
              options={SSL_MODE_OPTIONS}
              disabled={readOnly}
            />
          </FormField>
        </SpaceBetween>
      </ExpandableSection>

      {/* 额外参数 */}
      <ExpandableSection headerText="高级设置" variant="footer">
        <FormField
          label="额外连接参数"
          description="以 key=value 格式输入，每行一个参数"
        >
          <Textarea
            value={
              config.extraParams
                ? Object.entries(config.extraParams)
                    .map(([k, v]) => `${k}=${v}`)
                    .join('\n')
                : ''
            }
            onChange={({ detail }) => {
              const params: Record<string, string> = {};
              detail.value.split('\n').forEach((line) => {
                const [key, ...valueParts] = line.split('=');
                if (key && valueParts.length > 0) {
                  params[key.trim()] = valueParts.join('=').trim();
                }
              });
              onChange({ ...config, extraParams: Object.keys(params).length > 0 ? params : undefined });
            }}
            rows={3}
            placeholder="connect_timeout=10&#10;application_name=bi_platform"
            disabled={readOnly}
          />
        </FormField>
      </ExpandableSection>
    </SpaceBetween>
  );
}

/**
 * 云数据仓库配置表单
 */
function CloudWarehouseForm({
  sourceType,
  config,
  onChange,
  readOnly = false,
}: {
  sourceType: DataSourceType;
  config: CloudWarehouseConfig;
  onChange: (config: CloudWarehouseConfig) => void;
  readOnly?: boolean;
}) {
  // BigQuery 特有配置
  if (sourceType === 'bigquery') {
    return (
      <SpaceBetween size="l">
        <FormField label="项目 ID" constraintText="Google Cloud 项目 ID">
          <Input
            value={config.projectId || ''}
            onChange={({ detail }) => onChange({ ...config, projectId: detail.value })}
            placeholder="my-gcp-project"
            disabled={readOnly}
          />
        </FormField>
        <FormField label="数据集" constraintText="BigQuery 数据集名称">
          <Input
            value={config.database}
            onChange={({ detail }) => onChange({ ...config, database: detail.value })}
            placeholder="my_dataset"
            disabled={readOnly}
          />
        </FormField>
        <FormField
          label="服务账号密钥"
          description="JSON 格式的服务账号凭证"
        >
          <Textarea
            value={config.credentials.value}
            onChange={({ detail }) =>
              onChange({
                ...config,
                credentials: { ...config.credentials, value: detail.value },
              })
            }
            rows={6}
            placeholder='{"type": "service_account", "project_id": "...", ...}'
            disabled={readOnly}
          />
        </FormField>
      </SpaceBetween>
    );
  }

  // Snowflake 特有配置
  if (sourceType === 'snowflake') {
    return (
      <SpaceBetween size="l">
        <ColumnLayout columns={2}>
          <FormField label="账户标识符" constraintText="Snowflake 账户 ID">
            <Input
              value={config.account || ''}
              onChange={({ detail }) => onChange({ ...config, account: detail.value })}
              placeholder="xy12345.us-east-1"
              disabled={readOnly}
            />
          </FormField>
          <FormField label="仓库" constraintText="计算仓库名称">
            <Input
              value={config.warehouse || ''}
              onChange={({ detail }) => onChange({ ...config, warehouse: detail.value })}
              placeholder="COMPUTE_WH"
              disabled={readOnly}
            />
          </FormField>
        </ColumnLayout>
        <ColumnLayout columns={2}>
          <FormField label="数据库">
            <Input
              value={config.database}
              onChange={({ detail }) => onChange({ ...config, database: detail.value })}
              placeholder="MY_DB"
              disabled={readOnly}
            />
          </FormField>
          <FormField label="Schema">
            <Input
              value={config.schema || ''}
              onChange={({ detail }) => onChange({ ...config, schema: detail.value })}
              placeholder="PUBLIC"
              disabled={readOnly}
            />
          </FormField>
        </ColumnLayout>
        <FormField label="凭证类型">
          <Select
            selectedOption={
              CREDENTIAL_TYPE_OPTIONS.find((o) => o.value === config.credentials.type) || null
            }
            onChange={({ detail }) =>
              onChange({
                ...config,
                credentials: {
                  ...config.credentials,
                  type: detail.selectedOption.value as CredentialType,
                },
              })
            }
            options={CREDENTIAL_TYPE_OPTIONS}
            disabled={readOnly}
          />
        </FormField>
        {config.credentials.type === 'basic' && (
          <ColumnLayout columns={2}>
            <FormField label="用户名">
              <Input
                value={config.credentials.value}
                onChange={({ detail }) =>
                  onChange({
                    ...config,
                    credentials: { ...config.credentials, value: detail.value },
                  })
                }
                disabled={readOnly}
              />
            </FormField>
            <FormField label="密码">
              <Input
                value={config.credentials.secretKey || ''}
                onChange={({ detail }) =>
                  onChange({
                    ...config,
                    credentials: { ...config.credentials, secretKey: detail.value },
                  })
                }
                type="password"
                disabled={readOnly}
              />
            </FormField>
          </ColumnLayout>
        )}
      </SpaceBetween>
    );
  }

  // Redshift 配置（类似 PostgreSQL）
  if (sourceType === 'redshift') {
    return (
      <SpaceBetween size="l">
        <ColumnLayout columns={2}>
          <FormField label="集群端点">
            <Input
              value={config.account || ''}
              onChange={({ detail }) => onChange({ ...config, account: detail.value })}
              placeholder="my-cluster.xxx.us-east-1.redshift.amazonaws.com"
              disabled={readOnly}
            />
          </FormField>
          <FormField label="端口">
            <Input
              value={config.warehouse || '5439'}
              onChange={({ detail }) => onChange({ ...config, warehouse: detail.value })}
              type="number"
              disabled={readOnly}
            />
          </FormField>
        </ColumnLayout>
        <ColumnLayout columns={2}>
          <FormField label="数据库">
            <Input
              value={config.database}
              onChange={({ detail }) => onChange({ ...config, database: detail.value })}
              placeholder="dev"
              disabled={readOnly}
            />
          </FormField>
          <FormField label="Schema">
            <Input
              value={config.schema || ''}
              onChange={({ detail }) => onChange({ ...config, schema: detail.value })}
              placeholder="public"
              disabled={readOnly}
            />
          </FormField>
        </ColumnLayout>
        <ColumnLayout columns={2}>
          <FormField label="用户名">
            <Input
              value={config.credentials.value}
              onChange={({ detail }) =>
                onChange({
                  ...config,
                  credentials: { ...config.credentials, value: detail.value },
                })
              }
              disabled={readOnly}
            />
          </FormField>
          <FormField label="密码">
            <Input
              value={config.credentials.secretKey || ''}
              onChange={({ detail }) =>
                onChange({
                  ...config,
                  credentials: { ...config.credentials, secretKey: detail.value },
                })
              }
              type="password"
              disabled={readOnly}
            />
          </FormField>
        </ColumnLayout>
      </SpaceBetween>
    );
  }

  // Databricks 配置
  if (sourceType === 'databricks') {
    return (
      <SpaceBetween size="l">
        <FormField label="工作区 URL" constraintText="Databricks 工作区地址">
          <Input
            value={config.account || ''}
            onChange={({ detail }) => onChange({ ...config, account: detail.value })}
            placeholder="https://xxx.cloud.databricks.com"
            disabled={readOnly}
          />
        </FormField>
        <FormField label="HTTP 路径" constraintText="SQL 仓库的 HTTP 路径">
          <Input
            value={config.warehouse || ''}
            onChange={({ detail }) => onChange({ ...config, warehouse: detail.value })}
            placeholder="/sql/1.0/warehouses/xxx"
            disabled={readOnly}
          />
        </FormField>
        <ColumnLayout columns={2}>
          <FormField label="Catalog">
            <Input
              value={config.database}
              onChange={({ detail }) => onChange({ ...config, database: detail.value })}
              placeholder="hive_metastore"
              disabled={readOnly}
            />
          </FormField>
          <FormField label="Schema">
            <Input
              value={config.schema || ''}
              onChange={({ detail }) => onChange({ ...config, schema: detail.value })}
              placeholder="default"
              disabled={readOnly}
            />
          </FormField>
        </ColumnLayout>
        <FormField label="访问令牌" constraintText="个人访问令牌 (PAT)">
          <Input
            value={config.credentials.value}
            onChange={({ detail }) =>
              onChange({
                ...config,
                credentials: { ...config.credentials, value: detail.value },
              })
            }
            type="password"
            disabled={readOnly}
          />
        </FormField>
      </SpaceBetween>
    );
  }

  // ClickHouse 配置（类似数据库）
  if (sourceType === 'clickhouse') {
    return (
      <SpaceBetween size="l">
        <ColumnLayout columns={2}>
          <FormField label="主机地址">
            <Input
              value={config.account || ''}
              onChange={({ detail }) => onChange({ ...config, account: detail.value })}
              placeholder="localhost"
              disabled={readOnly}
            />
          </FormField>
          <FormField label="端口">
            <Input
              value={config.warehouse || '8123'}
              onChange={({ detail }) => onChange({ ...config, warehouse: detail.value })}
              type="number"
              disabled={readOnly}
            />
          </FormField>
        </ColumnLayout>
        <FormField label="数据库">
          <Input
            value={config.database}
            onChange={({ detail }) => onChange({ ...config, database: detail.value })}
            placeholder="default"
            disabled={readOnly}
          />
        </FormField>
        <ColumnLayout columns={2}>
          <FormField label="用户名">
            <Input
              value={config.credentials.value}
              onChange={({ detail }) =>
                onChange({
                  ...config,
                  credentials: { ...config.credentials, value: detail.value },
                })
              }
              placeholder="default"
              disabled={readOnly}
            />
          </FormField>
          <FormField label="密码">
            <Input
              value={config.credentials.secretKey || ''}
              onChange={({ detail }) =>
                onChange({
                  ...config,
                  credentials: { ...config.credentials, secretKey: detail.value },
                })
              }
              type="password"
              disabled={readOnly}
            />
          </FormField>
        </ColumnLayout>
      </SpaceBetween>
    );
  }

  // 默认数据仓库表单
  return (
    <SpaceBetween size="m">
      <FormField label="数据库">
        <Input
          value={config.database}
          onChange={({ detail }) => onChange({ ...config, database: detail.value })}
          disabled={readOnly}
        />
      </FormField>
      <FormField label="凭证">
        <Textarea
          value={config.credentials.value}
          onChange={({ detail }) =>
            onChange({
              ...config,
              credentials: { ...config.credentials, value: detail.value },
            })
          }
          rows={4}
          disabled={readOnly}
        />
      </FormField>
    </SpaceBetween>
  );
}

/**
 * 文件数据源配置表单
 */
function FileSourceForm({
  sourceType,
  config,
  onChange,
  readOnly = false,
}: {
  sourceType: DataSourceType;
  config: FileSourceConfig;
  onChange: (config: FileSourceConfig) => void;
  readOnly?: boolean;
}) {
  const isLocalStorage = config.storageType === 'local';

  return (
    <SpaceBetween size="l">
      <FormField label="存储类型" description="选择文件存储位置">
        <Select
          selectedOption={
            FILE_STORAGE_OPTIONS.find((o) => o.value === config.storageType) || null
          }
          onChange={({ detail }) =>
            onChange({ ...config, storageType: detail.selectedOption.value as FileStorageType })
          }
          options={FILE_STORAGE_OPTIONS}
          disabled={readOnly}
        />
      </FormField>

      {/* 云存储配置 */}
      {!isLocalStorage && (
        <SpaceBetween size="m">
          <ColumnLayout columns={2}>
            <FormField label="存储桶名称">
              <Input
                value={config.bucket || ''}
                onChange={({ detail }) => onChange({ ...config, bucket: detail.value })}
                placeholder="my-bucket"
                disabled={readOnly}
              />
            </FormField>
            <FormField label="区域">
              <Input
                value={config.region || ''}
                onChange={({ detail }) => onChange({ ...config, region: detail.value })}
                placeholder="us-east-1"
                disabled={readOnly}
              />
            </FormField>
          </ColumnLayout>
          <ColumnLayout columns={2}>
            <FormField label="访问密钥 ID">
              <Input
                value={config.accessKey || ''}
                onChange={({ detail }) => onChange({ ...config, accessKey: detail.value })}
                disabled={readOnly}
              />
            </FormField>
            <FormField label="访问密钥">
              <Input
                value={config.secretKey || ''}
                onChange={({ detail }) => onChange({ ...config, secretKey: detail.value })}
                type="password"
                disabled={readOnly}
              />
            </FormField>
          </ColumnLayout>
        </SpaceBetween>
      )}

      <FormField
        label="文件路径"
        description={isLocalStorage ? '本地文件的完整路径' : '云存储中的文件路径（相对于存储桶）'}
      >
        <Input
          value={config.path}
          onChange={({ detail }) => onChange({ ...config, path: detail.value })}
          placeholder={isLocalStorage ? '/path/to/file.csv' : 'data/file.csv'}
          disabled={readOnly}
        />
      </FormField>

      {/* CSV/Excel 特有配置 */}
      {(sourceType === 'csv' || sourceType === 'excel') && (
        <ExpandableSection headerText="文件解析选项" variant="footer">
          <SpaceBetween size="m">
            <Toggle
              checked={config.hasHeader ?? true}
              onChange={({ detail }) => onChange({ ...config, hasHeader: detail.checked })}
              disabled={readOnly}
            >
              首行为标题行
            </Toggle>

            {sourceType === 'csv' && (
              <ColumnLayout columns={2}>
                <FormField label="分隔符">
                  <Input
                    value={config.delimiter || ','}
                    onChange={({ detail }) => onChange({ ...config, delimiter: detail.value })}
                    placeholder=","
                    disabled={readOnly}
                  />
                </FormField>
                <FormField label="编码">
                  <Input
                    value={config.encoding || 'utf-8'}
                    onChange={({ detail }) => onChange({ ...config, encoding: detail.value })}
                    placeholder="utf-8"
                    disabled={readOnly}
                  />
                </FormField>
              </ColumnLayout>
            )}
          </SpaceBetween>
        </ExpandableSection>
      )}
    </SpaceBetween>
  );
}

/**
 * API 数据源配置表单
 */
function ApiSourceForm({
  sourceType,
  config,
  onChange,
  readOnly = false,
}: {
  sourceType: DataSourceType;
  config: ApiSourceConfig;
  onChange: (config: ApiSourceConfig) => void;
  readOnly?: boolean;
}) {
  const [headerItems, setHeaderItems] = useState<Array<{ key: string; value: string }>>(
    config.headers
      ? Object.entries(config.headers).map(([key, value]) => ({ key, value }))
      : []
  );

  // 同步 headers 到配置
  const updateHeaders = useCallback(
    (items: Array<{ key: string; value: string }>) => {
      setHeaderItems(items);
      const headers: Record<string, string> = {};
      items.forEach(({ key, value }) => {
        if (key) headers[key] = value;
      });
      onChange({ ...config, headers: Object.keys(headers).length > 0 ? headers : undefined });
    },
    [config, onChange]
  );

  return (
    <SpaceBetween size="l">
      <FormField
        label="基础 URL"
        description={sourceType === 'graphql' ? 'GraphQL 端点地址' : 'REST API 基础地址'}
      >
        <Input
          value={config.baseUrl}
          onChange={({ detail }) => onChange({ ...config, baseUrl: detail.value })}
          placeholder={sourceType === 'graphql' ? 'https://api.example.com/graphql' : 'https://api.example.com/v1'}
          disabled={readOnly}
        />
      </FormField>

      <FormField label="认证方式">
        <Select
          selectedOption={
            API_AUTH_TYPE_OPTIONS.find((o) => o.value === config.authType) || null
          }
          onChange={({ detail }) =>
            onChange({
              ...config,
              authType: detail.selectedOption.value as ApiSourceConfig['authType'],
            })
          }
          options={API_AUTH_TYPE_OPTIONS}
          disabled={readOnly}
        />
      </FormField>

      {/* 基本认证 */}
      {config.authType === 'basic' && (
        <ColumnLayout columns={2}>
          <FormField label="用户名">
            <Input
              value={config.username || ''}
              onChange={({ detail }) => onChange({ ...config, username: detail.value })}
              disabled={readOnly}
            />
          </FormField>
          <FormField label="密码">
            <Input
              value={config.password || ''}
              onChange={({ detail }) => onChange({ ...config, password: detail.value })}
              type="password"
              disabled={readOnly}
            />
          </FormField>
        </ColumnLayout>
      )}

      {/* Bearer Token */}
      {config.authType === 'bearer' && (
        <FormField label="Bearer Token">
          <Input
            value={config.token || ''}
            onChange={({ detail }) => onChange({ ...config, token: detail.value })}
            type="password"
            disabled={readOnly}
          />
        </FormField>
      )}

      {/* API Key */}
      {config.authType === 'api_key' && (
        <ColumnLayout columns={2}>
          <FormField label="API Key">
            <Input
              value={config.apiKey || ''}
              onChange={({ detail }) => onChange({ ...config, apiKey: detail.value })}
              type="password"
              disabled={readOnly}
            />
          </FormField>
          <FormField label="Header 名称" constraintText="API Key 放置的 Header">
            <Input
              value={config.apiKeyHeader || 'X-API-Key'}
              onChange={({ detail }) => onChange({ ...config, apiKeyHeader: detail.value })}
              placeholder="X-API-Key"
              disabled={readOnly}
            />
          </FormField>
        </ColumnLayout>
      )}

      {/* 自定义 Headers */}
      <ExpandableSection headerText="自定义请求头" variant="footer">
        <AttributeEditor
          items={headerItems}
          onAddButtonClick={() => updateHeaders([...headerItems, { key: '', value: '' }])}
          onRemoveButtonClick={({ detail }) =>
            updateHeaders(headerItems.filter((_, i) => i !== detail.itemIndex))
          }
          addButtonText="添加请求头"
          removeButtonText="移除"
          definition={[
            {
              label: 'Header 名称',
              control: (item, index) => (
                <Input
                  value={item.key}
                  onChange={({ detail }) => {
                    const newItems = [...headerItems];
                    newItems[index] = { ...newItems[index], key: detail.value };
                    updateHeaders(newItems);
                  }}
                  placeholder="Content-Type"
                  disabled={readOnly}
                />
              ),
            },
            {
              label: 'Header 值',
              control: (item, index) => (
                <Input
                  value={item.value}
                  onChange={({ detail }) => {
                    const newItems = [...headerItems];
                    newItems[index] = { ...newItems[index], value: detail.value };
                    updateHeaders(newItems);
                  }}
                  placeholder="application/json"
                  disabled={readOnly}
                />
              ),
            },
          ]}
          isItemRemovable={() => !readOnly}
          empty="暂无自定义请求头"
        />
      </ExpandableSection>
    </SpaceBetween>
  );
}

/**
 * 流数据源配置表单
 */
function StreamSourceForm({
  sourceType,
  config,
  onChange,
  readOnly = false,
}: {
  sourceType: DataSourceType;
  config: DataSourceStreamConfig;
  onChange: (config: DataSourceStreamConfig) => void;
  readOnly?: boolean;
}) {
  // Kafka 配置
  if (sourceType === 'kafka') {
    return (
      <SpaceBetween size="l">
        <FormField
          label="Bootstrap Servers"
          description="Kafka 集群地址，多个地址用逗号分隔"
        >
          <Input
            value={config.bootstrapServers}
            onChange={({ detail }) => onChange({ ...config, bootstrapServers: detail.value })}
            placeholder="localhost:9092,localhost:9093"
            disabled={readOnly}
          />
        </FormField>

        <ColumnLayout columns={2}>
          <FormField label="Topic" description="要消费的 Kafka Topic">
            <Input
              value={config.topic}
              onChange={({ detail }) => onChange({ ...config, topic: detail.value })}
              placeholder="my-topic"
              disabled={readOnly}
            />
          </FormField>
          <FormField label="Consumer Group">
            <Input
              value={config.consumerGroup || ''}
              onChange={({ detail }) => onChange({ ...config, consumerGroup: detail.value })}
              placeholder="bi-platform-consumer"
              disabled={readOnly}
            />
          </FormField>
        </ColumnLayout>

        <FormField label="偏移重置策略" description="当没有初始偏移时的处理方式">
          <Select
            selectedOption={
              OFFSET_RESET_OPTIONS.find((o) => o.value === config.offsetReset) || null
            }
            onChange={({ detail }) =>
              onChange({ ...config, offsetReset: detail.selectedOption.value as OffsetReset })
            }
            options={OFFSET_RESET_OPTIONS}
            disabled={readOnly}
          />
        </FormField>
      </SpaceBetween>
    );
  }

  // Kinesis 配置
  if (sourceType === 'kinesis') {
    return (
      <SpaceBetween size="l">
        <ColumnLayout columns={2}>
          <FormField label="Stream 名称">
            <Input
              value={config.streamName || ''}
              onChange={({ detail }) => onChange({ ...config, streamName: detail.value })}
              placeholder="my-kinesis-stream"
              disabled={readOnly}
            />
          </FormField>
          <FormField label="区域">
            <Input
              value={config.region || ''}
              onChange={({ detail }) => onChange({ ...config, region: detail.value })}
              placeholder="us-east-1"
              disabled={readOnly}
            />
          </FormField>
        </ColumnLayout>

        <FormField label="偏移重置策略">
          <Select
            selectedOption={
              OFFSET_RESET_OPTIONS.find((o) => o.value === config.offsetReset) || null
            }
            onChange={({ detail }) =>
              onChange({ ...config, offsetReset: detail.selectedOption.value as OffsetReset })
            }
            options={OFFSET_RESET_OPTIONS}
            disabled={readOnly}
          />
        </FormField>
      </SpaceBetween>
    );
  }

  return null;
}

// ============================================================================
// 主组件
// ============================================================================

export default function DataSourceConnectorForm({
  sourceType,
  config,
  onChange,
  onTest,
  testResult,
  isLoading = false,
  readOnly = false,
}: DataSourceConnectorFormProps) {
  const typeInfo = getDataSourceTypeInfo(sourceType);
  const category = getSourceCategory(sourceType);

  // 渲染对应类型的配置表单
  const renderConfigForm = () => {
    switch (category) {
      case 'database':
        return (
          <DatabaseConnectionForm
            sourceType={sourceType}
            config={config as DatabaseConnectionConfig}
            onChange={onChange}
            readOnly={readOnly}
          />
        );
      case 'warehouse':
        return (
          <CloudWarehouseForm
            sourceType={sourceType}
            config={config as CloudWarehouseConfig}
            onChange={onChange}
            readOnly={readOnly}
          />
        );
      case 'file':
        return (
          <FileSourceForm
            sourceType={sourceType}
            config={config as FileSourceConfig}
            onChange={onChange}
            readOnly={readOnly}
          />
        );
      case 'api':
        return (
          <ApiSourceForm
            sourceType={sourceType}
            config={config as ApiSourceConfig}
            onChange={onChange}
            readOnly={readOnly}
          />
        );
      case 'stream':
        return (
          <StreamSourceForm
            sourceType={sourceType}
            config={config as DataSourceStreamConfig}
            onChange={onChange}
            readOnly={readOnly}
          />
        );
      default:
        return (
          <Alert type="warning">
            暂不支持配置该类型的数据源: {sourceType}
          </Alert>
        );
    }
  };

  // 渲染测试结果
  const renderTestResult = () => {
    if (!testResult) return null;

    return (
      <Alert
        type={testResult.success ? 'success' : 'error'}
        header={testResult.success ? '连接成功' : '连接失败'}
      >
        <SpaceBetween size="xs">
          <Box>{testResult.message}</Box>
          {testResult.latencyMs !== undefined && (
            <Box color="text-body-secondary">响应时间: {testResult.latencyMs}ms</Box>
          )}
          {testResult.serverVersion && (
            <Box color="text-body-secondary">服务器版本: {testResult.serverVersion}</Box>
          )}
        </SpaceBetween>
      </Alert>
    );
  };

  return (
    <Container
      header={
        <Header
          variant="h2"
          description={typeInfo.description}
          actions={
            onTest && !readOnly && (
              <Button
                onClick={onTest}
                loading={isLoading}
                iconName="status-positive"
              >
                测试连接
              </Button>
            )
          }
        >
          {typeInfo.name} 连接配置
        </Header>
      }
    >
      <SpaceBetween size="l">
        {renderConfigForm()}
        {renderTestResult()}
      </SpaceBetween>
    </Container>
  );
}

// 导出工具函数，便于外部使用
export {
  createDefaultDatabaseConfig,
  createDefaultWarehouseConfig,
  createDefaultFileConfig,
  createDefaultApiConfig,
  createDefaultStreamConfig,
  getSourceCategory,
};
