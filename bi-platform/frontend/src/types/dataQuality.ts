/**
 * 数据质量类型定义
 * 定义数据质量监控所需的所有类型，包括规则、检查结果、评分和异常告警
 */

import type { BaseEntity, DateRange } from './common';

// ==================== 质量规则类型 ====================

/**
 * 质量规则类型枚举
 * 包含六种核心数据质量维度
 */
export type QualityRuleType =
  | 'completeness'  // 完整性 - 空值检查
  | 'uniqueness'    // 唯一性 - 重复检查
  | 'validity'      // 有效性 - 格式/范围检查
  | 'consistency'   // 一致性 - 跨表一致性
  | 'timeliness'    // 时效性 - 数据新鲜度
  | 'accuracy';     // 准确性 - 业务规则验证

/**
 * 规则类型元数据
 * 用于 UI 展示和国际化
 */
export interface QualityRuleTypeMeta {
  type: QualityRuleType;
  label: string;
  labelEn: string;
  description: string;
  icon: string;
  color: string;
}

/**
 * 质量规则严重级别
 */
export type RuleSeverity = 'critical' | 'high' | 'medium' | 'low';

/**
 * 规则状态
 */
export type RuleStatus = 'enabled' | 'disabled' | 'draft';

/**
 * 比较操作符
 */
export type ComparisonOperator =
  | 'eq'          // 等于
  | 'neq'         // 不等于
  | 'gt'          // 大于
  | 'gte'         // 大于等于
  | 'lt'          // 小于
  | 'lte'         // 小于等于
  | 'between'     // 区间
  | 'in'          // 在列表中
  | 'not_in'      // 不在列表中
  | 'regex'       // 正则匹配
  | 'contains'    // 包含
  | 'starts_with' // 以...开头
  | 'ends_with';  // 以...结尾

/**
 * 规则条件配置
 */
export interface RuleCondition {
  field: string;
  operator: ComparisonOperator;
  value: unknown;
  secondValue?: unknown; // 用于 between 操作
}

/**
 * 完整性规则配置
 */
export interface CompletenessRuleConfig {
  fields: string[];           // 需要检查的字段列表
  allowEmpty: boolean;        // 是否允许空字符串
  nullThreshold?: number;     // 允许的空值比例阈值(0-100)
}

/**
 * 唯一性规则配置
 */
export interface UniquenessRuleConfig {
  fields: string[];           // 唯一性检查的字段组合
  caseSensitive: boolean;     // 是否区分大小写
  duplicateThreshold?: number; // 允许的重复比例阈值(0-100)
}

/**
 * 有效性规则配置
 */
export interface ValidityRuleConfig {
  field: string;
  validationType: 'format' | 'range' | 'enum' | 'custom';
  // 格式验证
  formatPattern?: string;
  formatType?: 'email' | 'phone' | 'url' | 'date' | 'number' | 'custom';
  // 范围验证
  minValue?: number;
  maxValue?: number;
  // 枚举验证
  allowedValues?: string[];
  // 自定义表达式
  customExpression?: string;
}

/**
 * 一致性规则配置
 */
export interface ConsistencyRuleConfig {
  sourceTable: string;
  sourceField: string;
  targetTable: string;
  targetField: string;
  joinCondition?: string;
  consistencyType: 'referential' | 'cross_field' | 'aggregate';
}

/**
 * 时效性规则配置
 */
export interface TimelinessRuleConfig {
  timestampField: string;
  maxAge: number;              // 最大数据年龄
  maxAgeUnit: 'minutes' | 'hours' | 'days' | 'weeks';
  expectedUpdateFrequency?: string;
}

/**
 * 准确性规则配置
 */
export interface AccuracyRuleConfig {
  field: string;
  validationExpression: string;
  referenceLookup?: {
    table: string;
    field: string;
    joinKey: string;
  };
  businessRuleDescription?: string;
}

/**
 * 规则配置联合类型
 */
export type QualityRuleConfig =
  | CompletenessRuleConfig
  | UniquenessRuleConfig
  | ValidityRuleConfig
  | ConsistencyRuleConfig
  | TimelinessRuleConfig
  | AccuracyRuleConfig;

/**
 * 调度配置
 */
export interface ScheduleConfig {
  enabled: boolean;
  cronExpression: string;
  timezone: string;
}

/**
 * 质量规则实体
 */
export interface QualityRule extends BaseEntity {
  name: string;
  description?: string;
  type: QualityRuleType;
  severity: RuleSeverity;
  status: RuleStatus;
  datasetId: string;
  datasetName?: string;
  tableName?: string;
  config: QualityRuleConfig;
  schedule?: ScheduleConfig;
  threshold: number;           // 通过阈值(0-100)
  tags?: string[];
  lastCheckAt?: string;
  lastCheckResult?: QualityCheckResult;
}

/**
 * 创建/更新规则请求
 */
export interface QualityRuleInput {
  name: string;
  description?: string;
  type: QualityRuleType;
  severity: RuleSeverity;
  status?: RuleStatus;
  datasetId: string;
  tableName?: string;
  config: QualityRuleConfig;
  schedule?: ScheduleConfig;
  threshold: number;
  tags?: string[];
}

// ==================== 检查结果类型 ====================

/**
 * 检查结果状态
 */
export type CheckStatus = 'passed' | 'failed' | 'warning' | 'error' | 'skipped';

/**
 * 检查结果详情
 */
export interface CheckResultDetail {
  field?: string;
  expectedValue?: unknown;
  actualValue?: unknown;
  errorMessage?: string;
  sampleRecords?: Record<string, unknown>[];
  affectedCount: number;
}

/**
 * 质量检查结果
 */
export interface QualityCheckResult extends BaseEntity {
  ruleId: string;
  ruleName: string;
  ruleType: QualityRuleType;
  datasetId: string;
  datasetName: string;
  status: CheckStatus;
  score: number;                 // 0-100 的质量分数
  passedCount: number;           // 通过的记录数
  failedCount: number;           // 失败的记录数
  totalCount: number;            // 总记录数
  executionTimeMs: number;       // 执行耗时(毫秒)
  checkedAt: string;
  details?: CheckResultDetail[];
  errorMessage?: string;
}

/**
 * 检查执行请求
 */
export interface RunCheckRequest {
  ruleIds?: string[];            // 指定规则ID，空则执行所有
  datasetId?: string;            // 指定数据集
  async?: boolean;               // 是否异步执行
}

// ==================== 质量评分类型 ====================

/**
 * 质量维度评分
 */
export interface DimensionScore {
  dimension: QualityRuleType;
  score: number;
  ruleCount: number;
  passedCount: number;
  failedCount: number;
  trend: 'up' | 'down' | 'stable';
  changePercent: number;
}

/**
 * 质量评分概览
 */
export interface QualityScoreOverview {
  overallScore: number;
  trend: 'up' | 'down' | 'stable';
  changePercent: number;
  dimensionScores: DimensionScore[];
  lastUpdatedAt: string;
  totalRules: number;
  activeRules: number;
  passedRules: number;
  failedRules: number;
  warningRules: number;
}

/**
 * 质量趋势数据点
 */
export interface QualityTrendPoint {
  timestamp: string;
  overallScore: number;
  dimensionScores: Record<QualityRuleType, number>;
}

/**
 * 质量趋势查询参数
 */
export interface QualityTrendQuery {
  datasetId?: string;
  dateRange: DateRange;
  granularity: 'hour' | 'day' | 'week' | 'month';
}

// ==================== 异常告警类型 ====================

/**
 * 异常类型
 */
export type AnomalyType =
  | 'threshold_breach'    // 阈值突破
  | 'trend_deviation'     // 趋势偏离
  | 'sudden_change'       // 突变
  | 'missing_data'        // 数据缺失
  | 'schema_change'       // 结构变更
  | 'volume_anomaly';     // 数据量异常

/**
 * 告警状态
 */
export type AlertStatus = 'open' | 'acknowledged' | 'resolved' | 'ignored';

/**
 * 告警级别
 */
export type AlertLevel = 'critical' | 'warning' | 'info';

/**
 * 质量异常告警
 */
export interface QualityAnomaly extends BaseEntity {
  ruleId?: string;
  ruleName?: string;
  datasetId: string;
  datasetName: string;
  anomalyType: AnomalyType;
  alertLevel: AlertLevel;
  status: AlertStatus;
  title: string;
  description: string;
  detectedAt: string;
  resolvedAt?: string;
  resolvedBy?: string;
  resolution?: string;
  previousValue?: number;
  currentValue?: number;
  expectedRange?: {
    min: number;
    max: number;
  };
  affectedRecords?: number;
  assignee?: string;
}

/**
 * 告警统计
 */
export interface AnomalyStats {
  total: number;
  open: number;
  acknowledged: number;
  resolved: number;
  critical: number;
  warning: number;
  info: number;
}

/**
 * 更新告警状态请求
 */
export interface UpdateAnomalyRequest {
  status?: AlertStatus;
  assignee?: string;
  resolution?: string;
}

// ==================== 数据剖析类型 ====================

/**
 * 字段数据类型
 */
export type FieldDataType =
  | 'string'
  | 'number'
  | 'integer'
  | 'float'
  | 'boolean'
  | 'date'
  | 'datetime'
  | 'timestamp'
  | 'json'
  | 'array'
  | 'unknown';

/**
 * 字段剖析统计
 */
export interface FieldProfilingStats {
  fieldName: string;
  dataType: FieldDataType;
  totalCount: number;
  nullCount: number;
  nullPercent: number;
  distinctCount: number;
  distinctPercent: number;
  // 数值类型统计
  numericStats?: {
    min: number;
    max: number;
    mean: number;
    median: number;
    stdDev: number;
    sum: number;
    percentiles: {
      p25: number;
      p50: number;
      p75: number;
      p90: number;
      p95: number;
      p99: number;
    };
  };
  // 字符串类型统计
  stringStats?: {
    minLength: number;
    maxLength: number;
    avgLength: number;
    emptyCount: number;
    patternSamples: {
      pattern: string;
      count: number;
      percent: number;
    }[];
  };
  // 日期类型统计
  dateStats?: {
    minDate: string;
    maxDate: string;
    missingDates?: string[];
  };
  // 频率分布(Top N)
  topValues: {
    value: string | number;
    count: number;
    percent: number;
  }[];
  // 异常值
  outliers?: {
    value: unknown;
    count: number;
    reason: string;
  }[];
}

/**
 * 表剖析结果
 */
export interface TableProfilingResult extends BaseEntity {
  datasetId: string;
  datasetName: string;
  tableName: string;
  rowCount: number;
  columnCount: number;
  profiledAt: string;
  executionTimeMs: number;
  fields: FieldProfilingStats[];
  correlations?: {
    field1: string;
    field2: string;
    correlation: number;
  }[];
}

/**
 * 剖析请求
 */
export interface ProfilingRequest {
  datasetId: string;
  tableName?: string;
  sampleSize?: number;           // 采样大小
  fields?: string[];             // 指定字段，空则全部
}

// ==================== 常量定义 ====================

/**
 * 规则类型元数据映射
 */
export const QUALITY_RULE_TYPE_META: Record<QualityRuleType, QualityRuleTypeMeta> = {
  completeness: {
    type: 'completeness',
    label: '完整性',
    labelEn: 'Completeness',
    description: '检查数据是否存在空值或缺失',
    icon: 'check-circle',
    color: '#0073bb',
  },
  uniqueness: {
    type: 'uniqueness',
    label: '唯一性',
    labelEn: 'Uniqueness',
    description: '检查数据是否存在重复记录',
    icon: 'key',
    color: '#037f0c',
  },
  validity: {
    type: 'validity',
    label: '有效性',
    labelEn: 'Validity',
    description: '检查数据格式和取值范围是否有效',
    icon: 'shield',
    color: '#5f6b7a',
  },
  consistency: {
    type: 'consistency',
    label: '一致性',
    labelEn: 'Consistency',
    description: '检查数据在不同表或系统间是否一致',
    icon: 'link',
    color: '#8456ce',
  },
  timeliness: {
    type: 'timeliness',
    label: '时效性',
    labelEn: 'Timeliness',
    description: '检查数据是否在可接受的时间范围内',
    icon: 'clock',
    color: '#ec7211',
  },
  accuracy: {
    type: 'accuracy',
    label: '准确性',
    labelEn: 'Accuracy',
    description: '检查数据是否符合业务规则',
    icon: 'target',
    color: '#d13212',
  },
};

/**
 * 严重级别标签
 */
export const SEVERITY_LABELS: Record<RuleSeverity, string> = {
  critical: '严重',
  high: '高',
  medium: '中',
  low: '低',
};

/**
 * 检查状态标签
 */
export const CHECK_STATUS_LABELS: Record<CheckStatus, string> = {
  passed: '通过',
  failed: '失败',
  warning: '警告',
  error: '错误',
  skipped: '跳过',
};

/**
 * 告警状态标签
 */
export const ALERT_STATUS_LABELS: Record<AlertStatus, string> = {
  open: '待处理',
  acknowledged: '已确认',
  resolved: '已解决',
  ignored: '已忽略',
};

/**
 * 异常类型标签
 */
export const ANOMALY_TYPE_LABELS: Record<AnomalyType, string> = {
  threshold_breach: '阈值突破',
  trend_deviation: '趋势偏离',
  sudden_change: '数据突变',
  missing_data: '数据缺失',
  schema_change: '结构变更',
  volume_anomaly: '数据量异常',
};
