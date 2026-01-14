/**
 * 表格 Widget 组件
 * 渲染数据表格
 *
 * 支持两种配置格式：
 * 1. 旧格式: columns 是 TableColumn[] 对象数组
 * 2. 新格式: columns 来自 WidgetConfigPanel，可能包含简化的字段信息
 */

import React, { useMemo } from 'react';
import type { WidgetLayout, TableWidgetConfig, TableColumn } from '@/types';
import { useWidgetTableData } from '@/hooks';
import { WidgetContent } from './WidgetContent';
import { DataTable, type DataTableColumn } from '@/components/charts';

export interface TableWidgetProps {
  widget: WidgetLayout;
  width: number;
  height: number;
}

// 扩展配置类型，支持新配置格式
interface ExtendedTableConfig extends Record<string, unknown> {
  columns?: Array<TableColumn | { fieldId: string; field?: string; label?: string; sortable?: boolean }>;
  pageSize?: number;
  sortable?: boolean;
  filterable?: boolean;
  selectable?: boolean;
  exportable?: boolean;
}

/**
 * 表格 Widget 组件
 */
export const TableWidget: React.FC<TableWidgetProps> = ({
  widget,
  width,
  height,
}) => {
  const rawConfig = widget.config as (TableWidgetConfig & ExtendedTableConfig) | undefined;

  // 合并配置
  const mergedConfig = useMemo(() => ({
    datasetId: rawConfig?.datasetId ?? widget.datasetId,
    columns: rawConfig?.columns || [],
    pageSize: rawConfig?.pageSize ?? 10,
    sortable: rawConfig?.sortable ?? true,
    filterable: rawConfig?.filterable ?? false,
    selectable: rawConfig?.selectable ?? false,
    exportable: rawConfig?.exportable ?? true,
  }), [rawConfig, widget.datasetId]);

  // 获取表格数据
  const { data, isLoading, error } = useWidgetTableData(
    widget.id,
    mergedConfig.datasetId,
    mergedConfig
  );

  // 计算内容区域高度（减去头部）
  const contentHeight = height - 48;

  // 构建列定义 - 兼容两种格式
  const columns: DataTableColumn[] = useMemo(() =>
    mergedConfig.columns.map((col: any) => ({
      id: col.fieldId || col.field || col.id,
      header: col.label || col.header || col.fieldId || col.field,
      width: col.width,
      sortable: col.sortable ?? mergedConfig.sortable,
      align: col.align,
      type: 'string', // 默认为字符串类型
      format: col.format,
    })),
    [mergedConfig.columns, mergedConfig.sortable]
  );

  return (
    <WidgetContent
      isLoading={isLoading}
      error={error?.message}
      isEmpty={!data || data.length === 0}
      emptyMessage={columns.length === 0 ? "请配置显示列" : "请配置数据源"}
      minHeight={contentHeight}
    >
      <div style={{ height: contentHeight, overflow: 'auto' }}>
        <DataTable
          data={data || []}
          columns={columns}
          pageSize={mergedConfig.pageSize}
          filterable={mergedConfig.filterable}
          stickyHeader
        />
      </div>
    </WidgetContent>
  );
};

export default TableWidget;
