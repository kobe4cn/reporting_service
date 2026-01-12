/**
 * 报表查询 Hooks
 */

import { useQuery } from '@tanstack/react-query';
import { reportService, type ReportListParams } from '@/services';

// Query Keys
export const reportKeys = {
  all: ['reports'] as const,
  lists: () => [...reportKeys.all, 'list'] as const,
  list: (params?: ReportListParams) => [...reportKeys.lists(), params] as const,
  details: () => [...reportKeys.all, 'detail'] as const,
  detail: (id: string) => [...reportKeys.details(), id] as const,
  schedule: (id: string) => [...reportKeys.detail(id), 'schedule'] as const,
  executions: (id: string) => [...reportKeys.detail(id), 'executions'] as const,
  execution: (id: string, executionId: string) =>
    [...reportKeys.executions(id), executionId] as const,
  recipients: (id: string) => [...reportKeys.detail(id), 'recipients'] as const,
  templates: () => [...reportKeys.all, 'templates'] as const,
};

/**
 * 获取报表列表
 */
export function useReports(params?: ReportListParams) {
  return useQuery({
    queryKey: reportKeys.list(params),
    queryFn: () => reportService.list(params),
  });
}

/**
 * 获取报表详情
 */
export function useReport(id: string, enabled = true) {
  return useQuery({
    queryKey: reportKeys.detail(id),
    queryFn: () => reportService.getById(id),
    enabled: enabled && !!id,
  });
}

/**
 * 获取调度配置
 */
export function useReportSchedule(id: string, enabled = true) {
  return useQuery({
    queryKey: reportKeys.schedule(id),
    queryFn: () => reportService.getSchedule(id),
    enabled: enabled && !!id,
  });
}

/**
 * 获取执行历史
 */
export function useReportExecutions(
  id: string,
  params?: { page?: number; pageSize?: number },
  enabled = true
) {
  return useQuery({
    queryKey: [...reportKeys.executions(id), params],
    queryFn: () => reportService.getExecutions(id, params),
    enabled: enabled && !!id,
  });
}

/**
 * 获取执行详情
 */
export function useReportExecution(
  id: string,
  executionId: string,
  enabled = true
) {
  return useQuery({
    queryKey: reportKeys.execution(id, executionId),
    queryFn: () => reportService.getExecution(id, executionId),
    enabled: enabled && !!id && !!executionId,
  });
}

/**
 * 获取收件人列表
 */
export function useReportRecipients(id: string, enabled = true) {
  return useQuery({
    queryKey: reportKeys.recipients(id),
    queryFn: () => reportService.getRecipients(id),
    enabled: enabled && !!id,
  });
}

/**
 * 获取报表模板列表
 */
export function useReportTemplates() {
  return useQuery({
    queryKey: reportKeys.templates(),
    queryFn: () => reportService.getTemplates(),
    staleTime: 10 * 60 * 1000, // 10 分钟
  });
}
