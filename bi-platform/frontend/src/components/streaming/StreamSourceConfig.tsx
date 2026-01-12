/**
 * 流源配置组件
 * 支持配置 Kafka、NATS JetStream、WebSocket、CDC 等数据源
 */

import React, { useState, useCallback, useEffect } from 'react';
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
  Spinner,
} from '@cloudscape-design/components';
import type { SelectProps } from '@cloudscape-design/components';
import type {
  StreamSourceConfig,
  StreamSourceType,
  KafkaSourceConfig,
  NatsJetStreamSourceConfig,
  WebSocketSourceConfig,
  CDCSourceConfig,
  CDCConnectorType,
  KafkaAuthType,
  NatsAuthType,
} from '@/types';
import { STREAM_SOURCE_TYPES } from '@/types/streaming';

export interface StreamSourceConfigProps {
  value: StreamSourceConfig;
  onChange: (config: StreamSourceConfig) => void;
  onTest?: (config: StreamSourceConfig) => Promise<{
    success: boolean;
    message: string;
    sampleData?: unknown[];
  }>;
  readOnly?: boolean;
}

// Kafka 偏移重置选项
const KAFKA_OFFSET_OPTIONS: SelectProps.Option[] = [
  { value: 'earliest', label: '最早 (earliest)', description: '从最早的消息开始消费' },
  { value: 'latest', label: '最新 (latest)', description: '从最新的消息开始消费' },
  { value: 'none', label: '无 (none)', description: '如果没有偏移量则报错' },
];

// Kafka 认证类型选项
const KAFKA_AUTH_OPTIONS: SelectProps.Option[] = [
  { value: 'none', label: '无认证' },
  { value: 'sasl_plain', label: 'SASL/PLAIN' },
  { value: 'sasl_scram', label: 'SASL/SCRAM' },
  { value: 'ssl', label: 'SSL/TLS' },
];

// NATS 认证类型选项
const NATS_AUTH_OPTIONS: SelectProps.Option[] = [
  { value: 'none', label: '无认证' },
  { value: 'token', label: 'Token' },
  { value: 'nkey', label: 'NKey' },
  { value: 'jwt', label: 'JWT' },
];

// NATS 消费策略选项
const NATS_DELIVER_POLICY_OPTIONS: SelectProps.Option[] = [
  { value: 'all', label: '全部 (All)', description: '从头开始消费所有消息' },
  { value: 'last', label: '最新 (Last)', description: '从最新消息开始' },
  { value: 'new', label: '仅新消息 (New)', description: '只消费新到达的消息' },
  { value: 'by_start_sequence', label: '指定序号', description: '从指定序号开始' },
  { value: 'by_start_time', label: '指定时间', description: '从指定时间开始' },
];

// CDC 连接器类型选项
const CDC_CONNECTOR_OPTIONS: SelectProps.Option[] = [
  { value: 'debezium_mysql', label: 'MySQL (Debezium)' },
  { value: 'debezium_postgres', label: 'PostgreSQL (Debezium)' },
  { value: 'debezium_mongodb', label: 'MongoDB (Debezium)' },
];

// CDC 快照模式选项
const CDC_SNAPSHOT_OPTIONS: SelectProps.Option[] = [
  { value: 'initial', label: '初始快照', description: '首次启动时执行全量快照' },
  { value: 'schema_only', label: '仅 Schema', description: '只同步表结构' },
  { value: 'never', label: '从不', description: '不执行快照，只捕获变更' },
  { value: 'when_needed', label: '需要时', description: '在需要时执行快照' },
];

// 默认配置生成函数
function getDefaultConfig(type: StreamSourceType): StreamSourceConfig {
  switch (type) {
    case 'kafka':
      return {
        type: 'kafka',
        bootstrapServers: 'localhost:9092',
        topic: '',
        consumerGroup: 'insightflow-consumer',
        offsetReset: 'latest',
      };
    case 'nats_jetstream':
      return {
        type: 'nats_jetstream',
        servers: ['nats://localhost:4222'],
        stream: '',
        consumer: '',
      };
    case 'websocket':
      return {
        type: 'websocket',
        url: 'wss://',
        reconnect: {
          enabled: true,
          maxAttempts: 5,
          delay: 1000,
          maxDelay: 30000,
        },
      };
    case 'cdc':
      return {
        type: 'cdc',
        connector: 'debezium_postgres',
        database: {
          hostname: 'localhost',
          port: 5432,
          user: '',
          password: '',
          dbname: '',
        },
        serverName: 'dbserver1',
      };
    default:
      throw new Error(`Unsupported source type: ${type}`);
  }
}

export default function StreamSourceConfigComponent({
  value,
  onChange,
  onTest,
  readOnly = false,
}: StreamSourceConfigProps) {
  const [testing, setTesting] = useState(false);
  const [testResult, setTestResult] = useState<{
    success: boolean;
    message: string;
    sampleData?: unknown[];
  } | null>(null);

  // 处理源类型切换
  const handleTypeChange = useCallback(
    (newType: StreamSourceType) => {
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
  const renderKafkaConfig = (config: KafkaSourceConfig) => (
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
            placeholder="localhost:9092,localhost:9093"
            disabled={readOnly}
          />
        </FormField>
        <FormField label="Topic" description="要消费的 Kafka 主题">
          <Input
            value={config.topic}
            onChange={({ detail }) =>
              onChange({ ...config, topic: detail.value })
            }
            placeholder="my-topic"
            disabled={readOnly}
          />
        </FormField>
      </ColumnLayout>

      <ColumnLayout columns={2}>
        <FormField label="Consumer Group" description="消费者组 ID">
          <Input
            value={config.consumerGroup}
            onChange={({ detail }) =>
              onChange({ ...config, consumerGroup: detail.value })
            }
            placeholder="my-consumer-group"
            disabled={readOnly}
          />
        </FormField>
        <FormField label="Offset Reset" description="没有偏移量时的处理策略">
          <Select
            selectedOption={
              KAFKA_OFFSET_OPTIONS.find((o) => o.value === config.offsetReset) ||
              null
            }
            onChange={({ detail }) =>
              onChange({
                ...config,
                offsetReset: detail.selectedOption.value as 'earliest' | 'latest' | 'none',
              })
            }
            options={KAFKA_OFFSET_OPTIONS}
            disabled={readOnly}
          />
        </FormField>
      </ColumnLayout>

      <ExpandableSection headerText="认证配置">
        <SpaceBetween size="m">
          <FormField label="认证类型">
            <Select
              selectedOption={
                KAFKA_AUTH_OPTIONS.find(
                  (o) => o.value === (config.auth?.type || 'none')
                ) || KAFKA_AUTH_OPTIONS[0]
              }
              onChange={({ detail }) =>
                onChange({
                  ...config,
                  auth: {
                    ...(config.auth || { type: 'none' }),
                    type: detail.selectedOption.value as KafkaAuthType,
                  },
                })
              }
              options={KAFKA_AUTH_OPTIONS}
              disabled={readOnly}
            />
          </FormField>

          {config.auth?.type && config.auth.type !== 'none' && (
            <ColumnLayout columns={2}>
              {(config.auth.type === 'sasl_plain' ||
                config.auth.type === 'sasl_scram') && (
                <>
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
                </>
              )}
              {config.auth.type === 'ssl' && (
                <FormField label="启用 SSL">
                  <Toggle
                    checked={config.auth.ssl?.enabled || false}
                    onChange={({ detail }) =>
                      onChange({
                        ...config,
                        auth: {
                          ...config.auth!,
                          ssl: { ...config.auth?.ssl, enabled: detail.checked },
                        },
                      })
                    }
                    disabled={readOnly}
                  />
                </FormField>
              )}
            </ColumnLayout>
          )}
        </SpaceBetween>
      </ExpandableSection>

      <ExpandableSection headerText="高级配置">
        <ColumnLayout columns={2}>
          <FormField label="Max Poll Records" description="每次拉取的最大记录数">
            <Input
              value={String(config.advanced?.maxPollRecords || 500)}
              onChange={({ detail }) =>
                onChange({
                  ...config,
                  advanced: {
                    ...config.advanced,
                    maxPollRecords: parseInt(detail.value) || 500,
                  },
                })
              }
              type="number"
              disabled={readOnly}
            />
          </FormField>
          <FormField label="Session Timeout (ms)" description="会话超时时间">
            <Input
              value={String(config.advanced?.sessionTimeout || 30000)}
              onChange={({ detail }) =>
                onChange({
                  ...config,
                  advanced: {
                    ...config.advanced,
                    sessionTimeout: parseInt(detail.value) || 30000,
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

  // 渲染 NATS JetStream 配置
  const renderNatsConfig = (config: NatsJetStreamSourceConfig) => (
    <SpaceBetween size="l">
      <FormField
        label="NATS Servers"
        description="NATS 服务器地址，多个地址用逗号分隔"
      >
        <Input
          value={config.servers.join(',')}
          onChange={({ detail }) =>
            onChange({
              ...config,
              servers: detail.value.split(',').map((s) => s.trim()),
            })
          }
          placeholder="nats://localhost:4222"
          disabled={readOnly}
        />
      </FormField>

      <ColumnLayout columns={2}>
        <FormField label="Stream" description="JetStream 流名称">
          <Input
            value={config.stream}
            onChange={({ detail }) =>
              onChange({ ...config, stream: detail.value })
            }
            placeholder="my-stream"
            disabled={readOnly}
          />
        </FormField>
        <FormField label="Consumer" description="消费者名称">
          <Input
            value={config.consumer}
            onChange={({ detail }) =>
              onChange({ ...config, consumer: detail.value })
            }
            placeholder="my-consumer"
            disabled={readOnly}
          />
        </FormField>
      </ColumnLayout>

      <FormField label="Subject" description="可选，订阅的主题过滤">
        <Input
          value={config.subject || ''}
          onChange={({ detail }) =>
            onChange({ ...config, subject: detail.value || undefined })
          }
          placeholder="orders.>"
          disabled={readOnly}
        />
      </FormField>

      <ExpandableSection headerText="认证配置">
        <SpaceBetween size="m">
          <FormField label="认证类型">
            <Select
              selectedOption={
                NATS_AUTH_OPTIONS.find(
                  (o) => o.value === (config.auth?.type || 'none')
                ) || NATS_AUTH_OPTIONS[0]
              }
              onChange={({ detail }) =>
                onChange({
                  ...config,
                  auth: {
                    ...(config.auth || { type: 'none' }),
                    type: detail.selectedOption.value as NatsAuthType,
                  },
                })
              }
              options={NATS_AUTH_OPTIONS}
              disabled={readOnly}
            />
          </FormField>

          {config.auth?.type === 'token' && (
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
        </SpaceBetween>
      </ExpandableSection>

      <ExpandableSection headerText="消费者配置">
        <ColumnLayout columns={2}>
          <FormField label="消费策略">
            <Select
              selectedOption={
                NATS_DELIVER_POLICY_OPTIONS.find(
                  (o) =>
                    o.value === (config.consumerConfig?.deliverPolicy || 'all')
                ) || NATS_DELIVER_POLICY_OPTIONS[0]
              }
              onChange={({ detail }) =>
                onChange({
                  ...config,
                  consumerConfig: {
                    ...config.consumerConfig,
                    deliverPolicy: detail.selectedOption.value as 'all' | 'last' | 'new' | 'by_start_sequence' | 'by_start_time',
                  },
                })
              }
              options={NATS_DELIVER_POLICY_OPTIONS}
              disabled={readOnly}
            />
          </FormField>
          <FormField label="Ack Wait (秒)" description="确认等待时间">
            <Input
              value={String(config.consumerConfig?.ackWait || 30)}
              onChange={({ detail }) =>
                onChange({
                  ...config,
                  consumerConfig: {
                    ...config.consumerConfig,
                    ackWait: parseInt(detail.value) || 30,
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
  const renderWebSocketConfig = (config: WebSocketSourceConfig) => (
    <SpaceBetween size="l">
      <FormField label="WebSocket URL" description="WebSocket 服务器地址">
        <Input
          value={config.url}
          onChange={({ detail }) => onChange({ ...config, url: detail.value })}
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

      <ExpandableSection headerText="心跳配置">
        <SpaceBetween size="m">
          <Toggle
            checked={config.heartbeat?.enabled || false}
            onChange={({ detail }) =>
              onChange({
                ...config,
                heartbeat: {
                  ...config.heartbeat,
                  enabled: detail.checked,
                  interval: config.heartbeat?.interval || 30,
                },
              })
            }
            disabled={readOnly}
          >
            启用心跳
          </Toggle>

          {config.heartbeat?.enabled && (
            <ColumnLayout columns={2}>
              <FormField label="心跳间隔（秒）">
                <Input
                  value={String(config.heartbeat.interval || 30)}
                  onChange={({ detail }) =>
                    onChange({
                      ...config,
                      heartbeat: {
                        ...config.heartbeat!,
                        interval: parseInt(detail.value) || 30,
                      },
                    })
                  }
                  type="number"
                  disabled={readOnly}
                />
              </FormField>
              <FormField label="心跳消息">
                <Input
                  value={config.heartbeat.message || ''}
                  onChange={({ detail }) =>
                    onChange({
                      ...config,
                      heartbeat: {
                        ...config.heartbeat!,
                        message: detail.value || undefined,
                      },
                    })
                  }
                  placeholder='{"type":"ping"}'
                  disabled={readOnly}
                />
              </FormField>
            </ColumnLayout>
          )}
        </SpaceBetween>
      </ExpandableSection>

      <ExpandableSection headerText="重连配置">
        <SpaceBetween size="m">
          <Toggle
            checked={config.reconnect?.enabled ?? true}
            onChange={({ detail }) =>
              onChange({
                ...config,
                reconnect: {
                  ...config.reconnect,
                  enabled: detail.checked,
                  maxAttempts: config.reconnect?.maxAttempts || 5,
                  delay: config.reconnect?.delay || 1000,
                  maxDelay: config.reconnect?.maxDelay || 30000,
                },
              })
            }
            disabled={readOnly}
          >
            启用自动重连
          </Toggle>

          {config.reconnect?.enabled && (
            <ColumnLayout columns={3}>
              <FormField label="最大重试次数">
                <Input
                  value={String(config.reconnect.maxAttempts || 5)}
                  onChange={({ detail }) =>
                    onChange({
                      ...config,
                      reconnect: {
                        ...config.reconnect!,
                        maxAttempts: parseInt(detail.value) || 5,
                      },
                    })
                  }
                  type="number"
                  disabled={readOnly}
                />
              </FormField>
              <FormField label="初始延迟（毫秒）">
                <Input
                  value={String(config.reconnect.delay || 1000)}
                  onChange={({ detail }) =>
                    onChange({
                      ...config,
                      reconnect: {
                        ...config.reconnect!,
                        delay: parseInt(detail.value) || 1000,
                      },
                    })
                  }
                  type="number"
                  disabled={readOnly}
                />
              </FormField>
              <FormField label="最大延迟（毫秒）">
                <Input
                  value={String(config.reconnect.maxDelay || 30000)}
                  onChange={({ detail }) =>
                    onChange({
                      ...config,
                      reconnect: {
                        ...config.reconnect!,
                        maxDelay: parseInt(detail.value) || 30000,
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
    </SpaceBetween>
  );

  // 渲染 CDC 配置
  const renderCDCConfig = (config: CDCSourceConfig) => (
    <SpaceBetween size="l">
      <FormField label="连接器类型" description="选择数据库类型">
        <Select
          selectedOption={
            CDC_CONNECTOR_OPTIONS.find((o) => o.value === config.connector) ||
            null
          }
          onChange={({ detail }) =>
            onChange({
              ...config,
              connector: detail.selectedOption.value as CDCConnectorType,
            })
          }
          options={CDC_CONNECTOR_OPTIONS}
          disabled={readOnly}
        />
      </FormField>

      <Header variant="h3">数据库连接</Header>
      <ColumnLayout columns={2}>
        <FormField label="主机名">
          <Input
            value={config.database.hostname}
            onChange={({ detail }) =>
              onChange({
                ...config,
                database: { ...config.database, hostname: detail.value },
              })
            }
            placeholder="localhost"
            disabled={readOnly}
          />
        </FormField>
        <FormField label="端口">
          <Input
            value={String(config.database.port)}
            onChange={({ detail }) =>
              onChange({
                ...config,
                database: {
                  ...config.database,
                  port: parseInt(detail.value) || 5432,
                },
              })
            }
            type="number"
            disabled={readOnly}
          />
        </FormField>
      </ColumnLayout>

      <ColumnLayout columns={2}>
        <FormField label="用户名">
          <Input
            value={config.database.user}
            onChange={({ detail }) =>
              onChange({
                ...config,
                database: { ...config.database, user: detail.value },
              })
            }
            disabled={readOnly}
          />
        </FormField>
        <FormField label="密码">
          <Input
            value={config.database.password}
            onChange={({ detail }) =>
              onChange({
                ...config,
                database: { ...config.database, password: detail.value },
              })
            }
            type="password"
            disabled={readOnly}
          />
        </FormField>
      </ColumnLayout>

      <FormField label="数据库名">
        <Input
          value={config.database.dbname}
          onChange={({ detail }) =>
            onChange({
              ...config,
              database: { ...config.database, dbname: detail.value },
            })
          }
          disabled={readOnly}
        />
      </FormField>

      <FormField label="服务器名称" description="用于标识此 CDC 连接器">
        <Input
          value={config.serverName}
          onChange={({ detail }) =>
            onChange({ ...config, serverName: detail.value })
          }
          placeholder="dbserver1"
          disabled={readOnly}
        />
      </FormField>

      <ColumnLayout columns={2}>
        <FormField
          label="包含的表"
          description="要捕获变更的表，支持正则表达式，逗号分隔"
        >
          <Input
            value={config.tableIncludeList?.join(',') || ''}
            onChange={({ detail }) =>
              onChange({
                ...config,
                tableIncludeList: detail.value
                  ? detail.value.split(',').map((s) => s.trim())
                  : undefined,
              })
            }
            placeholder="public.orders,public.users"
            disabled={readOnly}
          />
        </FormField>
        <FormField label="排除的表" description="要排除的表，逗号分隔">
          <Input
            value={config.tableExcludeList?.join(',') || ''}
            onChange={({ detail }) =>
              onChange({
                ...config,
                tableExcludeList: detail.value
                  ? detail.value.split(',').map((s) => s.trim())
                  : undefined,
              })
            }
            placeholder="public.temp_*"
            disabled={readOnly}
          />
        </FormField>
      </ColumnLayout>

      <ExpandableSection headerText="高级配置">
        <ColumnLayout columns={2}>
          <FormField label="快照模式">
            <Select
              selectedOption={
                CDC_SNAPSHOT_OPTIONS.find(
                  (o) => o.value === (config.snapshotMode || 'initial')
                ) || CDC_SNAPSHOT_OPTIONS[0]
              }
              onChange={({ detail }) =>
                onChange({
                  ...config,
                  snapshotMode: detail.selectedOption.value as 'initial' | 'schema_only' | 'never' | 'when_needed',
                })
              }
              options={CDC_SNAPSHOT_OPTIONS}
              disabled={readOnly}
            />
          </FormField>
          {config.connector === 'debezium_postgres' && (
            <FormField label="Replication Slot 名称">
              <Input
                value={config.advanced?.slotName || ''}
                onChange={({ detail }) =>
                  onChange({
                    ...config,
                    advanced: {
                      ...config.advanced,
                      slotName: detail.value || undefined,
                    },
                  })
                }
                placeholder="debezium_slot"
                disabled={readOnly}
              />
            </FormField>
          )}
        </ColumnLayout>
      </ExpandableSection>
    </SpaceBetween>
  );

  // 渲染配置表单
  const renderConfigForm = () => {
    switch (value.type) {
      case 'kafka':
        return renderKafkaConfig(value as KafkaSourceConfig);
      case 'nats_jetstream':
        return renderNatsConfig(value as NatsJetStreamSourceConfig);
      case 'websocket':
        return renderWebSocketConfig(value as WebSocketSourceConfig);
      case 'cdc':
        return renderCDCConfig(value as CDCSourceConfig);
      default:
        return <Alert type="error">不支持的源类型</Alert>;
    }
  };

  return (
    <Container
      header={
        <Header
          variant="h2"
          description="配置流数据源连接"
          actions={
            onTest && (
              <Button onClick={handleTest} loading={testing} disabled={readOnly}>
                测试连接
              </Button>
            )
          }
        >
          数据源配置
        </Header>
      }
    >
      <SpaceBetween size="l">
        {/* 测试结果 */}
        {testResult && (
          <Alert type={testResult.success ? 'success' : 'error'}>
            {testResult.message}
            {testResult.sampleData && testResult.sampleData.length > 0 && (
              <Box margin={{ top: 's' }}>
                <Box variant="awsui-key-label">样例数据</Box>
                <pre style={{ overflow: 'auto', maxHeight: '200px' }}>
                  {JSON.stringify(testResult.sampleData, null, 2)}
                </pre>
              </Box>
            )}
          </Alert>
        )}

        {/* 源类型选择 */}
        <FormField label="数据源类型" description="选择要连接的流数据源类型">
          <Tiles
            value={value.type}
            onChange={({ detail }) =>
              handleTypeChange(detail.value as StreamSourceType)
            }
            items={STREAM_SOURCE_TYPES.map((t) => ({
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
