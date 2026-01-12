/**
 * 数据质量 API 服务
 * 提供数据质量规则管理、检查执行、评分统计、异常告警和数据剖析功能
 */

import { apiClient } from './api';
import type { PageRequest, PageResponse } from '@/types/common';
import type {
  QualityRule,
  QualityRuleInput,
  QualityRuleType,
  RuleStatus,
  RuleSeverity,
  QualityCheckResult,
  RunCheckRequest,
  QualityScoreOverview,
  QualityTrendPoint,
  QualityTrendQuery,
  QualityAnomaly,
  AnomalyStats,
  AlertStatus,
  UpdateAnomalyRequest,
  TableProfilingResult,
  ProfilingRequest,
} from '@/types/dataQuality';

const BASE_URL = '/data-quality';
const RULES_URL = `${BASE_URL}/rules`;
const CHECKS_URL = `${BASE_URL}/checks`;
const ANOMALIES_URL = `${BASE_URL}/anomalies`;
const PROFILING_URL = `${BASE_URL}/profiling`;

// ==================== 规则列表查询参数 ====================

export interface QualityRuleListParams extends PageRequest {
  datasetId?: string;
  type?: QualityRuleType;
  status?: RuleStatus;
  severity?: RuleSeverity;
  keyword?: string;
  tags?: string[];
}

// ==================== 检查结果查询参数 ====================

export interface CheckResultListParams extends PageRequest {
  ruleId?: string;
  datasetId?: string;
  status?: string;
  startDate?: string;
  endDate?: string;
}

// ==================== 异常告警查询参数 ====================

export interface AnomalyListParams extends PageRequest {
  datasetId?: string;
  status?: AlertStatus;
  alertLevel?: string;
  anomalyType?: string;
  startDate?: string;
  endDate?: string;
  assignee?: string;
}

/**
 * 数据质量服务
 */
export const dataQualityService = {
  // ==================== 质量规则管理 ====================

  /**
   * 获取规则列表
   */
  async listRules(params?: QualityRuleListParams): Promise<PageResponse<QualityRule>> {
    return apiClient.get<PageResponse<QualityRule>>(RULES_URL, { params });
  },

  /**
   * 获取单个规则详情
   */
  async getRule(ruleId: string): Promise<QualityRule> {
    return apiClient.get<QualityRule>(`${RULES_URL}/${ruleId}`);
  },

  /**
   * 创建规则
   */
  async createRule(data: QualityRuleInput): Promise<QualityRule> {
    return apiClient.post<QualityRule>(RULES_URL, data);
  },

  /**
   * 更新规则
   */
  async updateRule(ruleId: string, data: Partial<QualityRuleInput>): Promise<QualityRule> {
    return apiClient.put<QualityRule>(`${RULES_URL}/${ruleId}`, data);
  },

  /**
   * 删除规则
   */
  async deleteRule(ruleId: string): Promise<void> {
    return apiClient.delete<void>(`${RULES_URL}/${ruleId}`);
  },

  /**
   * 批量删除规则
   */
  async deleteRules(ruleIds: string[]): Promise<void> {
    return apiClient.post<void>(`${RULES_URL}/batch-delete`, { ruleIds });
  },

  /**
   * 启用/禁用规则
   */
  async toggleRuleStatus(ruleId: string, enabled: boolean): Promise<QualityRule> {
    return apiClient.patch<QualityRule>(`${RULES_URL}/${ruleId}/status`, {
      status: enabled ? 'enabled' : 'disabled',
    });
  },

  /**
   * 复制规则
   */
  async duplicateRule(ruleId: string, newName: string): Promise<QualityRule> {
    return apiClient.post<QualityRule>(`${RULES_URL}/${ruleId}/duplicate`, { name: newName });
  },

  /**
   * 获取规则建议（基于数据集自动推荐）
   */
  async suggestRules(datasetId: string): Promise<QualityRuleInput[]> {
    return apiClient.get<QualityRuleInput[]>(`${RULES_URL}/suggest`, {
      params: { datasetId },
    });
  },

  // ==================== 质量检查执行 ====================

  /**
   * 执行质量检查
   */
  async runChecks(request: RunCheckRequest): Promise<{ jobId: string; message: string }> {
    return apiClient.post<{ jobId: string; message: string }>(`${CHECKS_URL}/run`, request);
  },

  /**
   * 执行单个规则检查
   */
  async runRuleCheck(ruleId: string): Promise<QualityCheckResult> {
    return apiClient.post<QualityCheckResult>(`${CHECKS_URL}/run/${ruleId}`);
  },

  /**
   * 获取检查结果列表
   */
  async listCheckResults(params?: CheckResultListParams): Promise<PageResponse<QualityCheckResult>> {
    return apiClient.get<PageResponse<QualityCheckResult>>(CHECKS_URL, { params });
  },

  /**
   * 获取单个检查结果详情
   */
  async getCheckResult(resultId: string): Promise<QualityCheckResult> {
    return apiClient.get<QualityCheckResult>(`${CHECKS_URL}/${resultId}`);
  },

  /**
   * 获取规则的最近检查结果
   */
  async getLatestCheckResult(ruleId: string): Promise<QualityCheckResult | null> {
    return apiClient.get<QualityCheckResult | null>(`${CHECKS_URL}/latest/${ruleId}`);
  },

  /**
   * 获取检查任务状态
   */
  async getCheckJobStatus(jobId: string): Promise<{
    status: 'pending' | 'running' | 'completed' | 'failed';
    progress: number;
    completedRules: number;
    totalRules: number;
    results?: QualityCheckResult[];
    error?: string;
  }> {
    return apiClient.get(`${CHECKS_URL}/job/${jobId}`);
  },

  // ==================== 质量评分与趋势 ====================

  /**
   * 获取质量评分概览
   */
  async getScoreOverview(datasetId?: string): Promise<QualityScoreOverview> {
    return apiClient.get<QualityScoreOverview>(`${BASE_URL}/score/overview`, {
      params: datasetId ? { datasetId } : undefined,
    });
  },

  /**
   * 获取质量趋势数据
   */
  async getQualityTrend(query: QualityTrendQuery): Promise<QualityTrendPoint[]> {
    return apiClient.get<QualityTrendPoint[]>(`${BASE_URL}/score/trend`, {
      params: {
        datasetId: query.datasetId,
        startDate: query.dateRange.start,
        endDate: query.dateRange.end,
        granularity: query.granularity,
      },
    });
  },

  /**
   * 获取数据集质量排名
   */
  async getDatasetQualityRanking(): Promise<
    Array<{
      datasetId: string;
      datasetName: string;
      score: number;
      trend: 'up' | 'down' | 'stable';
      ruleCount: number;
    }>
  > {
    return apiClient.get(`${BASE_URL}/score/ranking`);
  },

  // ==================== 异常告警管理 ====================

  /**
   * 获取异常列表
   */
  async listAnomalies(params?: AnomalyListParams): Promise<PageResponse<QualityAnomaly>> {
    return apiClient.get<PageResponse<QualityAnomaly>>(ANOMALIES_URL, { params });
  },

  /**
   * 获取异常详情
   */
  async getAnomaly(anomalyId: string): Promise<QualityAnomaly> {
    return apiClient.get<QualityAnomaly>(`${ANOMALIES_URL}/${anomalyId}`);
  },

  /**
   * 更新异常状态
   */
  async updateAnomaly(anomalyId: string, data: UpdateAnomalyRequest): Promise<QualityAnomaly> {
    return apiClient.patch<QualityAnomaly>(`${ANOMALIES_URL}/${anomalyId}`, data);
  },

  /**
   * 批量更新异常状态
   */
  async batchUpdateAnomalies(
    anomalyIds: string[],
    data: UpdateAnomalyRequest
  ): Promise<QualityAnomaly[]> {
    return apiClient.post<QualityAnomaly[]>(`${ANOMALIES_URL}/batch-update`, {
      anomalyIds,
      ...data,
    });
  },

  /**
   * 获取异常统计
   */
  async getAnomalyStats(datasetId?: string): Promise<AnomalyStats> {
    return apiClient.get<AnomalyStats>(`${ANOMALIES_URL}/stats`, {
      params: datasetId ? { datasetId } : undefined,
    });
  },

  /**
   * 确认异常
   */
  async acknowledgeAnomaly(anomalyId: string): Promise<QualityAnomaly> {
    return apiClient.post<QualityAnomaly>(`${ANOMALIES_URL}/${anomalyId}/acknowledge`);
  },

  /**
   * 解决异常
   */
  async resolveAnomaly(anomalyId: string, resolution: string): Promise<QualityAnomaly> {
    return apiClient.post<QualityAnomaly>(`${ANOMALIES_URL}/${anomalyId}/resolve`, { resolution });
  },

  /**
   * 忽略异常
   */
  async ignoreAnomaly(anomalyId: string, reason?: string): Promise<QualityAnomaly> {
    return apiClient.post<QualityAnomaly>(`${ANOMALIES_URL}/${anomalyId}/ignore`, { reason });
  },

  // ==================== 数据剖析 ====================

  /**
   * 执行数据剖析
   */
  async runProfiling(request: ProfilingRequest): Promise<{ jobId: string; message: string }> {
    return apiClient.post<{ jobId: string; message: string }>(`${PROFILING_URL}/run`, request);
  },

  /**
   * 获取剖析结果
   */
  async getProfilingResult(datasetId: string, tableName?: string): Promise<TableProfilingResult> {
    return apiClient.get<TableProfilingResult>(`${PROFILING_URL}/result`, {
      params: { datasetId, tableName },
    });
  },

  /**
   * 获取剖析结果列表
   */
  async listProfilingResults(datasetId: string): Promise<TableProfilingResult[]> {
    return apiClient.get<TableProfilingResult[]>(`${PROFILING_URL}/results`, {
      params: { datasetId },
    });
  },

  /**
   * 获取字段剖析详情
   */
  async getFieldProfiling(
    datasetId: string,
    tableName: string,
    fieldName: string
  ): Promise<TableProfilingResult['fields'][0]> {
    return apiClient.get(`${PROFILING_URL}/field`, {
      params: { datasetId, tableName, fieldName },
    });
  },

  // ==================== 导出功能 ====================

  /**
   * 导出质量报告
   */
  async exportQualityReport(params: {
    datasetId?: string;
    format: 'pdf' | 'excel' | 'html';
    dateRange?: { start: string; end: string };
  }): Promise<Blob> {
    const response = await apiClient.get<Blob>(`${BASE_URL}/export/report`, {
      params,
      responseType: 'blob',
    });
    return response;
  },

  /**
   * 导出检查结果
   */
  async exportCheckResults(params: {
    ruleId?: string;
    datasetId?: string;
    format: 'csv' | 'excel';
    startDate?: string;
    endDate?: string;
  }): Promise<Blob> {
    const response = await apiClient.get<Blob>(`${CHECKS_URL}/export`, {
      params,
      responseType: 'blob',
    });
    return response;
  },
};

export type DataQualityService = typeof dataQualityService;
