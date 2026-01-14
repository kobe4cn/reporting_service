/**
 * 多轮对话管理组件
 * 提供会话历史、上下文管理、对话线程功能
 */

import React, {
  useState,
  useEffect,
  useCallback,
  useMemo,
  createContext,
  useContext,
  ReactNode,
} from 'react';
import {
  Box,
  Button,
  Container,
  Header,
  SpaceBetween,
  Input,
  SideNavigation,
  Badge,
  Modal,
  FormField,
  Textarea,
  Select,
  StatusIndicator,
  Icon,
  Popover,
  TextFilter,
  Pagination,
  Alert,
  ColumnLayout,
} from '@cloudscape-design/components';
import type {
  CopilotSession,
  CopilotMessage,
  NLQContext,
  SuggestedChart,
  SmartInsight,
} from '@/types';
import { nlqService } from '@/services';

// ============ 会话存储 ============

interface SessionStorageItem {
  session: CopilotSession;
  lastAccessed: string;
  isFavorite: boolean;
  tags: string[];
}

// 本地存储管理器
class ConversationStorage {
  private readonly storageKey = 'nlq_sessions';
  private readonly maxSessions = 50;

  // 获取所有会话
  getSessions(): SessionStorageItem[] {
    try {
      const data = localStorage.getItem(this.storageKey);
      return data ? JSON.parse(data) : [];
    } catch {
      return [];
    }
  }

  // 保存会话
  saveSession(session: CopilotSession, isFavorite = false, tags: string[] = []): void {
    const sessions = this.getSessions();
    const existingIndex = sessions.findIndex(s => s.session.id === session.id);

    const item: SessionStorageItem = {
      session,
      lastAccessed: new Date().toISOString(),
      isFavorite,
      tags,
    };

    if (existingIndex >= 0) {
      sessions[existingIndex] = item;
    } else {
      sessions.unshift(item);
    }

    // 保留最近的会话，但保留所有收藏的会话
    const favorites = sessions.filter(s => s.isFavorite);
    const nonFavorites = sessions.filter(s => !s.isFavorite).slice(0, this.maxSessions - favorites.length);

    localStorage.setItem(this.storageKey, JSON.stringify([...favorites, ...nonFavorites]));
  }

  // 删除会话
  deleteSession(sessionId: string): void {
    const sessions = this.getSessions().filter(s => s.session.id !== sessionId);
    localStorage.setItem(this.storageKey, JSON.stringify(sessions));
  }

  // 获取单个会话
  getSession(sessionId: string): SessionStorageItem | undefined {
    return this.getSessions().find(s => s.session.id === sessionId);
  }

  // 更新收藏状态
  toggleFavorite(sessionId: string): boolean {
    const sessions = this.getSessions();
    const session = sessions.find(s => s.session.id === sessionId);
    if (session) {
      session.isFavorite = !session.isFavorite;
      localStorage.setItem(this.storageKey, JSON.stringify(sessions));
      return session.isFavorite;
    }
    return false;
  }

  // 搜索会话
  searchSessions(query: string): SessionStorageItem[] {
    const sessions = this.getSessions();
    const lowerQuery = query.toLowerCase();
    return sessions.filter(s =>
      s.session.title.toLowerCase().includes(lowerQuery) ||
      s.tags.some(t => t.toLowerCase().includes(lowerQuery)) ||
      s.session.messages.some(m => m.content.toLowerCase().includes(lowerQuery))
    );
  }
}

const storage = new ConversationStorage();

// ============ 上下文管理 ============

interface ConversationContextValue {
  // 当前会话
  currentSession: CopilotSession | null;
  setCurrentSession: (session: CopilotSession | null) => void;

  // 会话列表
  sessions: SessionStorageItem[];
  refreshSessions: () => void;

  // 会话操作
  createSession: (datasetId?: string, title?: string) => Promise<CopilotSession>;
  resumeSession: (sessionId: string) => Promise<CopilotSession | null>;
  deleteSession: (sessionId: string) => void;
  toggleFavorite: (sessionId: string) => boolean;
  renameSession: (sessionId: string, title: string) => void;

  // 消息操作
  addMessage: (message: CopilotMessage) => void;
  updateContext: (context: Partial<NLQContext>) => void;

  // 导出
  exportSession: (sessionId: string, format: 'json' | 'md' | 'txt') => string;

  // 状态
  isLoading: boolean;
  error: string | null;
}

const ConversationContext = createContext<ConversationContextValue | null>(null);

// ============ Provider 组件 ============

export interface ConversationProviderProps {
  children: ReactNode;
  datasetId?: string;
  onSessionChange?: (session: CopilotSession | null) => void;
}

export function ConversationProvider({
  children,
  datasetId,
  onSessionChange,
}: ConversationProviderProps) {
  const [currentSession, setCurrentSessionState] = useState<CopilotSession | null>(null);
  const [sessions, setSessions] = useState<SessionStorageItem[]>([]);
  const [isLoading, setIsLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  // 加载会话列表
  const refreshSessions = useCallback(() => {
    setSessions(storage.getSessions());
  }, []);

  useEffect(() => {
    refreshSessions();
  }, [refreshSessions]);

  // 设置当前会话
  const setCurrentSession = useCallback((session: CopilotSession | null) => {
    setCurrentSessionState(session);
    if (session) {
      storage.saveSession(session);
      refreshSessions();
    }
    onSessionChange?.(session);
  }, [onSessionChange, refreshSessions]);

  // 创建新会话
  const createSession = useCallback(async (datasetId?: string, title?: string): Promise<CopilotSession> => {
    setIsLoading(true);
    setError(null);
    try {
      const session = await nlqService.createCopilotSession(datasetId);
      if (title) {
        session.title = title;
      }
      setCurrentSession(session);
      return session;
    } catch (err: any) {
      const message = err.message || '创建会话失败';
      setError(message);
      throw new Error(message);
    } finally {
      setIsLoading(false);
    }
  }, [setCurrentSession]);

  // 恢复会话
  const resumeSession = useCallback(async (sessionId: string): Promise<CopilotSession | null> => {
    setIsLoading(true);
    setError(null);
    try {
      // 先从本地获取
      const stored = storage.getSession(sessionId);
      if (stored) {
        setCurrentSession(stored.session);
        return stored.session;
      }

      // 从服务端获取
      const session = await nlqService.getCopilotSession(sessionId);
      if (session) {
        setCurrentSession(session);
        return session;
      }

      return null;
    } catch (err: any) {
      setError(err.message || '恢复会话失败');
      return null;
    } finally {
      setIsLoading(false);
    }
  }, [setCurrentSession]);

  // 删除会话
  const deleteSession = useCallback((sessionId: string) => {
    storage.deleteSession(sessionId);
    if (currentSession?.id === sessionId) {
      setCurrentSessionState(null);
    }
    refreshSessions();
  }, [currentSession, refreshSessions]);

  // 切换收藏
  const toggleFavorite = useCallback((sessionId: string): boolean => {
    const result = storage.toggleFavorite(sessionId);
    refreshSessions();
    return result;
  }, [refreshSessions]);

  // 重命名会话
  const renameSession = useCallback((sessionId: string, title: string) => {
    const stored = storage.getSession(sessionId);
    if (stored) {
      stored.session.title = title;
      storage.saveSession(stored.session, stored.isFavorite, stored.tags);
      if (currentSession?.id === sessionId) {
        setCurrentSessionState({ ...currentSession, title });
      }
      refreshSessions();
    }
  }, [currentSession, refreshSessions]);

  // 添加消息
  const addMessage = useCallback((message: CopilotMessage) => {
    if (!currentSession) return;

    const updatedSession: CopilotSession = {
      ...currentSession,
      messages: [...currentSession.messages, message],
      updatedAt: new Date().toISOString(),
    };

    setCurrentSession(updatedSession);
  }, [currentSession, setCurrentSession]);

  // 更新上下文
  const updateContext = useCallback((context: Partial<NLQContext>) => {
    if (!currentSession) return;

    const updatedSession: CopilotSession = {
      ...currentSession,
      context: { ...currentSession.context, ...context },
      updatedAt: new Date().toISOString(),
    };

    setCurrentSession(updatedSession);
  }, [currentSession, setCurrentSession]);

  // 导出会话
  const exportSession = useCallback((sessionId: string, format: 'json' | 'md' | 'txt'): string => {
    const stored = storage.getSession(sessionId);
    if (!stored) return '';

    const { session } = stored;

    switch (format) {
      case 'json':
        return JSON.stringify(session, null, 2);

      case 'md':
        return [
          `# ${session.title}`,
          '',
          `*创建时间: ${new Date(session.createdAt).toLocaleString()}*`,
          '',
          ...session.messages.map(m => [
            `## ${m.role === 'user' ? '用户' : 'AI'}`,
            '',
            m.content,
            '',
            m.metadata?.sql ? `\`\`\`sql\n${m.metadata.sql}\n\`\`\`` : '',
            '',
          ].join('\n')),
        ].join('\n');

      case 'txt':
        return session.messages.map(m =>
          `[${m.role === 'user' ? '用户' : 'AI'}] ${m.content}`
        ).join('\n\n');

      default:
        return '';
    }
  }, []);

  const contextValue = useMemo<ConversationContextValue>(() => ({
    currentSession,
    setCurrentSession,
    sessions,
    refreshSessions,
    createSession,
    resumeSession,
    deleteSession,
    toggleFavorite,
    renameSession,
    addMessage,
    updateContext,
    exportSession,
    isLoading,
    error,
  }), [
    currentSession,
    setCurrentSession,
    sessions,
    refreshSessions,
    createSession,
    resumeSession,
    deleteSession,
    toggleFavorite,
    renameSession,
    addMessage,
    updateContext,
    exportSession,
    isLoading,
    error,
  ]);

  return (
    <ConversationContext.Provider value={contextValue}>
      {children}
    </ConversationContext.Provider>
  );
}

// ============ Hooks ============

export function useConversation(): ConversationContextValue {
  const context = useContext(ConversationContext);
  if (!context) {
    throw new Error('useConversation must be used within ConversationProvider');
  }
  return context;
}

// 获取会话历史
export function useSessionHistory(limit?: number) {
  const { sessions } = useConversation();

  return useMemo(() => {
    const sorted = [...sessions].sort((a, b) =>
      new Date(b.lastAccessed).getTime() - new Date(a.lastAccessed).getTime()
    );
    return limit ? sorted.slice(0, limit) : sorted;
  }, [sessions, limit]);
}

// 获取收藏会话
export function useFavoriteSessions() {
  const { sessions } = useConversation();
  return useMemo(() => sessions.filter(s => s.isFavorite), [sessions]);
}

// ============ UI 组件 ============

export interface SessionHistorySidebarProps {
  onSelectSession?: (session: CopilotSession) => void;
  onNewSession?: () => void;
  width?: number | string;
}

export function SessionHistorySidebar({
  onSelectSession,
  onNewSession,
  width = 280,
}: SessionHistorySidebarProps) {
  const {
    currentSession,
    sessions,
    createSession,
    resumeSession,
    deleteSession,
    toggleFavorite,
    isLoading,
  } = useConversation();

  const [filterText, setFilterText] = useState('');
  const [showDeleteModal, setShowDeleteModal] = useState<string | null>(null);

  // 过滤会话
  const filteredSessions = useMemo(() => {
    if (!filterText) return sessions;
    const lower = filterText.toLowerCase();
    return sessions.filter(s =>
      s.session.title.toLowerCase().includes(lower) ||
      s.tags.some(t => t.toLowerCase().includes(lower))
    );
  }, [sessions, filterText]);

  // 分组：收藏 + 今天 + 昨天 + 更早
  const groupedSessions = useMemo(() => {
    const now = new Date();
    const today = new Date(now.getFullYear(), now.getMonth(), now.getDate());
    const yesterday = new Date(today.getTime() - 24 * 60 * 60 * 1000);

    const favorites: SessionStorageItem[] = [];
    const todaySessions: SessionStorageItem[] = [];
    const yesterdaySessions: SessionStorageItem[] = [];
    const olderSessions: SessionStorageItem[] = [];

    filteredSessions.forEach(s => {
      const date = new Date(s.lastAccessed);
      if (s.isFavorite) {
        favorites.push(s);
      } else if (date >= today) {
        todaySessions.push(s);
      } else if (date >= yesterday) {
        yesterdaySessions.push(s);
      } else {
        olderSessions.push(s);
      }
    });

    return { favorites, todaySessions, yesterdaySessions, olderSessions };
  }, [filteredSessions]);

  const handleNewSession = async () => {
    try {
      const session = await createSession();
      onNewSession?.();
      onSelectSession?.(session);
    } catch (err) {
      // 错误已在 context 中处理
    }
  };

  const handleSelectSession = async (sessionId: string) => {
    const session = await resumeSession(sessionId);
    if (session) {
      onSelectSession?.(session);
    }
  };

  const handleDeleteSession = (sessionId: string) => {
    deleteSession(sessionId);
    setShowDeleteModal(null);
  };

  const renderSessionItem = (item: SessionStorageItem) => {
    const isActive = currentSession?.id === item.session.id;
    const messageCount = item.session.messages.length;
    const lastMessage = item.session.messages[item.session.messages.length - 1];

    return (
      <div
        key={item.session.id}
        onClick={() => handleSelectSession(item.session.id)}
        style={{
          padding: '8px 12px',
          borderRadius: '4px',
          backgroundColor: isActive ? '#e6f7ff' : 'transparent',
          cursor: 'pointer',
          marginBottom: '4px',
          borderLeft: isActive ? '3px solid #1890ff' : '3px solid transparent',
        }}
      >
        <SpaceBetween direction="vertical" size="xxxs">
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
            <Box fontWeight={isActive ? 'bold' : 'normal'} fontSize="body-s">
              {item.session.title || '新对话'}
            </Box>
            <SpaceBetween direction="horizontal" size="xxxs">
              <Button
                variant="inline-icon"
                iconName={item.isFavorite ? 'star-filled' : 'star'}
                onClick={(e) => {
                  e.stopPropagation();
                  toggleFavorite(item.session.id);
                }}
              />
              <Button
                variant="inline-icon"
                iconName="remove"
                onClick={(e) => {
                  e.stopPropagation();
                  setShowDeleteModal(item.session.id);
                }}
              />
            </SpaceBetween>
          </div>
          <Box color="text-body-secondary" fontSize="body-s">
            {lastMessage?.content.slice(0, 50)}...
          </Box>
          <div style={{ display: 'flex', justifyContent: 'space-between' }}>
            <Box color="text-body-secondary" fontSize="body-s">
              {messageCount} 条消息
            </Box>
            <Box color="text-body-secondary" fontSize="body-s">
              {formatRelativeTime(new Date(item.lastAccessed))}
            </Box>
          </div>
        </SpaceBetween>
      </div>
    );
  };

  const renderGroup = (title: string, items: SessionStorageItem[]) => {
    if (items.length === 0) return null;
    return (
      <Box margin={{ bottom: 's' }}>
        <Box color="text-body-secondary" fontSize="body-s" margin={{ bottom: 'xs' }}>
          {title}
        </Box>
        {items.map(renderSessionItem)}
      </Box>
    );
  };

  return (
    <div style={{ width: typeof width === 'number' ? `${width}px` : width, height: '100%', borderRight: '1px solid #d9d9d9' }}>
      <Box padding="s">
        <SpaceBetween size="s">
          <Button
            variant="primary"
            iconName="add-plus"
            fullWidth
            onClick={handleNewSession}
            loading={isLoading}
          >
            新对话
          </Button>

          <TextFilter
            filteringText={filterText}
            onChange={({ detail }) => setFilterText(detail.filteringText)}
            filteringPlaceholder="搜索对话..."
          />
        </SpaceBetween>
      </Box>

      <div style={{ flex: 1, overflow: 'auto', padding: '0 8px' }}>
        {filteredSessions.length === 0 ? (
          <Box textAlign="center" padding="l" color="text-body-secondary">
            暂无对话历史
          </Box>
        ) : (
          <>
            {renderGroup('收藏', groupedSessions.favorites)}
            {renderGroup('今天', groupedSessions.todaySessions)}
            {renderGroup('昨天', groupedSessions.yesterdaySessions)}
            {renderGroup('更早', groupedSessions.olderSessions)}
          </>
        )}
      </div>

      {/* 删除确认弹窗 */}
      <Modal
        visible={!!showDeleteModal}
        onDismiss={() => setShowDeleteModal(null)}
        header="删除对话"
        footer={
          <Box float="right">
            <SpaceBetween direction="horizontal" size="xs">
              <Button onClick={() => setShowDeleteModal(null)}>取消</Button>
              <Button variant="primary" onClick={() => handleDeleteSession(showDeleteModal!)}>
                删除
              </Button>
            </SpaceBetween>
          </Box>
        }
      >
        确定要删除这个对话吗？此操作无法撤销。
      </Modal>
    </div>
  );
}

// ============ 对话线程视图 ============

export interface ConversationThreadProps {
  session: CopilotSession;
  onMessageSelect?: (message: CopilotMessage) => void;
  showTimestamps?: boolean;
}

export function ConversationThread({
  session,
  onMessageSelect,
  showTimestamps = true,
}: ConversationThreadProps) {
  // 构建消息线程结构
  const threads = useMemo(() => {
    const result: Array<{
      userMessage: CopilotMessage;
      assistantMessages: CopilotMessage[];
    }> = [];

    let currentThread: typeof result[0] | null = null;

    session.messages.forEach(msg => {
      if (msg.role === 'user') {
        if (currentThread) {
          result.push(currentThread);
        }
        currentThread = { userMessage: msg, assistantMessages: [] };
      } else if (msg.role === 'assistant' && currentThread) {
        currentThread.assistantMessages.push(msg);
      }
    });

    if (currentThread) {
      result.push(currentThread);
    }

    return result;
  }, [session.messages]);

  return (
    <SpaceBetween size="m">
      {threads.map((thread, index) => (
        <div
          key={thread.userMessage.id}
          style={{
            padding: '12px',
            borderLeft: '3px solid #1890ff',
            backgroundColor: '#fafafa',
            borderRadius: '0 4px 4px 0',
          }}
        >
          {/* 用户问题 */}
          <div
            onClick={() => onMessageSelect?.(thread.userMessage)}
            style={{ cursor: onMessageSelect ? 'pointer' : 'default' }}
          >
            <SpaceBetween direction="horizontal" size="xs">
              <Badge color="blue">问题 {index + 1}</Badge>
              {showTimestamps && (
                <Box color="text-body-secondary" fontSize="body-s">
                  {new Date(thread.userMessage.timestamp).toLocaleTimeString()}
                </Box>
              )}
            </SpaceBetween>
            <Box margin={{ top: 'xs' }} fontWeight="bold">
              {thread.userMessage.content}
            </Box>
          </div>

          {/* AI 回复 */}
          {thread.assistantMessages.map((msg) => (
            <div
              key={msg.id}
              onClick={() => onMessageSelect?.(msg)}
              style={{
                marginTop: '12px',
                marginLeft: '16px',
                cursor: onMessageSelect ? 'pointer' : 'default',
              }}
            >
              <Box color="text-body-secondary" fontSize="body-s">
                AI 回复
              </Box>
              <Box>{msg.content}</Box>

              {/* 元数据标签 */}
              <SpaceBetween direction="horizontal" size="xs">
                {msg.metadata?.sql && (
                  <Badge color="grey">SQL</Badge>
                )}
                {msg.metadata?.visualization && (
                  <Badge color="green">图表</Badge>
                )}
                {msg.metadata?.insights && msg.metadata.insights.length > 0 && (
                  <Badge color="red">{msg.metadata.insights.length} 个洞察</Badge>
                )}
              </SpaceBetween>
            </div>
          ))}
        </div>
      ))}
    </SpaceBetween>
  );
}

// ============ 上下文面板 ============

export interface ContextPanelProps {
  context: NLQContext;
  onContextChange?: (context: NLQContext) => void;
  readOnly?: boolean;
}

export function ContextPanel({
  context,
  onContextChange,
  readOnly = false,
}: ContextPanelProps) {
  return (
    <Container header={<Header variant="h3">对话上下文</Header>}>
      <SpaceBetween size="m">
        {/* 之前的问题 */}
        {context.previousQuestions && context.previousQuestions.length > 0 && (
          <FormField label="历史问题">
            <SpaceBetween size="xs">
              {context.previousQuestions.map((q, i) => (
                <div key={i} style={{ padding: '8px', backgroundColor: '#f5f5f5', borderRadius: '4px' }}>
                  {q}
                </div>
              ))}
            </SpaceBetween>
          </FormField>
        )}

        {/* 选中的字段 */}
        {context.selectedFields && context.selectedFields.length > 0 && (
          <FormField label="关注字段">
            <SpaceBetween direction="horizontal" size="xs">
              {context.selectedFields.map((field, i) => (
                <Badge key={i}>{field}</Badge>
              ))}
            </SpaceBetween>
          </FormField>
        )}

        {/* 活跃的过滤器 */}
        {context.activeFilters && Object.keys(context.activeFilters).length > 0 && (
          <FormField label="当前筛选">
            <ColumnLayout columns={2}>
              {Object.entries(context.activeFilters).map(([key, value]) => (
                <Box key={key}>
                  <Box fontWeight="bold">{key}</Box>
                  <Box>{String(value)}</Box>
                </Box>
              ))}
            </ColumnLayout>
          </FormField>
        )}

        {/* 偏好图表类型 */}
        {context.preferredChartType && (
          <FormField label="偏好图表">
            <Badge color="green">{context.preferredChartType}</Badge>
          </FormField>
        )}

        {!context.previousQuestions?.length &&
         !context.selectedFields?.length &&
         !context.activeFilters &&
         !context.preferredChartType && (
          <Box color="text-body-secondary" textAlign="center">
            暂无上下文信息
          </Box>
        )}
      </SpaceBetween>
    </Container>
  );
}

// ============ 导出对话对话框 ============

export interface ExportDialogProps {
  visible: boolean;
  sessionId: string;
  onDismiss: () => void;
}

export function ExportDialog({ visible, sessionId, onDismiss }: ExportDialogProps) {
  const { exportSession } = useConversation();
  const [format, setFormat] = useState<'json' | 'md' | 'txt'>('md');

  const handleExport = () => {
    const content = exportSession(sessionId, format);
    const blob = new Blob([content], { type: 'text/plain;charset=utf-8' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `conversation.${format}`;
    a.click();
    URL.revokeObjectURL(url);
    onDismiss();
  };

  return (
    <Modal
      visible={visible}
      onDismiss={onDismiss}
      header="导出对话"
      footer={
        <Box float="right">
          <SpaceBetween direction="horizontal" size="xs">
            <Button onClick={onDismiss}>取消</Button>
            <Button variant="primary" onClick={handleExport}>
              导出
            </Button>
          </SpaceBetween>
        </Box>
      }
    >
      <FormField label="导出格式">
        <Select
          selectedOption={{ value: format, label: format.toUpperCase() }}
          onChange={({ detail }) => setFormat(detail.selectedOption.value as typeof format)}
          options={[
            { value: 'md', label: 'Markdown' },
            { value: 'json', label: 'JSON' },
            { value: 'txt', label: '纯文本' },
          ]}
        />
      </FormField>
    </Modal>
  );
}

// ============ 工具函数 ============

function formatRelativeTime(date: Date): string {
  const now = new Date();
  const diffMs = now.getTime() - date.getTime();
  const diffMins = Math.floor(diffMs / 60000);
  const diffHours = Math.floor(diffMs / 3600000);
  const diffDays = Math.floor(diffMs / 86400000);

  if (diffMins < 1) return '刚刚';
  if (diffMins < 60) return `${diffMins} 分钟前`;
  if (diffHours < 24) return `${diffHours} 小时前`;
  if (diffDays < 7) return `${diffDays} 天前`;
  return date.toLocaleDateString();
}
