/**
 * InsightFlow Table 嵌入组件
 * 提供数据表格的嵌入功能
 */

import React, {
  forwardRef,
  useEffect,
  useImperativeHandle,
  useRef,
  useState,
  useCallback,
  useMemo,
} from 'react';
import type {
  InsightFlowTableProps,
  EmbedInstance,
  EmbedError,
  TableColumnConfig,
} from '../types';
import { useTableEmbed } from './useInsightFlow';
import { generateThemeStyles } from '../core/ThemeProvider';

// ============================================================================
// 样式常量
// ============================================================================

const containerStyles: React.CSSProperties = {
  position: 'relative',
  overflow: 'hidden',
  display: 'flex',
  flexDirection: 'column',
};

const loadingOverlayStyles: React.CSSProperties = {
  position: 'absolute',
  top: 0,
  left: 0,
  right: 0,
  bottom: 0,
  display: 'flex',
  alignItems: 'center',
  justifyContent: 'center',
  backgroundColor: 'var(--if-color-background, #ffffff)',
  zIndex: 100,
};

const errorContainerStyles: React.CSSProperties = {
  position: 'absolute',
  top: 0,
  left: 0,
  right: 0,
  bottom: 0,
  display: 'flex',
  flexDirection: 'column',
  alignItems: 'center',
  justifyContent: 'center',
  backgroundColor: 'var(--if-color-background, #ffffff)',
  color: 'var(--if-color-error, #d91515)',
  padding: '20px',
  textAlign: 'center',
};

const headerStyles: React.CSSProperties = {
  display: 'flex',
  justifyContent: 'space-between',
  alignItems: 'center',
  padding: '8px 12px',
  borderBottom: '1px solid var(--if-color-border, #e9ebed)',
  backgroundColor: 'var(--if-color-surface, #f9fafb)',
};

const toolbarStyles: React.CSSProperties = {
  display: 'flex',
  gap: '8px',
};

const buttonStyles: React.CSSProperties = {
  padding: '4px 8px',
  borderRadius: 'var(--if-border-radius-small, 4px)',
  border: '1px solid var(--if-color-border, #e9ebed)',
  backgroundColor: 'var(--if-color-surface, #f9fafb)',
  color: 'var(--if-color-text, #000716)',
  cursor: 'pointer',
  fontSize: 'var(--if-font-size-small, 12px)',
};

const tableContainerStyles: React.CSSProperties = {
  flex: 1,
  overflow: 'auto',
};

const tableStyles: React.CSSProperties = {
  width: '100%',
  borderCollapse: 'collapse',
  fontSize: 'var(--if-font-size-medium, 14px)',
};

const thStyles: React.CSSProperties = {
  padding: '10px 12px',
  textAlign: 'left',
  backgroundColor: 'var(--if-color-surface, #f9fafb)',
  borderBottom: '2px solid var(--if-color-border, #e9ebed)',
  fontWeight: 600,
  color: 'var(--if-color-text, #000716)',
  whiteSpace: 'nowrap',
  position: 'sticky',
  top: 0,
  zIndex: 1,
};

const tdStyles: React.CSSProperties = {
  padding: '10px 12px',
  borderBottom: '1px solid var(--if-color-border, #e9ebed)',
  color: 'var(--if-color-text, #000716)',
};

const paginationStyles: React.CSSProperties = {
  display: 'flex',
  justifyContent: 'space-between',
  alignItems: 'center',
  padding: '8px 12px',
  borderTop: '1px solid var(--if-color-border, #e9ebed)',
  backgroundColor: 'var(--if-color-surface, #f9fafb)',
  fontSize: 'var(--if-font-size-small, 12px)',
};

// ============================================================================
// 默认加载和错误组件
// ============================================================================

const DefaultLoadingContent: React.FC = () => (
  <div style={loadingOverlayStyles}>
    <div style={{ textAlign: 'center' }}>
      <div
        style={{
          width: 32,
          height: 32,
          border: '3px solid var(--if-color-border, #e9ebed)',
          borderTopColor: 'var(--if-color-primary, #0972d3)',
          borderRadius: '50%',
          animation: 'insightflow-table-spin 1s linear infinite',
        }}
      />
      <style>{`
        @keyframes insightflow-table-spin {
          to { transform: rotate(360deg); }
        }
      `}</style>
    </div>
  </div>
);

const DefaultErrorContent: React.FC<{ error: EmbedError; onRetry?: () => void }> = ({
  error,
  onRetry,
}) => (
  <div style={errorContainerStyles}>
    <p style={{ margin: 0, color: 'var(--if-color-text-secondary, #5f6b7a)', fontSize: 12 }}>
      {error.message}
    </p>
    {onRetry && (
      <button style={{ ...buttonStyles, marginTop: 12 }} onClick={onRetry}>
        重试
      </button>
    )}
  </div>
);

// ============================================================================
// 示例数据
// ============================================================================

interface TableRow {
  id: string;
  [key: string]: unknown;
}

const DEFAULT_COLUMNS: TableColumnConfig[] = [
  { key: 'id', title: 'ID', width: 80 },
  { key: 'name', title: '名称', sortable: true },
  { key: 'category', title: '类别', filterable: true },
  { key: 'value', title: '数值', align: 'right', sortable: true },
  { key: 'date', title: '日期', sortable: true },
];

const SAMPLE_DATA: TableRow[] = [
  { id: '1', name: '产品 A', category: '电子', value: 1200, date: '2024-01-15' },
  { id: '2', name: '产品 B', category: '服装', value: 850, date: '2024-01-16' },
  { id: '3', name: '产品 C', category: '电子', value: 2100, date: '2024-01-17' },
  { id: '4', name: '产品 D', category: '食品', value: 450, date: '2024-01-18' },
  { id: '5', name: '产品 E', category: '服装', value: 1680, date: '2024-01-19' },
];

// ============================================================================
// InsightFlowTable 组件
// ============================================================================

/**
 * InsightFlow Table 嵌入组件
 */
export const InsightFlowTable = forwardRef<EmbedInstance, InsightFlowTableProps>(
  (props, ref) => {
    const {
      className,
      style,
      loadingContent,
      errorContent,
      instanceRef,
      onLoad,
      onError,
      onInteract,
      height = '100%',
      columns: userColumns,
      ...config
    } = props;

    // 使用 Table 嵌入 Hook
    const {
      loading,
      error,
      initialized,
      refresh,
      setFilter,
      clearFilters,
      filterState,
      theme,
      tableConfig,
      allowSort,
      allowFilter,
      allowExport,
    } = useTableEmbed({
      ...config,
      height,
      columns: userColumns,
      onLoad,
      onError,
      onInteract,
    });

    // 状态
    const containerRef = useRef<HTMLDivElement>(null);
    const [data, setData] = useState<TableRow[]>(SAMPLE_DATA);
    const [sortConfig, setSortConfig] = useState<{
      key: string;
      direction: 'asc' | 'desc';
    } | null>(null);
    const [currentPage, setCurrentPage] = useState(1);
    const [selectedRows, setSelectedRows] = useState<Set<string>>(new Set());

    // 列配置
    const columns = useMemo(
      () => userColumns ?? DEFAULT_COLUMNS,
      [userColumns]
    );

    // 表格 ID
    const tableId = config.tableId ?? config.widgetId ?? config.datasetId ?? 'table';

    // 排序数据
    const sortedData = useMemo(() => {
      if (!sortConfig) return data;

      return [...data].sort((a, b) => {
        const aVal = a[sortConfig.key];
        const bVal = b[sortConfig.key];

        if (aVal === bVal) return 0;

        let comparison = 0;
        if (aVal == null) comparison = 1;
        else if (bVal == null) comparison = -1;
        else if (typeof aVal === 'number' && typeof bVal === 'number') {
          comparison = aVal - bVal;
        } else {
          comparison = String(aVal).localeCompare(String(bVal));
        }

        return sortConfig.direction === 'desc' ? -comparison : comparison;
      });
    }, [data, sortConfig]);

    // 分页数据
    const pageSize = tableConfig.pagination?.pageSize ?? 20;
    const totalPages = Math.ceil(sortedData.length / pageSize);
    const paginatedData = useMemo(() => {
      if (!tableConfig.pagination?.enabled) return sortedData;
      const start = (currentPage - 1) * pageSize;
      return sortedData.slice(start, start + pageSize);
    }, [sortedData, currentPage, pageSize, tableConfig.pagination?.enabled]);

    // 处理排序
    const handleSort = useCallback(
      (key: string) => {
        if (!allowSort) return;

        setSortConfig(current => {
          if (current?.key === key) {
            if (current.direction === 'asc') {
              return { key, direction: 'desc' };
            }
            return null;
          }
          return { key, direction: 'asc' };
        });
      },
      [allowSort]
    );

    // 处理行选择
    const handleRowSelect = useCallback((rowId: string) => {
      setSelectedRows(current => {
        const newSet = new Set(current);
        if (newSet.has(rowId)) {
          newSet.delete(rowId);
        } else {
          newSet.add(rowId);
        }
        return newSet;
      });
    }, []);

    // 导出数据为 CSV
    const exportToCSV = useCallback(() => {
      const headers = columns.map(col => col.title).join(',');
      const rows = sortedData.map(row =>
        columns.map(col => {
          const value = row[col.key];
          if (typeof value === 'string' && value.includes(',')) {
            return `"${value}"`;
          }
          return value ?? '';
        }).join(',')
      );
      const csv = [headers, ...rows].join('\n');
      const blob = new Blob([csv], { type: 'text/csv;charset=utf-8;' });
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = `table-${tableId}.csv`;
      a.click();
      URL.revokeObjectURL(url);
    }, [columns, sortedData, tableId]);

    // 创建实例
    const instance: EmbedInstance = useMemo(
      () => ({
        id: `table-${tableId}`,
        initialized,
        refresh,
        destroy: () => {},
        updateConfig: () => {},
        setFilter,
        clearFilters,
        getFilterState: () => filterState,
        exportData: async (format) => {
          if (format === 'csv') {
            const headers = columns.map(col => col.title).join(',');
            const rows = sortedData.map(row =>
              columns.map(col => row[col.key] ?? '').join(',')
            );
            const csv = [headers, ...rows].join('\n');
            return new Blob([csv], { type: 'text/csv' });
          }
          return new Blob();
        },
        exportImage: async () => new Blob(),
        enterFullscreen: () => containerRef.current?.requestFullscreen?.(),
        exitFullscreen: () => document.exitFullscreen?.(),
        on: () => {},
        off: () => {},
      }),
      [initialized, refresh, setFilter, clearFilters, filterState, tableId, columns, sortedData]
    );

    // 暴露实例
    useImperativeHandle(ref, () => instance, [instance]);

    useEffect(() => {
      if (instanceRef) {
        if (typeof instanceRef === 'function') {
          instanceRef(instance);
        } else {
          instanceRef.current = instance;
        }
      }
    }, [instance, instanceRef]);

    // 生成主题样式
    const themeStyles = useMemo(
      () => generateThemeStyles(theme, `.insightflow-table-${tableId}`),
      [theme, tableId]
    );

    // 渲染加载状态
    if (loading && !initialized) {
      return (
        <div
          ref={containerRef}
          className={`insightflow-embed insightflow-table insightflow-table-${tableId} ${className ?? ''}`}
          style={{
            ...containerStyles,
            height,
            ...style,
          }}
        >
          <style>{themeStyles}</style>
          {loadingContent ?? <DefaultLoadingContent />}
        </div>
      );
    }

    // 渲染错误状态
    if (error) {
      const errorNode =
        typeof errorContent === 'function'
          ? errorContent(error)
          : errorContent ?? <DefaultErrorContent error={error} onRetry={refresh} />;

      return (
        <div
          ref={containerRef}
          className={`insightflow-embed insightflow-table insightflow-table-${tableId} ${className ?? ''}`}
          style={{
            ...containerStyles,
            height,
            ...style,
          }}
        >
          <style>{themeStyles}</style>
          {errorNode}
        </div>
      );
    }

    // 渲染表格
    return (
      <div
        ref={containerRef}
        className={`insightflow-embed insightflow-table insightflow-table-${tableId} ${className ?? ''}`}
        style={{
          ...containerStyles,
          height,
          backgroundColor: theme.colors.background,
          borderRadius: theme.borderRadius.medium,
          border: `1px solid ${theme.colors.border}`,
          ...style,
        }}
      >
        <style>{themeStyles}</style>

        {/* 头部工具栏 */}
        <div style={headerStyles}>
          <div style={{ color: theme.colors.textSecondary, fontSize: 12 }}>
            共 {sortedData.length} 条记录
            {selectedRows.size > 0 && ` (已选 ${selectedRows.size} 条)`}
          </div>
          <div style={toolbarStyles}>
            <button style={buttonStyles} onClick={() => refresh()}>
              刷新
            </button>
            {allowFilter && (
              <button style={buttonStyles} onClick={clearFilters}>
                清除筛选
              </button>
            )}
            {allowExport && (
              <button style={buttonStyles} onClick={exportToCSV}>
                导出 CSV
              </button>
            )}
          </div>
        </div>

        {/* 表格容器 */}
        <div style={tableContainerStyles}>
          <table style={tableStyles}>
            <thead>
              <tr>
                {columns.map(col => (
                  <th
                    key={col.key}
                    style={{
                      ...thStyles,
                      width: col.width,
                      textAlign: col.align ?? 'left',
                      cursor: allowSort && col.sortable ? 'pointer' : 'default',
                    }}
                    onClick={() => col.sortable && handleSort(col.key)}
                  >
                    {col.title}
                    {sortConfig?.key === col.key && (
                      <span style={{ marginLeft: 4 }}>
                        {sortConfig.direction === 'asc' ? '↑' : '↓'}
                      </span>
                    )}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {paginatedData.map((row, rowIndex) => (
                <tr
                  key={row.id ?? rowIndex}
                  style={{
                    backgroundColor: selectedRows.has(row.id)
                      ? `${theme.colors.primary}15`
                      : rowIndex % 2 === 0
                        ? 'transparent'
                        : theme.colors.surface,
                    cursor: 'pointer',
                  }}
                  onClick={() => handleRowSelect(row.id)}
                >
                  {columns.map(col => (
                    <td
                      key={col.key}
                      style={{
                        ...tdStyles,
                        textAlign: col.align ?? 'left',
                      }}
                    >
                      {col.formatter
                        ? col.formatter(row[col.key], row)
                        : String(row[col.key] ?? '')}
                    </td>
                  ))}
                </tr>
              ))}
            </tbody>
          </table>

          {paginatedData.length === 0 && (
            <div
              style={{
                padding: '40px',
                textAlign: 'center',
                color: theme.colors.textSecondary,
              }}
            >
              暂无数据
            </div>
          )}
        </div>

        {/* 分页 */}
        {tableConfig.pagination?.enabled && totalPages > 1 && (
          <div style={paginationStyles}>
            <div style={{ color: theme.colors.textSecondary }}>
              {tableConfig.pagination?.showTotal &&
                `显示 ${(currentPage - 1) * pageSize + 1}-${Math.min(
                  currentPage * pageSize,
                  sortedData.length
                )} 条，共 ${sortedData.length} 条`}
            </div>
            <div style={{ display: 'flex', gap: 4 }}>
              <button
                style={{
                  ...buttonStyles,
                  opacity: currentPage === 1 ? 0.5 : 1,
                }}
                disabled={currentPage === 1}
                onClick={() => setCurrentPage(p => Math.max(1, p - 1))}
              >
                上一页
              </button>
              <span
                style={{
                  padding: '4px 12px',
                  color: theme.colors.text,
                }}
              >
                {currentPage} / {totalPages}
              </span>
              <button
                style={{
                  ...buttonStyles,
                  opacity: currentPage === totalPages ? 0.5 : 1,
                }}
                disabled={currentPage === totalPages}
                onClick={() => setCurrentPage(p => Math.min(totalPages, p + 1))}
              >
                下一页
              </button>
            </div>
          </div>
        )}

        {/* 加载覆盖层 */}
        {loading && (
          <div
            style={{
              ...loadingOverlayStyles,
              backgroundColor: 'rgba(255, 255, 255, 0.7)',
            }}
          >
            <DefaultLoadingContent />
          </div>
        )}
      </div>
    );
  }
);

InsightFlowTable.displayName = 'InsightFlowTable';

export default InsightFlowTable;
