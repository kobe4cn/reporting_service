/**
 * AI Copilot 对话界面
 * 提供自然语言数据分析对话体验
 */

import React, { useState, useRef, useEffect, useCallback } from 'react';
import {
  Box,
  Button,
  Container,
  Header,
  Input,
  SpaceBetween,
  Spinner,
  Badge,
  Icon,
  Alert,
  ExpandableSection,
  Popover,
  StatusIndicator,
  Tabs,
} from '@cloudscape-design/components';
import type {
  CopilotMessage,
  CopilotSession,
  CopilotAction,
  SuggestedChart,
  SmartInsight,
} from '@/types';
import { nlqService } from '@/services';
import { ChartContainer } from '../charts';

export interface AICopilotProps {
  datasetId?: string;
  onChartCreate?: (config: SuggestedChart) => void;
  onInsightSelect?: (insight: SmartInsight) => void;
  initialMessage?: string;
  height?: number | string;
}

export function AICopilot({
  datasetId,
  onChartCreate,
  onInsightSelect,
  initialMessage,
  height = '600px',
}: AICopilotProps) {
  const [session, setSession] = useState<CopilotSession | null>(null);
  const [messages, setMessages] = useState<CopilotMessage[]>([]);
  const [inputValue, setInputValue] = useState(initialMessage || '');
  const [isLoading, setIsLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [suggestedActions, setSuggestedActions] = useState<CopilotAction[]>([]);
  const [followUpQuestions, setFollowUpQuestions] = useState<string[]>([]);

  const messagesEndRef = useRef<HTMLDivElement>(null);
  const inputRef = useRef<HTMLInputElement>(null);

  // 滚动到底部
  const scrollToBottom = useCallback(() => {
    messagesEndRef.current?.scrollIntoView({ behavior: 'smooth' });
  }, []);

  useEffect(() => {
    scrollToBottom();
  }, [messages, scrollToBottom]);

  // 初始化会话
  useEffect(() => {
    const initSession = async () => {
      try {
        const newSession = await nlqService.createCopilotSession(datasetId);
        setSession(newSession);
        setMessages(newSession.messages || []);
      } catch (err: any) {
        setError('无法创建会话：' + (err.message || '未知错误'));
      }
    };
    initSession();
  }, [datasetId]);

  // 发送消息
  const sendMessage = useCallback(async (message: string) => {
    if (!message.trim() || !session) return;

    const userMessage: CopilotMessage = {
      id: `msg_${Date.now()}`,
      role: 'user',
      content: message,
      timestamp: new Date().toISOString(),
    };

    setMessages(prev => [...prev, userMessage]);
    setInputValue('');
    setIsLoading(true);
    setError(null);
    setSuggestedActions([]);
    setFollowUpQuestions([]);

    try {
      const response = await nlqService.sendCopilotMessage({
        sessionId: session.id,
        message,
        datasetId,
      });

      setMessages(prev => [...prev, response.message]);
      setSuggestedActions(response.suggestedActions || []);
      setFollowUpQuestions(response.followUpQuestions || []);
    } catch (err: any) {
      setError('发送失败：' + (err.message || '未知错误'));
      // 移除用户消息
      setMessages(prev => prev.slice(0, -1));
    } finally {
      setIsLoading(false);
    }
  }, [session, datasetId]);

  // 处理操作按钮
  const handleAction = useCallback(async (action: CopilotAction) => {
    if (!session) return;

    if (action.type === 'create_chart' && onChartCreate) {
      onChartCreate(action.payload);
      return;
    }

    setIsLoading(true);
    try {
      const result = await nlqService.executeCopilotAction(
        session.id,
        action.id,
        action.payload
      );
      if (result.message) {
        setMessages(prev => [...prev, result.message!]);
      }
    } catch (err: any) {
      setError('操作执行失败：' + (err.message || '未知错误'));
    } finally {
      setIsLoading(false);
    }
  }, [session, onChartCreate]);

  // 处理快速问题
  const handleQuickQuestion = useCallback((question: string) => {
    setInputValue(question);
    sendMessage(question);
  }, [sendMessage]);

  // 渲染消息
  const renderMessage = (message: CopilotMessage) => {
    const isUser = message.role === 'user';

    return (
      <div
        key={message.id}
        style={{
          display: 'flex',
          justifyContent: isUser ? 'flex-end' : 'flex-start',
          marginBottom: '8px',
        }}
      >
        <div
          style={{
            padding: '12px',
            borderRadius: '8px',
            backgroundColor: isUser ? '#e6f7ff' : '#f5f5f5',
            maxWidth: '80%',
          }}
        >
          {/* 消息内容 */}
          <Box>{message.content}</Box>

          {/* 元数据 */}
          {message.metadata && (
            <Box margin={{ top: 's' }}>
              {/* SQL 预览 */}
              {message.metadata.sql && (
                <ExpandableSection headerText="查看 SQL" variant="footer">
                  <div
                    style={{
                      padding: '4px 8px',
                      backgroundColor: '#282c34',
                      borderRadius: '4px',
                    }}
                  >
                    <code style={{ color: '#abb2bf', fontSize: '12px' }}>
                      {message.metadata.sql}
                    </code>
                  </div>
                </ExpandableSection>
              )}

              {/* 可视化 */}
              {message.metadata.visualization && (
                <Box margin={{ top: 's' }}>
                  <ChartContainer
                    title={`建议图表: ${message.metadata.visualization.chartType}`}
                    height={200}
                  >
                    {/* 这里渲染图表预览 */}
                    <Box textAlign="center" padding="l">
                      <Icon name="status-info" />
                      <Box>点击"创建图表"按钮添加到仪表板</Box>
                    </Box>
                  </ChartContainer>
                  {onChartCreate && (
                    <Button
                      variant="link"
                      onClick={() => onChartCreate(message.metadata!.visualization!)}
                    >
                      创建图表
                    </Button>
                  )}
                </Box>
              )}

              {/* 洞察 */}
              {message.metadata.insights && message.metadata.insights.length > 0 && (
                <Box margin={{ top: 's' }}>
                  <Box fontWeight="bold" margin={{ bottom: 'xs' }}>发现的洞察：</Box>
                  {message.metadata.insights.map((insight, i) => (
                    <div
                      key={i}
                      onClick={() => onInsightSelect?.(insight)}
                      style={{
                        padding: '8px',
                        marginBottom: '8px',
                        borderRadius: '4px',
                        backgroundColor: '#fff',
                        border: '1px solid #d9d9d9',
                        cursor: onInsightSelect ? 'pointer' : 'default',
                      }}
                    >
                      <SpaceBetween direction="horizontal" size="xs">
                        <Badge color={
                          insight.importance === 'high' ? 'red' :
                          insight.importance === 'medium' ? 'blue' : 'grey'
                        }>
                          {insight.type}
                        </Badge>
                        <Box>{insight.title}</Box>
                      </SpaceBetween>
                      <Box color="text-body-secondary" fontSize="body-s">
                        {insight.description}
                      </Box>
                    </div>
                  ))}
                </Box>
              )}
            </Box>
          )}

          {/* 时间戳 */}
          <Box
            color="text-body-secondary"
            fontSize="body-s"
            margin={{ top: 'xs' }}
            textAlign={isUser ? 'right' : 'left'}
          >
            {new Date(message.timestamp).toLocaleTimeString()}
          </Box>
        </div>
      </div>
    );
  };

  return (
    <Container
      header={
        <Header
          variant="h2"
          description="使用自然语言分析您的数据"
          actions={
            <SpaceBetween direction="horizontal" size="xs">
              <Popover
                position="bottom"
                size="medium"
                triggerType="custom"
                content={
                  <Box padding="s">
                    <Box fontWeight="bold" margin={{ bottom: 's' }}>示例问题：</Box>
                    <SpaceBetween size="xs">
                      {[
                        '上个月的总销售额是多少？',
                        '销售额最高的前10个产品',
                        '按地区显示销售趋势',
                        '本季度与上季度对比',
                      ].map((q, i) => (
                        <Button
                          key={i}
                          variant="link"
                          onClick={() => handleQuickQuestion(q)}
                        >
                          {q}
                        </Button>
                      ))}
                    </SpaceBetween>
                  </Box>
                }
              >
                <Button iconName="status-info" variant="icon" />
              </Popover>
              <Button
                iconName="refresh"
                variant="icon"
                onClick={() => {
                  setMessages([]);
                  setSuggestedActions([]);
                  setFollowUpQuestions([]);
                }}
              />
            </SpaceBetween>
          }
        >
          AI Copilot
        </Header>
      }
    >
      <div style={{ height: typeof height === 'number' ? `${height}px` : height, display: 'flex', flexDirection: 'column' }}>
        {/* 消息列表 */}
        <div
          style={{
            flex: 1,
            overflow: 'auto',
            padding: '8px',
            minHeight: 0,
          }}
        >
          {messages.length === 0 ? (
            <Box textAlign="center" padding="xxl" color="text-body-secondary">
              <Icon name="contact" size="big" />
              <Box margin={{ top: 's' }}>
                您好！我是 AI Copilot，可以帮助您分析数据。
                <br />
                试着问我一些关于数据的问题吧！
              </Box>
            </Box>
          ) : (
            messages.map(renderMessage)
          )}
          {isLoading && (
            <div style={{ display: 'flex', alignItems: 'center', padding: '8px' }}>
              <Spinner size="normal" />
              <Box margin={{ left: 's' }}>正在思考...</Box>
            </div>
          )}
          <div ref={messagesEndRef} />
        </div>

        {/* 错误提示 */}
        {error && (
          <Alert
            type="error"
            dismissible
            onDismiss={() => setError(null)}
          >
            {error}
          </Alert>
        )}

        {/* 建议操作 */}
        {suggestedActions.length > 0 && (
          <div style={{ padding: '4px 8px', borderTop: '1px solid #d9d9d9' }}>
            <SpaceBetween direction="horizontal" size="xs">
              {suggestedActions.map((action) => (
                <Button
                  key={action.id}
                  variant="link"
                  onClick={() => handleAction(action)}
                >
                  {action.label}
                </Button>
              ))}
            </SpaceBetween>
          </div>
        )}

        {/* 后续问题建议 */}
        {followUpQuestions.length > 0 && (
          <div style={{ padding: '4px 8px', borderTop: '1px solid #d9d9d9' }}>
            <Box color="text-body-secondary" fontSize="body-s" margin={{ bottom: 'xs' }}>
              您可能还想问：
            </Box>
            <SpaceBetween direction="horizontal" size="xs">
              {followUpQuestions.map((q, i) => (
                <Button
                  key={i}
                  variant="inline-link"
                  onClick={() => handleQuickQuestion(q)}
                >
                  {q}
                </Button>
              ))}
            </SpaceBetween>
          </div>
        )}

        {/* 输入区域 */}
        <div
          style={{
            padding: '8px',
            borderTop: '1px solid #d9d9d9',
            display: 'flex',
            alignItems: 'center',
          }}
        >
          <div style={{ flex: 1, marginRight: '8px' }}>
            <Input
              ref={inputRef as any}
              value={inputValue}
              onChange={(e) => setInputValue(e.detail.value)}
              placeholder="输入您的问题..."
              onKeyDown={(e) => {
                if (e.detail.key === 'Enter' && !e.detail.shiftKey) {
                  sendMessage(inputValue);
                }
              }}
              disabled={isLoading || !session}
            />
          </div>
          <Button
            variant="primary"
            onClick={() => sendMessage(inputValue)}
            disabled={!inputValue.trim() || isLoading || !session}
            loading={isLoading}
          >
            发送
          </Button>
        </div>
      </div>
    </Container>
  );
}
