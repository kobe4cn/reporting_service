/**
 * 自然语言查询 Hooks
 */

import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { nlqService, type NLQSessionListParams } from '@/services';
import { showSuccessNotification, showErrorNotification } from '@/stores';
import type { NLQRequest } from '@/types';

// Query Keys
export const nlqKeys = {
  all: ['nlq'] as const,
  sessions: () => [...nlqKeys.all, 'sessions'] as const,
  sessionList: (params?: NLQSessionListParams) => [...nlqKeys.sessions(), 'list', params] as const,
  session: (id: string) => [...nlqKeys.sessions(), id] as const,
  messages: (sessionId: string) => [...nlqKeys.session(sessionId), 'messages'] as const,
  suggestions: (datasetId: string) => [...nlqKeys.all, 'suggestions', datasetId] as const,
  config: () => [...nlqKeys.all, 'config'] as const,
  models: () => [...nlqKeys.all, 'models'] as const,
};

// ============ 会话管理 ============

/**
 * 获取会话列表
 */
export function useNLQSessions(params?: NLQSessionListParams) {
  return useQuery({
    queryKey: nlqKeys.sessionList(params),
    queryFn: () => nlqService.getSessions(params),
  });
}

/**
 * 获取会话详情
 */
export function useNLQSession(id: string, enabled = true) {
  return useQuery({
    queryKey: nlqKeys.session(id),
    queryFn: () => nlqService.getSession(id),
    enabled: enabled && !!id,
  });
}

/**
 * 创建新会话
 */
export function useCreateNLQSession() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (datasetId?: string) => nlqService.createSession(datasetId),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: nlqKeys.sessions() });
    },
    onError: (error: Error) => {
      showErrorNotification('创建会话失败', error.message);
    },
  });
}

/**
 * 删除会话
 */
export function useDeleteNLQSession() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (id: string) => nlqService.deleteSession(id),
    onSuccess: (_, id) => {
      queryClient.removeQueries({ queryKey: nlqKeys.session(id) });
      queryClient.invalidateQueries({ queryKey: nlqKeys.sessions() });
      showSuccessNotification('会话已删除');
    },
    onError: (error: Error) => {
      showErrorNotification('删除失败', error.message);
    },
  });
}

/**
 * 清除所有会话
 */
export function useClearNLQSessions() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (beforeDate?: string) => nlqService.clearSessions(beforeDate),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: nlqKeys.sessions() });
      showSuccessNotification('会话已清除');
    },
    onError: (error: Error) => {
      showErrorNotification('清除失败', error.message);
    },
  });
}

// ============ 消息交互 ============

/**
 * 获取会话消息
 */
export function useNLQMessages(sessionId: string, enabled = true) {
  return useQuery({
    queryKey: nlqKeys.messages(sessionId),
    queryFn: () => nlqService.getMessages(sessionId),
    enabled: enabled && !!sessionId,
  });
}

/**
 * 发送消息
 */
export function useSendNLQMessage() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({ sessionId, request }: { sessionId: string; request: NLQRequest }) =>
      nlqService.sendMessage(sessionId, request),
    onSuccess: (_, { sessionId }) => {
      queryClient.invalidateQueries({ queryKey: nlqKeys.messages(sessionId) });
    },
    onError: (error: Error) => {
      showErrorNotification('发送失败', error.message);
    },
  });
}

/**
 * 重新生成响应
 */
export function useRegenerateNLQResponse() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({ sessionId, messageId }: { sessionId: string; messageId: string }) =>
      nlqService.regenerateResponse(sessionId, messageId),
    onSuccess: (_, { sessionId }) => {
      queryClient.invalidateQueries({ queryKey: nlqKeys.messages(sessionId) });
    },
    onError: (error: Error) => {
      showErrorNotification('重新生成失败', error.message);
    },
  });
}

/**
 * 提供反馈
 */
export function useNLQFeedback() {
  return useMutation({
    mutationFn: ({
      sessionId,
      messageId,
      feedback,
    }: {
      sessionId: string;
      messageId: string;
      feedback: {
        rating: 'positive' | 'negative';
        comment?: string;
        expectedResult?: string;
      };
    }) => nlqService.provideFeedback(sessionId, messageId, feedback),
    onSuccess: () => {
      showSuccessNotification('感谢您的反馈');
    },
    onError: (error: Error) => {
      showErrorNotification('反馈提交失败', error.message);
    },
  });
}

// ============ 快速查询 ============

/**
 * 快速查询 (无需会话)
 */
export function useQuickNLQ() {
  return useMutation({
    mutationFn: (request: NLQRequest) => nlqService.quickQuery(request),
    onError: (error: Error) => {
      showErrorNotification('查询失败', error.message);
    },
  });
}

/**
 * 自然语言转查询
 */
export function useTranslateToQuery() {
  return useMutation({
    mutationFn: ({ question, datasetId }: { question: string; datasetId: string }) =>
      nlqService.translateToQuery(question, datasetId),
    onError: (error: Error) => {
      showErrorNotification('转换失败', error.message);
    },
  });
}

/**
 * 解释查询
 */
export function useExplainNLQ() {
  return useMutation({
    mutationFn: (query: Parameters<typeof nlqService.explainQuery>[0]) =>
      nlqService.explainQuery(query),
  });
}

// ============ 建议与辅助 ============

/**
 * 获取问题建议
 */
export function useNLQSuggestions(datasetId: string, context?: string) {
  return useQuery({
    queryKey: nlqKeys.suggestions(datasetId),
    queryFn: () => nlqService.getSuggestions(datasetId, context),
    enabled: !!datasetId,
    staleTime: 5 * 60 * 1000, // 5 分钟
  });
}

/**
 * 获取自动补全
 */
export function useNLQAutocomplete(partial: string, datasetId: string) {
  return useQuery({
    queryKey: [...nlqKeys.all, 'autocomplete', datasetId, partial],
    queryFn: () => nlqService.getAutocomplete(partial, datasetId),
    enabled: !!datasetId && partial.length >= 2,
    staleTime: 30 * 1000, // 30 秒
  });
}

/**
 * 获取相关问题
 */
export function useRelatedQuestions(question: string, datasetId: string, limit?: number) {
  return useQuery({
    queryKey: [...nlqKeys.all, 'related', datasetId, question],
    queryFn: () => nlqService.getRelatedQuestions(question, datasetId, limit),
    enabled: !!datasetId && question.length >= 5,
    staleTime: 60 * 1000, // 1 分钟
  });
}

// ============ 可视化建议 ============

/**
 * 获取可视化建议
 */
export function useVisualizationSuggestions() {
  return useMutation({
    mutationFn: ({
      query,
      resultSample,
    }: {
      query: Parameters<typeof nlqService.getVisualizationSuggestions>[0];
      resultSample?: unknown[];
    }) => nlqService.getVisualizationSuggestions(query, resultSample),
  });
}

/**
 * 自动生成图表配置
 */
export function useAutoGenerateChart() {
  return useMutation({
    mutationFn: ({ datasetId, question }: { datasetId: string; question: string }) =>
      nlqService.autoGenerateChart(datasetId, question),
    onError: (error: Error) => {
      showErrorNotification('生成失败', error.message);
    },
  });
}

// ============ 配置管理 ============

/**
 * 获取 NLQ 配置
 */
export function useNLQConfig() {
  return useQuery({
    queryKey: nlqKeys.config(),
    queryFn: () => nlqService.getConfig(),
    staleTime: 10 * 60 * 1000, // 10 分钟
  });
}

/**
 * 更新 NLQ 配置
 */
export function useUpdateNLQConfig() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (config: Parameters<typeof nlqService.updateConfig>[0]) =>
      nlqService.updateConfig(config),
    onSuccess: (newConfig) => {
      queryClient.setQueryData(nlqKeys.config(), newConfig);
      showSuccessNotification('配置已更新');
    },
    onError: (error: Error) => {
      showErrorNotification('更新失败', error.message);
    },
  });
}

/**
 * 获取可用模型列表
 */
export function useAvailableModels() {
  return useQuery({
    queryKey: nlqKeys.models(),
    queryFn: () => nlqService.getAvailableModels(),
    staleTime: 30 * 60 * 1000, // 30 分钟
  });
}
