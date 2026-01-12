/**
 * 质量检查结果组件
 * 展示数据质量检查的详细结果，包括通过/失败统计、问题记录和执行详情
 */

import { useState, useMemo } from 'react';
import {
  Table,
  Box,
  SpaceBetween,
  Button,
  Header,
  Pagination,
  StatusIndicator,
  Badge,
  Modal,
  ColumnLayout,
  Container,
  ExpandableSection,
  ProgressBar,
  Tabs,
  KeyValuePairs,
  Alert,
  Link,
  TextFilter,
  Select,
  DateRangePicker,
} from '@cloudscape-design/components';
import type { TableProps } from '@cloudscape-design/components';
import type {
  QualityCheckResult,
  CheckStatus,
  QualityRuleType,
  CheckResultDetail,
} from '@/types/dataQuality';
import {
  QUALITY_RULE_TYPE_META,
  CHECK_STATUS_LABELS,
} from '@/types/dataQuality';

export interface QualityCheckResultsProps {
  results: QualityCheckResult[];
  loading?: boolean;
  totalCount?: number;
  currentPage?: number;
  pageSize?: number;
  onPageChange?: (page: number) => void;
  onViewRule?: (ruleId: string) => void;
  onRerunCheck?: (resultId: string) => void;
  onExport?: (resultIds: string[]) => void;
  onFilterChange?: (filters: CheckResultFilters) => void;
}

export interface CheckResultFilters {
  keyword?: string;
  status?: CheckStatus;
  ruleType?: QualityRuleType;
  startDate?: string;
  endDate?: string;
}

/**
 * 检查状态指示器
 */
function CheckStatusIndicator({ status, score }: { status: CheckStatus; score: number }) {
  const statusConfig: Record<CheckStatus, { type: 'success' | 'error' | 'warning' | 'info' | 'stopped'; color: string }> = {
    passed: { type: 'success', color: '#037f0c' },
    failed: { type: 'error', color: '#d13212' },
    warning: { type: 'warning', color: '#ec7211' },
    error: { type: 'error', color: '#d13212' },
    skipped: { type: 'stopped', color: '#5f6b7a' },
  };

  const { type } = statusConfig[status];

  return (
    <SpaceBetween direction="horizontal" size="xs">
      <StatusIndicator type={type}>
        {CHECK_STATUS_LABELS[status]}
      </StatusIndicator>
      <Box fontWeight="bold">
        {score}分
      </Box>
    </SpaceBetween>
  );
}

/**
 * 规则类型徽章
 */
function RuleTypeBadge({ type }: { type: QualityRuleType }) {
  const meta = QUALITY_RULE_TYPE_META[type];
  return <Badge>{meta.label}</Badge>;
}

/**
 * 记录统计条
 */
function RecordStats({
  passedCount,
  failedCount,
  totalCount,
}: {
  passedCount: number;
  failedCount: number;
  totalCount: number;
}) {
  const passRate = totalCount > 0 ? (passedCount / totalCount) * 100 : 0;

  return (
    <SpaceBetween size="xxs">
      <ProgressBar
        value={passRate}
        additionalInfo={`${passedCount.toLocaleString()} / ${totalCount.toLocaleString()}`}
        status={passRate < 90 ? 'error' : undefined}
      />
      <Box fontSize="body-s" color="text-body-secondary">
        {failedCount.toLocaleString()} 条记录未通过
      </Box>
    </SpaceBetween>
  );
}

/**
 * 检查结果详情弹窗
 */
function ResultDetailModal({
  result,
  visible,
  onClose,
  onRerun,
}: {
  result: QualityCheckResult | null;
  visible: boolean;
  onClose: () => void;
  onRerun?: () => void;
}) {
  if (!result) return null;

  const meta = QUALITY_RULE_TYPE_META[result.ruleType];
  const passRate = result.totalCount > 0 ? (result.passedCount / result.totalCount) * 100 : 0;

  return (
    <Modal
      visible={visible}
      onDismiss={onClose}
      size="large"
      header={
        <SpaceBetween direction="horizontal" size="xs">
          <span>检查结果详情</span>
          <CheckStatusIndicator status={result.status} score={result.score} />
        </SpaceBetween>
      }
      footer={
        <Box float="right">
          <SpaceBetween direction="horizontal" size="xs">
            {onRerun && (
              <Button onClick={onRerun} iconName="refresh">
                重新执行
              </Button>
            )}
            <Button variant="primary" onClick={onClose}>
              关闭
            </Button>
          </SpaceBetween>
        </Box>
      }
    >
      <SpaceBetween size="l">
        {/* 基本信息 */}
        <Container header={<Header variant="h3">基本信息</Header>}>
          <KeyValuePairs
            columns={3}
            items={[
              { label: '规则名称', value: result.ruleName },
              { label: '规则类型', value: <RuleTypeBadge type={result.ruleType} /> },
              { label: '数据集', value: result.datasetName },
              { label: '检查时间', value: new Date(result.checkedAt).toLocaleString('zh-CN') },
              { label: '执行耗时', value: `${result.executionTimeMs.toLocaleString()} ms` },
              { label: '质量分数', value: <Box fontWeight="bold">{result.score}/100</Box> },
            ]}
          />
        </Container>

        {/* 统计数据 */}
        <Container header={<Header variant="h3">统计数据</Header>}>
          <ColumnLayout columns={4}>
            <Box textAlign="center" padding="s">
              <Box fontSize="display-l" fontWeight="bold">
                {result.totalCount.toLocaleString()}
              </Box>
              <Box color="text-body-secondary">总记录数</Box>
            </Box>
            <Box textAlign="center" padding="s">
              <Box fontSize="display-l" fontWeight="bold" color="text-status-success">
                {result.passedCount.toLocaleString()}
              </Box>
              <Box color="text-body-secondary">通过</Box>
            </Box>
            <Box textAlign="center" padding="s">
              <Box fontSize="display-l" fontWeight="bold" color="text-status-error">
                {result.failedCount.toLocaleString()}
              </Box>
              <Box color="text-body-secondary">失败</Box>
            </Box>
            <Box textAlign="center" padding="s">
              <Box fontSize="display-l" fontWeight="bold">
                {passRate.toFixed(1)}%
              </Box>
              <Box color="text-body-secondary">通过率</Box>
            </Box>
          </ColumnLayout>
        </Container>

        {/* 错误信息 */}
        {result.errorMessage && (
          <Alert type="error" header="执行错误">
            {result.errorMessage}
          </Alert>
        )}

        {/* 问题详情 */}
        {result.details && result.details.length > 0 && (
          <Container header={<Header variant="h3">问题详情</Header>}>
            <Tabs
              tabs={[
                {
                  id: 'summary',
                  label: '汇总',
                  content: (
                    <Table
                      items={result.details}
                      columnDefinitions={[
                        {
                          id: 'field',
                          header: '字段',
                          cell: (item) => item.field || '--',
                        },
                        {
                          id: 'errorMessage',
                          header: '问题描述',
                          cell: (item) => item.errorMessage || '--',
                        },
                        {
                          id: 'affectedCount',
                          header: '影响记录数',
                          cell: (item) => item.affectedCount.toLocaleString(),
                        },
                        {
                          id: 'expected',
                          header: '期望值',
                          cell: (item) => String(item.expectedValue ?? '--'),
                        },
                        {
                          id: 'actual',
                          header: '实际值',
                          cell: (item) => String(item.actualValue ?? '--'),
                        },
                      ]}
                      variant="embedded"
                    />
                  ),
                },
                {
                  id: 'samples',
                  label: '样本数据',
                  content: (
                    <Box>
                      {result.details[0]?.sampleRecords ? (
                        <Table
                          items={result.details[0].sampleRecords}
                          columnDefinitions={
                            Object.keys(result.details[0].sampleRecords[0] || {}).map((key) => ({
                              id: key,
                              header: key,
                              cell: (item: Record<string, unknown>) => String(item[key] ?? ''),
                            }))
                          }
                          variant="embedded"
                        />
                      ) : (
                        <Box color="text-body-secondary" textAlign="center" padding="l">
                          无样本数据
                        </Box>
                      )}
                    </Box>
                  ),
                },
              ]}
            />
          </Container>
        )}
      </SpaceBetween>
    </Modal>
  );
}

/**
 * 状态选项
 */
const STATUS_OPTIONS = [
  { label: '全部', value: '' },
  { label: '通过', value: 'passed' },
  { label: '失败', value: 'failed' },
  { label: '警告', value: 'warning' },
  { label: '错误', value: 'error' },
  { label: '跳过', value: 'skipped' },
];

/**
 * 规则类型选项
 */
const RULE_TYPE_OPTIONS = [
  { label: '全部', value: '' },
  ...Object.values(QUALITY_RULE_TYPE_META).map((meta) => ({
    label: meta.label,
    value: meta.type,
  })),
];

/**
 * 质量检查结果主组件
 */
export default function QualityCheckResults({
  results,
  loading = false,
  totalCount = 0,
  currentPage = 1,
  pageSize = 20,
  onPageChange,
  onViewRule,
  onRerunCheck,
  onExport,
  onFilterChange,
}: QualityCheckResultsProps) {
  // 选中项
  const [selectedItems, setSelectedItems] = useState<QualityCheckResult[]>([]);

  // 详情弹窗
  const [detailModalVisible, setDetailModalVisible] = useState(false);
  const [selectedResult, setSelectedResult] = useState<QualityCheckResult | null>(null);

  // 筛选状态
  const [filterText, setFilterText] = useState('');
  const [selectedStatus, setSelectedStatus] = useState<{ label: string; value: string } | null>(null);
  const [selectedRuleType, setSelectedRuleType] = useState<{ label: string; value: string } | null>(null);

  // 查看详情
  const handleViewDetail = (result: QualityCheckResult) => {
    setSelectedResult(result);
    setDetailModalVisible(true);
  };

  // 表格列定义
  const columnDefinitions: TableProps<QualityCheckResult>['columnDefinitions'] = useMemo(
    () => [
      {
        id: 'ruleName',
        header: '规则名称',
        cell: (item) => (
          <Link
            onFollow={(e) => {
              e.preventDefault();
              onViewRule?.(item.ruleId);
            }}
          >
            {item.ruleName}
          </Link>
        ),
        sortingField: 'ruleName',
        width: 200,
      },
      {
        id: 'ruleType',
        header: '规则类型',
        cell: (item) => <RuleTypeBadge type={item.ruleType} />,
        sortingField: 'ruleType',
        width: 100,
      },
      {
        id: 'status',
        header: '状态',
        cell: (item) => <CheckStatusIndicator status={item.status} score={item.score} />,
        sortingField: 'status',
        width: 120,
      },
      {
        id: 'records',
        header: '记录统计',
        cell: (item) => (
          <RecordStats
            passedCount={item.passedCount}
            failedCount={item.failedCount}
            totalCount={item.totalCount}
          />
        ),
        width: 200,
      },
      {
        id: 'dataset',
        header: '数据集',
        cell: (item) => item.datasetName,
        sortingField: 'datasetName',
        width: 150,
      },
      {
        id: 'checkedAt',
        header: '检查时间',
        cell: (item) => new Date(item.checkedAt).toLocaleString('zh-CN'),
        sortingField: 'checkedAt',
        width: 160,
      },
      {
        id: 'executionTime',
        header: '耗时',
        cell: (item) => `${item.executionTimeMs.toLocaleString()} ms`,
        sortingField: 'executionTimeMs',
        width: 100,
      },
      {
        id: 'actions',
        header: '操作',
        cell: (item) => (
          <SpaceBetween direction="horizontal" size="xs">
            <Button
              variant="inline-link"
              onClick={() => handleViewDetail(item)}
            >
              详情
            </Button>
            {onRerunCheck && (
              <Button
                variant="inline-icon"
                iconName="refresh"
                onClick={() => onRerunCheck(item.id)}
              />
            )}
          </SpaceBetween>
        ),
        width: 120,
      },
    ],
    [onViewRule, onRerunCheck]
  );

  // 统计摘要
  const summary = useMemo(() => {
    const passed = results.filter((r) => r.status === 'passed').length;
    const failed = results.filter((r) => r.status === 'failed').length;
    const warning = results.filter((r) => r.status === 'warning').length;
    const avgScore = results.length > 0
      ? Math.round(results.reduce((sum, r) => sum + r.score, 0) / results.length)
      : 0;

    return { passed, failed, warning, avgScore };
  }, [results]);

  return (
    <SpaceBetween size="l">
      {/* 统计摘要 */}
      <Container>
        <ColumnLayout columns={4}>
          <Box textAlign="center" padding="s">
            <Box fontSize="heading-xl" fontWeight="bold">
              {results.length}
            </Box>
            <Box color="text-body-secondary">检查总数</Box>
          </Box>
          <Box textAlign="center" padding="s">
            <Box fontSize="heading-xl" fontWeight="bold" color="text-status-success">
              {summary.passed}
            </Box>
            <Box color="text-body-secondary">通过</Box>
          </Box>
          <Box textAlign="center" padding="s">
            <Box fontSize="heading-xl" fontWeight="bold" color="text-status-error">
              {summary.failed}
            </Box>
            <Box color="text-body-secondary">失败</Box>
          </Box>
          <Box textAlign="center" padding="s">
            <Box fontSize="heading-xl" fontWeight="bold">
              {summary.avgScore}
            </Box>
            <Box color="text-body-secondary">平均分</Box>
          </Box>
        </ColumnLayout>
      </Container>

      {/* 结果列表 */}
      <Table
        loading={loading}
        loadingText="加载检查结果..."
        items={results}
        columnDefinitions={columnDefinitions}
        selectionType="multi"
        selectedItems={selectedItems}
        onSelectionChange={({ detail }) => setSelectedItems(detail.selectedItems)}
        trackBy="id"
        empty={
          <Box textAlign="center" padding="xl" color="text-body-secondary">
            <SpaceBetween size="m">
              <Box fontWeight="bold">暂无检查结果</Box>
              <Box>执行质量规则检查后，结果将在此显示</Box>
            </SpaceBetween>
          </Box>
        }
        header={
          <Header
            counter={`(${totalCount})`}
            actions={
              <SpaceBetween direction="horizontal" size="xs">
                {selectedItems.length > 0 && onExport && (
                  <Button onClick={() => onExport(selectedItems.map((i) => i.id))}>
                    导出选中
                  </Button>
                )}
              </SpaceBetween>
            }
          >
            检查结果
          </Header>
        }
        filter={
          <SpaceBetween direction="horizontal" size="xs">
            <TextFilter
              filteringText={filterText}
              filteringPlaceholder="搜索规则名称..."
              onChange={({ detail }) => setFilterText(detail.filteringText)}
            />
            <Select
              selectedOption={selectedStatus}
              onChange={({ detail }) => {
                setSelectedStatus(detail.selectedOption as { label: string; value: string });
                onFilterChange?.({
                  status: detail.selectedOption.value as CheckStatus | undefined,
                });
              }}
              options={STATUS_OPTIONS}
              placeholder="状态"
            />
            <Select
              selectedOption={selectedRuleType}
              onChange={({ detail }) => {
                setSelectedRuleType(detail.selectedOption as { label: string; value: string });
                onFilterChange?.({
                  ruleType: detail.selectedOption.value as QualityRuleType | undefined,
                });
              }}
              options={RULE_TYPE_OPTIONS}
              placeholder="规则类型"
            />
          </SpaceBetween>
        }
        pagination={
          <Pagination
            currentPageIndex={currentPage}
            pagesCount={Math.ceil(totalCount / pageSize)}
            onChange={({ detail }) => onPageChange?.(detail.currentPageIndex)}
          />
        }
        stickyHeader
        stripedRows
        variant="container"
      />

      {/* 详情弹窗 */}
      <ResultDetailModal
        result={selectedResult}
        visible={detailModalVisible}
        onClose={() => setDetailModalVisible(false)}
        onRerun={
          selectedResult && onRerunCheck
            ? () => {
                onRerunCheck(selectedResult.id);
                setDetailModalVisible(false);
              }
            : undefined
        }
      />
    </SpaceBetween>
  );
}
