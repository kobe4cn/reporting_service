/**
 * 报表服务 API
 * 对接后端: /api/v1/reports/*
 */

import { apiClient } from './api';
import type {
  PageRequest,
  PageResponse,
  Report,
  ReportConfig,
  ReportSchedule,
  ReportExecution,
  ReportStatus,
  ExportFormat,
} from '@/types';

const BASE_PATH = '/reports';

// 报表列表查询参数
export interface ReportListParams extends PageRequest {
  status?: ReportStatus;
  search?: string;
  dashboardId?: string;
}

// 创建报表请求（与后端 CreateReportRequest 对应）
export interface CreateReportRequest {
  name: string;
  description?: string;
  dashboardId?: string;
  reportType?: string;
  templateId?: string;
  config: {
    format?: string;
    filters?: Array<{
      fieldId: string;
      operator: string;
      value: unknown;
    }>;
    parameters?: Record<string, unknown>;
    includedWidgets?: string[];
    timeRange?: unknown;
  };
  schedule?: Partial<ReportSchedule>;
  distribution?: {
    channels?: unknown[];
    onFailure?: string;
    retryCount?: number;
  };
}

// 更新报表请求
export interface UpdateReportRequest {
  name?: string;
  description?: string;
  config?: Partial<ReportConfig>;
  schedule?: Partial<ReportSchedule>;
}

// 手动执行报表请求
export interface ExecuteReportRequest {
  format?: ExportFormat;
  filters?: Record<string, unknown>;
  recipients?: string[];
}

export const reportService = {
  /**
   * 获取报表列表
   * GET /api/v1/reports
   */
  list: (params?: ReportListParams): Promise<PageResponse<Report>> =>
    apiClient.get<PageResponse<Report>>(BASE_PATH, { params }),

  /**
   * 获取报表详情
   * GET /api/v1/reports/:id
   */
  getById: (id: string): Promise<Report> =>
    apiClient.get<Report>(`${BASE_PATH}/${id}`),

  /**
   * 创建报表
   * POST /api/v1/reports
   */
  create: (data: CreateReportRequest): Promise<Report> =>
    apiClient.post<Report>(BASE_PATH, data),

  /**
   * 更新报表
   * PUT /api/v1/reports/:id
   */
  update: (id: string, data: UpdateReportRequest): Promise<Report> =>
    apiClient.put<Report>(`${BASE_PATH}/${id}`, data),

  /**
   * 删除报表
   * DELETE /api/v1/reports/:id
   */
  delete: (id: string): Promise<{ message: string; id: string }> =>
    apiClient.delete(`${BASE_PATH}/${id}`),

  /**
   * 启用报表调度
   * POST /api/v1/reports/:id/enable
   */
  enable: (id: string): Promise<Report> =>
    apiClient.post<Report>(`${BASE_PATH}/${id}/enable`),

  /**
   * 禁用报表调度
   * POST /api/v1/reports/:id/disable
   */
  disable: (id: string): Promise<Report> =>
    apiClient.post<Report>(`${BASE_PATH}/${id}/disable`),

  // ============ 调度管理 ============

  /**
   * 获取调度配置
   * GET /api/v1/reports/:id/schedule
   */
  getSchedule: (id: string): Promise<ReportSchedule> =>
    apiClient.get<ReportSchedule>(`${BASE_PATH}/${id}/schedule`),

  /**
   * 更新调度配置
   * PUT /api/v1/reports/:id/schedule
   */
  updateSchedule: (id: string, data: Partial<ReportSchedule>): Promise<ReportSchedule> =>
    apiClient.put<ReportSchedule>(`${BASE_PATH}/${id}/schedule`, data),

  /**
   * 暂停调度
   * POST /api/v1/reports/:id/schedule/pause
   */
  pauseSchedule: (id: string): Promise<ReportSchedule> =>
    apiClient.post<ReportSchedule>(`${BASE_PATH}/${id}/schedule/pause`),

  /**
   * 恢复调度
   * POST /api/v1/reports/:id/schedule/resume
   */
  resumeSchedule: (id: string): Promise<ReportSchedule> =>
    apiClient.post<ReportSchedule>(`${BASE_PATH}/${id}/schedule/resume`),

  // ============ 执行管理 ============

  /**
   * 手动执行报表
   * POST /api/v1/reports/:id/execute
   */
  execute: (id: string, data?: ExecuteReportRequest): Promise<ReportExecution> =>
    apiClient.post<ReportExecution>(`${BASE_PATH}/${id}/execute`, data),

  /**
   * 获取执行历史
   * GET /api/v1/reports/:id/executions
   */
  getExecutions: (id: string, params?: PageRequest): Promise<PageResponse<ReportExecution>> =>
    apiClient.get<PageResponse<ReportExecution>>(`${BASE_PATH}/${id}/executions`, { params }),

  /**
   * 获取执行详情
   * GET /api/v1/reports/:id/executions/:executionId
   */
  getExecution: (id: string, executionId: string): Promise<ReportExecution> =>
    apiClient.get<ReportExecution>(`${BASE_PATH}/${id}/executions/${executionId}`),

  /**
   * 下载执行结果
   * GET /api/v1/reports/:id/executions/:executionId/download
   */
  downloadExecution: (id: string, executionId: string): Promise<Blob> =>
    apiClient.get(`${BASE_PATH}/${id}/executions/${executionId}/download`, {
      responseType: 'blob',
    }),

  /**
   * 重试执行
   * POST /api/v1/reports/:id/executions/:executionId/retry
   */
  retryExecution: (id: string, executionId: string): Promise<ReportExecution> =>
    apiClient.post<ReportExecution>(`${BASE_PATH}/${id}/executions/${executionId}/retry`),

  /**
   * 取消执行
   * POST /api/v1/reports/:id/executions/:executionId/cancel
   */
  cancelExecution: (id: string, executionId: string): Promise<void> =>
    apiClient.post(`${BASE_PATH}/${id}/executions/${executionId}/cancel`),

  // ============ 收件人管理 ============

  /**
   * 获取收件人列表
   * GET /api/v1/reports/:id/recipients
   */
  getRecipients: (id: string): Promise<Array<{
    email: string;
    name?: string;
    type: 'to' | 'cc' | 'bcc';
  }>> =>
    apiClient.get(`${BASE_PATH}/${id}/recipients`),

  /**
   * 更新收件人列表
   * PUT /api/v1/reports/:id/recipients
   */
  updateRecipients: (id: string, recipients: Array<{
    email: string;
    name?: string;
    type: 'to' | 'cc' | 'bcc';
  }>): Promise<void> =>
    apiClient.put(`${BASE_PATH}/${id}/recipients`, { recipients }),

  // ============ 预览功能 ============

  /**
   * 预览报表
   * POST /api/v1/reports/:id/preview
   */
  preview: (id: string, format?: ExportFormat): Promise<{
    previewUrl: string;
    expiresAt: string;
  }> =>
    apiClient.post(`${BASE_PATH}/${id}/preview`, { format }),

  /**
   * 发送测试邮件
   * POST /api/v1/reports/:id/test-email
   */
  sendTestEmail: (id: string, email: string): Promise<{ message: string }> =>
    apiClient.post(`${BASE_PATH}/${id}/test-email`, { email }),

  // ============ 模板管理 ============

  /**
   * 获取报表模板列表
   * GET /api/v1/reports/templates
   */
  getTemplates: (): Promise<Array<{
    id: string;
    name: string;
    description: string;
    thumbnail: string;
    category: string;
  }>> =>
    apiClient.get(`${BASE_PATH}/templates`),

  /**
   * 从模板创建报表
   * POST /api/v1/reports/from-template
   */
  createFromTemplate: (templateId: string, data: {
    name: string;
    description?: string;
    dashboardId: string;
  }): Promise<Report> =>
    apiClient.post<Report>(`${BASE_PATH}/from-template`, {
      templateId,
      ...data,
    }),

  // ============ 仪表板导出 ============

  /**
   * 直接导出仪表板为文件
   * POST /api/v1/reports/dashboard/:dashboardId/export
   * 不创建报表记录，直接返回导出文件
   */
  exportDashboard: (dashboardId: string, format: ExportFormat, options?: {
    includedWidgets?: string[];
    filters?: Record<string, unknown>;
  }): Promise<Blob> =>
    apiClient.post(`${BASE_PATH}/dashboard/${dashboardId}/export`, {
      format,
      ...options,
    }, {
      responseType: 'blob',
    }),

  /**
   * 从仪表板创建报表并立即执行导出
   * POST /api/v1/reports/dashboard/:dashboardId/export-as-report
   * 创建报表记录并执行，返回执行信息
   */
  exportDashboardAsReport: (dashboardId: string, data: {
    name: string;
    description?: string;
    format: ExportFormat;
    includedWidgets?: string[];
    schedule?: Partial<ReportSchedule>;
  }): Promise<{ report: Report; execution: ReportExecution }> =>
    apiClient.post(`${BASE_PATH}/dashboard/${dashboardId}/export-as-report`, data),
};
