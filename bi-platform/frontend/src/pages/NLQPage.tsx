/**
 * 自然语言查询页面
 * 提供 AI 驱动的数据分析对话界面
 */

import React, { useState, useEffect, useCallback } from 'react';
import {
  Box,
  Button,
  Container,
  ContentLayout,
  Grid,
  Header,
  SpaceBetween,
  Select,
  SelectProps,
  Tabs,
  Badge,
  Cards,
  Alert,
  Modal,
  FormField,
  Input,
  Icon,
  Link,
  TextContent,
  ColumnLayout,
  ExpandableSection,
} from '@cloudscape-design/components';
import type {
  NLQSession,
  SmartInsight,
  SuggestedChart,
  Dataset,
} from '@/types';
import { nlqService, datasetService } from '@/services';
import { AICopilot } from '@/components/nlq';
import { ChartContainer } from '@/components/charts';

// 会话卡片组件
interface SessionCardProps {
  session: NLQSession;
  onSelect: (session: NLQSession) => void;
  onDelete: (sessionId: string) => void;
}

function SessionCard({ session, onSelect, onDelete }: SessionCardProps) {
  return (
    <div style={{ backgroundColor: '#f9f9f9', borderRadius: '8px' }}>
      <Box padding="s">
        <SpaceBetween size="xs">
          <div style={{ display: 'flex', alignItems: 'center' }}>
            <div style={{ flex: 1 }}>
              <Box fontWeight="bold">
                {session.exchanges?.[0]?.question?.slice(0, 50) || '新会话'}
                {(session.exchanges?.[0]?.question?.length ?? 0) > 50 && '...'}
              </Box>
            </div>
            <Badge color="blue">{session.exchanges?.length || 0} 条消息</Badge>
          </div>
          <Box color="text-body-secondary" fontSize="body-s">
            {new Date(session.createdAt).toLocaleString()}
          </Box>
          <SpaceBetween direction="horizontal" size="xs">
            <Button variant="link" onClick={() => onSelect(session)}>
              继续对话
            </Button>
            <Button
              variant="link"
              onClick={(e) => {
                e.stopPropagation();
                onDelete(session.id);
              }}
            >
              删除
            </Button>
          </SpaceBetween>
        </SpaceBetween>
      </Box>
    </div>
  );
}

// 洞察卡片组件
interface InsightCardProps {
  insight: SmartInsight;
  onClick?: () => void;
}

function InsightCard({ insight, onClick }: InsightCardProps) {
  const importanceColor = {
    high: 'red',
    medium: 'blue',
    low: 'grey',
  } as const;

  return (
    <div
      style={{
        backgroundColor: '#fff',
        borderRadius: '8px',
        border: '1px solid #d9d9d9',
        cursor: onClick ? 'pointer' : 'default',
      }}
      onClick={onClick}
    >
      <Box padding="m">
        <SpaceBetween size="xs">
          <div style={{ display: 'flex', alignItems: 'center' }}>
            <div style={{ flex: 1 }}>
              <Box fontWeight="bold">
                {insight.title}
              </Box>
            </div>
            <Badge color={importanceColor[insight.importance]}>
              {insight.type}
            </Badge>
          </div>
          <Box color="text-body-secondary" fontSize="body-s">
            {insight.description}
          </Box>
          {insight.actionItems && insight.actionItems.length > 0 && (
            <Box fontSize="body-s">
              <Icon name="suggestions" /> {insight.actionItems[0]}
            </Box>
          )}
        </SpaceBetween>
      </Box>
    </div>
  );
}

export default function NLQPage() {
  // 状态管理
  const [datasets, setDatasets] = useState<Dataset[]>([]);
  const [selectedDataset, setSelectedDataset] = useState<SelectProps.Option | null>(null);
  const [sessions, setSessions] = useState<NLQSession[]>([]);
  const [currentSession, setCurrentSession] = useState<NLQSession | null>(null);
  const [insights, setInsights] = useState<SmartInsight[]>([]);
  const [isLoadingDatasets, setIsLoadingDatasets] = useState(true);
  const [isLoadingSessions, setIsLoadingSessions] = useState(false);
  const [isLoadingInsights, setIsLoadingInsights] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [activeTabId, setActiveTabId] = useState('copilot');
  const [showNewSessionModal, setShowNewSessionModal] = useState(false);
  const [createdChart, setCreatedChart] = useState<SuggestedChart | null>(null);

  // 加载数据集列表
  useEffect(() => {
    const loadDatasets = async () => {
      try {
        setIsLoadingDatasets(true);
        const response = await datasetService.list({ pageSize: 100 });
        setDatasets(response.items);
        if (response.items.length > 0) {
          setSelectedDataset({
            label: response.items[0].name,
            value: response.items[0].id,
          });
        }
      } catch (err: any) {
        setError('加载数据集失败: ' + (err.message || '未知错误'));
      } finally {
        setIsLoadingDatasets(false);
      }
    };
    loadDatasets();
  }, []);

  // 加载会话历史
  const loadSessions = useCallback(async () => {
    try {
      setIsLoadingSessions(true);
      const response = await nlqService.getSessions({ pageSize: 20 });
      setSessions(response.items);
    } catch (err: any) {
      console.error('加载会话失败:', err);
    } finally {
      setIsLoadingSessions(false);
    }
  }, []);

  useEffect(() => {
    loadSessions();
  }, [loadSessions]);

  // 加载智能洞察
  const loadInsights = useCallback(async () => {
    if (!selectedDataset?.value) return;

    try {
      setIsLoadingInsights(true);
      const response = await nlqService.generateInsights({
        datasetId: selectedDataset.value,
        limit: 10,
      });
      setInsights(response.insights);
    } catch (err: any) {
      console.error('加载洞察失败:', err);
    } finally {
      setIsLoadingInsights(false);
    }
  }, [selectedDataset?.value]);

  useEffect(() => {
    if (selectedDataset?.value) {
      loadInsights();
    }
  }, [selectedDataset?.value, loadInsights]);

  // 创建新会话
  const handleCreateSession = async () => {
    if (!selectedDataset?.value) return;

    try {
      const session = await nlqService.createSession(selectedDataset.value);
      setCurrentSession(session as unknown as NLQSession);
      setShowNewSessionModal(false);
      setActiveTabId('copilot');
      loadSessions();
    } catch (err: any) {
      setError('创建会话失败: ' + (err.message || '未知错误'));
    }
  };

  // 选择会话
  const handleSelectSession = (session: NLQSession) => {
    setCurrentSession(session);
    setActiveTabId('copilot');
  };

  // 删除会话
  const handleDeleteSession = async (sessionId: string) => {
    try {
      await nlqService.deleteSession(sessionId);
      loadSessions();
      if (currentSession?.id === sessionId) {
        setCurrentSession(null);
      }
    } catch (err: any) {
      setError('删除会话失败: ' + (err.message || '未知错误'));
    }
  };

  // 处理图表创建
  const handleChartCreate = (config: SuggestedChart) => {
    setCreatedChart(config);
  };

  // 处理洞察选择
  const handleInsightSelect = (insight: SmartInsight) => {
    // 可以将洞察作为问题发送给 Copilot
    console.log('选中洞察:', insight);
  };

  // 数据集选项
  const datasetOptions: SelectProps.Option[] = datasets.map((ds) => ({
    label: ds.name,
    value: ds.id,
    description: ds.description,
  }));

  return (
    <ContentLayout
      header={
        <Header
          variant="h1"
          description="使用自然语言与数据对话，获取智能洞察和可视化建议"
          actions={
            <SpaceBetween direction="horizontal" size="xs">
              <Select
                selectedOption={selectedDataset}
                onChange={({ detail }) => setSelectedDataset(detail.selectedOption)}
                options={datasetOptions}
                placeholder="选择数据集"
                statusType={isLoadingDatasets ? 'loading' : 'finished'}
                loadingText="加载中..."
                empty="暂无数据集"
                filteringType="auto"
              />
              <Button
                variant="primary"
                iconName="add-plus"
                onClick={() => setShowNewSessionModal(true)}
                disabled={!selectedDataset}
              >
                新建对话
              </Button>
            </SpaceBetween>
          }
        >
          AI 数据分析助手
        </Header>
      }
    >
      <SpaceBetween size="l">
        {error && (
          <Alert
            type="error"
            dismissible
            onDismiss={() => setError(null)}
          >
            {error}
          </Alert>
        )}

        <Tabs
          activeTabId={activeTabId}
          onChange={({ detail }) => setActiveTabId(detail.activeTabId)}
          tabs={[
            {
              id: 'copilot',
              label: 'AI Copilot',
              content: (
                <Grid gridDefinition={[{ colspan: 8 }, { colspan: 4 }]}>
                  {/* 主对话区域 */}
                  <Box>
                    {selectedDataset ? (
                      <AICopilot
                        datasetId={selectedDataset.value}
                        onChartCreate={handleChartCreate}
                        onInsightSelect={handleInsightSelect}
                        height="calc(100vh - 300px)"
                      />
                    ) : (
                      <Container>
                        <Box textAlign="center" padding="xxl">
                          <Icon name="status-info" size="big" />
                          <Box margin={{ top: 's' }}>
                            请先选择一个数据集以开始对话
                          </Box>
                        </Box>
                      </Container>
                    )}
                  </Box>

                  {/* 侧边栏 */}
                  <SpaceBetween size="m">
                    {/* 快速开始 */}
                    <Container
                      header={<Header variant="h3">快速开始</Header>}
                    >
                      <SpaceBetween size="xs">
                        <TextContent>
                          <p>试试这些问题：</p>
                        </TextContent>
                        {[
                          '上个月的总销售额是多少？',
                          '销售额最高的前10个产品',
                          '按地区显示销售趋势',
                        ].map((q, i) => (
                          <Button
                            key={i}
                            variant="link"
                            onClick={() => {
                              // 触发 Copilot 发送消息
                            }}
                          >
                            {q}
                          </Button>
                        ))}
                      </SpaceBetween>
                    </Container>

                    {/* 智能洞察 */}
                    <Container
                      header={
                        <Header
                          variant="h3"
                          actions={
                            <Button
                              iconName="refresh"
                              variant="icon"
                              onClick={loadInsights}
                              loading={isLoadingInsights}
                            />
                          }
                        >
                          智能洞察
                        </Header>
                      }
                    >
                      {isLoadingInsights ? (
                        <Box textAlign="center" padding="l">
                          加载中...
                        </Box>
                      ) : insights.length > 0 ? (
                        <SpaceBetween size="xs">
                          {insights.slice(0, 5).map((insight) => (
                            <InsightCard
                              key={insight.id}
                              insight={insight}
                              onClick={() => handleInsightSelect(insight)}
                            />
                          ))}
                        </SpaceBetween>
                      ) : (
                        <Box textAlign="center" padding="l" color="text-body-secondary">
                          选择数据集后将自动生成洞察
                        </Box>
                      )}
                    </Container>

                    {/* 已创建的图表 */}
                    {createdChart && (
                      <Container
                        header={<Header variant="h3">已创建图表</Header>}
                      >
                        <ChartContainer
                          title={createdChart.reason}
                          height={200}
                        >
                          <Box textAlign="center" padding="l">
                            <Icon name="status-positive" />
                            <Box>图表类型: {createdChart.chartType}</Box>
                            <Button
                              variant="link"
                              onClick={() => {
                                // 导航到仪表板添加图表
                              }}
                            >
                              添加到仪表板
                            </Button>
                          </Box>
                        </ChartContainer>
                      </Container>
                    )}
                  </SpaceBetween>
                </Grid>
              ),
            },
            {
              id: 'history',
              label: '历史会话',
              content: (
                <Container
                  header={
                    <Header
                      variant="h2"
                      counter={`(${sessions.length})`}
                      actions={
                        <Button
                          iconName="refresh"
                          variant="icon"
                          onClick={loadSessions}
                          loading={isLoadingSessions}
                        />
                      }
                    >
                      会话历史
                    </Header>
                  }
                >
                  {sessions.length > 0 ? (
                    <ColumnLayout columns={3} variant="text-grid">
                      {sessions.map((session) => (
                        <SessionCard
                          key={session.id}
                          session={session}
                          onSelect={handleSelectSession}
                          onDelete={handleDeleteSession}
                        />
                      ))}
                    </ColumnLayout>
                  ) : (
                    <Box textAlign="center" padding="xxl" color="text-body-secondary">
                      <Icon name="folder" size="big" />
                      <Box margin={{ top: 's' }}>暂无历史会话</Box>
                      <Button
                        variant="primary"
                        onClick={() => setShowNewSessionModal(true)}
                        disabled={!selectedDataset}
                      >
                        开始新对话
                      </Button>
                    </Box>
                  )}
                </Container>
              ),
            },
            {
              id: 'insights',
              label: '全部洞察',
              content: (
                <Container
                  header={
                    <Header
                      variant="h2"
                      counter={`(${insights.length})`}
                      actions={
                        <Button
                          iconName="refresh"
                          onClick={loadInsights}
                          loading={isLoadingInsights}
                        >
                          刷新
                        </Button>
                      }
                    >
                      智能洞察
                    </Header>
                  }
                >
                  {!selectedDataset ? (
                    <Box textAlign="center" padding="xxl" color="text-body-secondary">
                      请先选择数据集
                    </Box>
                  ) : isLoadingInsights ? (
                    <Box textAlign="center" padding="xxl">
                      正在分析数据...
                    </Box>
                  ) : insights.length > 0 ? (
                    <ColumnLayout columns={2} variant="text-grid">
                      {insights.map((insight) => (
                        <InsightCard
                          key={insight.id}
                          insight={insight}
                          onClick={() => handleInsightSelect(insight)}
                        />
                      ))}
                    </ColumnLayout>
                  ) : (
                    <Box textAlign="center" padding="xxl" color="text-body-secondary">
                      <Icon name="search" size="big" />
                      <Box margin={{ top: 's' }}>未发现显著洞察</Box>
                    </Box>
                  )}
                </Container>
              ),
            },
          ]}
        />

        {/* 新建会话模态框 */}
        <Modal
          visible={showNewSessionModal}
          onDismiss={() => setShowNewSessionModal(false)}
          header="新建对话"
          footer={
            <Box float="right">
              <SpaceBetween direction="horizontal" size="xs">
                <Button variant="link" onClick={() => setShowNewSessionModal(false)}>
                  取消
                </Button>
                <Button
                  variant="primary"
                  onClick={handleCreateSession}
                  disabled={!selectedDataset}
                >
                  开始对话
                </Button>
              </SpaceBetween>
            </Box>
          }
        >
          <SpaceBetween size="m">
            <FormField label="数据集">
              <Select
                selectedOption={selectedDataset}
                onChange={({ detail }) => setSelectedDataset(detail.selectedOption)}
                options={datasetOptions}
                placeholder="选择数据集"
                filteringType="auto"
              />
            </FormField>
            <TextContent>
              <p>
                选择要分析的数据集后，您可以使用自然语言提问，
                AI 助手将帮助您探索数据、生成图表和发现洞察。
              </p>
            </TextContent>
          </SpaceBetween>
        </Modal>
      </SpaceBetween>
    </ContentLayout>
  );
}
