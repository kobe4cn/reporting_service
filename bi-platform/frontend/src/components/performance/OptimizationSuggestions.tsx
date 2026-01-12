/**
 * 优化建议组件
 * 展示系统自动生成的性能优化建议
 */

import React, { useState, useMemo } from 'react';
import {
  Container,
  Header,
  SpaceBetween,
  Box,
  Badge,
  Button,
  Alert,
  ExpandableSection,
  ColumnLayout,
  StatusIndicator,
  Table,
  Link,
  Icon,
  Cards,
} from '@cloudscape-design/components';

// 优化建议类型
export type SuggestionType =
  | 'index'
  | 'materialized_view'
  | 'cache'
  | 'query_rewrite'
  | 'partition'
  | 'denormalization'
  | 'aggregation';

// 优化建议优先级
export type SuggestionPriority = 'critical' | 'high' | 'medium' | 'low';

// 优化建议
export interface OptimizationSuggestion {
  id: string;
  type: SuggestionType;
  priority: SuggestionPriority;
  title: string;
  description: string;
  impact: {
    expectedSpeedup: number;
    affectedQueries: number;
    estimatedSavingsMs: number;
  };
  details: {
    currentState?: string;
    suggestedChange?: string;
    sqlExample?: string;
    relatedTables?: string[];
    relatedQueries?: string[];
  };
  status: 'pending' | 'applied' | 'dismissed' | 'in_progress';
  createdAt: string;
  appliedAt?: string;
}

// 系统健康摘要
export interface SystemHealthSummary {
  overallScore: number;
  categories: {
    name: string;
    score: number;
    status: 'good' | 'warning' | 'critical';
    suggestions: number;
  }[];
}

export interface OptimizationSuggestionsProps {
  /** 优化建议列表 */
  suggestions: OptimizationSuggestion[];
  /** 系统健康摘要 */
  healthSummary?: SystemHealthSummary;
  /** 是否加载中 */
  loading?: boolean;
  /** 应用建议回调 */
  onApplySuggestion?: (id: string) => Promise<void>;
  /** 忽略建议回调 */
  onDismissSuggestion?: (id: string) => void;
  /** 刷新回调 */
  onRefresh?: () => void;
  /** 查看详情回调 */
  onViewDetails?: (suggestion: OptimizationSuggestion) => void;
}

export function OptimizationSuggestions({
  suggestions,
  healthSummary,
  loading = false,
  onApplySuggestion,
  onDismissSuggestion,
  onRefresh,
  onViewDetails,
}: OptimizationSuggestionsProps) {
  const [applyingId, setApplyingId] = useState<string | null>(null);
  const [selectedType, setSelectedType] = useState<SuggestionType | null>(null);

  // 类型标签配置
  const typeConfig: Record<SuggestionType, { label: string; color: 'blue' | 'green' | 'red' | 'grey' }> = {
    index: { label: '索引', color: 'blue' },
    materialized_view: { label: '物化视图', color: 'green' },
    cache: { label: '缓存', color: 'grey' },
    query_rewrite: { label: '查询重写', color: 'blue' },
    partition: { label: '分区', color: 'green' },
    denormalization: { label: '反规范化', color: 'red' },
    aggregation: { label: '预聚合', color: 'grey' },
  };

  // 优先级配置
  const priorityConfig: Record<SuggestionPriority, { label: string; color: 'red' | 'blue' | 'grey' }> = {
    critical: { label: '紧急', color: 'red' },
    high: { label: '高', color: 'red' },
    medium: { label: '中', color: 'blue' },
    low: { label: '低', color: 'grey' },
  };

  // 过滤建议
  const filteredSuggestions = useMemo(() => {
    let filtered = suggestions.filter(s => s.status === 'pending' || s.status === 'in_progress');
    if (selectedType) {
      filtered = filtered.filter(s => s.type === selectedType);
    }
    return filtered.sort((a, b) => {
      const priorityOrder = { critical: 0, high: 1, medium: 2, low: 3 };
      return priorityOrder[a.priority] - priorityOrder[b.priority];
    });
  }, [suggestions, selectedType]);

  // 统计各类型数量
  const typeCounts = useMemo(() => {
    const counts: Record<SuggestionType, number> = {
      index: 0,
      materialized_view: 0,
      cache: 0,
      query_rewrite: 0,
      partition: 0,
      denormalization: 0,
      aggregation: 0,
    };
    suggestions.filter(s => s.status === 'pending').forEach(s => {
      counts[s.type]++;
    });
    return counts;
  }, [suggestions]);

  // 应用建议
  const handleApply = async (id: string) => {
    if (!onApplySuggestion) return;

    setApplyingId(id);
    try {
      await onApplySuggestion(id);
    } finally {
      setApplyingId(null);
    }
  };

  // 健康分数颜色
  const getScoreColor = (score: number) => {
    if (score >= 80) return 'text-status-success';
    if (score >= 60) return 'text-status-warning';
    return 'text-status-error';
  };

  return (
    <SpaceBetween size="l">
      {/* 系统健康概览 */}
      {healthSummary && (
        <Container header={<Header variant="h2">系统健康评分</Header>}>
          <ColumnLayout columns={5}>
            <div style={{ textAlign: 'center' }}>
              <Box variant="awsui-key-label">总体评分</Box>
              <Box fontSize="display-l" color={getScoreColor(healthSummary.overallScore)}>
                {healthSummary.overallScore}
              </Box>
            </div>
            {healthSummary.categories.map((cat) => (
              <div key={cat.name} style={{ textAlign: 'center' }}>
                <Box variant="awsui-key-label">{cat.name}</Box>
                <Box fontSize="heading-l" color={getScoreColor(cat.score)}>
                  {cat.score}
                </Box>
                {cat.suggestions > 0 && (
                  <Badge color={cat.status === 'critical' ? 'red' : cat.status === 'warning' ? 'blue' : 'grey'}>
                    {cat.suggestions} 建议
                  </Badge>
                )}
              </div>
            ))}
          </ColumnLayout>
        </Container>
      )}

      {/* 类型过滤 */}
      <Container>
        <SpaceBetween direction="horizontal" size="xs">
          <Button
            variant={selectedType === null ? 'primary' : 'normal'}
            onClick={() => setSelectedType(null)}
          >
            全部 ({suggestions.filter(s => s.status === 'pending').length})
          </Button>
          {(Object.keys(typeConfig) as SuggestionType[]).map((type) => (
            typeCounts[type] > 0 && (
              <Button
                key={type}
                variant={selectedType === type ? 'primary' : 'normal'}
                onClick={() => setSelectedType(type)}
              >
                {typeConfig[type].label} ({typeCounts[type]})
              </Button>
            )
          ))}
          <Box float="right">
            <Button iconName="refresh" onClick={onRefresh}>
              刷新
            </Button>
          </Box>
        </SpaceBetween>
      </Container>

      {/* 建议列表 */}
      {filteredSuggestions.length === 0 ? (
        <Container>
          <Box textAlign="center" color="text-status-success" padding="l">
            <Icon name="status-positive" size="big" />
            <Box variant="h3" padding={{ top: 's' }}>系统运行良好</Box>
            <Box color="text-body-secondary">暂无待处理的优化建议</Box>
          </Box>
        </Container>
      ) : (
        <Cards
          items={filteredSuggestions}
          loading={loading}
          cardDefinition={{
            header: (item) => (
              <SpaceBetween direction="horizontal" size="xs">
                <Badge color={typeConfig[item.type].color}>
                  {typeConfig[item.type].label}
                </Badge>
                <Badge color={priorityConfig[item.priority].color}>
                  {priorityConfig[item.priority].label}
                </Badge>
                <Box fontWeight="bold">{item.title}</Box>
              </SpaceBetween>
            ),
            sections: [
              {
                id: 'description',
                content: (item) => (
                  <Box color="text-body-secondary">{item.description}</Box>
                ),
              },
              {
                id: 'impact',
                header: '预期影响',
                content: (item) => (
                  <ColumnLayout columns={3}>
                    <div>
                      <Box variant="awsui-key-label">预期提速</Box>
                      <Box color="text-status-success">
                        {item.impact.expectedSpeedup.toFixed(1)}x
                      </Box>
                    </div>
                    <div>
                      <Box variant="awsui-key-label">影响查询数</Box>
                      <Box>{item.impact.affectedQueries}</Box>
                    </div>
                    <div>
                      <Box variant="awsui-key-label">预计节省</Box>
                      <Box>{item.impact.estimatedSavingsMs}ms/查询</Box>
                    </div>
                  </ColumnLayout>
                ),
              },
              {
                id: 'details',
                header: '详情',
                content: (item) => (
                  <SpaceBetween size="xs">
                    {item.details.suggestedChange && (
                      <Box>
                        <Box variant="awsui-key-label">建议变更</Box>
                        <code style={{ fontSize: '12px' }}>
                          {item.details.suggestedChange}
                        </code>
                      </Box>
                    )}
                    {item.details.relatedTables && item.details.relatedTables.length > 0 && (
                      <Box>
                        <Box variant="awsui-key-label">相关表</Box>
                        <SpaceBetween direction="horizontal" size="xxs">
                          {item.details.relatedTables.map((table, i) => (
                            <Badge key={i} color="grey">{table}</Badge>
                          ))}
                        </SpaceBetween>
                      </Box>
                    )}
                  </SpaceBetween>
                ),
              },
              {
                id: 'actions',
                content: (item) => (
                  <SpaceBetween direction="horizontal" size="xs">
                    <Button
                      variant="primary"
                      onClick={() => handleApply(item.id)}
                      loading={applyingId === item.id}
                      disabled={item.status === 'in_progress'}
                    >
                      {item.status === 'in_progress' ? '应用中...' : '应用建议'}
                    </Button>
                    <Button onClick={() => onViewDetails?.(item)}>
                      查看详情
                    </Button>
                    <Button onClick={() => onDismissSuggestion?.(item.id)}>
                      忽略
                    </Button>
                  </SpaceBetween>
                ),
              },
            ],
          }}
        />
      )}

      {/* 已应用的建议 */}
      {suggestions.filter(s => s.status === 'applied').length > 0 && (
        <ExpandableSection headerText={`已应用的建议 (${suggestions.filter(s => s.status === 'applied').length})`}>
          <Table
            items={suggestions.filter(s => s.status === 'applied')}
            columnDefinitions={[
              {
                id: 'type',
                header: '类型',
                cell: (item) => (
                  <Badge color={typeConfig[item.type].color}>
                    {typeConfig[item.type].label}
                  </Badge>
                ),
              },
              {
                id: 'title',
                header: '标题',
                cell: (item) => item.title,
              },
              {
                id: 'impact',
                header: '预期提速',
                cell: (item) => `${item.impact.expectedSpeedup.toFixed(1)}x`,
              },
              {
                id: 'appliedAt',
                header: '应用时间',
                cell: (item) =>
                  item.appliedAt ? new Date(item.appliedAt).toLocaleString() : '--',
              },
            ]}
          />
        </ExpandableSection>
      )}
    </SpaceBetween>
  );
}

/**
 * 单个优化建议详情面板
 */
export interface SuggestionDetailPanelProps {
  suggestion: OptimizationSuggestion;
  onApply?: () => void;
  onDismiss?: () => void;
  applying?: boolean;
}

export function SuggestionDetailPanel({
  suggestion,
  onApply,
  onDismiss,
  applying = false,
}: SuggestionDetailPanelProps) {
  return (
    <Container
      header={
        <Header
          variant="h2"
          actions={
            <SpaceBetween direction="horizontal" size="xs">
              <Button onClick={onDismiss}>忽略</Button>
              <Button
                variant="primary"
                onClick={onApply}
                loading={applying}
              >
                应用建议
              </Button>
            </SpaceBetween>
          }
        >
          {suggestion.title}
        </Header>
      }
    >
      <SpaceBetween size="l">
        <Alert type="info">{suggestion.description}</Alert>

        <ColumnLayout columns={3} variant="text-grid">
          <div>
            <Box variant="awsui-key-label">预期提速</Box>
            <Box fontSize="heading-l" color="text-status-success">
              {suggestion.impact.expectedSpeedup.toFixed(1)}x
            </Box>
          </div>
          <div>
            <Box variant="awsui-key-label">影响查询数</Box>
            <Box fontSize="heading-l">{suggestion.impact.affectedQueries}</Box>
          </div>
          <div>
            <Box variant="awsui-key-label">预计节省时间</Box>
            <Box fontSize="heading-l">{suggestion.impact.estimatedSavingsMs}ms/查询</Box>
          </div>
        </ColumnLayout>

        {suggestion.details.currentState && (
          <div>
            <Box variant="awsui-key-label">当前状态</Box>
            <pre style={{
              background: '#f4f4f4',
              padding: '12px',
              borderRadius: '4px',
              overflow: 'auto',
            }}>
              {suggestion.details.currentState}
            </pre>
          </div>
        )}

        {suggestion.details.sqlExample && (
          <div>
            <Box variant="awsui-key-label">建议 SQL</Box>
            <pre style={{
              background: '#e8f4f8',
              padding: '12px',
              borderRadius: '4px',
              overflow: 'auto',
            }}>
              {suggestion.details.sqlExample}
            </pre>
          </div>
        )}

        {suggestion.details.relatedQueries && suggestion.details.relatedQueries.length > 0 && (
          <ExpandableSection headerText="相关查询">
            <SpaceBetween size="s">
              {suggestion.details.relatedQueries.map((query, i) => (
                <code key={i} style={{ display: 'block', fontSize: '12px' }}>
                  {query}
                </code>
              ))}
            </SpaceBetween>
          </ExpandableSection>
        )}
      </SpaceBetween>
    </Container>
  );
}
