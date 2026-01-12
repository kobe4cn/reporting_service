/**
 * 自然语言查询服务 API
 * 对接后端: /api/v1/nlq/*
 */

import { apiClient } from './api';
import type {
  NLQSession,
  NLQRequest,
  NLQResponse,
  NLQMessage,
  NLQSuggestion,
  QueryRequest,
  InsightRequest,
  InsightResponse,
  SmartInsight,
  ForecastRequest,
  ForecastResponse,
  CopilotSession,
  CopilotRequest,
  CopilotResponse,
  CopilotMessage,
} from '@/types';

const BASE_PATH = '/nlq';

// NLQ 配置
export interface NLQConfig {
  modelId?: string;
  temperature?: number;
  maxTokens?: number;
  enableAutoVisualization?: boolean;
  defaultDatasetId?: string;
}

// 会话历史查询参数
export interface NLQSessionListParams {
  page?: number;
  pageSize?: number;
  search?: string;
  startDate?: string;
  endDate?: string;
}

export const nlqService = {
  // ============ 会话管理 ============

  /**
   * 创建新会话
   * POST /api/v1/nlq/sessions
   */
  createSession: (datasetId?: string): Promise<NLQSession> =>
    apiClient.post<NLQSession>(`${BASE_PATH}/sessions`, { datasetId }),

  /**
   * 获取会话列表
   * GET /api/v1/nlq/sessions
   */
  getSessions: (params?: NLQSessionListParams): Promise<{
    items: NLQSession[];
    total: number;
    page: number;
    pageSize: number;
  }> =>
    apiClient.get(`${BASE_PATH}/sessions`, { params }),

  /**
   * 获取会话详情
   * GET /api/v1/nlq/sessions/:id
   */
  getSession: (id: string): Promise<NLQSession> =>
    apiClient.get<NLQSession>(`${BASE_PATH}/sessions/${id}`),

  /**
   * 删除会话
   * DELETE /api/v1/nlq/sessions/:id
   */
  deleteSession: (id: string): Promise<void> =>
    apiClient.delete(`${BASE_PATH}/sessions/${id}`),

  /**
   * 清除会话历史
   * DELETE /api/v1/nlq/sessions
   */
  clearSessions: (beforeDate?: string): Promise<{ deletedCount: number }> =>
    apiClient.delete(`${BASE_PATH}/sessions`, {
      params: { beforeDate },
    }),

  // ============ 消息交互 ============

  /**
   * 发送消息
   * POST /api/v1/nlq/sessions/:id/messages
   */
  sendMessage: (sessionId: string, request: NLQRequest): Promise<NLQResponse> =>
    apiClient.post<NLQResponse>(`${BASE_PATH}/sessions/${sessionId}/messages`, request),

  /**
   * 获取消息历史
   * GET /api/v1/nlq/sessions/:id/messages
   */
  getMessages: (sessionId: string): Promise<NLQMessage[]> =>
    apiClient.get<NLQMessage[]>(`${BASE_PATH}/sessions/${sessionId}/messages`),

  /**
   * 重新生成响应
   * POST /api/v1/nlq/sessions/:id/messages/:messageId/regenerate
   */
  regenerateResponse: (sessionId: string, messageId: string): Promise<NLQResponse> =>
    apiClient.post<NLQResponse>(
      `${BASE_PATH}/sessions/${sessionId}/messages/${messageId}/regenerate`
    ),

  /**
   * 提供反馈
   * POST /api/v1/nlq/sessions/:id/messages/:messageId/feedback
   */
  provideFeedback: (
    sessionId: string,
    messageId: string,
    feedback: {
      rating: 'positive' | 'negative';
      comment?: string;
      expectedResult?: string;
    }
  ): Promise<void> =>
    apiClient.post(
      `${BASE_PATH}/sessions/${sessionId}/messages/${messageId}/feedback`,
      feedback
    ),

  // ============ 快速查询 ============

  /**
   * 快速查询（无需会话）
   * POST /api/v1/nlq/query
   */
  quickQuery: (request: NLQRequest): Promise<NLQResponse> =>
    apiClient.post<NLQResponse>(`${BASE_PATH}/query`, request),

  /**
   * 将自然语言转换为查询
   * POST /api/v1/nlq/translate
   */
  translateToQuery: (
    question: string,
    datasetId: string
  ): Promise<{
    query: QueryRequest;
    explanation: string;
    confidence: number;
    alternativeQueries?: QueryRequest[];
  }> =>
    apiClient.post(`${BASE_PATH}/translate`, {
      question,
      datasetId,
    }),

  /**
   * 解释查询
   * POST /api/v1/nlq/explain
   */
  explainQuery: (query: QueryRequest): Promise<{
    naturalLanguage: string;
    steps: Array<{
      step: number;
      description: string;
      sql?: string;
    }>;
  }> =>
    apiClient.post(`${BASE_PATH}/explain`, { query }),

  // ============ 建议与辅助 ============

  /**
   * 获取问题建议
   * POST /api/v1/nlq/suggestions
   */
  getSuggestions: (datasetId: string, context?: string): Promise<NLQSuggestion[]> =>
    apiClient.post<NLQSuggestion[]>(`${BASE_PATH}/suggestions`, {
      datasetId,
      context,
    }),

  /**
   * 获取自动补全
   * POST /api/v1/nlq/autocomplete
   */
  getAutocomplete: (
    partial: string,
    datasetId: string
  ): Promise<Array<{
    text: string;
    type: 'field' | 'value' | 'operation' | 'suggestion';
    confidence: number;
  }>> =>
    apiClient.post(`${BASE_PATH}/autocomplete`, {
      partial,
      datasetId,
    }),

  /**
   * 获取相关问题
   * POST /api/v1/nlq/related
   */
  getRelatedQuestions: (
    question: string,
    datasetId: string,
    limit?: number
  ): Promise<string[]> =>
    apiClient.post(`${BASE_PATH}/related`, {
      question,
      datasetId,
      limit: limit ?? 5,
    }),

  // ============ 可视化建议 ============

  /**
   * 获取可视化建议
   * POST /api/v1/nlq/visualizations
   */
  getVisualizationSuggestions: (
    query: QueryRequest,
    resultSample?: unknown[]
  ): Promise<Array<{
    chartType: string;
    title: string;
    description: string;
    config: Record<string, unknown>;
    score: number;
  }>> =>
    apiClient.post(`${BASE_PATH}/visualizations`, {
      query,
      resultSample,
    }),

  /**
   * 自动生成图表配置
   * POST /api/v1/nlq/auto-chart
   */
  autoGenerateChart: (
    datasetId: string,
    question: string
  ): Promise<{
    query: QueryRequest;
    chartConfig: Record<string, unknown>;
    title: string;
    insights: string[];
  }> =>
    apiClient.post(`${BASE_PATH}/auto-chart`, {
      datasetId,
      question,
    }),

  // ============ 配置管理 ============

  /**
   * 获取 NLQ 配置
   * GET /api/v1/nlq/config
   */
  getConfig: (): Promise<NLQConfig> =>
    apiClient.get<NLQConfig>(`${BASE_PATH}/config`),

  /**
   * 更新 NLQ 配置
   * PUT /api/v1/nlq/config
   */
  updateConfig: (config: Partial<NLQConfig>): Promise<NLQConfig> =>
    apiClient.put<NLQConfig>(`${BASE_PATH}/config`, config),

  /**
   * 获取可用模型列表
   * GET /api/v1/nlq/models
   */
  getAvailableModels: (): Promise<Array<{
    id: string;
    name: string;
    description: string;
    capabilities: string[];
  }>> =>
    apiClient.get(`${BASE_PATH}/models`),

  // ============ 流式响应 ============

  /**
   * 获取流式响应 URL
   * 用于 EventSource 连接
   */
  getStreamUrl: (sessionId: string): string =>
    `${apiClient.defaults.baseURL}${BASE_PATH}/sessions/${sessionId}/stream`,

  /**
   * 创建流式查询会话
   * POST /api/v1/nlq/stream
   */
  createStreamSession: (request: NLQRequest): Promise<{
    streamId: string;
    streamUrl: string;
  }> =>
    apiClient.post(`${BASE_PATH}/stream`, request),

  // ============ 智能洞察 (Smart Insights) ============

  /**
   * 生成智能洞察
   * POST /api/v1/nlq/insights
   */
  generateInsights: (request: InsightRequest): Promise<InsightResponse> =>
    apiClient.post<InsightResponse>(`${BASE_PATH}/insights`, request),

  /**
   * 获取特定类型的洞察
   * POST /api/v1/nlq/insights/:type
   */
  getInsightByType: (
    type: string,
    datasetId: string,
    fields?: string[]
  ): Promise<SmartInsight[]> =>
    apiClient.post<SmartInsight[]>(`${BASE_PATH}/insights/${type}`, {
      datasetId,
      fields,
    }),

  /**
   * 获取异常检测结果
   * POST /api/v1/nlq/insights/anomalies
   */
  detectAnomalies: (
    datasetId: string,
    measureField: string,
    timeField?: string,
    sensitivity?: number
  ): Promise<SmartInsight[]> =>
    apiClient.post<SmartInsight[]>(`${BASE_PATH}/insights/anomalies`, {
      datasetId,
      measureField,
      timeField,
      sensitivity: sensitivity ?? 0.05,
    }),

  /**
   * 获取趋势分析
   * POST /api/v1/nlq/insights/trends
   */
  analyzeTrends: (
    datasetId: string,
    measureField: string,
    timeField: string,
    granularity?: 'day' | 'week' | 'month' | 'quarter' | 'year'
  ): Promise<SmartInsight[]> =>
    apiClient.post<SmartInsight[]>(`${BASE_PATH}/insights/trends`, {
      datasetId,
      measureField,
      timeField,
      granularity: granularity ?? 'month',
    }),

  /**
   * 获取相关性分析
   * POST /api/v1/nlq/insights/correlations
   */
  analyzeCorrelations: (
    datasetId: string,
    fields: string[]
  ): Promise<SmartInsight[]> =>
    apiClient.post<SmartInsight[]>(`${BASE_PATH}/insights/correlations`, {
      datasetId,
      fields,
    }),

  // ============ 预测分析 (Forecasting) ============

  /**
   * 生成预测
   * POST /api/v1/nlq/forecast
   */
  generateForecast: (request: ForecastRequest): Promise<ForecastResponse> =>
    apiClient.post<ForecastResponse>(`${BASE_PATH}/forecast`, request),

  /**
   * 获取可用的预测方法
   * GET /api/v1/nlq/forecast/methods
   */
  getForecastMethods: (): Promise<Array<{
    id: string;
    name: string;
    description: string;
    requiredDataPoints: number;
    supportsSeasonality: boolean;
  }>> =>
    apiClient.get(`${BASE_PATH}/forecast/methods`),

  /**
   * 验证预测模型
   * POST /api/v1/nlq/forecast/validate
   */
  validateForecastModel: (
    datasetId: string,
    measureField: string,
    timeField: string,
    method?: string
  ): Promise<{
    isValid: boolean;
    dataPoints: number;
    missingData: number;
    recommendedMethod: string;
    warnings: string[];
  }> =>
    apiClient.post(`${BASE_PATH}/forecast/validate`, {
      datasetId,
      measureField,
      timeField,
      method,
    }),

  // ============ AI Copilot ============

  /**
   * 创建 Copilot 会话
   * POST /api/v1/nlq/copilot/sessions
   */
  createCopilotSession: (datasetId?: string): Promise<CopilotSession> =>
    apiClient.post<CopilotSession>(`${BASE_PATH}/copilot/sessions`, { datasetId }),

  /**
   * 获取 Copilot 会话列表
   * GET /api/v1/nlq/copilot/sessions
   */
  getCopilotSessions: (params?: {
    page?: number;
    pageSize?: number;
  }): Promise<{
    items: CopilotSession[];
    total: number;
  }> =>
    apiClient.get(`${BASE_PATH}/copilot/sessions`, { params }),

  /**
   * 获取 Copilot 会话详情
   * GET /api/v1/nlq/copilot/sessions/:id
   */
  getCopilotSession: (id: string): Promise<CopilotSession> =>
    apiClient.get<CopilotSession>(`${BASE_PATH}/copilot/sessions/${id}`),

  /**
   * 删除 Copilot 会话
   * DELETE /api/v1/nlq/copilot/sessions/:id
   */
  deleteCopilotSession: (id: string): Promise<void> =>
    apiClient.delete(`${BASE_PATH}/copilot/sessions/${id}`),

  /**
   * 发送 Copilot 消息
   * POST /api/v1/nlq/copilot/chat
   */
  sendCopilotMessage: (request: CopilotRequest): Promise<CopilotResponse> =>
    apiClient.post<CopilotResponse>(`${BASE_PATH}/copilot/chat`, request),

  /**
   * 获取 Copilot 流式响应 URL
   */
  getCopilotStreamUrl: (sessionId: string): string =>
    `${apiClient.defaults.baseURL}${BASE_PATH}/copilot/sessions/${sessionId}/stream`,

  /**
   * 执行 Copilot 建议的操作
   * POST /api/v1/nlq/copilot/actions/:actionId
   */
  executeCopilotAction: (
    sessionId: string,
    actionId: string,
    payload?: any
  ): Promise<{
    success: boolean;
    result?: any;
    message?: CopilotMessage;
  }> =>
    apiClient.post(`${BASE_PATH}/copilot/sessions/${sessionId}/actions/${actionId}`, {
      payload,
    }),

  /**
   * 获取 Copilot 能力
   * GET /api/v1/nlq/copilot/capabilities
   */
  getCopilotCapabilities: (): Promise<Array<{
    id: string;
    name: string;
    description: string;
    enabled: boolean;
    examples: string[];
  }>> =>
    apiClient.get(`${BASE_PATH}/copilot/capabilities`),
};
