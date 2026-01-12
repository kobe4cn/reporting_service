/**
 * Widget 数据获取 Hooks
 * 用于获取图表、表格、KPI 等 Widget 的数据
 */

import { useQuery } from '@tanstack/react-query';
import { widgetService } from '@/services';
import type { ChartConfig, TableWidgetConfig, KPIConfig } from '@/types';

// Query Keys
export const widgetDataKeys = {
  all: ['widget-data'] as const,
  chart: (widgetId: string, datasetId?: string) =>
    [...widgetDataKeys.all, 'chart', widgetId, datasetId] as const,
  table: (widgetId: string, datasetId?: string) =>
    [...widgetDataKeys.all, 'table', widgetId, datasetId] as const,
  kpi: (widgetId: string, datasetId?: string) =>
    [...widgetDataKeys.all, 'kpi', widgetId, datasetId] as const,
};

/**
 * 获取图表 Widget 数据
 */
export function useWidgetChartData(
  widgetId: string,
  datasetId?: string,
  config?: ChartConfig
) {
  return useQuery({
    queryKey: widgetDataKeys.chart(widgetId, datasetId),
    queryFn: () => widgetService.getChartWidgetData(widgetId, datasetId, config),
    enabled: !!widgetId && !!datasetId,
    staleTime: 5 * 60 * 1000, // 5分钟
    gcTime: 30 * 60 * 1000, // 30分钟
  });
}

/**
 * 获取表格 Widget 数据
 */
export function useWidgetTableData(
  widgetId: string,
  datasetId?: string,
  config?: TableWidgetConfig
) {
  return useQuery({
    queryKey: widgetDataKeys.table(widgetId, datasetId),
    queryFn: () => widgetService.getTableWidgetData(widgetId, datasetId, config),
    enabled: !!widgetId && !!datasetId,
    staleTime: 5 * 60 * 1000,
    gcTime: 30 * 60 * 1000,
  });
}

/**
 * 获取 KPI Widget 数据
 */
export function useWidgetKPIData(
  widgetId: string,
  datasetId?: string,
  config?: KPIConfig
) {
  return useQuery({
    queryKey: widgetDataKeys.kpi(widgetId, datasetId),
    queryFn: () => widgetService.getKPIWidgetData(widgetId, datasetId, config),
    enabled: !!widgetId && !!datasetId,
    staleTime: 5 * 60 * 1000,
    gcTime: 30 * 60 * 1000,
  });
}
