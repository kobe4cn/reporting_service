/**
 * 质量规则列表组件
 * 展示和管理数据质量规则，支持筛选、排序、批量操作
 */

import { useState, useCallback, useMemo } from 'react';
import {
  Table,
  Box,
  SpaceBetween,
  Button,
  Header,
  Pagination,
  CollectionPreferences,
  TextFilter,
  Select,
  Badge,
  StatusIndicator,
  ButtonDropdown,
  Modal,
  Alert,
  Toggle,
  FormField,
  Multiselect,
  DateRangePicker,
} from '@cloudscape-design/components';
import type { TableProps } from '@cloudscape-design/components';
import type {
  QualityRule,
  QualityRuleType,
  RuleStatus,
  RuleSeverity,
  CheckStatus,
} from '@/types/dataQuality';
import {
  QUALITY_RULE_TYPE_META,
  SEVERITY_LABELS,
  CHECK_STATUS_LABELS,
} from '@/types/dataQuality';

export interface QualityRuleListProps {
  rules: QualityRule[];
  loading?: boolean;
  totalCount?: number;
  currentPage?: number;
  pageSize?: number;
  onPageChange?: (page: number) => void;
  onPageSizeChange?: (pageSize: number) => void;
  onCreateRule?: () => void;
  onEditRule?: (rule: QualityRule) => void;
  onDeleteRule?: (rule: QualityRule) => void;
  onRunRule?: (rule: QualityRule) => void;
  onToggleStatus?: (rule: QualityRule, enabled: boolean) => void;
  onBatchDelete?: (rules: QualityRule[]) => void;
  onBatchRun?: (rules: QualityRule[]) => void;
  onFilterChange?: (filters: RuleListFilters) => void;
}

export interface RuleListFilters {
  keyword?: string;
  types?: QualityRuleType[];
  status?: RuleStatus;
  severity?: RuleSeverity;
  datasetId?: string;
}

/**
 * 获取规则类型徽章
 */
function RuleTypeBadge({ type }: { type: QualityRuleType }) {
  const meta = QUALITY_RULE_TYPE_META[type];
  return (
    <Badge color={getTypeColor(type)}>
      {meta.label}
    </Badge>
  );
}

/**
 * 根据规则类型获取颜色
 */
function getTypeColor(type: QualityRuleType): 'blue' | 'green' | 'grey' | 'red' {
  const colorMap: Record<QualityRuleType, 'blue' | 'green' | 'grey' | 'red'> = {
    completeness: 'blue',
    uniqueness: 'green',
    validity: 'grey',
    consistency: 'blue',
    timeliness: 'grey',
    accuracy: 'red',
  };
  return colorMap[type];
}

/**
 * 获取严重级别徽章
 */
function SeverityBadge({ severity }: { severity: RuleSeverity }) {
  const colorMap: Record<RuleSeverity, 'red' | 'grey' | 'blue' | 'green'> = {
    critical: 'red',
    high: 'red',
    medium: 'grey',
    low: 'blue',
  };
  return <Badge color={colorMap[severity]}>{SEVERITY_LABELS[severity]}</Badge>;
}

/**
 * 规则状态指示器
 */
function RuleStatusIndicator({ status }: { status: RuleStatus }) {
  const config: Record<RuleStatus, { type: 'success' | 'warning' | 'stopped'; label: string }> = {
    enabled: { type: 'success', label: '已启用' },
    disabled: { type: 'stopped', label: '已禁用' },
    draft: { type: 'warning', label: '草稿' },
  };
  const { type, label } = config[status];
  return <StatusIndicator type={type}>{label}</StatusIndicator>;
}

/**
 * 最近检查结果指示器
 */
function LastCheckIndicator({ result }: { result?: QualityRule['lastCheckResult'] }) {
  if (!result) {
    return <Box color="text-body-secondary">--</Box>;
  }

  const statusConfig: Record<CheckStatus, { type: 'success' | 'error' | 'warning' | 'info' | 'stopped' }> = {
    passed: { type: 'success' },
    failed: { type: 'error' },
    warning: { type: 'warning' },
    error: { type: 'error' },
    skipped: { type: 'stopped' },
  };

  return (
    <SpaceBetween direction="horizontal" size="xs">
      <StatusIndicator type={statusConfig[result.status].type}>
        {result.score}分
      </StatusIndicator>
    </SpaceBetween>
  );
}

/**
 * 规则类型选项
 */
const RULE_TYPE_OPTIONS = Object.values(QUALITY_RULE_TYPE_META).map((meta) => ({
  label: meta.label,
  value: meta.type,
  description: meta.description,
}));

/**
 * 严重级别选项
 */
const SEVERITY_OPTIONS = Object.entries(SEVERITY_LABELS).map(([value, label]) => ({
  label,
  value,
}));

/**
 * 状态选项
 */
const STATUS_OPTIONS = [
  { label: '已启用', value: 'enabled' },
  { label: '已禁用', value: 'disabled' },
  { label: '草稿', value: 'draft' },
];

export default function QualityRuleList({
  rules,
  loading = false,
  totalCount = 0,
  currentPage = 1,
  pageSize = 20,
  onPageChange,
  onPageSizeChange,
  onCreateRule,
  onEditRule,
  onDeleteRule,
  onRunRule,
  onToggleStatus,
  onBatchDelete,
  onBatchRun,
  onFilterChange,
}: QualityRuleListProps) {
  // 选中项
  const [selectedItems, setSelectedItems] = useState<QualityRule[]>([]);

  // 筛选状态
  const [filterText, setFilterText] = useState('');
  const [selectedTypes, setSelectedTypes] = useState<{ label: string; value: string }[]>([]);
  const [selectedStatus, setSelectedStatus] = useState<{ label: string; value: string } | null>(null);
  const [selectedSeverity, setSelectedSeverity] = useState<{ label: string; value: string } | null>(null);

  // 删除确认对话框
  const [deleteModalVisible, setDeleteModalVisible] = useState(false);
  const [ruleToDelete, setRuleToDelete] = useState<QualityRule | null>(null);
  const [deleteLoading, setDeleteLoading] = useState(false);

  // 表格偏好设置
  const [preferences, setPreferences] = useState({
    pageSize: pageSize,
    visibleContent: ['name', 'type', 'severity', 'status', 'dataset', 'lastCheck', 'actions'],
  });

  // 处理筛选变化
  const handleFilterChange = useCallback(() => {
    onFilterChange?.({
      keyword: filterText || undefined,
      types: selectedTypes.length > 0 ? selectedTypes.map((t) => t.value as QualityRuleType) : undefined,
      status: selectedStatus?.value as RuleStatus | undefined,
      severity: selectedSeverity?.value as RuleSeverity | undefined,
    });
  }, [filterText, selectedTypes, selectedStatus, selectedSeverity, onFilterChange]);

  // 表格列定义
  const columnDefinitions: TableProps<QualityRule>['columnDefinitions'] = useMemo(
    () => [
      {
        id: 'name',
        header: '规则名称',
        cell: (item) => (
          <SpaceBetween size="xxs">
            <Box fontWeight="bold">{item.name}</Box>
            {item.description && (
              <Box color="text-body-secondary" fontSize="body-s">
                {item.description}
              </Box>
            )}
          </SpaceBetween>
        ),
        sortingField: 'name',
        width: 250,
      },
      {
        id: 'type',
        header: '类型',
        cell: (item) => <RuleTypeBadge type={item.type} />,
        sortingField: 'type',
        width: 100,
      },
      {
        id: 'severity',
        header: '严重级别',
        cell: (item) => <SeverityBadge severity={item.severity} />,
        sortingField: 'severity',
        width: 100,
      },
      {
        id: 'status',
        header: '状态',
        cell: (item) => <RuleStatusIndicator status={item.status} />,
        sortingField: 'status',
        width: 100,
      },
      {
        id: 'dataset',
        header: '数据集',
        cell: (item) => item.datasetName || '--',
        sortingField: 'datasetName',
        width: 150,
      },
      {
        id: 'threshold',
        header: '阈值',
        cell: (item) => `${item.threshold}%`,
        sortingField: 'threshold',
        width: 80,
      },
      {
        id: 'lastCheck',
        header: '最近检查',
        cell: (item) => (
          <SpaceBetween size="xxs">
            <LastCheckIndicator result={item.lastCheckResult} />
            {item.lastCheckAt && (
              <Box color="text-body-secondary" fontSize="body-s">
                {new Date(item.lastCheckAt).toLocaleString('zh-CN')}
              </Box>
            )}
          </SpaceBetween>
        ),
        width: 150,
      },
      {
        id: 'actions',
        header: '操作',
        cell: (item) => (
          <SpaceBetween direction="horizontal" size="xs">
            {onRunRule && (
              <Button
                variant="inline-icon"
                iconName="play"
                onClick={() => onRunRule(item)}
                disabled={item.status === 'disabled'}
              />
            )}
            {onEditRule && (
              <Button
                variant="inline-icon"
                iconName="edit"
                onClick={() => onEditRule(item)}
              />
            )}
            {onToggleStatus && (
              <Toggle
                checked={item.status === 'enabled'}
                onChange={({ detail }) => onToggleStatus(item, detail.checked)}
              />
            )}
            <ButtonDropdown
              variant="inline-icon"
              items={[
                { id: 'duplicate', text: '复制规则' },
                { id: 'export', text: '导出' },
                { id: 'divider', text: '-' },
                { id: 'delete', text: '删除', disabled: item.status === 'enabled' },
              ]}
              onItemClick={({ detail }) => {
                if (detail.id === 'delete') {
                  setRuleToDelete(item);
                  setDeleteModalVisible(true);
                }
              }}
            />
          </SpaceBetween>
        ),
        width: 150,
      },
    ],
    [onRunRule, onEditRule, onToggleStatus]
  );

  // 处理删除确认
  const handleConfirmDelete = async () => {
    if (!ruleToDelete) return;

    setDeleteLoading(true);
    try {
      await onDeleteRule?.(ruleToDelete);
      setDeleteModalVisible(false);
      setRuleToDelete(null);
    } finally {
      setDeleteLoading(false);
    }
  };

  // 批量操作项
  const batchActions = useMemo(
    () => [
      {
        id: 'run',
        text: '执行检查',
        disabled: selectedItems.length === 0 || selectedItems.some((r) => r.status === 'disabled'),
      },
      {
        id: 'enable',
        text: '批量启用',
        disabled: selectedItems.length === 0,
      },
      {
        id: 'disable',
        text: '批量禁用',
        disabled: selectedItems.length === 0,
      },
      {
        id: 'delete',
        text: '批量删除',
        disabled: selectedItems.length === 0 || selectedItems.some((r) => r.status === 'enabled'),
      },
    ],
    [selectedItems]
  );

  return (
    <SpaceBetween size="l">
      <Table
        loading={loading}
        loadingText="加载规则列表..."
        items={rules}
        columnDefinitions={columnDefinitions}
        selectionType="multi"
        selectedItems={selectedItems}
        onSelectionChange={({ detail }) => setSelectedItems(detail.selectedItems)}
        trackBy="id"
        empty={
          <Box textAlign="center" padding="xl" color="text-body-secondary">
            <SpaceBetween size="m">
              <Box fontWeight="bold">暂无质量规则</Box>
              <Box>开始创建您的第一个数据质量规则</Box>
              {onCreateRule && (
                <Button onClick={onCreateRule}>创建规则</Button>
              )}
            </SpaceBetween>
          </Box>
        }
        header={
          <Header
            counter={`(${totalCount})`}
            actions={
              <SpaceBetween direction="horizontal" size="xs">
                {selectedItems.length > 0 && (
                  <ButtonDropdown
                    items={batchActions}
                    onItemClick={({ detail }) => {
                      if (detail.id === 'run') {
                        onBatchRun?.(selectedItems);
                      } else if (detail.id === 'delete') {
                        onBatchDelete?.(selectedItems);
                      }
                    }}
                  >
                    批量操作
                  </ButtonDropdown>
                )}
                {onCreateRule && (
                  <Button variant="primary" onClick={onCreateRule}>
                    创建规则
                  </Button>
                )}
              </SpaceBetween>
            }
          >
            质量规则
          </Header>
        }
        filter={
          <SpaceBetween direction="horizontal" size="xs">
            <TextFilter
              filteringText={filterText}
              filteringPlaceholder="搜索规则..."
              onChange={({ detail }) => setFilterText(detail.filteringText)}
              onDelayedChange={handleFilterChange}
            />
            <Multiselect
              selectedOptions={selectedTypes}
              onChange={({ detail }) => {
                setSelectedTypes(detail.selectedOptions as { label: string; value: string }[]);
                handleFilterChange();
              }}
              options={RULE_TYPE_OPTIONS}
              placeholder="规则类型"
              expandToViewport
            />
            <Select
              selectedOption={selectedSeverity}
              onChange={({ detail }) => {
                setSelectedSeverity(detail.selectedOption as { label: string; value: string });
                handleFilterChange();
              }}
              options={SEVERITY_OPTIONS}
              placeholder="严重级别"
            />
            <Select
              selectedOption={selectedStatus}
              onChange={({ detail }) => {
                setSelectedStatus(detail.selectedOption as { label: string; value: string });
                handleFilterChange();
              }}
              options={STATUS_OPTIONS}
              placeholder="状态"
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
        preferences={
          <CollectionPreferences
            title="偏好设置"
            confirmLabel="确认"
            cancelLabel="取消"
            preferences={preferences}
            onConfirm={({ detail }) => {
              setPreferences(detail as typeof preferences);
              if (detail.pageSize !== pageSize) {
                onPageSizeChange?.(detail.pageSize || 20);
              }
            }}
            pageSizePreference={{
              title: '每页条数',
              options: [
                { value: 10, label: '10' },
                { value: 20, label: '20' },
                { value: 50, label: '50' },
                { value: 100, label: '100' },
              ],
            }}
            visibleContentPreference={{
              title: '显示列',
              options: [
                {
                  label: '规则属性',
                  options: [
                    { id: 'name', label: '规则名称' },
                    { id: 'type', label: '类型' },
                    { id: 'severity', label: '严重级别' },
                    { id: 'status', label: '状态' },
                    { id: 'dataset', label: '数据集' },
                    { id: 'threshold', label: '阈值' },
                    { id: 'lastCheck', label: '最近检查' },
                    { id: 'actions', label: '操作' },
                  ],
                },
              ],
            }}
          />
        }
        stickyHeader
        stripedRows
        variant="container"
      />

      {/* 删除确认对话框 */}
      <Modal
        visible={deleteModalVisible}
        onDismiss={() => setDeleteModalVisible(false)}
        header="确认删除"
        footer={
          <Box float="right">
            <SpaceBetween direction="horizontal" size="xs">
              <Button variant="link" onClick={() => setDeleteModalVisible(false)}>
                取消
              </Button>
              <Button
                variant="primary"
                onClick={handleConfirmDelete}
                loading={deleteLoading}
              >
                确认删除
              </Button>
            </SpaceBetween>
          </Box>
        }
      >
        <SpaceBetween size="m">
          <Box>
            确定要删除规则 <strong>{ruleToDelete?.name}</strong> 吗？
          </Box>
          <Alert type="warning">
            删除规则后，相关的检查历史记录将会保留，但无法再执行该规则。此操作不可撤销。
          </Alert>
        </SpaceBetween>
      </Modal>
    </SpaceBetween>
  );
}
