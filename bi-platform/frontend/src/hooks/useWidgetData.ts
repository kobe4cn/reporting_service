/**
 * Widget 数据获取 Hooks
 * 用于获取图表、表格、KPI 等 Widget 的数据
 *
 * 配置类型使用 unknown 以支持新旧两种配置格式，
 * 具体的类型转换在 widgetService 中处理。
 *
 * 支持全局筛选器：筛选值变化时会自动重新获取数据
 */

import { useQuery } from '@tanstack/react-query';
import { widgetService } from '@/services';
import { useDashboardStore } from '@/stores';

// Query Keys - 包含 filters 以确保筛选变化时重新获取数据
export const widgetDataKeys = {
  all: ['widget-data'] as const,
  chart: (widgetId: string, datasetId?: string, filters?: Record<string, unknown>) =>
    [...widgetDataKeys.all, 'chart', widgetId, datasetId, filters] as const,
  table: (widgetId: string, datasetId?: string, filters?: Record<string, unknown>) =>
    [...widgetDataKeys.all, 'table', widgetId, datasetId, filters] as const,
  kpi: (widgetId: string, datasetId?: string, filters?: Record<string, unknown>) =>
    [...widgetDataKeys.all, 'kpi', widgetId, datasetId, filters] as const,
};

/**
 * 获取图表 Widget 数据
 * @param widgetId Widget ID
 * @param datasetId 数据集 ID
 * @param config 图表配置（支持新旧格式）
 * @param customFilters 自定义筛选（可选，会与全局筛选合并）
 */
export function useWidgetChartData(
  widgetId: string,
  datasetId?: string,
  config?: unknown,
  customFilters?: Record<string, unknown>
) {
  const filterValues = useDashboardStore((state) => state.filterValues);

  // 合并全局筛选和自定义筛选
  const mergedFilters = {
    ...filterValues,
    ...customFilters,
  };

  // 只有当有筛选值时才传递 filters
  const hasFilters = Object.keys(mergedFilters).length > 0;

  return useQuery({
    queryKey: widgetDataKeys.chart(widgetId, datasetId, hasFilters ? mergedFilters : undefined),
    queryFn: () => widgetService.getChartWidgetData(
      widgetId,
      datasetId,
      config,
      hasFilters ? mergedFilters : undefined
    ),
    enabled: !!widgetId && !!datasetId,
    staleTime: 5 * 60 * 1000, // 5分钟
    gcTime: 30 * 60 * 1000, // 30分钟
  });
}

/**
 * 获取表格 Widget 数据
 * @param widgetId Widget ID
 * @param datasetId 数据集 ID
 * @param config 表格配置（支持新旧格式）
 * @param customFilters 自定义筛选（可选，会与全局筛选合并）
 */
export function useWidgetTableData(
  widgetId: string,
  datasetId?: string,
  config?: unknown,
  customFilters?: Record<string, unknown>
) {
  const filterValues = useDashboardStore((state) => state.filterValues);

  // 合并全局筛选和自定义筛选
  const mergedFilters = {
    ...filterValues,
    ...customFilters,
  };

  const hasFilters = Object.keys(mergedFilters).length > 0;

  return useQuery({
    queryKey: widgetDataKeys.table(widgetId, datasetId, hasFilters ? mergedFilters : undefined),
    queryFn: () => widgetService.getTableWidgetData(
      widgetId,
      datasetId,
      config,
      hasFilters ? mergedFilters : undefined
    ),
    enabled: !!widgetId && !!datasetId,
    staleTime: 5 * 60 * 1000,
    gcTime: 30 * 60 * 1000,
  });
}

/**
 * 获取 KPI Widget 数据
 * @param widgetId Widget ID
 * @param datasetId 数据集 ID
 * @param config KPI 配置（支持新旧格式）
 * @param customFilters 自定义筛选（可选，会与全局筛选合并）
 */
export function useWidgetKPIData(
  widgetId: string,
  datasetId?: string,
  config?: unknown,
  customFilters?: Record<string, unknown>
) {
  const filterValues = useDashboardStore((state) => state.filterValues);

  // 合并全局筛选和自定义筛选
  const mergedFilters = {
    ...filterValues,
    ...customFilters,
  };

  const hasFilters = Object.keys(mergedFilters).length > 0;

  return useQuery({
    queryKey: widgetDataKeys.kpi(widgetId, datasetId, hasFilters ? mergedFilters : undefined),
    queryFn: () => widgetService.getKPIWidgetData(
      widgetId,
      datasetId,
      config,
      hasFilters ? mergedFilters : undefined
    ),
    enabled: !!widgetId && !!datasetId,
    staleTime: 5 * 60 * 1000,
    gcTime: 30 * 60 * 1000,
  });
}
