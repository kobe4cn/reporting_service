/**
 * 数据集相关类型定义
 * 对应后端: backend/shared/domain/src/entities/dataset.rs
 */

import type { BaseEntity, DatasetBuildStatus } from './common';
import type { AggregationType } from './chart';

// 数据类型
export type DataType =
  | 'string'
  | 'integer'
  | 'float'
  | 'decimal'
  | 'boolean'
  | 'date'
  | 'datetime'
  | 'time'
  | 'json'
  | 'array';

// 字段类型
export type FieldType = 'dimension' | 'measure' | 'attribute';

// 格式化类型
export type FormatType =
  | 'number'
  | 'currency'
  | 'percentage'
  | 'date'
  | 'datetime'
  | 'duration'
  | 'custom';

// 关系类型
export type RelationshipType =
  | 'one_to_one'
  | 'one_to_many'
  | 'many_to_one'
  | 'many_to_many';

// 数据集状态（包含构建状态）
export type DatasetStatus = DatasetBuildStatus;

// 数据集实体
export interface Dataset extends BaseEntity {
  name: string;
  description?: string;
  datasourceId: string;
  schemaConfig: DatasetSchemaConfig;
  status: DatasetStatus;
  lastRefreshAt?: string;
  refreshSchedule?: RefreshSchedule;
  tags?: string[];
  // 发布相关字段
  isPublished: boolean;
  publishedAt?: string;
  publishedBy?: string;
  currentVersion: number;
}

// 数据集 Schema 配置
export interface DatasetSchemaConfig {
  tables: TableConfig[];
  relationships: RelationshipConfig[];
  calculatedFields: CalculatedField[];
  hierarchies?: Hierarchy[];
}

// 表配置
export interface TableConfig {
  id: string;
  name: string;
  sourceTable: string;
  alias?: string;
  description?: string;
  fields: FieldConfig[];
}

// 字段配置
export interface FieldConfig {
  id: string;
  name: string;
  sourceColumn: string;
  displayName: string;
  description?: string;
  dataType: DataType;
  fieldType: FieldType;
  aggregation?: AggregationType;
  format?: FieldFormat;
  hidden: boolean;
  sortOrder?: number;
  semanticType?: SemanticType;
}

// 语义类型
export type SemanticType =
  | 'city'
  | 'country'
  | 'region'
  | 'postal_code'
  | 'latitude'
  | 'longitude'
  | 'currency'
  | 'email'
  | 'url'
  | 'phone'
  | 'name'
  | 'address'
  | 'image_url'
  | 'custom';

// 字段格式
export interface FieldFormat {
  formatType: FormatType;
  pattern?: string;
  decimalPlaces?: number;
  useGrouping?: boolean;
  prefix?: string;
  suffix?: string;
  currencyCode?: string;
  dateFormat?: string;
  nullDisplay?: string;
}

// 关系配置
export interface RelationshipConfig {
  id: string;
  name: string;
  fromTable: string;
  fromField: string;
  toTable: string;
  toField: string;
  relationshipType: RelationshipType;
  active: boolean;
}

// 计算字段
export interface CalculatedField {
  id: string;
  name: string;
  displayName: string;
  expression: string;
  fieldType: FieldType;
  dataType: DataType;
  format?: FieldFormat;
  description?: string;
  dependencies?: string[];
}

// 层次结构
export interface Hierarchy {
  id: string;
  name: string;
  displayName: string;
  levels: HierarchyLevel[];
}

// 层次级别
export interface HierarchyLevel {
  id: string;
  name: string;
  fieldId: string;
  displayName: string;
  order: number;
}

// 刷新调度
export interface RefreshSchedule {
  enabled: boolean;
  cronExpression: string;
  timezone: string;
  lastRunAt?: string;
  nextRunAt?: string;
}

// 创建数据集请求
export interface CreateDatasetRequest {
  name: string;
  description?: string;
  datasourceId: string;
  tables: CreateTableConfig[];
}

// 创建表配置
export interface CreateTableConfig {
  sourceTable: string;
  alias?: string;
  fields?: CreateFieldConfig[];
}

// 创建字段配置
export interface CreateFieldConfig {
  sourceColumn: string;
  displayName?: string;
  fieldType?: FieldType;
  hidden?: boolean;
}

// 更新数据集请求
export interface UpdateDatasetRequest {
  name?: string;
  description?: string;
  tags?: string[];
  // Schema 配置更新
  schemaConfig?: Partial<DatasetSchemaConfig>;
  // 刷新调度
  refreshSchedule?: RefreshSchedule;
}

// 添加字段请求
export interface AddFieldRequest {
  tableId: string;
  sourceColumn: string;
  displayName: string;
  fieldType: FieldType;
  dataType: DataType;
  format?: FieldFormat;
}

// 更新字段请求
export interface UpdateFieldRequest {
  displayName?: string;
  description?: string;
  fieldType?: FieldType;
  aggregation?: AggregationType;
  format?: FieldFormat;
  hidden?: boolean;
  sortOrder?: number;
  semanticType?: SemanticType;
}

// 添加关系请求
export interface AddRelationshipRequest {
  name: string;
  fromTable: string;
  fromField: string;
  toTable: string;
  toField: string;
  relationshipType: RelationshipType;
}

// 添加计算字段请求
export interface AddCalculatedFieldRequest {
  name: string;
  displayName: string;
  expression: string;
  fieldType: FieldType;
  dataType: DataType;
  format?: FieldFormat;
  description?: string;
}

// 验证表达式请求
export interface ValidateExpressionRequest {
  expression: string;
  datasetId: string;
}

// 验证表达式结果
export interface ValidateExpressionResult {
  valid: boolean;
  errors?: string[];
  inferredType?: DataType;
  referencedFields?: string[];
}

// 数据预览请求
export interface DataPreviewRequest {
  datasetId: string;
  fields?: string[];
  limit?: number;
  filters?: PreviewFilter[];
}

// 预览过滤器
export interface PreviewFilter {
  fieldId: string;
  operator: string;
  value: unknown;
}

// 数据预览结果
export interface DataPreviewResult {
  columns: PreviewColumn[];
  rows: unknown[][];
  rowCount: number;
  truncated: boolean;
}

// 预览列
export interface PreviewColumn {
  id: string;
  name: string;
  dataType: DataType;
}

// 字段统计
export interface FieldStatistics {
  fieldId: string;
  dataType: DataType;
  count: number;
  nullCount: number;
  distinctCount: number;
  // 数值字段统计
  min?: number;
  max?: number;
  avg?: number;
  sum?: number;
  stddev?: number;
  // 字符串字段统计
  minLength?: number;
  maxLength?: number;
  avgLength?: number;
  // 日期字段统计
  minDate?: string;
  maxDate?: string;
  // 常见值
  topValues?: Array<{
    value: unknown;
    count: number;
    percentage: number;
  }>;
}

// 数据集分析结果
export interface DatasetAnalysis {
  datasetId: string;
  rowCount: number;
  columnCount: number;
  sizeBytes: number;
  fields: FieldStatistics[];
  relationships: RelationshipAnalysis[];
  suggestions: AnalysisSuggestion[];
}

// 关系分析
export interface RelationshipAnalysis {
  relationshipId: string;
  matchRate: number;
  orphanCount: number;
  duplicateCount: number;
}

// 分析建议
export interface AnalysisSuggestion {
  type: 'field_type' | 'relationship' | 'calculated_field' | 'hierarchy';
  priority: 'high' | 'medium' | 'low';
  message: string;
  action?: {
    type: string;
    params: Record<string, unknown>;
  };
}

// 表达式函数
export interface ExpressionFunction {
  name: string;
  category: 'aggregate' | 'scalar' | 'date' | 'string' | 'logical' | 'math';
  description: string;
  syntax: string;
  examples: string[];
  returnType: DataType;
  parameters: ExpressionParameter[];
}

// 表达式参数
export interface ExpressionParameter {
  name: string;
  type: DataType | DataType[];
  required: boolean;
  description: string;
}

// 可用表达式函数
export const EXPRESSION_FUNCTIONS: ExpressionFunction[] = [
  // 聚合函数
  {
    name: 'SUM',
    category: 'aggregate',
    description: '求和',
    syntax: 'SUM(field)',
    examples: ['SUM([Sales])'],
    returnType: 'decimal',
    parameters: [{ name: 'field', type: ['integer', 'float', 'decimal'], required: true, description: '数值字段' }],
  },
  {
    name: 'AVG',
    category: 'aggregate',
    description: '平均值',
    syntax: 'AVG(field)',
    examples: ['AVG([Price])'],
    returnType: 'decimal',
    parameters: [{ name: 'field', type: ['integer', 'float', 'decimal'], required: true, description: '数值字段' }],
  },
  {
    name: 'COUNT',
    category: 'aggregate',
    description: '计数',
    syntax: 'COUNT(field)',
    examples: ['COUNT([OrderID])'],
    returnType: 'integer',
    parameters: [{ name: 'field', type: 'string', required: true, description: '任意字段' }],
  },
  {
    name: 'COUNTD',
    category: 'aggregate',
    description: '去重计数',
    syntax: 'COUNTD(field)',
    examples: ['COUNTD([CustomerID])'],
    returnType: 'integer',
    parameters: [{ name: 'field', type: 'string', required: true, description: '任意字段' }],
  },
  {
    name: 'MIN',
    category: 'aggregate',
    description: '最小值',
    syntax: 'MIN(field)',
    examples: ['MIN([Date])', 'MIN([Price])'],
    returnType: 'decimal',
    parameters: [{ name: 'field', type: ['integer', 'float', 'decimal', 'date', 'datetime'], required: true, description: '数值或日期字段' }],
  },
  {
    name: 'MAX',
    category: 'aggregate',
    description: '最大值',
    syntax: 'MAX(field)',
    examples: ['MAX([Date])', 'MAX([Price])'],
    returnType: 'decimal',
    parameters: [{ name: 'field', type: ['integer', 'float', 'decimal', 'date', 'datetime'], required: true, description: '数值或日期字段' }],
  },
  // 日期函数
  {
    name: 'YEAR',
    category: 'date',
    description: '提取年份',
    syntax: 'YEAR(date)',
    examples: ['YEAR([OrderDate])'],
    returnType: 'integer',
    parameters: [{ name: 'date', type: ['date', 'datetime'], required: true, description: '日期字段' }],
  },
  {
    name: 'MONTH',
    category: 'date',
    description: '提取月份',
    syntax: 'MONTH(date)',
    examples: ['MONTH([OrderDate])'],
    returnType: 'integer',
    parameters: [{ name: 'date', type: ['date', 'datetime'], required: true, description: '日期字段' }],
  },
  {
    name: 'DATEDIFF',
    category: 'date',
    description: '日期差',
    syntax: 'DATEDIFF(unit, start, end)',
    examples: ['DATEDIFF("day", [StartDate], [EndDate])'],
    returnType: 'integer',
    parameters: [
      { name: 'unit', type: 'string', required: true, description: '单位: year, month, day, hour, minute, second' },
      { name: 'start', type: ['date', 'datetime'], required: true, description: '开始日期' },
      { name: 'end', type: ['date', 'datetime'], required: true, description: '结束日期' },
    ],
  },
  // 字符串函数
  {
    name: 'CONCAT',
    category: 'string',
    description: '字符串连接',
    syntax: 'CONCAT(str1, str2, ...)',
    examples: ['CONCAT([FirstName], " ", [LastName])'],
    returnType: 'string',
    parameters: [{ name: 'strings', type: 'string', required: true, description: '要连接的字符串' }],
  },
  {
    name: 'UPPER',
    category: 'string',
    description: '转大写',
    syntax: 'UPPER(str)',
    examples: ['UPPER([Name])'],
    returnType: 'string',
    parameters: [{ name: 'str', type: 'string', required: true, description: '字符串' }],
  },
  {
    name: 'LOWER',
    category: 'string',
    description: '转小写',
    syntax: 'LOWER(str)',
    examples: ['LOWER([Email])'],
    returnType: 'string',
    parameters: [{ name: 'str', type: 'string', required: true, description: '字符串' }],
  },
  // 逻辑函数
  {
    name: 'IF',
    category: 'logical',
    description: '条件判断',
    syntax: 'IF(condition, then_value, else_value)',
    examples: ['IF([Sales] > 1000, "High", "Low")'],
    returnType: 'string',
    parameters: [
      { name: 'condition', type: 'boolean', required: true, description: '条件表达式' },
      { name: 'then_value', type: 'string', required: true, description: '条件为真时的值' },
      { name: 'else_value', type: 'string', required: true, description: '条件为假时的值' },
    ],
  },
  {
    name: 'CASE',
    category: 'logical',
    description: '多条件判断',
    syntax: 'CASE field WHEN value1 THEN result1 ... ELSE default END',
    examples: ['CASE [Region] WHEN "East" THEN "Eastern" WHEN "West" THEN "Western" ELSE "Other" END'],
    returnType: 'string',
    parameters: [],
  },
  // 数学函数
  {
    name: 'ROUND',
    category: 'math',
    description: '四舍五入',
    syntax: 'ROUND(number, decimals)',
    examples: ['ROUND([Price], 2)'],
    returnType: 'decimal',
    parameters: [
      { name: 'number', type: ['integer', 'float', 'decimal'], required: true, description: '数值' },
      { name: 'decimals', type: 'integer', required: false, description: '小数位数' },
    ],
  },
  {
    name: 'ABS',
    category: 'math',
    description: '绝对值',
    syntax: 'ABS(number)',
    examples: ['ABS([Profit])'],
    returnType: 'decimal',
    parameters: [{ name: 'number', type: ['integer', 'float', 'decimal'], required: true, description: '数值' }],
  },
];
