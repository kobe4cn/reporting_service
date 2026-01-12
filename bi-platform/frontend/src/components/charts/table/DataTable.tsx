/**
 * 数据表格组件
 * 基于 Cloudscape Table 封装
 */

import React, { useMemo, useState } from 'react';
import {
  Table,
  Box,
  Pagination,
  TextFilter,
  Header,
  SpaceBetween,
  Button,
  CollectionPreferences,
} from '@cloudscape-design/components';
import type { TableProps as CloudscapeTableProps } from '@cloudscape-design/components';
import { formatNumber, formatDate } from '@/utils';

export interface DataTableColumn {
  id: string;
  header: string;
  width?: number;
  minWidth?: number;
  sortable?: boolean;
  type?: 'string' | 'number' | 'date' | 'boolean';
  format?: string;
  align?: 'left' | 'center' | 'right';
  render?: (value: unknown, row: Record<string, unknown>) => React.ReactNode;
}

export interface DataTableProps {
  columns: DataTableColumn[];
  data: Record<string, unknown>[];
  loading?: boolean;
  error?: string | null;
  title?: string;
  description?: string;
  pageSize?: number;
  totalCount?: number;
  currentPage?: number;
  onPageChange?: (page: number) => void;
  onSort?: (sortingColumn: string, sortingDescending: boolean) => void;
  onRowClick?: (row: Record<string, unknown>) => void;
  selectionType?: 'single' | 'multi';
  selectedItems?: Record<string, unknown>[];
  onSelectionChange?: (items: Record<string, unknown>[]) => void;
  onExport?: () => void;
  onRefresh?: () => void;
  filterable?: boolean;
  filterText?: string;
  onFilterChange?: (text: string) => void;
  stickyHeader?: boolean;
  stripedRows?: boolean;
  wrapLines?: boolean;
  resizableColumns?: boolean;
  empty?: React.ReactNode;
}

/**
 * 数据表格组件
 */
export const DataTable: React.FC<DataTableProps> = ({
  columns,
  data,
  loading = false,
  error = null,
  title,
  description,
  pageSize = 10,
  totalCount,
  currentPage = 1,
  onPageChange,
  onSort,
  onRowClick,
  selectionType,
  selectedItems = [],
  onSelectionChange,
  onExport,
  onRefresh,
  filterable = true,
  filterText = '',
  onFilterChange,
  stickyHeader = true,
  stripedRows = true,
  wrapLines = false,
  resizableColumns = true,
  empty,
}) => {
  const [localFilterText, setLocalFilterText] = useState(filterText);
  const [sortingColumn, setSortingColumn] = useState<string | null>(null);
  const [sortingDescending, setSortingDescending] = useState(false);
  const [preferences, setPreferences] = useState({
    pageSize,
    wrapLines,
    stripedRows,
    visibleContent: columns.map((c) => c.id),
  });

  // 转换列定义
  const tableColumns: CloudscapeTableProps.ColumnDefinition<Record<string, unknown>>[] = useMemo(
    () =>
      columns.map((col) => ({
        id: col.id,
        header: col.header,
        width: col.width,
        minWidth: col.minWidth ?? 100,
        sortingField: col.sortable !== false ? col.id : undefined,
        cell: (item: Record<string, unknown>) => {
          const value = item[col.id];

          if (col.render) {
            return col.render(value, item);
          }

          if (value === null || value === undefined) {
            return <Box color="text-status-inactive">-</Box>;
          }

          switch (col.type) {
            case 'number':
              return (
                <Box textAlign={col.align ?? 'right'}>
                  {formatNumber(value as number, { maximumFractionDigits: col.format ? parseInt(col.format, 10) : 2 })}
                </Box>
              );
            case 'date':
              return formatDate(value as string | Date, col.format ?? 'YYYY-MM-DD');
            case 'boolean':
              return value ? '是' : '否';
            default:
              return String(value);
          }
        },
      })),
    [columns]
  );

  // 本地过滤
  const filteredData = useMemo(() => {
    if (!localFilterText || onFilterChange) {
      return data;
    }

    const lowerFilter = localFilterText.toLowerCase();
    return data.filter((row) =>
      columns.some((col) => {
        const value = row[col.id];
        if (value === null || value === undefined) return false;
        return String(value).toLowerCase().includes(lowerFilter);
      })
    );
  }, [data, localFilterText, columns, onFilterChange]);

  // 本地排序
  const sortedData = useMemo(() => {
    if (!sortingColumn || onSort) {
      return filteredData;
    }

    return [...filteredData].sort((a, b) => {
      const aVal = a[sortingColumn];
      const bVal = b[sortingColumn];

      if (aVal === null || aVal === undefined) return 1;
      if (bVal === null || bVal === undefined) return -1;

      let comparison = 0;
      if (typeof aVal === 'number' && typeof bVal === 'number') {
        comparison = aVal - bVal;
      } else {
        comparison = String(aVal).localeCompare(String(bVal));
      }

      return sortingDescending ? -comparison : comparison;
    });
  }, [filteredData, sortingColumn, sortingDescending, onSort]);

  // 本地分页
  const paginatedData = useMemo(() => {
    if (onPageChange) {
      return sortedData;
    }

    const start = (currentPage - 1) * preferences.pageSize;
    return sortedData.slice(start, start + preferences.pageSize);
  }, [sortedData, currentPage, preferences.pageSize, onPageChange]);

  // 计算总页数
  const totalPages = Math.ceil(
    (totalCount ?? filteredData.length) / preferences.pageSize
  );

  // 处理排序
  const handleSort = (event: {
    detail: { sortingColumn: { sortingField?: string }; isDescending?: boolean };
  }) => {
    const field = event.detail.sortingColumn.sortingField;
    if (!field) return;

    const isDesc = event.detail.isDescending ?? false;
    setSortingColumn(field);
    setSortingDescending(isDesc);

    if (onSort) {
      onSort(field, isDesc);
    }
  };

  // 处理过滤
  const handleFilterChange = (text: string) => {
    setLocalFilterText(text);
    if (onFilterChange) {
      onFilterChange(text);
    }
  };

  // Error 状态
  if (error) {
    return (
      <Box padding="l" textAlign="center" color="text-status-error">
        <SpaceBetween size="m">
          <Box>加载失败: {error}</Box>
          {onRefresh && (
            <Button onClick={onRefresh} iconName="refresh">
              重试
            </Button>
          )}
        </SpaceBetween>
      </Box>
    );
  }

  return (
    <Table
      columnDefinitions={tableColumns}
      items={paginatedData}
      loading={loading}
      loadingText="加载中..."
      stickyHeader={stickyHeader}
      stripedRows={preferences.stripedRows}
      wrapLines={preferences.wrapLines}
      resizableColumns={resizableColumns}
      sortingColumn={
        sortingColumn
          ? { sortingField: sortingColumn }
          : undefined
      }
      sortingDescending={sortingDescending}
      onSortingChange={handleSort}
      selectionType={selectionType}
      selectedItems={selectedItems}
      onSelectionChange={(e) => onSelectionChange?.(e.detail.selectedItems)}
      onRowClick={onRowClick ? (e) => onRowClick(e.detail.item) : undefined}
      trackBy="id"
      header={
        title || onExport || onRefresh ? (
          <Header
            variant="h2"
            description={description}
            actions={
              <SpaceBetween direction="horizontal" size="xs">
                {onRefresh && (
                  <Button iconName="refresh" onClick={onRefresh}>
                    刷新
                  </Button>
                )}
                {onExport && (
                  <Button iconName="download" onClick={onExport}>
                    导出
                  </Button>
                )}
              </SpaceBetween>
            }
          >
            {title}
          </Header>
        ) : undefined
      }
      filter={
        filterable ? (
          <TextFilter
            filteringText={localFilterText}
            filteringPlaceholder="搜索..."
            onChange={(e) => handleFilterChange(e.detail.filteringText)}
          />
        ) : undefined
      }
      pagination={
        totalPages > 1 ? (
          <Pagination
            currentPageIndex={currentPage}
            pagesCount={totalPages}
            onChange={(e) => {
              const newPage = e.detail.currentPageIndex;
              if (onPageChange) {
                onPageChange(newPage);
              }
            }}
          />
        ) : undefined
      }
      preferences={
        <CollectionPreferences
          title="偏好设置"
          confirmLabel="确认"
          cancelLabel="取消"
          preferences={preferences}
          onConfirm={(e) => setPreferences(e.detail as typeof preferences)}
          pageSizePreference={{
            title: '每页行数',
            options: [
              { value: 10, label: '10 行' },
              { value: 25, label: '25 行' },
              { value: 50, label: '50 行' },
              { value: 100, label: '100 行' },
            ],
          }}
          wrapLinesPreference={{
            label: '自动换行',
            description: '是否在单元格内自动换行显示内容',
          }}
          stripedRowsPreference={{
            label: '条纹行',
            description: '使用交替的背景色',
          }}
          visibleContentPreference={{
            title: '可见列',
            options: [
              {
                label: '列',
                options: columns.map((col) => ({
                  id: col.id,
                  label: col.header,
                })),
              },
            ],
          }}
        />
      }
      empty={
        empty ?? (
          <Box textAlign="center" color="inherit">
            <b>暂无数据</b>
            <Box padding={{ bottom: 's' }} variant="p" color="inherit">
              没有找到匹配的数据
            </Box>
          </Box>
        )
      }
    />
  );
};

export default DataTable;
