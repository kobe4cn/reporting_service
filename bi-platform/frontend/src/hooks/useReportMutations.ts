/**
 * 报表变更 Hooks
 */

import { useMutation, useQueryClient } from '@tanstack/react-query';
import {
  reportService,
  type CreateReportRequest,
  type UpdateReportRequest,
  type ExecuteReportRequest,
} from '@/services';
import { reportKeys } from './useReports';
import { showSuccessNotification, showErrorNotification } from '@/stores';
import type { ReportSchedule, ExportFormat } from '@/types';

/**
 * 创建报表
 */
export function useCreateReport() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (data: CreateReportRequest) => reportService.create(data),
    onSuccess: (report) => {
      queryClient.invalidateQueries({ queryKey: reportKeys.lists() });
      showSuccessNotification('报表已创建', report.name);
    },
    onError: (error: Error) => {
      showErrorNotification('创建失败', error.message);
    },
  });
}

/**
 * 更新报表
 */
export function useUpdateReport() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({ id, data }: { id: string; data: UpdateReportRequest }) =>
      reportService.update(id, data),
    onSuccess: (report) => {
      queryClient.setQueryData(reportKeys.detail(report.id), report);
      queryClient.invalidateQueries({ queryKey: reportKeys.lists() });
      showSuccessNotification('报表已更新');
    },
    onError: (error: Error) => {
      showErrorNotification('更新失败', error.message);
    },
  });
}

/**
 * 删除报表
 */
export function useDeleteReport() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (id: string) => reportService.delete(id),
    onSuccess: (_, id) => {
      queryClient.removeQueries({ queryKey: reportKeys.detail(id) });
      queryClient.invalidateQueries({ queryKey: reportKeys.lists() });
      showSuccessNotification('报表已删除');
    },
    onError: (error: Error) => {
      showErrorNotification('删除失败', error.message);
    },
  });
}

/**
 * 启用报表调度
 */
export function useEnableReport() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (id: string) => reportService.enable(id),
    onSuccess: (report) => {
      queryClient.setQueryData(reportKeys.detail(report.id), report);
      queryClient.invalidateQueries({ queryKey: reportKeys.lists() });
      showSuccessNotification('报表调度已启用');
    },
    onError: (error: Error) => {
      showErrorNotification('启用失败', error.message);
    },
  });
}

/**
 * 禁用报表调度
 */
export function useDisableReport() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (id: string) => reportService.disable(id),
    onSuccess: (report) => {
      queryClient.setQueryData(reportKeys.detail(report.id), report);
      queryClient.invalidateQueries({ queryKey: reportKeys.lists() });
      showSuccessNotification('报表调度已禁用');
    },
    onError: (error: Error) => {
      showErrorNotification('禁用失败', error.message);
    },
  });
}

// ============ 调度管理 ============

/**
 * 更新调度配置
 */
export function useUpdateSchedule() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({ id, data }: { id: string; data: Partial<ReportSchedule> }) =>
      reportService.updateSchedule(id, data),
    onSuccess: (schedule, { id }) => {
      queryClient.setQueryData(reportKeys.schedule(id), schedule);
      showSuccessNotification('调度配置已更新');
    },
    onError: (error: Error) => {
      showErrorNotification('更新失败', error.message);
    },
  });
}

/**
 * 暂停调度
 */
export function usePauseSchedule() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (id: string) => reportService.pauseSchedule(id),
    onSuccess: (schedule, id) => {
      queryClient.setQueryData(reportKeys.schedule(id), schedule);
      showSuccessNotification('调度已暂停');
    },
    onError: (error: Error) => {
      showErrorNotification('操作失败', error.message);
    },
  });
}

/**
 * 恢复调度
 */
export function useResumeSchedule() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (id: string) => reportService.resumeSchedule(id),
    onSuccess: (schedule, id) => {
      queryClient.setQueryData(reportKeys.schedule(id), schedule);
      showSuccessNotification('调度已恢复');
    },
    onError: (error: Error) => {
      showErrorNotification('操作失败', error.message);
    },
  });
}

// ============ 执行管理 ============

/**
 * 手动执行报表
 */
export function useExecuteReport() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({ id, data }: { id: string; data?: ExecuteReportRequest }) =>
      reportService.execute(id, data),
    onSuccess: (execution, { id }) => {
      queryClient.invalidateQueries({ queryKey: reportKeys.executions(id) });
      showSuccessNotification('报表执行已启动');
    },
    onError: (error: Error) => {
      showErrorNotification('执行失败', error.message);
    },
  });
}

/**
 * 下载执行结果
 */
export function useDownloadExecution() {
  return useMutation({
    mutationFn: ({ id, executionId }: { id: string; executionId: string }) =>
      reportService.downloadExecution(id, executionId),
    onSuccess: (blob) => {
      const url = window.URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = `report_${Date.now()}.pdf`;
      document.body.appendChild(a);
      a.click();
      window.URL.revokeObjectURL(url);
      document.body.removeChild(a);
      showSuccessNotification('下载成功');
    },
    onError: (error: Error) => {
      showErrorNotification('下载失败', error.message);
    },
  });
}

/**
 * 重试执行
 */
export function useRetryExecution() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({ id, executionId }: { id: string; executionId: string }) =>
      reportService.retryExecution(id, executionId),
    onSuccess: (_, { id }) => {
      queryClient.invalidateQueries({ queryKey: reportKeys.executions(id) });
      showSuccessNotification('重试已启动');
    },
    onError: (error: Error) => {
      showErrorNotification('重试失败', error.message);
    },
  });
}

/**
 * 取消执行
 */
export function useCancelExecution() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({ id, executionId }: { id: string; executionId: string }) =>
      reportService.cancelExecution(id, executionId),
    onSuccess: (_, { id }) => {
      queryClient.invalidateQueries({ queryKey: reportKeys.executions(id) });
      showSuccessNotification('执行已取消');
    },
    onError: (error: Error) => {
      showErrorNotification('取消失败', error.message);
    },
  });
}

// ============ 收件人管理 ============

/**
 * 更新收件人列表
 */
export function useUpdateRecipients() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({
      id,
      recipients,
    }: {
      id: string;
      recipients: Array<{
        email: string;
        name?: string;
        type: 'to' | 'cc' | 'bcc';
      }>;
    }) => reportService.updateRecipients(id, recipients),
    onSuccess: (_, { id }) => {
      queryClient.invalidateQueries({ queryKey: reportKeys.recipients(id) });
      showSuccessNotification('收件人已更新');
    },
    onError: (error: Error) => {
      showErrorNotification('更新失败', error.message);
    },
  });
}

// ============ 其他操作 ============

/**
 * 预览报表
 */
export function usePreviewReport() {
  return useMutation({
    mutationFn: ({ id, format }: { id: string; format?: ExportFormat }) =>
      reportService.preview(id, format),
    onSuccess: (result) => {
      window.open(result.previewUrl, '_blank');
    },
    onError: (error: Error) => {
      showErrorNotification('预览失败', error.message);
    },
  });
}

/**
 * 发送测试邮件
 */
export function useSendTestEmail() {
  return useMutation({
    mutationFn: ({ id, email }: { id: string; email: string }) =>
      reportService.sendTestEmail(id, email),
    onSuccess: () => {
      showSuccessNotification('测试邮件已发送');
    },
    onError: (error: Error) => {
      showErrorNotification('发送失败', error.message);
    },
  });
}

/**
 * 从模板创建报表
 */
export function useCreateFromTemplate() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({
      templateId,
      data,
    }: {
      templateId: string;
      data: {
        name: string;
        description?: string;
        dashboardId: string;
      };
    }) => reportService.createFromTemplate(templateId, data),
    onSuccess: (report) => {
      queryClient.invalidateQueries({ queryKey: reportKeys.lists() });
      showSuccessNotification('报表已创建', report.name);
    },
    onError: (error: Error) => {
      showErrorNotification('创建失败', error.message);
    },
  });
}
