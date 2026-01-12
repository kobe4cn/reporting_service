/**
 * 查询相关类型定义
 * 对应后端: backend/shared/domain/src/value_objects/query.rs
 */

import type { DateGranularity, AggregationType } from './chart';
import type { DataType } from './dataset';

// 过滤器操作符
export type FilterOperator =
  // 比较操作符
  | 'eq'
  | 'ne'
  | 'gt'
  | 'gte'
  | 'lt'
  | 'lte'
  // 范围操作符
  | 'between'
  | 'not_between'
  // 列表操作符
  | 'in'
  | 'not_in'
  // 字符串操作符
  | 'contains'
  | 'not_contains'
  | 'starts_with'
  | 'ends_with'
  // 空值操作符
  | 'is_null'
  | 'is_not_null'
  // 日期快捷操作符
  | 'today'
  | 'yesterday'
  | 'this_week'
  | 'last_week'
  | 'this_month'
  | 'last_month'
  | 'this_year'
  | 'last_year'
  | 'last_n_days';

// 排序方向
export type SortDirection = 'asc' | 'desc';

// 查询请求
export interface QueryRequest {
  datasetId: string;
  dimensions: DimensionQuery[];
  measures: MeasureQuery[];
  filters: FilterQuery[];
  sorts: SortQuery[];
  limit?: number;
  offset?: number;
  options?: QueryOptions;
}

// 维度查询
export interface DimensionQuery {
  fieldId: string;
  alias?: string;
  dateGranularity?: DateGranularity;
}

// 度量查询
export interface MeasureQuery {
  fieldId: string;
  alias?: string;
  aggregation?: AggregationType;
}

// 过滤器查询
export interface FilterQuery {
  fieldId: string;
  operator: FilterOperator;
  value: unknown;
  // 用于 between/last_n_days 等需要两个值的情况
  value2?: unknown;
}

// 排序查询
export interface SortQuery {
  fieldId: string;
  direction: SortDirection;
}

// 查询选项
export interface QueryOptions {
  timeoutSeconds?: number;
  useCache?: boolean;
  maxRows?: number;
  includeMetadata?: boolean;
  explainPlan?: boolean;
}

// 查询结果
export interface QueryResult {
  columns: ColumnMeta[];
  rows: unknown[][];
  rowCount: number;
  executionTimeMs: number;
  truncated: boolean;
  cached: boolean;
  queryId?: string;
  metadata?: QueryMetadata;
}

// 列元数据
export interface ColumnMeta {
  id: string;
  name: string;
  dataType: DataType;
  isNullable: boolean;
  isDimension: boolean;
  isMeasure: boolean;
}

// 查询元数据
export interface QueryMetadata {
  generatedSql?: string;
  cacheKey?: string;
  cacheHit?: boolean;
  planExplanation?: string;
  dataSourceLatencyMs?: number;
}

// 查询执行状态
export type QueryStatus =
  | 'pending'
  | 'running'
  | 'completed'
  | 'failed'
  | 'cancelled';

// 查询任务
export interface QueryJob {
  id: string;
  status: QueryStatus;
  progress: number;
  request: QueryRequest;
  result?: QueryResult;
  error?: QueryError;
  createdAt: string;
  startedAt?: string;
  completedAt?: string;
}

// 查询错误
export interface QueryError {
  code: string;
  message: string;
  details?: string;
  suggestion?: string;
}

// 查询历史记录
export interface QueryHistory {
  id: string;
  userId: string;
  datasetId: string;
  request: QueryRequest;
  status: QueryStatus;
  executionTimeMs?: number;
  rowCount?: number;
  createdAt: string;
}

// 缓存统计
export interface CacheStats {
  hits: number;
  misses: number;
  hitRate: number;
  totalSize: number;
  entryCount: number;
}

// 查询执行选项
export interface ExecuteQueryOptions {
  async?: boolean;
  pollInterval?: number;
  onProgress?: (progress: number) => void;
  signal?: AbortSignal;
}

// 查询构建器辅助函数
export class QueryBuilder {
  private query: QueryRequest;

  constructor(datasetId: string) {
    this.query = {
      datasetId,
      dimensions: [],
      measures: [],
      filters: [],
      sorts: [],
    };
  }

  addDimension(fieldId: string, options?: Partial<DimensionQuery>): this {
    this.query.dimensions.push({ fieldId, ...options });
    return this;
  }

  addMeasure(fieldId: string, aggregation?: AggregationType, alias?: string): this {
    this.query.measures.push({ fieldId, aggregation, alias });
    return this;
  }

  addFilter(fieldId: string, operator: FilterOperator, value: unknown, value2?: unknown): this {
    this.query.filters.push({ fieldId, operator, value, value2 });
    return this;
  }

  addSort(fieldId: string, direction: SortDirection = 'asc'): this {
    this.query.sorts.push({ fieldId, direction });
    return this;
  }

  setLimit(limit: number): this {
    this.query.limit = limit;
    return this;
  }

  setOffset(offset: number): this {
    this.query.offset = offset;
    return this;
  }

  setOptions(options: QueryOptions): this {
    this.query.options = options;
    return this;
  }

  build(): QueryRequest {
    return { ...this.query };
  }
}

// 过滤器操作符信息
export interface FilterOperatorInfo {
  operator: FilterOperator;
  label: string;
  description: string;
  valueCount: 0 | 1 | 2;
  applicableTypes: DataType[];
}

// 过滤器操作符定义
export const FILTER_OPERATORS: FilterOperatorInfo[] = [
  // 通用比较
  { operator: 'eq', label: '等于', description: '精确匹配', valueCount: 1, applicableTypes: ['string', 'integer', 'float', 'decimal', 'boolean', 'date', 'datetime'] },
  { operator: 'ne', label: '不等于', description: '不匹配', valueCount: 1, applicableTypes: ['string', 'integer', 'float', 'decimal', 'boolean', 'date', 'datetime'] },
  { operator: 'gt', label: '大于', description: '大于指定值', valueCount: 1, applicableTypes: ['integer', 'float', 'decimal', 'date', 'datetime'] },
  { operator: 'gte', label: '大于等于', description: '大于或等于指定值', valueCount: 1, applicableTypes: ['integer', 'float', 'decimal', 'date', 'datetime'] },
  { operator: 'lt', label: '小于', description: '小于指定值', valueCount: 1, applicableTypes: ['integer', 'float', 'decimal', 'date', 'datetime'] },
  { operator: 'lte', label: '小于等于', description: '小于或等于指定值', valueCount: 1, applicableTypes: ['integer', 'float', 'decimal', 'date', 'datetime'] },
  // 范围
  { operator: 'between', label: '介于', description: '在两个值之间', valueCount: 2, applicableTypes: ['integer', 'float', 'decimal', 'date', 'datetime'] },
  { operator: 'not_between', label: '不介于', description: '不在两个值之间', valueCount: 2, applicableTypes: ['integer', 'float', 'decimal', 'date', 'datetime'] },
  // 列表
  { operator: 'in', label: '包含于', description: '在列表中', valueCount: 1, applicableTypes: ['string', 'integer', 'float', 'decimal'] },
  { operator: 'not_in', label: '不包含于', description: '不在列表中', valueCount: 1, applicableTypes: ['string', 'integer', 'float', 'decimal'] },
  // 字符串
  { operator: 'contains', label: '包含', description: '包含指定文本', valueCount: 1, applicableTypes: ['string'] },
  { operator: 'not_contains', label: '不包含', description: '不包含指定文本', valueCount: 1, applicableTypes: ['string'] },
  { operator: 'starts_with', label: '开头是', description: '以指定文本开头', valueCount: 1, applicableTypes: ['string'] },
  { operator: 'ends_with', label: '结尾是', description: '以指定文本结尾', valueCount: 1, applicableTypes: ['string'] },
  // 空值
  { operator: 'is_null', label: '为空', description: '值为空', valueCount: 0, applicableTypes: ['string', 'integer', 'float', 'decimal', 'boolean', 'date', 'datetime', 'json', 'array'] },
  { operator: 'is_not_null', label: '不为空', description: '值不为空', valueCount: 0, applicableTypes: ['string', 'integer', 'float', 'decimal', 'boolean', 'date', 'datetime', 'json', 'array'] },
  // 日期快捷
  { operator: 'today', label: '今天', description: '今天', valueCount: 0, applicableTypes: ['date', 'datetime'] },
  { operator: 'yesterday', label: '昨天', description: '昨天', valueCount: 0, applicableTypes: ['date', 'datetime'] },
  { operator: 'this_week', label: '本周', description: '本周', valueCount: 0, applicableTypes: ['date', 'datetime'] },
  { operator: 'last_week', label: '上周', description: '上周', valueCount: 0, applicableTypes: ['date', 'datetime'] },
  { operator: 'this_month', label: '本月', description: '本月', valueCount: 0, applicableTypes: ['date', 'datetime'] },
  { operator: 'last_month', label: '上月', description: '上月', valueCount: 0, applicableTypes: ['date', 'datetime'] },
  { operator: 'this_year', label: '今年', description: '今年', valueCount: 0, applicableTypes: ['date', 'datetime'] },
  { operator: 'last_year', label: '去年', description: '去年', valueCount: 0, applicableTypes: ['date', 'datetime'] },
  { operator: 'last_n_days', label: '最近N天', description: '最近N天', valueCount: 1, applicableTypes: ['date', 'datetime'] },
];

// 获取适用于指定数据类型的过滤器操作符
export function getApplicableOperators(dataType: DataType): FilterOperatorInfo[] {
  return FILTER_OPERATORS.filter((op) => op.applicableTypes.includes(dataType));
}

// ============================================================================
// 执行计划类型定义
// ============================================================================

/**
 * 执行计划节点类型
 * 包含各种数据库常见的执行计划操作类型
 */
export type ExecutionPlanNodeType =
  // 扫描操作
  | 'SeqScan'        // 顺序扫描
  | 'IndexScan'      // 索引扫描
  | 'IndexOnlyScan'  // 仅索引扫描
  | 'BitmapIndexScan'// 位图索引扫描
  | 'BitmapHeapScan' // 位图堆扫描
  // 连接操作
  | 'NestedLoop'     // 嵌套循环连接
  | 'HashJoin'       // 哈希连接
  | 'MergeJoin'      // 归并连接
  // 排序和哈希
  | 'Sort'           // 排序
  | 'Hash'           // 哈希
  | 'Materialize'    // 物化
  // 聚合操作
  | 'Aggregate'      // 聚合
  | 'GroupAggregate' // 分组聚合
  | 'HashAggregate'  // 哈希聚合
  // 结果控制
  | 'Limit'          // 限制行数
  | 'Offset'         // 偏移
  | 'Unique'         // 去重
  // 其他操作
  | 'Result'         // 结果
  | 'Append'         // 追加
  | 'Subquery'       // 子查询
  | 'CTE'            // 公共表表达式
  | 'WindowAgg'      // 窗口聚合
  | 'SetOp'          // 集合操作
  | 'Unknown';       // 未知类型

/**
 * 执行计划节点
 * 表示执行计划树中的单个节点
 */
export interface ExecutionPlanNode {
  /** 节点唯一标识 */
  id: string;
  /** 节点类型 */
  nodeType: ExecutionPlanNodeType;
  /** 操作描述（如表名、索引名） */
  operation: string;
  /** 关系名称（表名或别名） */
  relationName?: string;
  /** 模式名称 */
  schemaName?: string;
  /** 别名 */
  alias?: string;
  /** 索引名称 */
  indexName?: string;
  /** 索引条件 */
  indexCondition?: string;
  /** 过滤条件 */
  filter?: string;
  /** 连接条件（用于 JOIN 操作） */
  joinCondition?: string;
  /** 排序键（用于 Sort 操作） */
  sortKey?: string[];
  /** 分组键（用于 Aggregate 操作） */
  groupKey?: string[];

  // 成本估算
  /** 启动成本 - 返回第一行之前的成本 */
  startupCost: number;
  /** 总成本 - 返回所有行的成本 */
  totalCost: number;
  /** 预估行数 */
  planRows: number;
  /** 预估行宽度（字节） */
  planWidth: number;

  // 实际执行统计（EXPLAIN ANALYZE 时可用）
  /** 实际行数 */
  actualRows?: number;
  /** 实际循环次数 */
  actualLoops?: number;
  /** 实际启动时间（毫秒） */
  actualStartupTime?: number;
  /** 实际总时间（毫秒） */
  actualTotalTime?: number;

  // 内存和 I/O 统计
  /** 共享块命中数 */
  sharedHitBlocks?: number;
  /** 共享块读取数 */
  sharedReadBlocks?: number;
  /** 本地块命中数 */
  localHitBlocks?: number;
  /** 本地块读取数 */
  localReadBlocks?: number;
  /** 临时块读取数 */
  tempReadBlocks?: number;
  /** 临时块写入数 */
  tempWrittenBlocks?: number;

  // 工作内存使用
  /** 排序使用的内存（KB） */
  sortSpaceUsed?: number;
  /** 排序使用的空间类型（Memory/Disk） */
  sortSpaceType?: 'Memory' | 'Disk';
  /** 哈希桶数量 */
  hashBuckets?: number;
  /** 哈希批次数量 */
  hashBatches?: number;
  /** 峰值内存使用（KB） */
  peakMemoryUsage?: number;

  /** 子节点 */
  children: ExecutionPlanNode[];

  /** 附加信息（用于存储其他自定义信息） */
  extra?: Record<string, unknown>;
}

/**
 * 执行计划
 * 包含完整的查询执行计划信息
 */
export interface ExecutionPlan {
  /** 执行计划唯一标识 */
  id: string;
  /** 关联的查询 ID */
  queryId?: string;
  /** 执行计划根节点 */
  rootNode: ExecutionPlanNode;
  /** 计划生成时间 */
  planningTime?: number;
  /** 执行时间（EXPLAIN ANALYZE 时可用） */
  executionTime?: number;
  /** 总成本 */
  totalCost: number;
  /** 是否为实际执行结果（EXPLAIN ANALYZE） */
  isAnalyzed: boolean;
  /** 原始 SQL 语句 */
  sql?: string;
  /** 数据库类型（PostgreSQL, MySQL 等） */
  databaseType?: string;
  /** 执行计划的原始 JSON 格式 */
  rawPlan?: unknown;
  /** 生成时间 */
  createdAt: string;
}

/**
 * 执行计划节点统计摘要
 * 用于展示统计信息
 */
export interface ExecutionPlanSummary {
  /** 节点总数 */
  totalNodes: number;
  /** 节点类型分布 */
  nodeTypeDistribution: Record<ExecutionPlanNodeType, number>;
  /** 最昂贵的节点列表（按成本排序） */
  costliestNodes: Array<{
    nodeId: string;
    nodeType: ExecutionPlanNodeType;
    operation: string;
    totalCost: number;
    costPercentage: number;
  }>;
  /** 顺序扫描列表（潜在性能问题） */
  sequentialScans: Array<{
    nodeId: string;
    relationName: string;
    planRows: number;
    totalCost: number;
  }>;
  /** 性能瓶颈节点（成本占比超过阈值的节点） */
  bottleneckNodes: string[];
  /** 总预估行数 */
  totalEstimatedRows: number;
  /** 总实际行数（如有） */
  totalActualRows?: number;
  /** 成本预估偏差比（实际/预估） */
  estimationAccuracy?: number;
}

/**
 * 执行计划分析结果
 * 包含优化建议
 */
export interface ExecutionPlanAnalysis {
  /** 执行计划 ID */
  planId: string;
  /** 统计摘要 */
  summary: ExecutionPlanSummary;
  /** 性能警告 */
  warnings: ExecutionPlanWarning[];
  /** 优化建议 */
  suggestions: ExecutionPlanSuggestion[];
  /** 分析时间 */
  analyzedAt: string;
}

/**
 * 执行计划警告
 */
export interface ExecutionPlanWarning {
  /** 警告级别 */
  level: 'info' | 'warning' | 'critical';
  /** 相关节点 ID */
  nodeId?: string;
  /** 警告类型 */
  type: 'sequential_scan' | 'high_cost' | 'row_estimation_error' | 'disk_sort' | 'nested_loop_large' | 'missing_index' | 'other';
  /** 警告标题 */
  title: string;
  /** 警告描述 */
  description: string;
}

/**
 * 执行计划优化建议
 */
export interface ExecutionPlanSuggestion {
  /** 建议优先级 */
  priority: 'low' | 'medium' | 'high';
  /** 相关节点 ID */
  nodeId?: string;
  /** 建议类型 */
  type: 'create_index' | 'rewrite_query' | 'adjust_statistics' | 'increase_work_mem' | 'partition_table' | 'other';
  /** 建议标题 */
  title: string;
  /** 建议描述 */
  description: string;
  /** 建议的 SQL（如创建索引的 SQL） */
  suggestedSql?: string;
}

/**
 * 节点显示颜色配置
 * 根据节点类型和性能状况设置颜色
 */
export interface ExecutionPlanNodeStyle {
  /** 背景颜色 */
  backgroundColor: string;
  /** 边框颜色 */
  borderColor: string;
  /** 文本颜色 */
  textColor: string;
  /** 图标名称 */
  icon?: string;
}

/**
 * 获取节点类型的中文标签
 */
export function getNodeTypeLabel(nodeType: ExecutionPlanNodeType): string {
  const labels: Record<ExecutionPlanNodeType, string> = {
    SeqScan: '顺序扫描',
    IndexScan: '索引扫描',
    IndexOnlyScan: '仅索引扫描',
    BitmapIndexScan: '位图索引扫描',
    BitmapHeapScan: '位图堆扫描',
    NestedLoop: '嵌套循环连接',
    HashJoin: '哈希连接',
    MergeJoin: '归并连接',
    Sort: '排序',
    Hash: '哈希',
    Materialize: '物化',
    Aggregate: '聚合',
    GroupAggregate: '分组聚合',
    HashAggregate: '哈希聚合',
    Limit: '限制',
    Offset: '偏移',
    Unique: '去重',
    Result: '结果',
    Append: '追加',
    Subquery: '子查询',
    CTE: '公共表表达式',
    WindowAgg: '窗口聚合',
    SetOp: '集合操作',
    Unknown: '未知',
  };
  return labels[nodeType] || nodeType;
}

/**
 * 判断节点是否为性能瓶颈
 * @param node 执行计划节点
 * @param totalCost 执行计划总成本
 * @param threshold 瓶颈阈值（默认 30%）
 */
export function isBottleneckNode(
  node: ExecutionPlanNode,
  totalCost: number,
  threshold: number = 0.3
): boolean {
  if (totalCost <= 0) return false;
  const costPercentage = node.totalCost / totalCost;
  return costPercentage >= threshold;
}

/**
 * 判断节点是否存在行数估算偏差
 * @param node 执行计划节点
 * @param errorThreshold 误差阈值（默认 10 倍）
 */
export function hasRowEstimationError(
  node: ExecutionPlanNode,
  errorThreshold: number = 10
): boolean {
  if (node.actualRows === undefined || node.planRows <= 0) return false;
  const ratio = node.actualRows / node.planRows;
  return ratio > errorThreshold || ratio < 1 / errorThreshold;
}

// ============ 数据库 Schema 元数据 ============

/**
 * 列元数据
 * 用于 SQL 编辑器的 Schema 浏览和自动补全
 */
export interface ColumnMetadata {
  name: string;
  dataType: string;
  nullable: boolean;
  isPrimaryKey: boolean;
  isForeignKey: boolean;
  defaultValue?: string;
  comment?: string;
}

/**
 * 表元数据
 * 用于 SQL 编辑器的 Schema 浏览
 */
export interface TableMetadata {
  name: string;
  schema?: string;
  type: 'table' | 'view' | 'materialized_view';
  columns: ColumnMetadata[];
  rowCount?: number;
  sizeBytes?: number;
  comment?: string;
}

/**
 * Schema 元数据
 * 用于 SQL 编辑器的 Schema 浏览
 */
export interface SchemaMetadata {
  name: string;
  tables: TableMetadata[];
  owner?: string;
}

/**
 * 查询解释结果
 * 用于 EXPLAIN 查询响应
 */
export interface QueryExplainResult {
  sql: string;
  plan: ExecutionPlan;
  analysis?: ExecutionPlanAnalysis;
  formattedPlan?: string;
  rawOutput?: string;
}
