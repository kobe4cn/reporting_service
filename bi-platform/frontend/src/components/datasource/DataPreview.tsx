/**
 * 数据预览组件
 * 展示数据源或数据集的数据预览
 */

import React, { useState, useEffect, useMemo, useCallback } from 'react';
import {
  Box,
  Button,
  SpaceBetween,
  Table,
  Pagination,
  TextFilter,
  Header,
  Container,
  StatusIndicator,
  Select,
  FormField,
  ColumnLayout,
  Badge,
  Popover,
  Icon,
  Modal,
  Input,
  Spinner,
} from '@cloudscape-design/components';

// 列信息
export interface ColumnInfo {
  name: string;
  type: string;
  nullable: boolean;
  primaryKey?: boolean;
  foreignKey?: string;
  comment?: string;
  statistics?: ColumnStatistics;
}

// 列统计信息
export interface ColumnStatistics {
  nullCount: number;
  distinctCount: number;
  minValue?: string | number;
  maxValue?: string | number;
  avgValue?: number;
  sampleValues?: string[];
}

// 预览请求
export interface PreviewRequest {
  limit?: number;
  offset?: number;
  columns?: string[];
  filter?: string;
  orderBy?: { column: string; direction: 'asc' | 'desc' };
}

// 预览响应
export interface PreviewResponse {
  columns: ColumnInfo[];
  rows: Record<string, unknown>[];
  totalRows: number;
  executionTimeMs: number;
  truncated: boolean;
}

export interface DataPreviewProps {
  /** 数据源/表名称 */
  sourceName: string;
  /** 表名称（如果是表预览） */
  tableName?: string;
  /** 加载预览数据 */
  onLoadPreview: (request: PreviewRequest) => Promise<PreviewResponse>;
  /** 刷新回调 */
  onRefresh?: () => void;
  /** 初始列数限制 */
  initialColumnLimit?: number;
  /** 初始行数限制 */
  initialRowLimit?: number;
  /** 是否显示统计信息 */
  showStatistics?: boolean;
  /** 是否允许 SQL 过滤 */
  allowFilter?: boolean;
  /** 紧凑模式 */
  compact?: boolean;
}

export function DataPreview({
  sourceName,
  tableName,
  onLoadPreview,
  onRefresh,
  initialColumnLimit = 50,
  initialRowLimit = 100,
  showStatistics = true,
  allowFilter = true,
  compact = false,
}: DataPreviewProps) {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [data, setData] = useState<PreviewResponse | null>(null);

  // 分页状态
  const [currentPage, setCurrentPage] = useState(1);
  const [pageSize, setPageSize] = useState(initialRowLimit);

  // 过滤和排序
  const [filterText, setFilterText] = useState('');
  const [sqlFilter, setSqlFilter] = useState('');
  const [sortColumn, setSortColumn] = useState<string | null>(null);
  const [sortDirection, setSortDirection] = useState<'asc' | 'desc'>('asc');

  // 列选择
  const [selectedColumns, setSelectedColumns] = useState<string[]>([]);
  const [showColumnSelector, setShowColumnSelector] = useState(false);

  // 统计面板
  const [selectedStatColumn, setSelectedStatColumn] = useState<ColumnInfo | null>(null);

  // 加载数据
  const loadData = useCallback(async () => {
    setLoading(true);
    setError(null);

    try {
      const request: PreviewRequest = {
        limit: pageSize,
        offset: (currentPage - 1) * pageSize,
        columns: selectedColumns.length > 0 ? selectedColumns : undefined,
        filter: sqlFilter || undefined,
        orderBy: sortColumn
          ? { column: sortColumn, direction: sortDirection }
          : undefined,
      };

      const response = await onLoadPreview(request);
      setData(response);

      // 如果没有选择列，使用返回的所有列
      if (selectedColumns.length === 0 && response.columns.length > 0) {
        setSelectedColumns(response.columns.slice(0, initialColumnLimit).map(c => c.name));
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : '加载数据失败');
    } finally {
      setLoading(false);
    }
  }, [
    onLoadPreview,
    currentPage,
    pageSize,
    selectedColumns,
    sqlFilter,
    sortColumn,
    sortDirection,
    initialColumnLimit,
  ]);

  // 初始加载
  useEffect(() => {
    loadData();
  }, [loadData]);

  // 处理排序
  const handleSort = useCallback((column: string) => {
    if (sortColumn === column) {
      setSortDirection(prev => (prev === 'asc' ? 'desc' : 'asc'));
    } else {
      setSortColumn(column);
      setSortDirection('asc');
    }
    setCurrentPage(1);
  }, [sortColumn]);

  // 处理刷新
  const handleRefresh = useCallback(() => {
    onRefresh?.();
    loadData();
  }, [onRefresh, loadData]);

  // 过滤数据（本地过滤）
  const filteredRows = useMemo(() => {
    if (!data || !filterText) return data?.rows || [];

    const lowerFilter = filterText.toLowerCase();
    return data.rows.filter(row =>
      Object.values(row).some(val =>
        String(val).toLowerCase().includes(lowerFilter)
      )
    );
  }, [data, filterText]);

  // 列定义
  const columnDefinitions = useMemo(() => {
    if (!data) return [];

    return data.columns
      .filter(col => selectedColumns.length === 0 || selectedColumns.includes(col.name))
      .map(col => ({
        id: col.name,
        header: (
          <SpaceBetween direction="horizontal" size="xxs">
            <span>{col.name}</span>
            {col.primaryKey && (
              <Icon name="key" variant="subtle" />
            )}
            {showStatistics && (
              <Button
                variant="icon"
                iconName="status-info"
                onClick={(e) => {
                  e.stopPropagation();
                  setSelectedStatColumn(col);
                }}
                ariaLabel="查看统计"
              />
            )}
          </SpaceBetween>
        ),
        sortingField: col.name,
        cell: (item: Record<string, unknown>) => {
          const value = item[col.name];
          return <CellRenderer value={value} type={col.type} />;
        },
        minWidth: 100,
      }));
  }, [data, selectedColumns, showStatistics]);

  // 格式化数据类型
  const formatDataType = (type: string) => {
    const typeColors: Record<string, 'blue' | 'green' | 'grey' | 'red'> = {
      string: 'blue',
      varchar: 'blue',
      text: 'blue',
      integer: 'green',
      int: 'green',
      bigint: 'green',
      float: 'green',
      double: 'green',
      decimal: 'green',
      boolean: 'grey',
      bool: 'grey',
      date: 'red',
      datetime: 'red',
      timestamp: 'red',
    };

    const lowerType = type.toLowerCase();
    const color = Object.entries(typeColors).find(([key]) =>
      lowerType.includes(key)
    )?.[1] || 'grey';

    return <Badge color={color}>{type}</Badge>;
  };

  // 紧凑模式
  if (compact) {
    return (
      <Box>
        {loading && (
          <Box textAlign="center" padding="l">
            <Spinner /> 加载中...
          </Box>
        )}
        {error && (
          <StatusIndicator type="error">{error}</StatusIndicator>
        )}
        {data && (
          <Table
            items={filteredRows.slice(0, 10)}
            columnDefinitions={columnDefinitions.slice(0, 5)}
            variant="embedded"
            stripedRows
          />
        )}
      </Box>
    );
  }

  return (
    <Container
      header={
        <Header
          variant="h2"
          counter={data ? `(${data.totalRows.toLocaleString()} 行)` : undefined}
          actions={
            <SpaceBetween direction="horizontal" size="xs">
              <Button onClick={() => setShowColumnSelector(true)} iconName="settings">
                列选择
              </Button>
              <Button onClick={handleRefresh} iconName="refresh" loading={loading}>
                刷新
              </Button>
            </SpaceBetween>
          }
          description={
            data && (
              <SpaceBetween direction="horizontal" size="xs">
                <Box variant="small">
                  执行时间: {data.executionTimeMs}ms
                </Box>
                {data.truncated && (
                  <Badge color="red">数据已截断</Badge>
                )}
              </SpaceBetween>
            )
          }
        >
          {tableName || sourceName} 数据预览
        </Header>
      }
    >
      <SpaceBetween size="m">
        {/* 过滤工具栏 */}
        <ColumnLayout columns={allowFilter ? 2 : 1}>
          <TextFilter
            filteringText={filterText}
            onChange={({ detail }) => setFilterText(detail.filteringText)}
            filteringPlaceholder="搜索数据..."
          />
          {allowFilter && (
            <FormField label="SQL WHERE 条件">
              <Input
                value={sqlFilter}
                onChange={({ detail }) => setSqlFilter(detail.value)}
                placeholder="例如: column_name > 100"
                onKeyDown={(e) => {
                  if (e.detail.key === 'Enter') {
                    setCurrentPage(1);
                    loadData();
                  }
                }}
              />
            </FormField>
          )}
        </ColumnLayout>

        {/* 错误显示 */}
        {error && (
          <StatusIndicator type="error">{error}</StatusIndicator>
        )}

        {/* 数据表格 */}
        <Table
          items={filteredRows}
          columnDefinitions={columnDefinitions}
          loading={loading}
          loadingText="加载数据中..."
          sortingColumn={sortColumn ? { sortingField: sortColumn } : undefined}
          sortingDescending={sortDirection === 'desc'}
          onSortingChange={({ detail }) => {
            if (detail.sortingColumn?.sortingField) {
              handleSort(detail.sortingColumn.sortingField);
            }
          }}
          stripedRows
          stickyHeader
          variant="full-page"
          empty={
            <Box textAlign="center" color="text-body-secondary" padding="l">
              无数据
            </Box>
          }
          pagination={
            <Pagination
              currentPageIndex={currentPage}
              pagesCount={Math.ceil((data?.totalRows || 0) / pageSize)}
              onChange={({ detail }) => setCurrentPage(detail.currentPageIndex)}
            />
          }
          preferences={
            <Select
              selectedOption={{ value: String(pageSize), label: `${pageSize} 行/页` }}
              onChange={({ detail }) => {
                setPageSize(Number(detail.selectedOption.value));
                setCurrentPage(1);
              }}
              options={[
                { value: '25', label: '25 行/页' },
                { value: '50', label: '50 行/页' },
                { value: '100', label: '100 行/页' },
                { value: '200', label: '200 行/页' },
              ]}
            />
          }
        />

        {/* 列信息摘要 */}
        {data && (
          <ColumnLayout columns={4} variant="text-grid">
            <div>
              <Box variant="awsui-key-label">总列数</Box>
              <Box>{data.columns.length}</Box>
            </div>
            <div>
              <Box variant="awsui-key-label">显示列数</Box>
              <Box>{selectedColumns.length || data.columns.length}</Box>
            </div>
            <div>
              <Box variant="awsui-key-label">总行数</Box>
              <Box>{data.totalRows.toLocaleString()}</Box>
            </div>
            <div>
              <Box variant="awsui-key-label">显示行数</Box>
              <Box>{filteredRows.length}</Box>
            </div>
          </ColumnLayout>
        )}
      </SpaceBetween>

      {/* 列选择模态框 */}
      <ColumnSelectorModal
        visible={showColumnSelector}
        onDismiss={() => setShowColumnSelector(false)}
        columns={data?.columns || []}
        selectedColumns={selectedColumns}
        onSelect={setSelectedColumns}
        formatDataType={formatDataType}
      />

      {/* 列统计模态框 */}
      {selectedStatColumn && (
        <ColumnStatisticsModal
          column={selectedStatColumn}
          onDismiss={() => setSelectedStatColumn(null)}
          formatDataType={formatDataType}
        />
      )}
    </Container>
  );
}

/**
 * 单元格渲染器
 */
interface CellRendererProps {
  value: unknown;
  type: string;
}

function CellRenderer({ value, type }: CellRendererProps) {
  if (value === null || value === undefined) {
    return <Box color="text-status-inactive"><span style={{ fontStyle: 'italic' }}>NULL</span></Box>;
  }

  const lowerType = type.toLowerCase();

  // 布尔值
  if (lowerType.includes('bool')) {
    return (
      <StatusIndicator type={value ? 'success' : 'stopped'}>
        {String(value)}
      </StatusIndicator>
    );
  }

  // 日期时间
  if (lowerType.includes('date') || lowerType.includes('time')) {
    try {
      const date = new Date(String(value));
      if (!isNaN(date.getTime())) {
        return <Box>{date.toLocaleString()}</Box>;
      }
    } catch {
      // 使用原始值
    }
  }

  // JSON 对象
  if (typeof value === 'object') {
    return (
      <Popover
        content={
          <pre style={{ fontSize: '12px', maxWidth: '400px', overflow: 'auto' }}>
            {JSON.stringify(value, null, 2)}
          </pre>
        }
        header="JSON 数据"
      >
        <Box color="text-body-secondary">[对象]</Box>
      </Popover>
    );
  }

  // 长文本
  const strValue = String(value);
  if (strValue.length > 100) {
    return (
      <Popover content={<Box>{strValue}</Box>} header="完整内容">
        <Box>{strValue.slice(0, 100)}...</Box>
      </Popover>
    );
  }

  return <Box>{strValue}</Box>;
}

/**
 * 列选择模态框
 */
interface ColumnSelectorModalProps {
  visible: boolean;
  onDismiss: () => void;
  columns: ColumnInfo[];
  selectedColumns: string[];
  onSelect: (columns: string[]) => void;
  formatDataType: (type: string) => React.ReactNode;
}

function ColumnSelectorModal({
  visible,
  onDismiss,
  columns,
  selectedColumns,
  onSelect,
  formatDataType,
}: ColumnSelectorModalProps) {
  const [tempSelected, setTempSelected] = useState<Set<string>>(new Set(selectedColumns));

  useEffect(() => {
    setTempSelected(new Set(selectedColumns));
  }, [selectedColumns]);

  const handleToggle = (name: string) => {
    const newSet = new Set(tempSelected);
    if (newSet.has(name)) {
      newSet.delete(name);
    } else {
      newSet.add(name);
    }
    setTempSelected(newSet);
  };

  const handleSelectAll = () => {
    setTempSelected(new Set(columns.map(c => c.name)));
  };

  const handleClearAll = () => {
    setTempSelected(new Set());
  };

  const handleApply = () => {
    onSelect(Array.from(tempSelected));
    onDismiss();
  };

  return (
    <Modal
      visible={visible}
      onDismiss={onDismiss}
      header="选择显示列"
      size="medium"
      footer={
        <Box float="right">
          <SpaceBetween direction="horizontal" size="xs">
            <Button onClick={onDismiss}>取消</Button>
            <Button variant="primary" onClick={handleApply}>
              应用
            </Button>
          </SpaceBetween>
        </Box>
      }
    >
      <SpaceBetween size="m">
        <SpaceBetween direction="horizontal" size="xs">
          <Button onClick={handleSelectAll} variant="link">全选</Button>
          <Button onClick={handleClearAll} variant="link">清除</Button>
          <Box color="text-body-secondary">
            已选择 {tempSelected.size} / {columns.length} 列
          </Box>
        </SpaceBetween>

        <Box>
          {columns.map(col => (
            <Box
              key={col.name}
              padding={{ vertical: 'xxs' }}
              variant="div"
            >
              <SpaceBetween direction="horizontal" size="s">
                <input
                  type="checkbox"
                  checked={tempSelected.has(col.name)}
                  onChange={() => handleToggle(col.name)}
                />
                <Box fontWeight={col.primaryKey ? 'bold' : 'normal'}>
                  {col.name}
                </Box>
                {formatDataType(col.type)}
                {col.nullable && (
                  <Box color="text-body-secondary" variant="small">
                    可为空
                  </Box>
                )}
              </SpaceBetween>
            </Box>
          ))}
        </Box>
      </SpaceBetween>
    </Modal>
  );
}

/**
 * 列统计模态框
 */
interface ColumnStatisticsModalProps {
  column: ColumnInfo;
  onDismiss: () => void;
  formatDataType: (type: string) => React.ReactNode;
}

function ColumnStatisticsModal({
  column,
  onDismiss,
  formatDataType,
}: ColumnStatisticsModalProps) {
  const stats = column.statistics;

  return (
    <Modal
      visible={true}
      onDismiss={onDismiss}
      header={`列统计: ${column.name}`}
      size="medium"
    >
      <SpaceBetween size="l">
        <ColumnLayout columns={2} variant="text-grid">
          <div>
            <Box variant="awsui-key-label">列名</Box>
            <Box fontWeight="bold">{column.name}</Box>
          </div>
          <div>
            <Box variant="awsui-key-label">数据类型</Box>
            {formatDataType(column.type)}
          </div>
          <div>
            <Box variant="awsui-key-label">可为空</Box>
            <StatusIndicator type={column.nullable ? 'warning' : 'success'}>
              {column.nullable ? '是' : '否'}
            </StatusIndicator>
          </div>
          <div>
            <Box variant="awsui-key-label">主键</Box>
            <StatusIndicator type={column.primaryKey ? 'success' : 'stopped'}>
              {column.primaryKey ? '是' : '否'}
            </StatusIndicator>
          </div>
        </ColumnLayout>

        {column.comment && (
          <div>
            <Box variant="awsui-key-label">备注</Box>
            <Box>{column.comment}</Box>
          </div>
        )}

        {stats && (
          <>
            <Header variant="h3">统计信息</Header>
            <ColumnLayout columns={3} variant="text-grid">
              <div>
                <Box variant="awsui-key-label">空值数</Box>
                <Box>{stats.nullCount.toLocaleString()}</Box>
              </div>
              <div>
                <Box variant="awsui-key-label">唯一值数</Box>
                <Box>{stats.distinctCount.toLocaleString()}</Box>
              </div>
              {stats.avgValue !== undefined && (
                <div>
                  <Box variant="awsui-key-label">平均值</Box>
                  <Box>{stats.avgValue.toFixed(2)}</Box>
                </div>
              )}
              {stats.minValue !== undefined && (
                <div>
                  <Box variant="awsui-key-label">最小值</Box>
                  <Box>{String(stats.minValue)}</Box>
                </div>
              )}
              {stats.maxValue !== undefined && (
                <div>
                  <Box variant="awsui-key-label">最大值</Box>
                  <Box>{String(stats.maxValue)}</Box>
                </div>
              )}
            </ColumnLayout>

            {stats.sampleValues && stats.sampleValues.length > 0 && (
              <div>
                <Box variant="awsui-key-label">示例值</Box>
                <SpaceBetween direction="horizontal" size="xxs">
                  {stats.sampleValues.slice(0, 5).map((val, i) => (
                    <Badge key={i} color="grey">{val}</Badge>
                  ))}
                </SpaceBetween>
              </div>
            )}
          </>
        )}
      </SpaceBetween>
    </Modal>
  );
}
