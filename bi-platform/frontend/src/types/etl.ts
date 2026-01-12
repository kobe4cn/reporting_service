/**
 * ETL 可视化设计器类型定义
 * 支持拖拽式数据流设计
 */

// ============================================================================
// 节点类型枚举
// ============================================================================

/** ETL 节点类型 */
export type ETLNodeType =
  | 'source'      // 数据源节点
  | 'transform'   // 转换节点
  | 'filter'      // 过滤节点
  | 'aggregate'   // 聚合节点
  | 'join'        // 联接节点
  | 'union'       // 合并节点
  | 'split'       // 分支节点
  | 'lookup'      // 查找节点
  | 'sort'        // 排序节点
  | 'deduplicate' // 去重节点
  | 'expression'  // 表达式节点
  | 'script'      // 脚本节点
  | 'destination' // 目标节点
  | 'custom';     // 自定义节点

/** 数据源类型 */
export type SourceType =
  | 'database'    // 数据库
  | 'file'        // 文件
  | 'api'         // API
  | 'stream'      // 流数据
  | 'dataset';    // 数据集

/** 目标类型 */
export type DestinationType =
  | 'database'    // 数据库
  | 'file'        // 文件
  | 'api'         // API
  | 'dataset';    // 数据集

/** 联接类型 */
export type JoinType =
  | 'inner'       // 内联接
  | 'left'        // 左联接
  | 'right'       // 右联接
  | 'full'        // 全联接
  | 'cross';      // 交叉联接

/** 聚合函数类型 */
export type AggregateFunction =
  | 'sum'
  | 'avg'
  | 'count'
  | 'min'
  | 'max'
  | 'first'
  | 'last'
  | 'stddev'
  | 'variance'
  | 'median'
  | 'percentile';

// ============================================================================
// 节点配置接口
// ============================================================================

/** 字段映射 */
export interface FieldMapping {
  sourceField: string;
  targetField: string;
  expression?: string;
  dataType?: string;
}

/** 过滤条件 */
export interface FilterCondition {
  field: string;
  operator: 'eq' | 'ne' | 'gt' | 'gte' | 'lt' | 'lte' | 'in' | 'not_in' | 'like' | 'is_null' | 'is_not_null';
  value?: unknown;
  logicalOperator?: 'and' | 'or';
}

/** 数据源节点配置 */
export interface SourceNodeConfig {
  sourceType: SourceType;
  dataSourceId?: string;
  datasetId?: string;
  tableName?: string;
  query?: string;
  filePath?: string;
  fileFormat?: 'csv' | 'json' | 'parquet' | 'excel';
  apiEndpoint?: string;
  apiMethod?: 'GET' | 'POST';
  apiHeaders?: Record<string, string>;
  streamConfig?: {
    topic?: string;
    broker?: string;
    format?: string;
  };
  schema?: FieldSchema[];
}

/** 转换节点配置 */
export interface TransformNodeConfig {
  transformType: 'rename' | 'cast' | 'derive' | 'drop' | 'reorder';
  fieldMappings: FieldMapping[];
  derivedFields?: DerivedField[];
  dropFields?: string[];
}

/** 过滤节点配置 */
export interface FilterNodeConfig {
  conditions: FilterCondition[];
  combineMode: 'and' | 'or';
}

/** 聚合节点配置 */
export interface AggregateNodeConfig {
  groupByFields: string[];
  aggregations: {
    field: string;
    function: AggregateFunction;
    alias: string;
    percentile?: number;
  }[];
  having?: FilterCondition[];
}

/** 联接节点配置 */
export interface JoinNodeConfig {
  joinType: JoinType;
  leftKey: string[];
  rightKey: string[];
  outputFields?: string[];
}

/** 合并节点配置 */
export interface UnionNodeConfig {
  unionType: 'all' | 'distinct';
  mappings?: { inputIndex: number; fieldMappings: FieldMapping[] }[];
}

/** 排序节点配置 */
export interface SortNodeConfig {
  sortFields: {
    field: string;
    direction: 'asc' | 'desc';
    nullsFirst?: boolean;
  }[];
}

/** 去重节点配置 */
export interface DeduplicateNodeConfig {
  keyFields: string[];
  keepStrategy: 'first' | 'last' | 'any';
  orderBy?: { field: string; direction: 'asc' | 'desc' }[];
}

/** 查找节点配置 */
export interface LookupNodeConfig {
  lookupDataSourceId: string;
  lookupTableName?: string;
  lookupKey: string[];
  mainKey: string[];
  returnFields: string[];
  matchType: 'first' | 'all';
  defaultValue?: Record<string, unknown>;
}

/** 表达式节点配置 */
export interface ExpressionNodeConfig {
  expressions: {
    outputField: string;
    expression: string;
    dataType: string;
  }[];
}

/** 脚本节点配置 */
export interface ScriptNodeConfig {
  language: 'sql' | 'python' | 'javascript';
  code: string;
  inputSchema?: FieldSchema[];
  outputSchema?: FieldSchema[];
}

/** 目标节点配置 */
export interface DestinationNodeConfig {
  destinationType: DestinationType;
  dataSourceId?: string;
  tableName?: string;
  writeMode: 'append' | 'overwrite' | 'upsert' | 'merge';
  upsertKeys?: string[];
  filePath?: string;
  fileFormat?: 'csv' | 'json' | 'parquet';
  apiEndpoint?: string;
  apiMethod?: 'POST' | 'PUT';
  batchSize?: number;
  preSql?: string;
  postSql?: string;
}

/** 分支节点配置 */
export interface SplitNodeConfig {
  splitType: 'conditional' | 'random' | 'round_robin';
  conditions?: {
    outputPort: string;
    condition: FilterCondition[];
  }[];
  randomWeights?: Record<string, number>;
}

// ============================================================================
// 核心接口
// ============================================================================

/** 字段模式 */
export interface FieldSchema {
  name: string;
  dataType: 'string' | 'number' | 'boolean' | 'date' | 'datetime' | 'timestamp' | 'array' | 'object';
  nullable?: boolean;
  description?: string;
  defaultValue?: unknown;
}

/** 派生字段 */
export interface DerivedField {
  name: string;
  expression: string;
  dataType: string;
  description?: string;
}

/** 节点端口 */
export interface NodePort {
  id: string;
  name: string;
  type: 'input' | 'output';
  dataType?: string;
  schema?: FieldSchema[];
  required?: boolean;
  multiple?: boolean;
}

/** ETL 节点 */
export interface ETLNode {
  id: string;
  type: ETLNodeType;
  name: string;
  description?: string;
  position: { x: number; y: number };
  config:
    | SourceNodeConfig
    | TransformNodeConfig
    | FilterNodeConfig
    | AggregateNodeConfig
    | JoinNodeConfig
    | UnionNodeConfig
    | SortNodeConfig
    | DeduplicateNodeConfig
    | LookupNodeConfig
    | ExpressionNodeConfig
    | ScriptNodeConfig
    | DestinationNodeConfig
    | SplitNodeConfig
    | Record<string, unknown>;
  inputPorts: NodePort[];
  outputPorts: NodePort[];
  inputSchema?: FieldSchema[];
  outputSchema?: FieldSchema[];
  status?: 'idle' | 'running' | 'success' | 'error' | 'warning';
  errorMessage?: string;
  statistics?: NodeStatistics;
}

/** 节点统计信息 */
export interface NodeStatistics {
  inputRows?: number;
  outputRows?: number;
  errorRows?: number;
  processingTime?: number;
  bytesProcessed?: number;
}

/** 连接线 */
export interface ETLEdge {
  id: string;
  sourceNodeId: string;
  sourcePortId: string;
  targetNodeId: string;
  targetPortId: string;
  label?: string;
  style?: {
    color?: string;
    strokeWidth?: number;
    animated?: boolean;
  };
}

/** ETL 流程 */
export interface ETLPipeline {
  id: string;
  name: string;
  description?: string;
  nodes: ETLNode[];
  edges: ETLEdge[];
  variables?: PipelineVariable[];
  schedule?: PipelineSchedule;
  createdAt: string;
  updatedAt: string;
  createdBy: string;
  version?: number;
  status?: 'draft' | 'published' | 'archived';
  tags?: string[];
}

/** 流程变量 */
export interface PipelineVariable {
  name: string;
  type: 'string' | 'number' | 'boolean' | 'date' | 'secret';
  defaultValue?: unknown;
  description?: string;
  required?: boolean;
}

/** 流程调度 */
export interface PipelineSchedule {
  enabled: boolean;
  cronExpression?: string;
  timezone?: string;
  startDate?: string;
  endDate?: string;
  retryPolicy?: {
    maxRetries: number;
    retryInterval: number;
  };
  notifications?: {
    onSuccess?: string[];
    onFailure?: string[];
  };
}

// ============================================================================
// 执行相关接口
// ============================================================================

/** 执行实例 */
export interface PipelineExecution {
  id: string;
  pipelineId: string;
  pipelineVersion: number;
  status: 'pending' | 'running' | 'success' | 'failed' | 'cancelled';
  startTime?: string;
  endTime?: string;
  duration?: number;
  triggeredBy: 'manual' | 'schedule' | 'api';
  triggeredByUser?: string;
  nodeExecutions: NodeExecution[];
  variables?: Record<string, unknown>;
  errorMessage?: string;
  logs?: string[];
}

/** 节点执行信息 */
export interface NodeExecution {
  nodeId: string;
  nodeName: string;
  status: 'pending' | 'running' | 'success' | 'failed' | 'skipped';
  startTime?: string;
  endTime?: string;
  duration?: number;
  statistics?: NodeStatistics;
  errorMessage?: string;
  logs?: string[];
}

// ============================================================================
// 节点定义（用于调色板）
// ============================================================================

/** 节点定义 */
export interface ETLNodeDefinition {
  type: ETLNodeType;
  name: string;
  description: string;
  icon: string;
  category: 'source' | 'transform' | 'output';
  color: string;
  defaultConfig: Record<string, unknown>;
  inputPorts: Omit<NodePort, 'id'>[];
  outputPorts: Omit<NodePort, 'id'>[];
}

/** 预定义节点 */
export const ETL_NODE_DEFINITIONS: ETLNodeDefinition[] = [
  // 数据源节点
  {
    type: 'source',
    name: '数据源',
    description: '从数据库、文件或 API 读取数据',
    icon: 'database',
    category: 'source',
    color: '#52c41a',
    defaultConfig: { sourceType: 'database' },
    inputPorts: [],
    outputPorts: [{ name: 'output', type: 'output' }],
  },
  // 转换节点
  {
    type: 'transform',
    name: '字段转换',
    description: '重命名、类型转换、派生字段',
    icon: 'edit',
    category: 'transform',
    color: '#1890ff',
    defaultConfig: { transformType: 'rename', fieldMappings: [] },
    inputPorts: [{ name: 'input', type: 'input', required: true }],
    outputPorts: [{ name: 'output', type: 'output' }],
  },
  {
    type: 'filter',
    name: '过滤',
    description: '根据条件过滤数据行',
    icon: 'filter',
    category: 'transform',
    color: '#1890ff',
    defaultConfig: { conditions: [], combineMode: 'and' },
    inputPorts: [{ name: 'input', type: 'input', required: true }],
    outputPorts: [{ name: 'output', type: 'output' }],
  },
  {
    type: 'aggregate',
    name: '聚合',
    description: '分组聚合计算',
    icon: 'calculator',
    category: 'transform',
    color: '#1890ff',
    defaultConfig: { groupByFields: [], aggregations: [] },
    inputPorts: [{ name: 'input', type: 'input', required: true }],
    outputPorts: [{ name: 'output', type: 'output' }],
  },
  {
    type: 'join',
    name: '联接',
    description: '联接两个数据流',
    icon: 'merge',
    category: 'transform',
    color: '#722ed1',
    defaultConfig: { joinType: 'inner', leftKey: [], rightKey: [] },
    inputPorts: [
      { name: 'left', type: 'input', required: true },
      { name: 'right', type: 'input', required: true },
    ],
    outputPorts: [{ name: 'output', type: 'output' }],
  },
  {
    type: 'union',
    name: '合并',
    description: '合并多个数据流',
    icon: 'cluster',
    category: 'transform',
    color: '#722ed1',
    defaultConfig: { unionType: 'all' },
    inputPorts: [{ name: 'input', type: 'input', required: true, multiple: true }],
    outputPorts: [{ name: 'output', type: 'output' }],
  },
  {
    type: 'sort',
    name: '排序',
    description: '对数据进行排序',
    icon: 'sort-ascending',
    category: 'transform',
    color: '#1890ff',
    defaultConfig: { sortFields: [] },
    inputPorts: [{ name: 'input', type: 'input', required: true }],
    outputPorts: [{ name: 'output', type: 'output' }],
  },
  {
    type: 'deduplicate',
    name: '去重',
    description: '根据键字段去除重复行',
    icon: 'copy',
    category: 'transform',
    color: '#1890ff',
    defaultConfig: { keyFields: [], keepStrategy: 'first' },
    inputPorts: [{ name: 'input', type: 'input', required: true }],
    outputPorts: [{ name: 'output', type: 'output' }],
  },
  {
    type: 'lookup',
    name: '查找',
    description: '从维度表查找补充数据',
    icon: 'search',
    category: 'transform',
    color: '#722ed1',
    defaultConfig: { lookupKey: [], mainKey: [], returnFields: [], matchType: 'first' },
    inputPorts: [{ name: 'input', type: 'input', required: true }],
    outputPorts: [{ name: 'output', type: 'output' }],
  },
  {
    type: 'expression',
    name: '表达式',
    description: '使用表达式计算新字段',
    icon: 'function',
    category: 'transform',
    color: '#fa8c16',
    defaultConfig: { expressions: [] },
    inputPorts: [{ name: 'input', type: 'input', required: true }],
    outputPorts: [{ name: 'output', type: 'output' }],
  },
  {
    type: 'script',
    name: '脚本',
    description: '使用 SQL/Python 处理数据',
    icon: 'code',
    category: 'transform',
    color: '#fa8c16',
    defaultConfig: { language: 'sql', code: '' },
    inputPorts: [{ name: 'input', type: 'input', required: true }],
    outputPorts: [{ name: 'output', type: 'output' }],
  },
  {
    type: 'split',
    name: '分支',
    description: '根据条件将数据分流',
    icon: 'branches',
    category: 'transform',
    color: '#eb2f96',
    defaultConfig: { splitType: 'conditional', conditions: [] },
    inputPorts: [{ name: 'input', type: 'input', required: true }],
    outputPorts: [
      { name: 'output1', type: 'output' },
      { name: 'output2', type: 'output' },
    ],
  },
  // 输出节点
  {
    type: 'destination',
    name: '目标',
    description: '写入数据库、文件或 API',
    icon: 'export',
    category: 'output',
    color: '#f5222d',
    defaultConfig: { destinationType: 'database', writeMode: 'append' },
    inputPorts: [{ name: 'input', type: 'input', required: true }],
    outputPorts: [],
  },
];
