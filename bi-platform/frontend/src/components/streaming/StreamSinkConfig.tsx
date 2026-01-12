/**
 * 流目标配置组件
 * 支持配置 Kafka、ClickHouse、PostgreSQL、Elasticsearch、Redis、HTTP、WebSocket 等目标
 */

import React, { useState, useCallback } from 'react';
import {
  Box,
  Button,
  Container,
  SpaceBetween,
  FormField,
  Input,
  Select,
  Tiles,
  Toggle,
  ExpandableSection,
  Alert,
  ColumnLayout,
  Header,
} from '@cloudscape-design/components';
import type { SelectProps } from '@cloudscape-design/components';
import type {
  StreamSinkConfig,
  StreamSinkType,
  KafkaSinkConfig,
  ClickHouseSinkConfig,
  PostgreSQLSinkConfig,
  ElasticsearchSinkConfig,
  RedisSinkConfig,
  HttpSinkConfig,
  WebSocketSinkConfig,
} from '@/types';
import { STREAM_SINK_TYPES } from '@/types/streaming';

export interface StreamSinkConfigProps {
  value: StreamSinkConfig;
  onChange: (config: StreamSinkConfig) => void;
  onTest?: (config: StreamSinkConfig) => Promise<{
    success: boolean;
    message: string;
  }>;
  readOnly?: boolean;
}

// Kafka ACK 选项
const KAFKA_ACKS_OPTIONS: SelectProps.Option[] = [
  { value: 'all', label: '全部 (all)', description: '等待所有副本确认' },
  { value: '1', label: '领导者 (1)', description: '等待领导者确认' },
  { value: '0', label: '无 (0)', description: '不等待确认' },
];

// Kafka 压缩类型选项
const KAFKA_COMPRESSION_OPTIONS: SelectProps.Option[] = [
  { value: 'none', label: '无压缩' },
  { value: 'gzip', label: 'GZIP' },
  { value: 'snappy', label: 'Snappy' },
  { value: 'lz4', label: 'LZ4' },
  { value: 'zstd', label: 'ZSTD' },
];

// PostgreSQL 写入模式选项
const PG_WRITE_MODE_OPTIONS: SelectProps.Option[] = [
  { value: 'insert', label: '插入 (INSERT)', description: '只插入新记录' },
  { value: 'upsert', label: '更新插入 (UPSERT)', description: '存在则更新，不存在则插入' },
  { value: 'update', label: '更新 (UPDATE)', description: '只更新已存在的记录' },
];

// Redis 数据类型选项
const REDIS_DATA_TYPE_OPTIONS: SelectProps.Option[] = [
  { value: 'string', label: 'String' },
  { value: 'hash', label: 'Hash' },
  { value: 'list', label: 'List' },
  { value: 'set', label: 'Set' },
  { value: 'sorted_set', label: 'Sorted Set' },
  { value: 'stream', label: 'Stream' },
];

// HTTP 方法选项
const HTTP_METHOD_OPTIONS: SelectProps.Option[] = [
  { value: 'POST', label: 'POST' },
  { value: 'PUT', label: 'PUT' },
  { value: 'PATCH', label: 'PATCH' },
];

// HTTP 认证类型选项
const HTTP_AUTH_OPTIONS: SelectProps.Option[] = [
  { value: 'none', label: '无认证' },
  { value: 'basic', label: 'Basic Auth' },
  { value: 'bearer', label: 'Bearer Token' },
  { value: 'api_key', label: 'API Key' },
];

// 默认配置生成函数
function getDefaultConfig(type: StreamSinkType): StreamSinkConfig {
  switch (type) {
    case 'kafka':
      return {
        type: 'kafka',
        bootstrapServers: 'localhost:9092',
        topic: '',
        producerConfig: {
          acks: 'all',
          retries: 3,
          compressionType: 'none',
        },
      };
    case 'clickhouse':
      return {
        type: 'clickhouse',
        host: 'localhost',
        port: 8123,
        database: 'default',
        table: '',
        batch: {
          size: 1000,
          interval: 1000,
        },
      };
    case 'postgresql':
      return {
        type: 'postgresql',
        host: 'localhost',
        port: 5432,
        database: '',
        table: '',
        user: '',
        password: '',
        writeMode: 'insert',
        batch: {
          size: 100,
          interval: 1000,
        },
      };
    case 'elasticsearch':
      return {
        type: 'elasticsearch',
        hosts: ['http://localhost:9200'],
        index: '',
        bulk: {
          size: 500,
          interval: 1000,
          retries: 3,
        },
      };
    case 'redis':
      return {
        type: 'redis',
        host: 'localhost',
        port: 6379,
        keyPattern: 'stream:{id}',
        dataType: 'string',
      };
    case 'http':
      return {
        type: 'http',
        url: '',
        method: 'POST',
        batch: {
          enabled: false,
          size: 100,
          interval: 1000,
        },
        retry: {
          maxAttempts: 3,
          delay: 1000,
          maxDelay: 10000,
        },
      };
    case 'websocket':
      return {
        type: 'websocket',
        url: 'wss://',
      };
    default:
      throw new Error(`Unsupported sink type: ${type}`);
  }
}

export default function StreamSinkConfigComponent({
  value,
  onChange,
  onTest,
  readOnly = false,
}: StreamSinkConfigProps) {
  const [testing, setTesting] = useState(false);
  const [testResult, setTestResult] = useState<{
    success: boolean;
    message: string;
  } | null>(null);

  // 处理目标类型切换
  const handleTypeChange = useCallback(
    (newType: StreamSinkType) => {
      if (newType !== value.type) {
        onChange(getDefaultConfig(newType));
        setTestResult(null);
      }
    },
    [value.type, onChange]
  );

  // 测试连接
  const handleTest = useCallback(async () => {
    if (!onTest) return;
    setTesting(true);
    setTestResult(null);
    try {
      const result = await onTest(value);
      setTestResult(result);
    } catch (err: unknown) {
      setTestResult({
        success: false,
        message: err instanceof Error ? err.message : '测试失败',
      });
    } finally {
      setTesting(false);
    }
  }, [value, onTest]);

  // 渲染 Kafka 配置
  const renderKafkaConfig = (config: KafkaSinkConfig) => (
    <SpaceBetween size="l">
      <ColumnLayout columns={2}>
        <FormField
          label="Bootstrap Servers"
          description="Kafka 集群地址，多个地址用逗号分隔"
        >
          <Input
            value={config.bootstrapServers}
            onChange={({ detail }) =>
              onChange({ ...config, bootstrapServers: detail.value })
            }
            placeholder="localhost:9092"
            disabled={readOnly}
          />
        </FormField>
        <FormField label="Topic" description="目标 Kafka 主题">
          <Input
            value={config.topic}
            onChange={({ detail }) =>
              onChange({ ...config, topic: detail.value })
            }
            placeholder="output-topic"
            disabled={readOnly}
          />
        </FormField>
      </ColumnLayout>

      <FormField label="分区键字段" description="用于分区的字段名（可选）">
        <Input
          value={config.keyField || ''}
          onChange={({ detail }) =>
            onChange({ ...config, keyField: detail.value || undefined })
          }
          placeholder="user_id"
          disabled={readOnly}
        />
      </FormField>

      <ExpandableSection headerText="生产者配置">
        <ColumnLayout columns={2}>
          <FormField label="确认模式 (acks)">
            <Select
              selectedOption={
                KAFKA_ACKS_OPTIONS.find(
                  (o) => o.value === (config.producerConfig?.acks || 'all')
                ) || KAFKA_ACKS_OPTIONS[0]
              }
              onChange={({ detail }) =>
                onChange({
                  ...config,
                  producerConfig: {
                    ...config.producerConfig,
                    acks: detail.selectedOption.value as 'all' | '1' | '0',
                  },
                })
              }
              options={KAFKA_ACKS_OPTIONS}
              disabled={readOnly}
            />
          </FormField>
          <FormField label="压缩类型">
            <Select
              selectedOption={
                KAFKA_COMPRESSION_OPTIONS.find(
                  (o) =>
                    o.value === (config.producerConfig?.compressionType || 'none')
                ) || KAFKA_COMPRESSION_OPTIONS[0]
              }
              onChange={({ detail }) =>
                onChange({
                  ...config,
                  producerConfig: {
                    ...config.producerConfig,
                    compressionType: detail.selectedOption.value as 'none' | 'gzip' | 'snappy' | 'lz4' | 'zstd',
                  },
                })
              }
              options={KAFKA_COMPRESSION_OPTIONS}
              disabled={readOnly}
            />
          </FormField>
        </ColumnLayout>

        <ColumnLayout columns={3}>
          <FormField label="重试次数">
            <Input
              value={String(config.producerConfig?.retries || 3)}
              onChange={({ detail }) =>
                onChange({
                  ...config,
                  producerConfig: {
                    ...config.producerConfig,
                    retries: parseInt(detail.value) || 3,
                  },
                })
              }
              type="number"
              disabled={readOnly}
            />
          </FormField>
          <FormField label="批量大小">
            <Input
              value={String(config.producerConfig?.batchSize || 16384)}
              onChange={({ detail }) =>
                onChange({
                  ...config,
                  producerConfig: {
                    ...config.producerConfig,
                    batchSize: parseInt(detail.value) || 16384,
                  },
                })
              }
              type="number"
              disabled={readOnly}
            />
          </FormField>
          <FormField label="Linger (ms)">
            <Input
              value={String(config.producerConfig?.lingerMs || 0)}
              onChange={({ detail }) =>
                onChange({
                  ...config,
                  producerConfig: {
                    ...config.producerConfig,
                    lingerMs: parseInt(detail.value) || 0,
                  },
                })
              }
              type="number"
              disabled={readOnly}
            />
          </FormField>
        </ColumnLayout>
      </ExpandableSection>
    </SpaceBetween>
  );

  // 渲染 ClickHouse 配置
  const renderClickHouseConfig = (config: ClickHouseSinkConfig) => (
    <SpaceBetween size="l">
      <ColumnLayout columns={2}>
        <FormField label="主机">
          <Input
            value={config.host}
            onChange={({ detail }) =>
              onChange({ ...config, host: detail.value })
            }
            placeholder="localhost"
            disabled={readOnly}
          />
        </FormField>
        <FormField label="端口">
          <Input
            value={String(config.port)}
            onChange={({ detail }) =>
              onChange({ ...config, port: parseInt(detail.value) || 8123 })
            }
            type="number"
            disabled={readOnly}
          />
        </FormField>
      </ColumnLayout>

      <ColumnLayout columns={2}>
        <FormField label="数据库">
          <Input
            value={config.database}
            onChange={({ detail }) =>
              onChange({ ...config, database: detail.value })
            }
            placeholder="default"
            disabled={readOnly}
          />
        </FormField>
        <FormField label="表名">
          <Input
            value={config.table}
            onChange={({ detail }) =>
              onChange({ ...config, table: detail.value })
            }
            placeholder="events"
            disabled={readOnly}
          />
        </FormField>
      </ColumnLayout>

      <ColumnLayout columns={2}>
        <FormField label="用户名">
          <Input
            value={config.user || ''}
            onChange={({ detail }) =>
              onChange({ ...config, user: detail.value || undefined })
            }
            placeholder="default"
            disabled={readOnly}
          />
        </FormField>
        <FormField label="密码">
          <Input
            value={config.password || ''}
            onChange={({ detail }) =>
              onChange({ ...config, password: detail.value || undefined })
            }
            type="password"
            disabled={readOnly}
          />
        </FormField>
      </ColumnLayout>

      <ExpandableSection headerText="批量写入配置">
        <ColumnLayout columns={2}>
          <FormField label="批量大小" description="每批写入的记录数">
            <Input
              value={String(config.batch?.size || 1000)}
              onChange={({ detail }) =>
                onChange({
                  ...config,
                  batch: {
                    ...config.batch,
                    size: parseInt(detail.value) || 1000,
                    interval: config.batch?.interval || 1000,
                  },
                })
              }
              type="number"
              disabled={readOnly}
            />
          </FormField>
          <FormField label="写入间隔 (ms)" description="批量写入的时间间隔">
            <Input
              value={String(config.batch?.interval || 1000)}
              onChange={({ detail }) =>
                onChange({
                  ...config,
                  batch: {
                    ...config.batch,
                    size: config.batch?.size || 1000,
                    interval: parseInt(detail.value) || 1000,
                  },
                })
              }
              type="number"
              disabled={readOnly}
            />
          </FormField>
        </ColumnLayout>
      </ExpandableSection>
    </SpaceBetween>
  );

  // 渲染 PostgreSQL 配置
  const renderPostgreSQLConfig = (config: PostgreSQLSinkConfig) => (
    <SpaceBetween size="l">
      <ColumnLayout columns={2}>
        <FormField label="主机">
          <Input
            value={config.host}
            onChange={({ detail }) =>
              onChange({ ...config, host: detail.value })
            }
            placeholder="localhost"
            disabled={readOnly}
          />
        </FormField>
        <FormField label="端口">
          <Input
            value={String(config.port)}
            onChange={({ detail }) =>
              onChange({ ...config, port: parseInt(detail.value) || 5432 })
            }
            type="number"
            disabled={readOnly}
          />
        </FormField>
      </ColumnLayout>

      <ColumnLayout columns={2}>
        <FormField label="数据库">
          <Input
            value={config.database}
            onChange={({ detail }) =>
              onChange({ ...config, database: detail.value })
            }
            disabled={readOnly}
          />
        </FormField>
        <FormField label="Schema">
          <Input
            value={config.schema || ''}
            onChange={({ detail }) =>
              onChange({ ...config, schema: detail.value || undefined })
            }
            placeholder="public"
            disabled={readOnly}
          />
        </FormField>
      </ColumnLayout>

      <FormField label="表名">
        <Input
          value={config.table}
          onChange={({ detail }) =>
            onChange({ ...config, table: detail.value })
          }
          disabled={readOnly}
        />
      </FormField>

      <ColumnLayout columns={2}>
        <FormField label="用户名">
          <Input
            value={config.user}
            onChange={({ detail }) =>
              onChange({ ...config, user: detail.value })
            }
            disabled={readOnly}
          />
        </FormField>
        <FormField label="密码">
          <Input
            value={config.password}
            onChange={({ detail }) =>
              onChange({ ...config, password: detail.value })
            }
            type="password"
            disabled={readOnly}
          />
        </FormField>
      </ColumnLayout>

      <ColumnLayout columns={2}>
        <FormField label="写入模式">
          <Select
            selectedOption={
              PG_WRITE_MODE_OPTIONS.find(
                (o) => o.value === (config.writeMode || 'insert')
              ) || PG_WRITE_MODE_OPTIONS[0]
            }
            onChange={({ detail }) =>
              onChange({
                ...config,
                writeMode: detail.selectedOption.value as 'insert' | 'upsert' | 'update',
              })
            }
            options={PG_WRITE_MODE_OPTIONS}
            disabled={readOnly}
          />
        </FormField>
        {(config.writeMode === 'upsert' || config.writeMode === 'update') && (
          <FormField label="主键字段" description="用于 UPSERT/UPDATE 的主键字段，逗号分隔">
            <Input
              value={config.primaryKeys?.join(',') || ''}
              onChange={({ detail }) =>
                onChange({
                  ...config,
                  primaryKeys: detail.value
                    ? detail.value.split(',').map((s) => s.trim())
                    : undefined,
                })
              }
              placeholder="id"
              disabled={readOnly}
            />
          </FormField>
        )}
      </ColumnLayout>

      <ExpandableSection headerText="批量写入配置">
        <ColumnLayout columns={2}>
          <FormField label="批量大小">
            <Input
              value={String(config.batch?.size || 100)}
              onChange={({ detail }) =>
                onChange({
                  ...config,
                  batch: {
                    ...config.batch,
                    size: parseInt(detail.value) || 100,
                    interval: config.batch?.interval || 1000,
                  },
                })
              }
              type="number"
              disabled={readOnly}
            />
          </FormField>
          <FormField label="写入间隔 (ms)">
            <Input
              value={String(config.batch?.interval || 1000)}
              onChange={({ detail }) =>
                onChange({
                  ...config,
                  batch: {
                    ...config.batch,
                    size: config.batch?.size || 100,
                    interval: parseInt(detail.value) || 1000,
                  },
                })
              }
              type="number"
              disabled={readOnly}
            />
          </FormField>
        </ColumnLayout>
      </ExpandableSection>
    </SpaceBetween>
  );

  // 渲染 Elasticsearch 配置
  const renderElasticsearchConfig = (config: ElasticsearchSinkConfig) => (
    <SpaceBetween size="l">
      <FormField label="Hosts" description="Elasticsearch 节点地址，多个地址用逗号分隔">
        <Input
          value={config.hosts.join(',')}
          onChange={({ detail }) =>
            onChange({
              ...config,
              hosts: detail.value.split(',').map((s) => s.trim()),
            })
          }
          placeholder="http://localhost:9200"
          disabled={readOnly}
        />
      </FormField>

      <ColumnLayout columns={2}>
        <FormField label="索引名">
          <Input
            value={config.index}
            onChange={({ detail }) =>
              onChange({ ...config, index: detail.value })
            }
            placeholder="events"
            disabled={readOnly}
          />
        </FormField>
        <FormField label="文档 ID 字段" description="用作文档 ID 的字段（可选）">
          <Input
            value={config.idField || ''}
            onChange={({ detail }) =>
              onChange({ ...config, idField: detail.value || undefined })
            }
            placeholder="id"
            disabled={readOnly}
          />
        </FormField>
      </ColumnLayout>

      <ExpandableSection headerText="认证配置">
        <ColumnLayout columns={2}>
          <FormField label="用户名">
            <Input
              value={config.auth?.username || ''}
              onChange={({ detail }) =>
                onChange({
                  ...config,
                  auth: { ...config.auth, username: detail.value || undefined },
                })
              }
              disabled={readOnly}
            />
          </FormField>
          <FormField label="密码">
            <Input
              value={config.auth?.password || ''}
              onChange={({ detail }) =>
                onChange({
                  ...config,
                  auth: { ...config.auth, password: detail.value || undefined },
                })
              }
              type="password"
              disabled={readOnly}
            />
          </FormField>
        </ColumnLayout>
        <FormField label="API Key">
          <Input
            value={config.auth?.apiKey || ''}
            onChange={({ detail }) =>
              onChange({
                ...config,
                auth: { ...config.auth, apiKey: detail.value || undefined },
              })
            }
            type="password"
            disabled={readOnly}
          />
        </FormField>
      </ExpandableSection>

      <ExpandableSection headerText="批量写入配置">
        <ColumnLayout columns={3}>
          <FormField label="批量大小">
            <Input
              value={String(config.bulk?.size || 500)}
              onChange={({ detail }) =>
                onChange({
                  ...config,
                  bulk: {
                    ...config.bulk,
                    size: parseInt(detail.value) || 500,
                    interval: config.bulk?.interval || 1000,
                    retries: config.bulk?.retries || 3,
                  },
                })
              }
              type="number"
              disabled={readOnly}
            />
          </FormField>
          <FormField label="写入间隔 (ms)">
            <Input
              value={String(config.bulk?.interval || 1000)}
              onChange={({ detail }) =>
                onChange({
                  ...config,
                  bulk: {
                    ...config.bulk,
                    size: config.bulk?.size || 500,
                    interval: parseInt(detail.value) || 1000,
                    retries: config.bulk?.retries || 3,
                  },
                })
              }
              type="number"
              disabled={readOnly}
            />
          </FormField>
          <FormField label="重试次数">
            <Input
              value={String(config.bulk?.retries || 3)}
              onChange={({ detail }) =>
                onChange({
                  ...config,
                  bulk: {
                    ...config.bulk,
                    size: config.bulk?.size || 500,
                    interval: config.bulk?.interval || 1000,
                    retries: parseInt(detail.value) || 3,
                  },
                })
              }
              type="number"
              disabled={readOnly}
            />
          </FormField>
        </ColumnLayout>
      </ExpandableSection>
    </SpaceBetween>
  );

  // 渲染 Redis 配置
  const renderRedisConfig = (config: RedisSinkConfig) => (
    <SpaceBetween size="l">
      <ColumnLayout columns={2}>
        <FormField label="主机">
          <Input
            value={config.host}
            onChange={({ detail }) =>
              onChange({ ...config, host: detail.value })
            }
            placeholder="localhost"
            disabled={readOnly}
          />
        </FormField>
        <FormField label="端口">
          <Input
            value={String(config.port)}
            onChange={({ detail }) =>
              onChange({ ...config, port: parseInt(detail.value) || 6379 })
            }
            type="number"
            disabled={readOnly}
          />
        </FormField>
      </ColumnLayout>

      <ColumnLayout columns={2}>
        <FormField label="密码">
          <Input
            value={config.password || ''}
            onChange={({ detail }) =>
              onChange({ ...config, password: detail.value || undefined })
            }
            type="password"
            disabled={readOnly}
          />
        </FormField>
        <FormField label="数据库编号">
          <Input
            value={String(config.database || 0)}
            onChange={({ detail }) =>
              onChange({ ...config, database: parseInt(detail.value) || 0 })
            }
            type="number"
            disabled={readOnly}
          />
        </FormField>
      </ColumnLayout>

      <ColumnLayout columns={2}>
        <FormField
          label="键模式"
          description="使用 {field} 引用字段值，如 stream:{id}"
        >
          <Input
            value={config.keyPattern}
            onChange={({ detail }) =>
              onChange({ ...config, keyPattern: detail.value })
            }
            placeholder="stream:{id}"
            disabled={readOnly}
          />
        </FormField>
        <FormField label="数据类型">
          <Select
            selectedOption={
              REDIS_DATA_TYPE_OPTIONS.find(
                (o) => o.value === config.dataType
              ) || REDIS_DATA_TYPE_OPTIONS[0]
            }
            onChange={({ detail }) =>
              onChange({
                ...config,
                dataType: detail.selectedOption.value as RedisSinkConfig['dataType'],
              })
            }
            options={REDIS_DATA_TYPE_OPTIONS}
            disabled={readOnly}
          />
        </FormField>
      </ColumnLayout>

      <FormField label="TTL (秒)" description="键过期时间，留空表示永不过期">
        <Input
          value={config.ttl ? String(config.ttl) : ''}
          onChange={({ detail }) =>
            onChange({
              ...config,
              ttl: detail.value ? parseInt(detail.value) : undefined,
            })
          }
          type="number"
          disabled={readOnly}
        />
      </FormField>
    </SpaceBetween>
  );

  // 渲染 HTTP 配置
  const renderHttpConfig = (config: HttpSinkConfig) => (
    <SpaceBetween size="l">
      <ColumnLayout columns={2}>
        <FormField label="URL" description="HTTP 端点地址">
          <Input
            value={config.url}
            onChange={({ detail }) =>
              onChange({ ...config, url: detail.value })
            }
            placeholder="https://api.example.com/data"
            disabled={readOnly}
          />
        </FormField>
        <FormField label="请求方法">
          <Select
            selectedOption={
              HTTP_METHOD_OPTIONS.find((o) => o.value === config.method) ||
              HTTP_METHOD_OPTIONS[0]
            }
            onChange={({ detail }) =>
              onChange({
                ...config,
                method: detail.selectedOption.value as 'POST' | 'PUT' | 'PATCH',
              })
            }
            options={HTTP_METHOD_OPTIONS}
            disabled={readOnly}
          />
        </FormField>
      </ColumnLayout>

      <ExpandableSection headerText="认证配置">
        <SpaceBetween size="m">
          <FormField label="认证类型">
            <Select
              selectedOption={
                HTTP_AUTH_OPTIONS.find(
                  (o) => o.value === (config.auth?.type || 'none')
                ) || HTTP_AUTH_OPTIONS[0]
              }
              onChange={({ detail }) =>
                onChange({
                  ...config,
                  auth: {
                    ...(config.auth || { type: 'none' }),
                    type: detail.selectedOption.value as 'none' | 'basic' | 'bearer' | 'api_key',
                  },
                })
              }
              options={HTTP_AUTH_OPTIONS}
              disabled={readOnly}
            />
          </FormField>

          {config.auth?.type === 'basic' && (
            <ColumnLayout columns={2}>
              <FormField label="用户名">
                <Input
                  value={config.auth.username || ''}
                  onChange={({ detail }) =>
                    onChange({
                      ...config,
                      auth: { ...config.auth!, username: detail.value },
                    })
                  }
                  disabled={readOnly}
                />
              </FormField>
              <FormField label="密码">
                <Input
                  value={config.auth.password || ''}
                  onChange={({ detail }) =>
                    onChange({
                      ...config,
                      auth: { ...config.auth!, password: detail.value },
                    })
                  }
                  type="password"
                  disabled={readOnly}
                />
              </FormField>
            </ColumnLayout>
          )}

          {config.auth?.type === 'bearer' && (
            <FormField label="Token">
              <Input
                value={config.auth.token || ''}
                onChange={({ detail }) =>
                  onChange({
                    ...config,
                    auth: { ...config.auth!, token: detail.value },
                  })
                }
                type="password"
                disabled={readOnly}
              />
            </FormField>
          )}

          {config.auth?.type === 'api_key' && (
            <ColumnLayout columns={2}>
              <FormField label="API Key">
                <Input
                  value={config.auth.apiKey || ''}
                  onChange={({ detail }) =>
                    onChange({
                      ...config,
                      auth: { ...config.auth!, apiKey: detail.value },
                    })
                  }
                  type="password"
                  disabled={readOnly}
                />
              </FormField>
              <FormField label="Header 名称">
                <Input
                  value={config.auth.apiKeyHeader || ''}
                  onChange={({ detail }) =>
                    onChange({
                      ...config,
                      auth: { ...config.auth!, apiKeyHeader: detail.value },
                    })
                  }
                  placeholder="X-API-Key"
                  disabled={readOnly}
                />
              </FormField>
            </ColumnLayout>
          )}
        </SpaceBetween>
      </ExpandableSection>

      <ExpandableSection headerText="批量配置">
        <SpaceBetween size="m">
          <Toggle
            checked={config.batch?.enabled || false}
            onChange={({ detail }) =>
              onChange({
                ...config,
                batch: {
                  ...config.batch,
                  enabled: detail.checked,
                  size: config.batch?.size || 100,
                  interval: config.batch?.interval || 1000,
                },
              })
            }
            disabled={readOnly}
          >
            启用批量发送
          </Toggle>

          {config.batch?.enabled && (
            <ColumnLayout columns={2}>
              <FormField label="批量大小">
                <Input
                  value={String(config.batch.size || 100)}
                  onChange={({ detail }) =>
                    onChange({
                      ...config,
                      batch: {
                        ...config.batch!,
                        size: parseInt(detail.value) || 100,
                      },
                    })
                  }
                  type="number"
                  disabled={readOnly}
                />
              </FormField>
              <FormField label="发送间隔 (ms)">
                <Input
                  value={String(config.batch.interval || 1000)}
                  onChange={({ detail }) =>
                    onChange({
                      ...config,
                      batch: {
                        ...config.batch!,
                        interval: parseInt(detail.value) || 1000,
                      },
                    })
                  }
                  type="number"
                  disabled={readOnly}
                />
              </FormField>
            </ColumnLayout>
          )}
        </SpaceBetween>
      </ExpandableSection>

      <ExpandableSection headerText="重试配置">
        <ColumnLayout columns={3}>
          <FormField label="最大重试次数">
            <Input
              value={String(config.retry?.maxAttempts || 3)}
              onChange={({ detail }) =>
                onChange({
                  ...config,
                  retry: {
                    ...config.retry,
                    maxAttempts: parseInt(detail.value) || 3,
                    delay: config.retry?.delay || 1000,
                    maxDelay: config.retry?.maxDelay || 10000,
                  },
                })
              }
              type="number"
              disabled={readOnly}
            />
          </FormField>
          <FormField label="初始延迟 (ms)">
            <Input
              value={String(config.retry?.delay || 1000)}
              onChange={({ detail }) =>
                onChange({
                  ...config,
                  retry: {
                    ...config.retry,
                    maxAttempts: config.retry?.maxAttempts || 3,
                    delay: parseInt(detail.value) || 1000,
                    maxDelay: config.retry?.maxDelay || 10000,
                  },
                })
              }
              type="number"
              disabled={readOnly}
            />
          </FormField>
          <FormField label="最大延迟 (ms)">
            <Input
              value={String(config.retry?.maxDelay || 10000)}
              onChange={({ detail }) =>
                onChange({
                  ...config,
                  retry: {
                    ...config.retry,
                    maxAttempts: config.retry?.maxAttempts || 3,
                    delay: config.retry?.delay || 1000,
                    maxDelay: parseInt(detail.value) || 10000,
                  },
                })
              }
              type="number"
              disabled={readOnly}
            />
          </FormField>
        </ColumnLayout>
      </ExpandableSection>
    </SpaceBetween>
  );

  // 渲染 WebSocket 配置
  const renderWebSocketConfig = (config: WebSocketSinkConfig) => (
    <SpaceBetween size="l">
      <FormField label="WebSocket URL" description="WebSocket 服务器地址">
        <Input
          value={config.url}
          onChange={({ detail }) =>
            onChange({ ...config, url: detail.value })
          }
          placeholder="wss://example.com/stream"
          disabled={readOnly}
        />
      </FormField>

      <FormField label="协议" description="可选的子协议，逗号分隔">
        <Input
          value={config.protocols?.join(',') || ''}
          onChange={({ detail }) =>
            onChange({
              ...config,
              protocols: detail.value
                ? detail.value.split(',').map((s) => s.trim())
                : undefined,
            })
          }
          placeholder="graphql-ws"
          disabled={readOnly}
        />
      </FormField>
    </SpaceBetween>
  );

  // 渲染配置表单
  const renderConfigForm = () => {
    switch (value.type) {
      case 'kafka':
        return renderKafkaConfig(value as KafkaSinkConfig);
      case 'clickhouse':
        return renderClickHouseConfig(value as ClickHouseSinkConfig);
      case 'postgresql':
        return renderPostgreSQLConfig(value as PostgreSQLSinkConfig);
      case 'elasticsearch':
        return renderElasticsearchConfig(value as ElasticsearchSinkConfig);
      case 'redis':
        return renderRedisConfig(value as RedisSinkConfig);
      case 'http':
        return renderHttpConfig(value as HttpSinkConfig);
      case 'websocket':
        return renderWebSocketConfig(value as WebSocketSinkConfig);
      default:
        return <Alert type="error">不支持的目标类型</Alert>;
    }
  };

  return (
    <Container
      header={
        <Header
          variant="h2"
          description="配置流数据输出目标"
          actions={
            onTest && (
              <Button onClick={handleTest} loading={testing} disabled={readOnly}>
                测试连接
              </Button>
            )
          }
        >
          目标配置
        </Header>
      }
    >
      <SpaceBetween size="l">
        {/* 测试结果 */}
        {testResult && (
          <Alert type={testResult.success ? 'success' : 'error'}>
            {testResult.message}
          </Alert>
        )}

        {/* 目标类型选择 */}
        <FormField label="目标类型" description="选择数据输出的目标类型">
          <Tiles
            value={value.type}
            onChange={({ detail }) =>
              handleTypeChange(detail.value as StreamSinkType)
            }
            items={STREAM_SINK_TYPES.map((t) => ({
              value: t.type,
              label: t.name,
              description: t.description,
            }))}
            columns={4}
          />
        </FormField>

        {/* 具体配置 */}
        {renderConfigForm()}
      </SpaceBetween>
    </Container>
  );
}
