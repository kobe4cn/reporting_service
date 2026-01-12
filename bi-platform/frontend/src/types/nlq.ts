/**
 * 自然语言查询 (NLQ) 相关类型定义
 * 对应后端: backend/nlq-service
 */

import type { QueryResult } from './query';
import type { ChartType, ChartConfig } from './chart';

// NLQ 会话
export interface NLQSession {
  id: string;
  tenantId: string;
  userId: string;
  datasetId?: string;
  exchanges: NLQExchange[];
  context?: NLQContext;
  createdAt: string;
  updatedAt: string;
}

// NLQ 对话交换
export interface NLQExchange {
  id: string;
  question: string;
  response: NLQResponse;
  feedback?: NLQFeedback;
  timestamp: string;
}

// NLQ 请求
export interface NLQRequest {
  question: string;
  datasetId?: string;
  sessionId?: string;
  context?: NLQContext;
  options?: NLQOptions;
}

// NLQ 上下文
export interface NLQContext {
  previousQuestions?: string[];
  selectedFields?: string[];
  activeFilters?: Record<string, unknown>;
  preferredChartType?: ChartType;
}

// NLQ 选项
export interface NLQOptions {
  maxResults?: number;
  includeAlternatives?: boolean;
  autoExecute?: boolean;
  language?: string;
}

// NLQ 响应
export interface NLQResponse {
  sql: string;
  explanation: string;
  confidence: number;
  alternatives?: NLQAlternative[];
  suggestedChart?: SuggestedChart;
  result?: QueryResult;
  executionTimeMs?: number;
  warnings?: string[];
}

// NLQ 替代方案
export interface NLQAlternative {
  sql: string;
  explanation: string;
  confidence: number;
}

// 建议的图表
export interface SuggestedChart {
  chartType: ChartType;
  config: Partial<ChartConfig>;
  reason: string;
}

// NLQ 反馈
export interface NLQFeedback {
  rating: 'positive' | 'negative' | 'neutral';
  correctSql?: string;
  comment?: string;
  timestamp: string;
}

// 提交反馈请求
export interface SubmitFeedbackRequest {
  sessionId: string;
  exchangeIndex: number;
  rating: 'positive' | 'negative' | 'neutral';
  correctSql?: string;
  comment?: string;
}

// NLQ 建议
export interface NLQSuggestion {
  text: string;
  category: 'recent' | 'popular' | 'related' | 'example';
  confidence?: number;
}

// 获取建议请求
export interface GetSuggestionsRequest {
  datasetId: string;
  partialQuery?: string;
  limit?: number;
}

// 数据模型上下文
export interface DataModelContext {
  datasetId: string;
  schema: SchemaContext;
  semantics: SemanticContext;
}

// Schema 上下文
export interface SchemaContext {
  tables: TableContext[];
  relationships: RelationshipContext[];
}

// 表上下文
export interface TableContext {
  name: string;
  displayName: string;
  description?: string;
  fields: FieldContext[];
}

// 字段上下文
export interface FieldContext {
  name: string;
  displayName: string;
  description?: string;
  dataType: string;
  fieldType: 'dimension' | 'measure';
  synonyms?: string[];
  examples?: string[];
}

// 关系上下文
export interface RelationshipContext {
  fromTable: string;
  fromField: string;
  toTable: string;
  toField: string;
  type: string;
}

// 语义上下文
export interface SemanticContext {
  businessTerms: BusinessTerm[];
  commonQueries: CommonQuery[];
  calculatedMetrics: CalculatedMetric[];
}

// 业务术语
export interface BusinessTerm {
  term: string;
  definition: string;
  relatedFields: string[];
  synonyms?: string[];
}

// 常用查询
export interface CommonQuery {
  name: string;
  description: string;
  template: string;
  parameters?: string[];
}

// 计算指标
export interface CalculatedMetric {
  name: string;
  displayName: string;
  formula: string;
  description?: string;
}

// NLQ 使用统计
export interface NLQUsageStats {
  totalQueries: number;
  successfulQueries: number;
  averageConfidence: number;
  topQuestions: Array<{
    question: string;
    count: number;
  }>;
  feedbackSummary: {
    positive: number;
    negative: number;
    neutral: number;
  };
}

// 示例问题
export const EXAMPLE_QUESTIONS: NLQSuggestion[] = [
  {
    text: '上个月的总销售额是多少？',
    category: 'example',
  },
  {
    text: '按地区显示销售趋势',
    category: 'example',
  },
  {
    text: '销售额最高的前10个产品是什么？',
    category: 'example',
  },
  {
    text: '本季度与上季度的收入对比',
    category: 'example',
  },
  {
    text: '每月新增客户数量趋势',
    category: 'example',
  },
  {
    text: '各类别产品的销售占比',
    category: 'example',
  },
  {
    text: '退货率最高的产品有哪些？',
    category: 'example',
  },
  {
    text: '客户平均订单金额是多少？',
    category: 'example',
  },
];

// NLQ 错误类型
export type NLQErrorType =
  | 'ambiguous_query'
  | 'unknown_field'
  | 'invalid_aggregation'
  | 'unsupported_operation'
  | 'no_data'
  | 'timeout'
  | 'internal_error';

// NLQ 错误
export interface NLQError {
  type: NLQErrorType;
  message: string;
  suggestions?: string[];
  relatedFields?: string[];
}

// 判断是否为 NLQ 错误
export function isNLQError(response: NLQResponse | NLQError): response is NLQError {
  return 'type' in response && 'message' in response;
}

// ============ 智能洞察 (Smart Insights) ============

// 洞察类型
export type InsightType =
  | 'anomaly'           // 异常检测
  | 'trend'             // 趋势分析
  | 'correlation'       // 相关性分析
  | 'distribution'      // 分布分析
  | 'comparison'        // 对比分析
  | 'forecast'          // 预测
  | 'segment'           // 分群分析
  | 'top_performers'    // 排名分析
  | 'change_point'      // 变化点检测
  | 'seasonality';      // 季节性分析

// 智能洞察
export interface SmartInsight {
  id: string;
  type: InsightType;
  title: string;
  description: string;
  importance: 'high' | 'medium' | 'low';
  score: number;
  data?: any;
  visualization?: SuggestedChart;
  actionItems?: string[];
  relatedFields?: string[];
  createdAt: string;
}

// 智能洞察请求
export interface InsightRequest {
  datasetId: string;
  fields?: string[];
  insightTypes?: InsightType[];
  timeRange?: {
    start: string;
    end: string;
  };
  limit?: number;
}

// 智能洞察响应
export interface InsightResponse {
  insights: SmartInsight[];
  summary: string;
  processingTime: number;
}

// ============ 预测分析 (Forecasting) ============

// 预测请求
export interface ForecastRequest {
  datasetId: string;
  measureField: string;
  timeField: string;
  periods: number;
  confidenceLevel?: number;
  method?: 'auto' | 'arima' | 'prophet' | 'lstm' | 'exponential_smoothing';
  seasonality?: 'auto' | 'daily' | 'weekly' | 'monthly' | 'yearly' | 'none';
}

// 预测响应
export interface ForecastResponse {
  predictions: ForecastPoint[];
  confidence: {
    lower: number[];
    upper: number[];
  };
  accuracy: {
    mape: number;
    rmse: number;
    mae: number;
  };
  method: string;
  seasonality?: string;
  trend?: 'increasing' | 'decreasing' | 'stable';
}

// 预测数据点
export interface ForecastPoint {
  timestamp: string;
  value: number;
  isPrediction: boolean;
}

// ============ AI Copilot ============

// AI Copilot 消息
export interface CopilotMessage {
  id: string;
  role: 'user' | 'assistant' | 'system';
  content: string;
  timestamp: string;
  metadata?: {
    sql?: string;
    data?: any;
    visualization?: SuggestedChart;
    insights?: SmartInsight[];
    suggestions?: string[];
    processingTime?: number;
  };
}

// AI Copilot 会话
export interface CopilotSession {
  id: string;
  title: string;
  messages: CopilotMessage[];
  datasetId?: string;
  context: NLQContext;
  createdAt: string;
  updatedAt: string;
}

// AI Copilot 请求
export interface CopilotRequest {
  sessionId?: string;
  message: string;
  datasetId?: string;
  context?: NLQContext;
  capabilities?: CopilotCapability[];
}

// Copilot 能力
export type CopilotCapability =
  | 'query'           // 数据查询
  | 'insight'         // 智能洞察
  | 'forecast'        // 预测分析
  | 'visualization'   // 可视化建议
  | 'explanation'     // 解释说明
  | 'action';         // 操作执行

// AI Copilot 响应
export interface CopilotResponse {
  sessionId: string;
  message: CopilotMessage;
  suggestedActions?: CopilotAction[];
  followUpQuestions?: string[];
}

// Copilot 建议操作
export interface CopilotAction {
  id: string;
  type: CopilotActionType;
  label: string;
  description?: string;
  payload: any;
}

// Copilot 操作类型
export type CopilotActionType =
  | 'query'           // 执行查询
  | 'filter'          // 添加筛选
  | 'drill'           // 钻取分析
  | 'create_chart'    // 创建图表
  | 'create_dashboard' // 创建仪表板
  | 'export'          // 导出数据
  | 'share'           // 分享
  | 'schedule';       // 调度任务

// NLQ 消息（兼容旧 API）
export interface NLQMessage {
  id: string;
  role: 'user' | 'assistant' | 'system';
  content: string;
  timestamp: string;
  sql?: string;
  result?: QueryResult;
  visualization?: SuggestedChart;
  insights?: SmartInsight[];
  suggestions?: string[];
}
