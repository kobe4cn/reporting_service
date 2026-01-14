/**
 * NLQ (Natural Language Query) 组件导出
 * 包含 AI Copilot 和自然语言查询相关组件
 */

export { AICopilot } from './AICopilot';
export type { AICopilotProps } from './AICopilot';

// 多轮对话管理
export {
  ConversationProvider,
  useConversation,
  useSessionHistory,
  useFavoriteSessions,
  SessionHistorySidebar,
  ConversationThread,
  ContextPanel,
  ExportDialog,
} from './ConversationManager';
export type {
  ConversationProviderProps,
  SessionHistorySidebarProps,
  ConversationThreadProps,
  ContextPanelProps,
  ExportDialogProps,
} from './ConversationManager';
