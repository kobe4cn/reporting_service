/**
 * 数据源查询 Hooks
 */

import { useQuery } from '@tanstack/react-query';
import { dataSourceService, type DataSourceListParams } from '@/services';

// Query Keys
export const dataSourceKeys = {
  all: ['dataSources'] as const,
  lists: () => [...dataSourceKeys.all, 'list'] as const,
  list: (params?: DataSourceListParams) => [...dataSourceKeys.lists(), params] as const,
  details: () => [...dataSourceKeys.all, 'detail'] as const,
  detail: (id: string) => [...dataSourceKeys.details(), id] as const,
  schema: (id: string) => [...dataSourceKeys.detail(id), 'schema'] as const,
  tables: (id: string) => [...dataSourceKeys.detail(id), 'tables'] as const,
  columns: (id: string, tableName: string) =>
    [...dataSourceKeys.tables(id), tableName, 'columns'] as const,
};

/**
 * 获取数据源列表
 */
export function useDataSources(params?: DataSourceListParams) {
  return useQuery({
    queryKey: dataSourceKeys.list(params),
    queryFn: () => dataSourceService.list(params),
  });
}

/**
 * 获取数据源详情
 */
export function useDataSource(id: string, enabled = true) {
  return useQuery({
    queryKey: dataSourceKeys.detail(id),
    queryFn: () => dataSourceService.getById(id),
    enabled: enabled && !!id,
  });
}

/**
 * 获取数据源 Schema
 */
export function useDataSourceSchema(id: string, enabled = true) {
  return useQuery({
    queryKey: dataSourceKeys.schema(id),
    queryFn: () => dataSourceService.getSchema(id),
    enabled: enabled && !!id,
    staleTime: 5 * 60 * 1000, // 5 分钟
  });
}

/**
 * 获取表列表
 */
export function useDataSourceTables(id: string, enabled = true) {
  return useQuery({
    queryKey: dataSourceKeys.tables(id),
    queryFn: () => dataSourceService.getTables(id),
    enabled: enabled && !!id,
    staleTime: 5 * 60 * 1000, // 5 分钟
  });
}

/**
 * 获取表的列信息
 */
export function useDataSourceColumns(id: string, tableName: string, enabled = true) {
  return useQuery({
    queryKey: dataSourceKeys.columns(id, tableName),
    queryFn: () => dataSourceService.getColumns(id, tableName),
    enabled: enabled && !!id && !!tableName,
    staleTime: 5 * 60 * 1000, // 5 分钟
  });
}

/**
 * 预览数据
 */
export function useDataSourcePreview(
  id: string,
  table: string,
  limit = 100,
  enabled = true
) {
  return useQuery({
    queryKey: [...dataSourceKeys.tables(id), table, 'preview', limit],
    queryFn: () => dataSourceService.previewData(id, table, limit),
    enabled: enabled && !!id && !!table,
    staleTime: 60 * 1000, // 1 分钟
  });
}
