/**
 * 数据资产列表组件
 * 支持列表视图和卡片视图两种展示模式
 */

import React, { useState } from 'react';
import {
  Box,
  Table,
  Pagination,
  Badge,
  Link,
  SpaceBetween,
  Icon,
  StatusIndicator,
  ButtonGroup,
  Button,
  Header,
  CollectionPreferences,
  TextFilter,
} from '@cloudscape-design/components';
import type { DataAssetSummary, DataAssetType, DataClassification } from '@/types';
import { DataAssetCard } from './DataAssetCard';

export interface DataAssetListProps {
  assets: DataAssetSummary[];
  loading?: boolean;
  totalCount: number;
  currentPage: number;
  pageSize: number;
  onPageChange: (page: number) => void;
  onPageSizeChange?: (size: number) => void;
  onAssetClick?: (asset: DataAssetSummary) => void;
  onTagClick?: (tagId: string) => void;
  selectedAssetId?: string;
  showViewToggle?: boolean;
  defaultViewMode?: 'list' | 'card';
  emptyMessage?: string;
  filterText?: string;
  onFilterChange?: (text: string) => void;
}

/**
 * 获取资产类型中文名称
 */
const getAssetTypeName = (type: DataAssetType): string => {
  const nameMap: Record<DataAssetType, string> = {
    table: '表',
    column: '列',
    dataset: '数据集',
    dashboard: '仪表板',
    report: '报表',
  };
  return nameMap[type];
};

/**
 * 获取分类级别颜色
 */
const getClassificationColor = (
  classification: DataClassification
): 'blue' | 'green' | 'red' | 'grey' => {
  const colorMap: Record<DataClassification, 'blue' | 'green' | 'red' | 'grey'> = {
    public: 'green',
    internal: 'blue',
    confidential: 'red',
    restricted: 'red',
  };
  return colorMap[classification];
};

/**
 * 获取分类级别中文名称
 */
const getClassificationName = (classification: DataClassification): string => {
  const nameMap: Record<DataClassification, string> = {
    public: '公开',
    internal: '内部',
    confidential: '机密',
    restricted: '限制',
  };
  return nameMap[classification];
};

/**
 * 获取质量评分状态
 */
const getQualityStatus = (
  score: number
): 'success' | 'warning' | 'error' => {
  if (score >= 80) return 'success';
  if (score >= 60) return 'warning';
  return 'error';
};

/**
 * 数据资产列表组件
 */
export const DataAssetList: React.FC<DataAssetListProps> = ({
  assets,
  loading = false,
  totalCount,
  currentPage,
  pageSize,
  onPageChange,
  onPageSizeChange,
  onAssetClick,
  onTagClick,
  selectedAssetId,
  showViewToggle = true,
  defaultViewMode = 'list',
  emptyMessage = '暂无数据资产',
  filterText = '',
  onFilterChange,
}) => {
  const [viewMode, setViewMode] = useState<'list' | 'card'>(defaultViewMode);
  const [preferences, setPreferences] = useState({
    pageSize,
    visibleContent: ['type', 'classification', 'owner', 'quality', 'updated'],
  });

  const totalPages = Math.ceil(totalCount / pageSize);

  // 表格列定义
  const columnDefinitions = [
    {
      id: 'name',
      header: '名称',
      cell: (item: DataAssetSummary) => (
        <SpaceBetween size="xxs">
          <Link
            href={`/governance/assets/${item.id}`}
            onFollow={(e) => {
              if (onAssetClick) {
                e.preventDefault();
                onAssetClick(item);
              }
            }}
          >
            {item.displayName || item.name}
          </Link>
          <Box fontSize="body-s" color="text-body-secondary">
            {item.path}
          </Box>
        </SpaceBetween>
      ),
      sortingField: 'name',
      width: 250,
    },
    {
      id: 'type',
      header: '类型',
      cell: (item: DataAssetSummary) => (
        <Badge color="blue">{getAssetTypeName(item.type)}</Badge>
      ),
      sortingField: 'type',
      width: 100,
    },
    {
      id: 'description',
      header: '描述',
      cell: (item: DataAssetSummary) => (
        <div
          style={{
            overflow: 'hidden',
            textOverflow: 'ellipsis',
            whiteSpace: 'nowrap',
            maxWidth: '200px',
          }}
          title={item.description}
        >
          <Box fontSize="body-s" color="text-body-secondary">
            {item.description || '-'}
          </Box>
        </div>
      ),
      width: 200,
    },
    {
      id: 'classification',
      header: '分类',
      cell: (item: DataAssetSummary) => (
        <Badge color={getClassificationColor(item.classification)}>
          {getClassificationName(item.classification)}
        </Badge>
      ),
      sortingField: 'classification',
      width: 80,
    },
    {
      id: 'tags',
      header: '标签',
      cell: (item: DataAssetSummary) => (
        <SpaceBetween direction="horizontal" size="xxs">
          {item.tags.slice(0, 2).map((tag) => (
            <span
              key={tag.id}
              onClick={() => onTagClick?.(tag.id)}
              style={{ cursor: onTagClick ? 'pointer' : 'default' }}
            >
              <Badge color="grey">
                {tag.name}
              </Badge>
            </span>
          ))}
          {item.tags.length > 2 && (
            <Badge color="grey">+{item.tags.length - 2}</Badge>
          )}
        </SpaceBetween>
      ),
      width: 150,
    },
    {
      id: 'owner',
      header: '所有者',
      cell: (item: DataAssetSummary) => (
        <Box fontSize="body-s">
          <Icon name="user-profile" /> {item.owner.name}
        </Box>
      ),
      sortingField: 'owner',
      width: 120,
    },
    {
      id: 'quality',
      header: '质量',
      cell: (item: DataAssetSummary) => (
        <StatusIndicator type={getQualityStatus(item.qualityScore)}>
          {item.qualityScore}%
        </StatusIndicator>
      ),
      sortingField: 'qualityScore',
      width: 80,
    },
    {
      id: 'updated',
      header: '更新时间',
      cell: (item: DataAssetSummary) => (
        <Box fontSize="body-s">
          {new Date(item.lastUpdated).toLocaleDateString('zh-CN')}
        </Box>
      ),
      sortingField: 'lastUpdated',
      width: 100,
    },
    {
      id: 'actions',
      header: '操作',
      cell: (item: DataAssetSummary) => (
        <SpaceBetween direction="horizontal" size="xs">
          <Link
            href={`/governance/assets/${item.id}?tab=lineage`}
            fontSize="body-s"
          >
            血缘
          </Link>
          <Link
            href={`/governance/assets/${item.id}?tab=quality`}
            fontSize="body-s"
          >
            质量
          </Link>
        </SpaceBetween>
      ),
      width: 100,
    },
  ];

  // 卡片视图
  const renderCardView = () => (
    <Box>
      <div
        style={{
          display: 'grid',
          gridTemplateColumns: 'repeat(auto-fill, minmax(350px, 1fr))',
          gap: '16px',
        }}
      >
        {assets.map((asset) => (
          <DataAssetCard
            key={asset.id}
            asset={asset}
            onClick={onAssetClick}
            onTagClick={onTagClick}
            selected={asset.id === selectedAssetId}
          />
        ))}
      </div>
      {assets.length === 0 && !loading && (
        <div style={{ textAlign: 'center' }}>
          <Box padding="xl" color="text-body-secondary">
            <SpaceBetween size="m">
              <Icon name="search" size="large" />
              <Box variant="h4">{emptyMessage}</Box>
            </SpaceBetween>
          </Box>
        </div>
      )}
    </Box>
  );

  // 列表视图
  const renderListView = () => (
    <Table
      columnDefinitions={columnDefinitions}
      items={assets}
      loading={loading}
      loadingText="加载中..."
      selectionType="single"
      selectedItems={assets.filter((a) => a.id === selectedAssetId)}
      onSelectionChange={({ detail }) => {
        if (detail.selectedItems.length > 0) {
          onAssetClick?.(detail.selectedItems[0]);
        }
      }}
      trackBy="id"
      variant="container"
      stickyHeader
      stripedRows
      wrapLines
      empty={
        <div style={{ textAlign: 'center' }}>
          <Box padding="l" color="inherit">
            <SpaceBetween size="m">
              <b>{emptyMessage}</b>
              <Box color="text-body-secondary">
                尝试调整筛选条件或搜索关键词
              </Box>
            </SpaceBetween>
          </Box>
        </div>
      }
      preferences={
        <CollectionPreferences
          title="偏好设置"
          confirmLabel="确认"
          cancelLabel="取消"
          preferences={preferences}
          onConfirm={({ detail }) => {
            setPreferences(detail as any);
            if (detail.pageSize && onPageSizeChange) {
              onPageSizeChange(detail.pageSize);
            }
          }}
          pageSizePreference={{
            title: '每页显示',
            options: [
              { value: 10, label: '10 条' },
              { value: 20, label: '20 条' },
              { value: 50, label: '50 条' },
            ],
          }}
          visibleContentPreference={{
            title: '显示列',
            options: [
              {
                label: '资产属性',
                options: [
                  { id: 'type', label: '类型' },
                  { id: 'classification', label: '分类' },
                  { id: 'tags', label: '标签' },
                  { id: 'owner', label: '所有者' },
                  { id: 'quality', label: '质量' },
                  { id: 'updated', label: '更新时间' },
                ],
              },
            ],
          }}
        />
      }
    />
  );

  return (
    <SpaceBetween size="m">
      {/* 工具栏 */}
      <Box>
        <SpaceBetween direction="horizontal" size="m">
          {/* 搜索过滤 */}
          {onFilterChange && (
            <div style={{ minWidth: '300px' }}>
              <TextFilter
                filteringText={filterText}
                filteringPlaceholder="搜索资产名称或描述..."
                onChange={({ detail }) => onFilterChange(detail.filteringText)}
              />
            </div>
          )}

          {/* 视图切换 */}
          {showViewToggle && (
            <ButtonGroup
              variant="icon"
              items={[
                {
                  type: 'icon-toggle-button',
                  id: 'list',
                  iconName: 'view-horizontal',
                  text: '列表视图',
                  pressed: viewMode === 'list',
                },
                {
                  type: 'icon-toggle-button',
                  id: 'card',
                  iconName: 'view-vertical',
                  text: '卡片视图',
                  pressed: viewMode === 'card',
                },
              ]}
              onItemClick={({ detail }) => {
                setViewMode(detail.id as 'list' | 'card');
              }}
            />
          )}

          {/* 总数显示 */}
          <Box color="text-body-secondary" fontSize="body-s">
            共 {totalCount} 条结果
          </Box>
        </SpaceBetween>
      </Box>

      {/* 内容区 */}
      {viewMode === 'list' ? renderListView() : renderCardView()}

      {/* 分页 */}
      {totalPages > 1 && (
        <Box float="right">
          <Pagination
            currentPageIndex={currentPage}
            pagesCount={totalPages}
            onChange={({ detail }) => onPageChange(detail.currentPageIndex)}
            ariaLabels={{
              nextPageLabel: '下一页',
              previousPageLabel: '上一页',
              pageLabel: (pageNumber) => `第 ${pageNumber} 页`,
            }}
          />
        </Box>
      )}
    </SpaceBetween>
  );
};

export default DataAssetList;
