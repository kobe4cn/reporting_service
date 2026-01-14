/**
 * 实时流处理相关类型定义
 * 流作业配置、源、处理器、目标及窗口聚合
 */

import type { BaseEntity } from './common';

// ============ 流源类型 ============

/** 流源类型 */
export type StreamSourceType = 'kafka' | 'nats_jetstream' | 'websocket' | 'cdc';

/** CDC 连接器类型 */
export type CDCConnectorType = 'debezium_mysql' | 'debezium_postgres' | 'debezium_mongodb';

/** Kafka 认证类型 */
export type KafkaAuthType = 'none' | 'sasl_plain' | 'sasl_scram' | 'ssl';

/** NATS 认证类型 */
export type NatsAuthType = 'none' | 'token' | 'nkey' | 'jwt';

// ============ 流目标类型 ============

/** 流目标类型 */
export type StreamSinkType =
  | 'kafka'
  | 'clickhouse'
  | 'postgresql'
  | 'elasticsearch'
  | 'redis'
  | 'http'
  | 'websocket';

// ============ 窗口类型 ============

/** 窗口类型 */
export type WindowType = 'tumbling' | 'sliding' | 'session';

/** 聚合函数类型 */
export type AggregateFunction =
  | 'count'
  | 'sum'
  | 'avg'
  | 'min'
  | 'max'
  | 'first'
  | 'last'
  | 'distinct_count'
  | 'percentile';

// ============ 流作业状态 ============

/** 流作业状态 */
export type StreamJobStatus =
  | 'draft'
  | 'pending'
  | 'running'
  | 'paused'
  | 'stopped'
  | 'failed'
  | 'completed';

/** 流作业健康状态 */
export type StreamJobHealth = 'healthy' | 'degraded' | 'unhealthy' | 'unknown';

// ============ 源配置 ============

/** Kafka 源配置 */
export interface KafkaSourceConfig {
  type: 'kafka';
  bootstrapServers: string;
  topic: string;
  consumerGroup: string;
  /** 从何处开始消费 */
  offsetReset: 'earliest' | 'latest' | 'none';
  /** 认证配置 */
  auth?: {
    type: KafkaAuthType;
    username?: string;
    password?: string;
    /** SSL 配置 */
    ssl?: {
      enabled: boolean;
      truststore?: string;
      keystore?: string;
    };
  };
  /** 高级配置 */
  advanced?: {
    maxPollRecords?: number;
    fetchMinBytes?: number;
    fetchMaxWait?: number;
    sessionTimeout?: number;
    heartbeatInterval?: number;
  };
}

/** NATS JetStream 源配置 */
export interface NatsJetStreamSourceConfig {
  type: 'nats_jetstream';
  servers: string[];
  stream: string;
  consumer: string;
  subject?: string;
  /** 认证配置 */
  auth?: {
    type: NatsAuthType;
    token?: string;
    nkey?: string;
    jwt?: string;
    seed?: string;
  };
  /** 消费者配置 */
  consumerConfig?: {
    ackWait?: number;
    maxDeliver?: number;
    filterSubject?: string;
    deliverPolicy?: 'all' | 'last' | 'new' | 'by_start_sequence' | 'by_start_time';
    optStartSeq?: number;
    optStartTime?: string;
  };
}

/** WebSocket 源配置 */
export interface WebSocketSourceConfig {
  type: 'websocket';
  url: string;
  /** 协议 */
  protocols?: string[];
  /** 请求头 */
  headers?: Record<string, string>;
  /** 心跳配置 */
  heartbeat?: {
    enabled: boolean;
    interval: number;
    message?: string;
  };
  /** 重连配置 */
  reconnect?: {
    enabled: boolean;
    maxAttempts: number;
    delay: number;
    maxDelay: number;
  };
}

/** CDC (Debezium) 源配置 */
export interface CDCSourceConfig {
  type: 'cdc';
  connector: CDCConnectorType;
  /** 数据库连接配置 */
  database: {
    hostname: string;
    port: number;
    user: string;
    password: string;
    dbname: string;
  };
  /** 需要捕获变更的表 */
  tableIncludeList?: string[];
  tableExcludeList?: string[];
  /** 服务器名称（用于标识） */
  serverName: string;
  /** 快照模式 */
  snapshotMode?: 'initial' | 'schema_only' | 'never' | 'when_needed';
  /** 高级配置 */
  advanced?: {
    slotName?: string;
    publicationName?: string;
    decimalHandlingMode?: 'precise' | 'double' | 'string';
    timePrecisionMode?: 'adaptive' | 'connect';
  };
}

/** 流源配置联合类型 */
export type StreamSourceConfig =
  | KafkaSourceConfig
  | NatsJetStreamSourceConfig
  | WebSocketSourceConfig
  | CDCSourceConfig;

// ============ 目标配置 ============

/** Kafka 目标配置 */
export interface KafkaSinkConfig {
  type: 'kafka';
  bootstrapServers: string;
  topic: string;
  /** 分区键字段 */
  keyField?: string;
  /** 认证配置 */
  auth?: KafkaSourceConfig['auth'];
  /** 生产者配置 */
  producerConfig?: {
    acks?: 'all' | '1' | '0';
    retries?: number;
    batchSize?: number;
    lingerMs?: number;
    compressionType?: 'none' | 'gzip' | 'snappy' | 'lz4' | 'zstd';
  };
}

/** ClickHouse 目标配置 */
export interface ClickHouseSinkConfig {
  type: 'clickhouse';
  host: string;
  port: number;
  database: string;
  table: string;
  user?: string;
  password?: string;
  /** 批量写入配置 */
  batch?: {
    size: number;
    interval: number;
  };
  /** 列映射 */
  columnMapping?: Record<string, string>;
}

/** PostgreSQL 目标配置 */
export interface PostgreSQLSinkConfig {
  type: 'postgresql';
  host: string;
  port: number;
  database: string;
  schema?: string;
  table: string;
  user: string;
  password: string;
  /** 写入模式 */
  writeMode?: 'insert' | 'upsert' | 'update';
  /** 主键字段（upsert 时需要） */
  primaryKeys?: string[];
  /** 批量写入配置 */
  batch?: {
    size: number;
    interval: number;
  };
}

/** Elasticsearch 目标配置 */
export interface ElasticsearchSinkConfig {
  type: 'elasticsearch';
  hosts: string[];
  index: string;
  /** 文档 ID 字段 */
  idField?: string;
  /** 认证 */
  auth?: {
    username?: string;
    password?: string;
    apiKey?: string;
  };
  /** 批量写入配置 */
  bulk?: {
    size: number;
    interval: number;
    retries: number;
  };
}

/** Redis 目标配置 */
export interface RedisSinkConfig {
  type: 'redis';
  host: string;
  port: number;
  password?: string;
  database?: number;
  /** 键模式 */
  keyPattern: string;
  /** 数据类型 */
  dataType: 'string' | 'hash' | 'list' | 'set' | 'sorted_set' | 'stream';
  /** TTL（秒） */
  ttl?: number;
}

/** HTTP 目标配置 */
export interface HttpSinkConfig {
  type: 'http';
  url: string;
  method: 'POST' | 'PUT' | 'PATCH';
  headers?: Record<string, string>;
  /** 认证 */
  auth?: {
    type: 'none' | 'basic' | 'bearer' | 'api_key';
    username?: string;
    password?: string;
    token?: string;
    apiKey?: string;
    apiKeyHeader?: string;
  };
  /** 批量配置 */
  batch?: {
    enabled: boolean;
    size: number;
    interval: number;
  };
  /** 重试配置 */
  retry?: {
    maxAttempts: number;
    delay: number;
    maxDelay: number;
  };
}

/** WebSocket 目标配置 */
export interface WebSocketSinkConfig {
  type: 'websocket';
  url: string;
  protocols?: string[];
  headers?: Record<string, string>;
}

/** 流目标配置联合类型 */
export type StreamSinkConfig =
  | KafkaSinkConfig
  | ClickHouseSinkConfig
  | PostgreSQLSinkConfig
  | ElasticsearchSinkConfig
  | RedisSinkConfig
  | HttpSinkConfig
  | WebSocketSinkConfig;

// ============ 处理器配置 ============

/** 字段转换 */
export interface FieldTransform {
  /** 源字段 */
  sourceField: string;
  /** 目标字段 */
  targetField: string;
  /** 转换类型 */
  transformType:
    | 'rename'
    | 'cast'
    | 'format'
    | 'extract'
    | 'concat'
    | 'split'
    | 'replace'
    | 'expression';
  /** 转换参数 */
  params?: Record<string, unknown>;
}

/** 过滤条件 */
export interface FilterCondition {
  field: string;
  operator:
    | 'eq'
    | 'ne'
    | 'gt'
    | 'gte'
    | 'lt'
    | 'lte'
    | 'in'
    | 'not_in'
    | 'contains'
    | 'not_contains'
    | 'starts_with'
    | 'ends_with'
    | 'regex'
    | 'is_null'
    | 'is_not_null';
  value?: unknown;
  values?: unknown[];
}

/** 过滤器配置 */
export interface FilterConfig {
  /** 逻辑操作符 */
  logic: 'and' | 'or';
  conditions: FilterCondition[];
  /** 嵌套过滤器 */
  nested?: FilterConfig[];
}

/** 处理器类型 */
export type ProcessorType =
  | 'filter'
  | 'transform'
  | 'enrich'
  | 'deduplicate'
  | 'aggregate'
  | 'join'
  | 'custom';

/** 基础处理器配置 */
export interface BaseProcessorConfig {
  type: ProcessorType;
  name: string;
  description?: string;
  enabled: boolean;
  order: number;
}

/** 过滤处理器 */
export interface FilterProcessor extends BaseProcessorConfig {
  type: 'filter';
  config: FilterConfig;
}

/** 转换处理器 */
export interface TransformProcessor extends BaseProcessorConfig {
  type: 'transform';
  config: {
    transforms: FieldTransform[];
    /** 是否保留原始字段 */
    keepOriginal?: boolean;
  };
}

/** 数据增强处理器 */
export interface EnrichProcessor extends BaseProcessorConfig {
  type: 'enrich';
  config: {
    /** 增强源类型 */
    sourceType: 'lookup' | 'api' | 'cache';
    /** 查找表/API 配置 */
    source: {
      /** 数据源 ID 或 API URL */
      target: string;
      /** 关联键 */
      joinKey: string;
      /** 要添加的字段 */
      fields: string[];
    };
    /** 缓存配置 */
    cache?: {
      enabled: boolean;
      ttl: number;
    };
  };
}

/** 去重处理器 */
export interface DeduplicateProcessor extends BaseProcessorConfig {
  type: 'deduplicate';
  config: {
    /** 去重键字段 */
    keyFields: string[];
    /** 去重窗口（秒） */
    windowSize: number;
    /** 保留策略 */
    keepPolicy: 'first' | 'last';
  };
}

/** 自定义处理器 */
export interface CustomProcessor extends BaseProcessorConfig {
  type: 'custom';
  config: {
    /** 处理脚本（SQL/JavaScript） */
    script: string;
    /** 脚本语言 */
    language: 'sql' | 'javascript';
    /** 输入 Schema */
    inputSchema?: Record<string, string>;
    /** 输出 Schema */
    outputSchema?: Record<string, string>;
  };
}

/** 处理器配置联合类型 */
export type ProcessorConfig =
  | FilterProcessor
  | TransformProcessor
  | EnrichProcessor
  | DeduplicateProcessor
  | CustomProcessor;

// ============ 窗口聚合配置 ============

/** 滚动窗口配置 */
export interface TumblingWindowConfig {
  type: 'tumbling';
  /** 窗口大小（秒） */
  size: number;
  /** 时间字段 */
  timeField: string;
  /** 允许的延迟（秒） */
  allowedLateness?: number;
}

/** 滑动窗口配置 */
export interface SlidingWindowConfig {
  type: 'sliding';
  /** 窗口大小（秒） */
  size: number;
  /** 滑动间隔（秒） */
  slide: number;
  /** 时间字段 */
  timeField: string;
  /** 允许的延迟（秒） */
  allowedLateness?: number;
}

/** 会话窗口配置 */
export interface SessionWindowConfig {
  type: 'session';
  /** 会话间隔（秒） */
  gap: number;
  /** 时间字段 */
  timeField: string;
  /** 会话键字段 */
  sessionKey?: string;
  /** 最大会话长度（秒） */
  maxDuration?: number;
}

/** 窗口配置联合类型 */
export type WindowConfig =
  | TumblingWindowConfig
  | SlidingWindowConfig
  | SessionWindowConfig;

/** 聚合字段配置 */
export interface AggregateField {
  /** 源字段 */
  field: string;
  /** 聚合函数 */
  function: AggregateFunction;
  /** 输出字段名 */
  alias: string;
  /** 额外参数（如百分位数的值） */
  params?: Record<string, unknown>;
}

/** 窗口聚合配置 */
export interface WindowAggregateConfig {
  enabled: boolean;
  window: WindowConfig;
  /** 分组字段 */
  groupBy?: string[];
  /** 聚合字段 */
  aggregates: AggregateField[];
  /** 输出水印 */
  outputWatermark?: boolean;
}

// ============ 流作业实体 ============

/** 流作业指标 */
export interface StreamJobMetrics {
  /** 输入消息数 */
  messagesIn: number;
  /** 输出消息数 */
  messagesOut: number;
  /** 处理延迟（毫秒） */
  latencyMs: number;
  /** 吞吐量（消息/秒） */
  throughput: number;
  /** 错误数 */
  errors: number;
  /** 最后处理时间 */
  lastProcessedAt?: string;
  /** 背压状态 */
  backpressure?: number;
}

/** 流作业检查点 */
export interface StreamJobCheckpoint {
  id: string;
  jobId: string;
  timestamp: string;
  offset?: string;
  state?: Record<string, unknown>;
  // 检查点统计信息
  duration?: number;
  size?: number;
}

/** 流作业错误日志 */
export interface StreamJobError {
  timestamp: string;
  message: string;
  stackTrace?: string;
  context?: Record<string, unknown>;
}

/** 流作业配置 */
export interface StreamJobConfig {
  /** 并行度 */
  parallelism?: number;
  /** 检查点间隔（秒） */
  checkpointInterval?: number;
  /** 检查点超时（秒） */
  checkpointTimeout?: number;
  /** 最大并发检查点 */
  maxConcurrentCheckpoints?: number;
  /** 重启策略 */
  restartStrategy?: {
    type: 'fixed-delay' | 'failure-rate' | 'exponential-delay' | 'none';
    attempts?: number;
    delay?: number;
    failureRateInterval?: number;
    maxFailures?: number;
  };
  /** 资源配置 */
  resources?: {
    cpuCores?: number;
    memoryMb?: number;
    taskSlots?: number;
  };
}

/** 流作业实体 */
export interface StreamJob extends BaseEntity {
  name: string;
  description?: string;
  /** 作业状态 */
  status: StreamJobStatus;
  /** 健康状态 */
  health: StreamJobHealth;
  /** 源配置 */
  source: StreamSourceConfig;
  /** 处理器配置列表 */
  processors: ProcessorConfig[];
  /** 窗口聚合配置 */
  windowAggregate?: WindowAggregateConfig;
  /** 目标配置 */
  sink: StreamSinkConfig;
  /** 作业配置 */
  config?: StreamJobConfig;
  /** 运行时指标 */
  metrics?: StreamJobMetrics;
  /** 最后启动时间 */
  startedAt?: string;
  /** 最后停止时间 */
  stoppedAt?: string;
  /** 标签 */
  tags?: string[];
}

// ============ API 请求/响应类型 ============

/** 创建流作业请求 */
export interface CreateStreamJobRequest {
  name: string;
  description?: string;
  source: StreamSourceConfig;
  processors?: ProcessorConfig[];
  windowAggregate?: WindowAggregateConfig;
  sink: StreamSinkConfig;
  config?: StreamJobConfig;
  tags?: string[];
}

/** 更新流作业请求 */
export interface UpdateStreamJobRequest {
  name?: string;
  description?: string;
  source?: StreamSourceConfig;
  processors?: ProcessorConfig[];
  windowAggregate?: WindowAggregateConfig;
  sink?: StreamSinkConfig;
  config?: StreamJobConfig;
  tags?: string[];
}

/** 流作业列表查询参数 */
export interface StreamJobListParams {
  page?: number;
  pageSize?: number;
  status?: StreamJobStatus;
  health?: StreamJobHealth;
  sourceType?: StreamSourceType;
  sinkType?: StreamSinkType;
  search?: string;
  tags?: string[];
  sortBy?: 'name' | 'status' | 'createdAt' | 'updatedAt' | 'startedAt';
  sortOrder?: 'asc' | 'desc';
}

/** 流作业操作结果 */
export interface StreamJobOperationResult {
  success: boolean;
  message?: string;
  jobId: string;
  newStatus?: StreamJobStatus;
}

/** 测试源连接请求 */
export interface TestSourceConnectionRequest {
  source: StreamSourceConfig;
}

/** 测试源连接结果 */
export interface TestSourceConnectionResult {
  success: boolean;
  message: string;
  latencyMs?: number;
  sampleData?: unknown[];
}

/** 测试目标连接请求 */
export interface TestSinkConnectionRequest {
  sink: StreamSinkConfig;
}

/** 测试目标连接结果 */
export interface TestSinkConnectionResult {
  success: boolean;
  message: string;
  latencyMs?: number;
}

/** 验证处理器请求 */
export interface ValidateProcessorRequest {
  processor: ProcessorConfig;
  sampleData?: unknown[];
}

/** 验证处理器结果 */
export interface ValidateProcessorResult {
  valid: boolean;
  errors?: string[];
  outputSample?: unknown[];
}

// ============ 辅助类型和常量 ============

/** 流源类型信息 */
export interface StreamSourceTypeInfo {
  type: StreamSourceType;
  name: string;
  description: string;
  icon: string;
}

/** 流目标类型信息 */
export interface StreamSinkTypeInfo {
  type: StreamSinkType;
  name: string;
  description: string;
  icon: string;
}

/** 窗口类型信息 */
export interface WindowTypeInfo {
  type: WindowType;
  name: string;
  description: string;
}

/** 获取流源类型信息 */
export const STREAM_SOURCE_TYPES: StreamSourceTypeInfo[] = [
  {
    type: 'kafka',
    name: 'Apache Kafka',
    description: '分布式流处理平台，支持高吞吐量的消息传递',
    icon: 'kafka',
  },
  {
    type: 'nats_jetstream',
    name: 'NATS JetStream',
    description: '轻量级、高性能的消息系统',
    icon: 'nats',
  },
  {
    type: 'websocket',
    name: 'WebSocket',
    description: '实时双向通信协议',
    icon: 'websocket',
  },
  {
    type: 'cdc',
    name: 'CDC (Debezium)',
    description: '变更数据捕获，实时同步数据库变更',
    icon: 'database-sync',
  },
];

/** 获取流目标类型信息 */
export const STREAM_SINK_TYPES: StreamSinkTypeInfo[] = [
  {
    type: 'kafka',
    name: 'Apache Kafka',
    description: '将数据发送到 Kafka 主题',
    icon: 'kafka',
  },
  {
    type: 'clickhouse',
    name: 'ClickHouse',
    description: '高性能列式数据库，适合实时分析',
    icon: 'clickhouse',
  },
  {
    type: 'postgresql',
    name: 'PostgreSQL',
    description: '写入 PostgreSQL 数据库表',
    icon: 'postgresql',
  },
  {
    type: 'elasticsearch',
    name: 'Elasticsearch',
    description: '写入 Elasticsearch 索引',
    icon: 'elasticsearch',
  },
  {
    type: 'redis',
    name: 'Redis',
    description: '写入 Redis 缓存',
    icon: 'redis',
  },
  {
    type: 'http',
    name: 'HTTP API',
    description: '通过 HTTP 请求发送数据',
    icon: 'api',
  },
  {
    type: 'websocket',
    name: 'WebSocket',
    description: '通过 WebSocket 推送数据',
    icon: 'websocket',
  },
];

/** 窗口类型信息 */
export const WINDOW_TYPES: WindowTypeInfo[] = [
  {
    type: 'tumbling',
    name: '滚动窗口',
    description: '固定大小、不重叠的时间窗口',
  },
  {
    type: 'sliding',
    name: '滑动窗口',
    description: '固定大小、可重叠的时间窗口',
  },
  {
    type: 'session',
    name: '会话窗口',
    description: '基于活动间隔的动态窗口',
  },
];

/** 聚合函数信息 */
export const AGGREGATE_FUNCTIONS: Array<{
  value: AggregateFunction;
  label: string;
  description: string;
}> = [
  { value: 'count', label: '计数', description: '统计记录数量' },
  { value: 'sum', label: '求和', description: '计算数值总和' },
  { value: 'avg', label: '平均值', description: '计算平均值' },
  { value: 'min', label: '最小值', description: '获取最小值' },
  { value: 'max', label: '最大值', description: '获取最大值' },
  { value: 'first', label: '首个值', description: '获取窗口内第一个值' },
  { value: 'last', label: '末个值', description: '获取窗口内最后一个值' },
  { value: 'distinct_count', label: '去重计数', description: '统计不同值的数量' },
  { value: 'percentile', label: '百分位数', description: '计算指定百分位的值' },
];

/** 获取作业状态显示信息 */
export function getStreamJobStatusInfo(status: StreamJobStatus): {
  label: string;
  color: 'green' | 'blue' | 'grey' | 'red';
  icon: string;
} {
  const statusMap: Record<StreamJobStatus, { label: string; color: 'green' | 'blue' | 'grey' | 'red'; icon: string }> = {
    draft: { label: '草稿', color: 'grey', icon: 'edit' },
    pending: { label: '等待中', color: 'blue', icon: 'clock' },
    running: { label: '运行中', color: 'green', icon: 'play' },
    paused: { label: '已暂停', color: 'blue', icon: 'pause' },
    stopped: { label: '已停止', color: 'grey', icon: 'stop' },
    failed: { label: '失败', color: 'red', icon: 'error' },
    completed: { label: '已完成', color: 'green', icon: 'check' },
  };
  return statusMap[status];
}

/** 获取健康状态显示信息 */
export function getStreamJobHealthInfo(health: StreamJobHealth): {
  label: string;
  color: 'green' | 'blue' | 'grey' | 'red';
} {
  const healthMap: Record<StreamJobHealth, { label: string; color: 'green' | 'blue' | 'grey' | 'red' }> = {
    healthy: { label: '健康', color: 'green' },
    degraded: { label: '降级', color: 'blue' },
    unhealthy: { label: '不健康', color: 'red' },
    unknown: { label: '未知', color: 'grey' },
  };
  return healthMap[health];
}
