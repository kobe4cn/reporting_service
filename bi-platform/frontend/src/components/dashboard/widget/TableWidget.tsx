/**
 * 表格 Widget 组件
 * 渲染数据表格
 */

import React from 'react';
import type { WidgetLayout, TableWidgetConfig } from '@/types';
import { useWidgetTableData } from '@/hooks';
import { WidgetContent } from './WidgetContent';
import { DataTable, type DataTableColumn } from '@/components/charts';

export interface TableWidgetProps {
  widget: WidgetLayout;
  width: number;
  height: number;
}

/**
 * 表格 Widget 组件
 */
export const TableWidget: React.FC<TableWidgetProps> = ({
  widget,
  width,
  height,
}) => {
  const config = widget.config as TableWidgetConfig | undefined;

  // 获取表格数据
  const { data, isLoading, error } = useWidgetTableData(
    widget.id,
    config?.datasetId ?? widget.datasetId,
    config
  );

  // 计算内容区域高度（减去头部）
  const contentHeight = height - 48;

  // 构建列定义
  const columns: DataTableColumn[] = config?.columns?.map((col) => ({
    id: col.fieldId,
    header: col.label || col.fieldId,
    width: col.width,
    sortable: col.sortable,
    align: col.align,
    type: 'string', // 默认为字符串类型
    format: col.format,
  })) || [];

  return (
    <WidgetContent
      isLoading={isLoading}
      error={error?.message}
      isEmpty={!data || data.length === 0}
      emptyMessage="请配置数据源"
      minHeight={contentHeight}
    >
      <div style={{ height: contentHeight, overflow: 'auto' }}>
        <DataTable
          data={data || []}
          columns={columns}
          pageSize={config?.pageSize || 10}
          filterable={config?.filterable}
          stickyHeader
        />
      </div>
    </WidgetContent>
  );
};

export default TableWidget;
