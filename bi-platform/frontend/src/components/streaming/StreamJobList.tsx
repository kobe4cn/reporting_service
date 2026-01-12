/**
 * 流作业列表组件
 * 展示流作业列表，支持筛选和排序
 */

import React, { useState, useCallback } from 'react';
import {
  Box,
  Button,
  Cards,
  Header,
  SpaceBetween,
  TextFilter,
  Pagination,
  Select,
  FormField,
  Grid,
  Alert,
  Spinner,
  Modal,
  Input,
} from '@cloudscape-design/components';
import type { SelectProps } from '@cloudscape-design/components';
import StreamJobCard from './StreamJobCard';
import type {
  StreamJob,
  StreamJobStatus,
  StreamJobHealth,
  StreamSourceType,
  StreamSinkType,
} from '@/types';
import { STREAM_SOURCE_TYPES, STREAM_SINK_TYPES } from '@/types/streaming';

export interface StreamJobListProps {
  jobs: StreamJob[];
  loading?: boolean;
  error?: Error | null;
  total?: number;
  page?: number;
  pageSize?: number;
  onPageChange?: (page: number) => void;
  onFilterChange?: (filters: StreamJobFilters) => void;
  onCreate?: () => void;
  onEdit?: (job: StreamJob) => void;
  onStart?: (job: StreamJob) => void;
  onStop?: (job: StreamJob) => void;
  onPause?: (job: StreamJob) => void;
  onResume?: (job: StreamJob) => void;
  onDelete?: (job: StreamJob) => void;
  onDuplicate?: (job: StreamJob) => void;
  onViewMetrics?: (job: StreamJob) => void;
  onRefresh?: () => void;
  actionLoading?: string | null;
}

export interface StreamJobFilters {
  search?: string;
  status?: StreamJobStatus;
  health?: StreamJobHealth;
  sourceType?: StreamSourceType;
  sinkType?: StreamSinkType;
}

// 状态选项
const STATUS_OPTIONS: SelectProps.Option[] = [
  { value: '', label: '全部状态' },
  { value: 'draft', label: '草稿' },
  { value: 'pending', label: '等待中' },
  { value: 'running', label: '运行中' },
  { value: 'paused', label: '已暂停' },
  { value: 'stopped', label: '已停止' },
  { value: 'failed', label: '失败' },
  { value: 'completed', label: '已完成' },
];

// 健康状态选项
const HEALTH_OPTIONS: SelectProps.Option[] = [
  { value: '', label: '全部健康状态' },
  { value: 'healthy', label: '健康' },
  { value: 'degraded', label: '降级' },
  { value: 'unhealthy', label: '不健康' },
  { value: 'unknown', label: '未知' },
];

// 源类型选项
const SOURCE_TYPE_OPTIONS: SelectProps.Option[] = [
  { value: '', label: '全部源类型' },
  ...STREAM_SOURCE_TYPES.map((t) => ({ value: t.type, label: t.name })),
];

// 目标类型选项
const SINK_TYPE_OPTIONS: SelectProps.Option[] = [
  { value: '', label: '全部目标类型' },
  ...STREAM_SINK_TYPES.map((t) => ({ value: t.type, label: t.name })),
];

export default function StreamJobList({
  jobs,
  loading = false,
  error = null,
  total = 0,
  page = 1,
  pageSize = 12,
  onPageChange,
  onFilterChange,
  onCreate,
  onEdit,
  onStart,
  onStop,
  onPause,
  onResume,
  onDelete,
  onDuplicate,
  onViewMetrics,
  onRefresh,
  actionLoading = null,
}: StreamJobListProps) {
  // 筛选状态
  const [filterText, setFilterText] = useState('');
  const [statusFilter, setStatusFilter] = useState<SelectProps.Option | null>(
    STATUS_OPTIONS[0]
  );
  const [healthFilter, setHealthFilter] = useState<SelectProps.Option | null>(
    HEALTH_OPTIONS[0]
  );
  const [sourceTypeFilter, setSourceTypeFilter] =
    useState<SelectProps.Option | null>(SOURCE_TYPE_OPTIONS[0]);
  const [sinkTypeFilter, setSinkTypeFilter] =
    useState<SelectProps.Option | null>(SINK_TYPE_OPTIONS[0]);

  // 删除确认
  const [deleteTarget, setDeleteTarget] = useState<StreamJob | null>(null);

  // 复制确认
  const [duplicateTarget, setDuplicateTarget] = useState<StreamJob | null>(null);
  const [duplicateName, setDuplicateName] = useState('');

  // 应用筛选
  const applyFilters = useCallback(() => {
    onFilterChange?.({
      search: filterText || undefined,
      status: (statusFilter?.value as StreamJobStatus) || undefined,
      health: (healthFilter?.value as StreamJobHealth) || undefined,
      sourceType: (sourceTypeFilter?.value as StreamSourceType) || undefined,
      sinkType: (sinkTypeFilter?.value as StreamSinkType) || undefined,
    });
  }, [
    filterText,
    statusFilter,
    healthFilter,
    sourceTypeFilter,
    sinkTypeFilter,
    onFilterChange,
  ]);

  // 处理删除
  const handleDeleteClick = useCallback((job: StreamJob) => {
    setDeleteTarget(job);
  }, []);

  const handleDeleteConfirm = useCallback(() => {
    if (deleteTarget) {
      onDelete?.(deleteTarget);
      setDeleteTarget(null);
    }
  }, [deleteTarget, onDelete]);

  // 处理复制
  const handleDuplicateClick = useCallback((job: StreamJob) => {
    setDuplicateTarget(job);
    setDuplicateName(`${job.name} (副本)`);
  }, []);

  const handleDuplicateConfirm = useCallback(() => {
    if (duplicateTarget) {
      onDuplicate?.({ ...duplicateTarget, name: duplicateName });
      setDuplicateTarget(null);
      setDuplicateName('');
    }
  }, [duplicateTarget, duplicateName, onDuplicate]);

  // 分页计算
  const totalPages = Math.ceil(total / pageSize);

  // 错误状态
  if (error) {
    return (
      <Alert type="error" header="加载失败">
        {error.message || '无法加载流作业列表'}
        <Box margin={{ top: 's' }}>
          <Button onClick={onRefresh}>重试</Button>
        </Box>
      </Alert>
    );
  }

  return (
    <SpaceBetween size="l">
      {/* 页面头部 */}
      <Header
        variant="h1"
        description="创建和管理实时流处理作业"
        actions={
          <SpaceBetween direction="horizontal" size="xs">
            <Button iconName="refresh" onClick={onRefresh} loading={loading}>
              刷新
            </Button>
            <Button variant="primary" onClick={onCreate}>
              创建流作业
            </Button>
          </SpaceBetween>
        }
        counter={`(${total})`}
      >
        流作业
      </Header>

      {/* 筛选区域 */}
      <Grid
        gridDefinition={[
          { colspan: { default: 12, s: 4 } },
          { colspan: { default: 6, s: 2 } },
          { colspan: { default: 6, s: 2 } },
          { colspan: { default: 6, s: 2 } },
          { colspan: { default: 6, s: 2 } },
        ]}
      >
        <TextFilter
          filteringText={filterText}
          filteringPlaceholder="搜索流作业..."
          onChange={({ detail }) => setFilterText(detail.filteringText)}
          onDelayedChange={applyFilters}
        />
        <FormField label="状态">
          <Select
            selectedOption={statusFilter}
            onChange={({ detail }) => {
              setStatusFilter(detail.selectedOption);
              setTimeout(applyFilters, 0);
            }}
            options={STATUS_OPTIONS}
          />
        </FormField>
        <FormField label="健康状态">
          <Select
            selectedOption={healthFilter}
            onChange={({ detail }) => {
              setHealthFilter(detail.selectedOption);
              setTimeout(applyFilters, 0);
            }}
            options={HEALTH_OPTIONS}
          />
        </FormField>
        <FormField label="源类型">
          <Select
            selectedOption={sourceTypeFilter}
            onChange={({ detail }) => {
              setSourceTypeFilter(detail.selectedOption);
              setTimeout(applyFilters, 0);
            }}
            options={SOURCE_TYPE_OPTIONS}
          />
        </FormField>
        <FormField label="目标类型">
          <Select
            selectedOption={sinkTypeFilter}
            onChange={({ detail }) => {
              setSinkTypeFilter(detail.selectedOption);
              setTimeout(applyFilters, 0);
            }}
            options={SINK_TYPE_OPTIONS}
          />
        </FormField>
      </Grid>

      {/* 加载状态 */}
      {loading && jobs.length === 0 && (
        <Box textAlign="center" padding="xxl">
          <Spinner size="large" />
          <Box margin={{ top: 's' }}>加载流作业列表...</Box>
        </Box>
      )}

      {/* 作业列表 */}
      {!loading || jobs.length > 0 ? (
        <Cards
          items={jobs}
          cardDefinition={{
            header: () => null,
            sections: [
              {
                id: 'card',
                content: (job) => (
                  <StreamJobCard
                    job={job}
                    onEdit={onEdit}
                    onStart={onStart}
                    onStop={onStop}
                    onPause={onPause}
                    onResume={onResume}
                    onDelete={handleDeleteClick}
                    onDuplicate={handleDuplicateClick}
                    onViewMetrics={onViewMetrics}
                    loading={actionLoading === job.id}
                  />
                ),
              },
            ],
          }}
          cardsPerRow={[{ cards: 1 }, { minWidth: 600, cards: 2 }]}
          empty={
            <Box textAlign="center" color="inherit" padding="l">
              <SpaceBetween size="m">
                <Box fontSize="display-l">
                  <span role="img" aria-label="stream">
                    /
                  </span>
                </Box>
                <b>暂无流作业</b>
                <Box color="text-body-secondary">
                  创建您的第一个流作业开始实时数据处理
                </Box>
                <Button onClick={onCreate}>创建流作业</Button>
              </SpaceBetween>
            </Box>
          }
        />
      ) : null}

      {/* 分页 */}
      {totalPages > 1 && (
        <Pagination
          currentPageIndex={page}
          pagesCount={totalPages}
          onChange={({ detail }) => onPageChange?.(detail.currentPageIndex)}
        />
      )}

      {/* 删除确认对话框 */}
      <Modal
        visible={!!deleteTarget}
        onDismiss={() => setDeleteTarget(null)}
        header="确认删除"
        footer={
          <SpaceBetween direction="horizontal" size="xs">
            <Button onClick={() => setDeleteTarget(null)}>取消</Button>
            <Button variant="primary" onClick={handleDeleteConfirm}>
              删除
            </Button>
          </SpaceBetween>
        }
      >
        <SpaceBetween size="m">
          <Box>
            确定要删除流作业 &quot;{deleteTarget?.name}&quot; 吗？此操作不可撤销。
          </Box>
          {(deleteTarget?.status === 'running' ||
            deleteTarget?.status === 'paused') && (
            <Alert type="warning">
              该作业当前正在运行或已暂停，删除前请先停止作业。
            </Alert>
          )}
        </SpaceBetween>
      </Modal>

      {/* 复制确认对话框 */}
      <Modal
        visible={!!duplicateTarget}
        onDismiss={() => {
          setDuplicateTarget(null);
          setDuplicateName('');
        }}
        header="复制流作业"
        footer={
          <SpaceBetween direction="horizontal" size="xs">
            <Button
              onClick={() => {
                setDuplicateTarget(null);
                setDuplicateName('');
              }}
            >
              取消
            </Button>
            <Button
              variant="primary"
              onClick={handleDuplicateConfirm}
              disabled={!duplicateName.trim()}
            >
              复制
            </Button>
          </SpaceBetween>
        }
      >
        <FormField label="新作业名称" description="为复制的作业设置一个新名称">
          <Input
            value={duplicateName}
            onChange={({ detail }) => setDuplicateName(detail.value)}
            placeholder="输入作业名称"
          />
        </FormField>
      </Modal>
    </SpaceBetween>
  );
}
