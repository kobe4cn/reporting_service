/**
 * 活动流组件
 * 显示活动日志列表，支持筛选和无限滚动
 */

import { useState, useCallback, useEffect, useRef } from 'react';
import {
  SpaceBetween,
  Box,
  Button,
  Header,
  Select,
  SelectProps,
  FormField,
  DateRangePicker,
  DateRangePickerProps,
  Spinner,
  Alert,
  Pagination,
  ColumnLayout,
  Toggle,
} from '@cloudscape-design/components';
import ActivityItem, {
  ActivityItemSkeleton,
  EmptyActivity,
} from './ActivityItem';
import type {
  ActivityItem as ActivityItemType,
  ActivityType,
  ShareableResourceType,
  ActivityListParams,
} from '@/services/collaboration.service';

// 活动类型选项
const ACTIVITY_TYPE_OPTIONS: SelectProps.Option[] = [
  { value: 'all', label: '全部活动' },
  { value: 'created', label: '创建' },
  { value: 'updated', label: '更新' },
  { value: 'deleted', label: '删除' },
  { value: 'published', label: '发布' },
  { value: 'shared', label: '分享' },
  { value: 'commented', label: '评论' },
  { value: 'exported', label: '导出' },
  { value: 'permission_changed', label: '权限变更' },
];

// 资源类型选项
const RESOURCE_TYPE_OPTIONS: SelectProps.Option[] = [
  { value: 'all', label: '全部资源' },
  { value: 'dashboard', label: '仪表板' },
  { value: 'report', label: '报表' },
  { value: 'dataset', label: '数据集' },
  { value: 'datasource', label: '数据源' },
];

export interface ActivityFeedProps {
  /** 活动列表 */
  activities: ActivityItemType[];
  /** 加载状态 */
  loading?: boolean;
  /** 加载更多状态 */
  loadingMore?: boolean;
  /** 错误信息 */
  error?: string | null;
  /** 是否还有更多 */
  hasMore?: boolean;
  /** 当前页码 */
  currentPage?: number;
  /** 总页数 */
  totalPages?: number;
  /** 加载更多回调 */
  onLoadMore?: () => void;
  /** 翻页回调 */
  onPageChange?: (page: number) => void;
  /** 筛选变更回调 */
  onFilterChange?: (params: ActivityListParams) => void;
  /** 刷新回调 */
  onRefresh?: () => void;
  /** 点击用户回调 */
  onUserClick?: (userId: string) => void;
  /** 点击资源回调 */
  onResourceClick?: (resourceType: ShareableResourceType, resourceId: string) => void;
  /** 特定资源的活动（不显示资源类型筛选） */
  resourceType?: ShareableResourceType;
  /** 特定资源 ID */
  resourceId?: string;
  /** 是否紧凑模式 */
  compact?: boolean;
  /** 是否显示筛选器 */
  showFilters?: boolean;
  /** 是否无限滚动模式 */
  infiniteScroll?: boolean;
  /** 标题 */
  title?: string;
}

/**
 * 活动流组件
 */
export default function ActivityFeed({
  activities,
  loading = false,
  loadingMore = false,
  error = null,
  hasMore = false,
  currentPage = 1,
  totalPages = 1,
  onLoadMore,
  onPageChange,
  onFilterChange,
  onRefresh,
  onUserClick,
  onResourceClick,
  resourceType,
  resourceId,
  compact = false,
  showFilters = true,
  infiniteScroll = false,
  title = '活动日志',
}: ActivityFeedProps) {
  // 筛选状态
  const [selectedType, setSelectedType] = useState<string>('all');
  const [selectedResourceType, setSelectedResourceType] = useState<string>(
    resourceType || 'all'
  );
  const [dateRange, setDateRange] = useState<DateRangePickerProps.Value | null>(null);
  const [showChanges, setShowChanges] = useState(true);
  const [timeFormat, setTimeFormat] = useState<'relative' | 'absolute'>('relative');

  // 无限滚动相关
  const containerRef = useRef<HTMLDivElement>(null);
  const observerRef = useRef<IntersectionObserver | null>(null);
  const loadMoreRef = useRef<HTMLDivElement>(null);

  // 设置无限滚动观察器
  useEffect(() => {
    if (!infiniteScroll || !onLoadMore) return;

    observerRef.current = new IntersectionObserver(
      (entries) => {
        if (entries[0].isIntersecting && hasMore && !loadingMore) {
          onLoadMore();
        }
      },
      { threshold: 0.1 }
    );

    if (loadMoreRef.current) {
      observerRef.current.observe(loadMoreRef.current);
    }

    return () => {
      observerRef.current?.disconnect();
    };
  }, [infiniteScroll, hasMore, loadingMore, onLoadMore]);

  // 处理筛选变更
  const handleFilterChange = useCallback(() => {
    if (!onFilterChange) return;

    const params: ActivityListParams = {};

    if (selectedType !== 'all') {
      params.types = [selectedType as ActivityType];
    }

    if (selectedResourceType !== 'all') {
      params.resourceType = selectedResourceType as ShareableResourceType;
    }

    if (resourceId) {
      params.resourceId = resourceId;
    }

    if (dateRange?.type === 'absolute') {
      params.startDate = dateRange.startDate;
      params.endDate = dateRange.endDate;
    }

    onFilterChange(params);
  }, [selectedType, selectedResourceType, dateRange, resourceId, onFilterChange]);

  // 当筛选条件变更时触发
  useEffect(() => {
    handleFilterChange();
  }, [selectedType, selectedResourceType, dateRange, handleFilterChange]);

  // 处理类型筛选变更
  const handleTypeChange = useCallback((type: string) => {
    setSelectedType(type);
  }, []);

  // 处理资源类型筛选变更
  const handleResourceTypeChange = useCallback((type: string) => {
    setSelectedResourceType(type);
  }, []);

  // 渲染活动列表
  const renderActivityList = () => {
    if (loading) {
      return (
        <SpaceBetween size="s">
          {[1, 2, 3, 4, 5].map((i) => (
            <ActivityItemSkeleton key={i} />
          ))}
        </SpaceBetween>
      );
    }

    if (error) {
      return (
        <Alert type="error" header="加载失败">
          {error}
          {onRefresh && (
            <Box margin={{ top: 's' }}>
              <Button onClick={onRefresh}>重试</Button>
            </Box>
          )}
        </Alert>
      );
    }

    if (activities.length === 0) {
      return <EmptyActivity message="暂无活动记录" />;
    }

    return (
      <SpaceBetween size={compact ? 'xs' : 's'}>
        {activities.map((activity) => (
          <ActivityItem
            key={activity.id}
            activity={activity}
            onUserClick={onUserClick}
            onResourceClick={onResourceClick}
            showChanges={showChanges}
            compact={compact}
            timeFormat={timeFormat}
          />
        ))}

        {/* 加载更多触发器 */}
        {infiniteScroll && hasMore && (
          <div ref={loadMoreRef} style={{ padding: '20px', textAlign: 'center' }}>
            {loadingMore ? (
              <Spinner />
            ) : (
              <Box color="text-body-secondary">向下滚动加载更多</Box>
            )}
          </div>
        )}
      </SpaceBetween>
    );
  };

  return (
    <div ref={containerRef}>
      <SpaceBetween size="l">
        {/* 头部 */}
        <Header
          variant="h2"
          description={`共 ${activities.length} 条活动记录`}
          actions={
            onRefresh && (
              <Button iconName="refresh" onClick={onRefresh} loading={loading}>
                刷新
              </Button>
            )
          }
        >
          {title}
        </Header>

        {/* 筛选器 */}
        {showFilters && (
          <ColumnLayout columns={4}>
            <FormField label="活动类型">
              <Select
                selectedOption={
                  ACTIVITY_TYPE_OPTIONS.find((opt) => opt.value === selectedType) || null
                }
                onChange={({ detail }) =>
                  handleTypeChange(detail.selectedOption.value || 'all')
                }
                options={ACTIVITY_TYPE_OPTIONS}
              />
            </FormField>

            {!resourceType && (
              <FormField label="资源类型">
                <Select
                  selectedOption={
                    RESOURCE_TYPE_OPTIONS.find(
                      (opt) => opt.value === selectedResourceType
                    ) || null
                  }
                  onChange={({ detail }) =>
                    handleResourceTypeChange(detail.selectedOption.value || 'all')
                  }
                  options={RESOURCE_TYPE_OPTIONS}
                />
              </FormField>
            )}

            <FormField label="时间范围">
              <DateRangePicker
                value={dateRange}
                onChange={({ detail }) => setDateRange(detail.value)}
                placeholder="选择时间范围"
                isValidRange={(range) => {
                  if (range?.type === 'absolute') {
                    const startDate = new Date(range.startDate);
                    const endDate = new Date(range.endDate);
                    if (startDate > endDate) {
                      return {
                        valid: false,
                        errorMessage: '开始日期必须早于结束日期',
                      };
                    }
                  }
                  return { valid: true };
                }}
                relativeOptions={[
                  {
                    key: 'today',
                    amount: 0,
                    unit: 'day',
                    type: 'relative',
                  },
                  {
                    key: 'yesterday',
                    amount: 1,
                    unit: 'day',
                    type: 'relative',
                  },
                  {
                    key: 'last-7-days',
                    amount: 7,
                    unit: 'day',
                    type: 'relative',
                  },
                  {
                    key: 'last-30-days',
                    amount: 30,
                    unit: 'day',
                    type: 'relative',
                  },
                ]}
                i18nStrings={{
                  todayAriaLabel: '今天',
                  nextMonthAriaLabel: '下月',
                  previousMonthAriaLabel: '上月',
                  customRelativeRangeDurationLabel: '持续时间',
                  customRelativeRangeDurationPlaceholder: '输入持续时间',
                  customRelativeRangeOptionLabel: '自定义范围',
                  customRelativeRangeOptionDescription: '设置自定义时间范围',
                  customRelativeRangeUnitLabel: '时间单位',
                  formatRelativeRange: (e) => {
                    const unit =
                      e.unit === 'day'
                        ? '天'
                        : e.unit === 'week'
                        ? '周'
                        : e.unit === 'month'
                        ? '月'
                        : '年';
                    return `过去 ${e.amount} ${unit}`;
                  },
                  formatUnit: (unit, value) =>
                    value === 1
                      ? unit === 'day'
                        ? '天'
                        : unit === 'week'
                        ? '周'
                        : unit === 'month'
                        ? '月'
                        : '年'
                      : unit === 'day'
                      ? '天'
                      : unit === 'week'
                      ? '周'
                      : unit === 'month'
                      ? '月'
                      : '年',
                  relativeModeTitle: '相对时间',
                  absoluteModeTitle: '绝对时间',
                  relativeRangeSelectionHeading: '选择范围',
                  startDateLabel: '开始日期',
                  endDateLabel: '结束日期',
                  startTimeLabel: '开始时间',
                  endTimeLabel: '结束时间',
                  clearButtonLabel: '清除',
                  cancelButtonLabel: '取消',
                  applyButtonLabel: '应用',
                }}
              />
            </FormField>

            <FormField label="显示选项">
              <SpaceBetween direction="horizontal" size="m">
                <Toggle
                  checked={showChanges}
                  onChange={({ detail }) => setShowChanges(detail.checked)}
                >
                  显示变更详情
                </Toggle>
                <Toggle
                  checked={timeFormat === 'absolute'}
                  onChange={({ detail }) =>
                    setTimeFormat(detail.checked ? 'absolute' : 'relative')
                  }
                >
                  绝对时间
                </Toggle>
              </SpaceBetween>
            </FormField>
          </ColumnLayout>
        )}

        {/* 活动列表 */}
        {renderActivityList()}

        {/* 分页（非无限滚动模式） */}
        {!infiniteScroll && totalPages > 1 && onPageChange && (
          <Pagination
            currentPageIndex={currentPage}
            pagesCount={totalPages}
            onChange={({ detail }) => onPageChange(detail.currentPageIndex)}
          />
        )}

        {/* 加载更多按钮（非无限滚动模式） */}
        {!infiniteScroll && hasMore && onLoadMore && (
          <Box textAlign="center">
            <Button onClick={onLoadMore} loading={loadingMore}>
              加载更多
            </Button>
          </Box>
        )}
      </SpaceBetween>
    </div>
  );
}

// 资源活动面板组件
export interface ResourceActivityPanelProps {
  resourceType: ShareableResourceType;
  resourceId: string;
  activities: ActivityItemType[];
  loading?: boolean;
  error?: string | null;
  onLoadMore?: () => void;
  hasMore?: boolean;
  loadingMore?: boolean;
  onUserClick?: (userId: string) => void;
  maxHeight?: number | string;
}

export function ResourceActivityPanel({
  resourceType,
  resourceId,
  activities,
  loading = false,
  error = null,
  onLoadMore,
  hasMore = false,
  loadingMore = false,
  onUserClick,
  maxHeight = 400,
}: ResourceActivityPanelProps) {
  return (
    <div style={{ maxHeight, overflow: 'auto' }}>
      <ActivityFeed
        activities={activities}
        loading={loading}
        error={error}
        resourceType={resourceType}
        resourceId={resourceId}
        onUserClick={onUserClick}
        onLoadMore={onLoadMore}
        hasMore={hasMore}
        loadingMore={loadingMore}
        compact
        showFilters={false}
        infiniteScroll
        title="最近活动"
      />
    </div>
  );
}

// 活动时间线组件
export interface ActivityTimelineProps {
  activities: ActivityItemType[];
  onUserClick?: (userId: string) => void;
  onResourceClick?: (resourceType: ShareableResourceType, resourceId: string) => void;
}

export function ActivityTimeline({
  activities,
  onUserClick,
  onResourceClick,
}: ActivityTimelineProps) {
  // 按日期分组
  const groupedActivities = activities.reduce((groups, activity) => {
    const date = new Date(activity.createdAt).toLocaleDateString('zh-CN');
    if (!groups[date]) {
      groups[date] = [];
    }
    groups[date].push(activity);
    return groups;
  }, {} as Record<string, ActivityItemType[]>);

  return (
    <SpaceBetween size="l">
      {Object.entries(groupedActivities).map(([date, items]) => (
        <div key={date}>
          <Box variant="h4" margin={{ bottom: 's' }}>
            {date}
          </Box>
          <div
            style={{
              borderLeft: '2px solid var(--color-border-divider-default)',
              paddingLeft: '20px',
            }}
          >
            <SpaceBetween size="s">
              {items.map((activity) => (
                <ActivityItem
                  key={activity.id}
                  activity={activity}
                  onUserClick={onUserClick}
                  onResourceClick={onResourceClick}
                  compact
                  timeFormat="absolute"
                />
              ))}
            </SpaceBetween>
          </div>
        </div>
      ))}
    </SpaceBetween>
  );
}
