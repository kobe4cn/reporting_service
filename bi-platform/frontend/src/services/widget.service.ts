/**
 * Widget 数据服务 API
 * 处理 Widget 数据获取与刷新
 */

import { apiClient } from './api';
import type {
  WidgetLayout,
  WidgetData,
  ChartWidgetConfig,
  TableWidgetConfig,
  KpiWidgetConfig,
  QueryRequest,
  QueryResult,
} from '@/types';

const BASE_PATH = '/widgets';

// Widget 数据请求
export interface WidgetDataRequest {
  dashboardId: string;
  widgetId: string;
  filters?: Record<string, unknown>;
  pagination?: {
    page: number;
    pageSize: number;
  };
  sort?: {
    field: string;
    order: 'asc' | 'desc';
  };
}

// Widget 批量数据请求
export interface BatchWidgetDataRequest {
  dashboardId: string;
  widgetIds: string[];
  filters?: Record<string, unknown>;
}

// Widget 钻取请求
export interface WidgetDrillDownRequest {
  dashboardId: string;
  widgetId: string;
  fieldId: string;
  value: unknown;
  currentFilters?: Record<string, unknown>;
}

export const widgetService = {
  /**
   * 获取 Widget 数据
   * POST /api/v1/widgets/data
   */
  getData: (request: WidgetDataRequest): Promise<WidgetData> =>
    apiClient.post<WidgetData>(`${BASE_PATH}/data`, request),

  /**
   * 批量获取 Widget 数据
   * POST /api/v1/widgets/data/batch
   */
  getBatchData: (request: BatchWidgetDataRequest): Promise<Record<string, WidgetData>> =>
    apiClient.post<Record<string, WidgetData>>(`${BASE_PATH}/data/batch`, request),

  /**
   * 刷新 Widget 数据
   * POST /api/v1/widgets/:widgetId/refresh
   */
  refresh: (dashboardId: string, widgetId: string): Promise<WidgetData> =>
    apiClient.post<WidgetData>(`${BASE_PATH}/${widgetId}/refresh`, { dashboardId }),

  /**
   * 获取钻取数据
   * POST /api/v1/widgets/drill-down
   */
  drillDown: (request: WidgetDrillDownRequest): Promise<WidgetData> =>
    apiClient.post<WidgetData>(`${BASE_PATH}/drill-down`, request),

  /**
   * 导出 Widget 数据
   * POST /api/v1/widgets/:widgetId/export
   */
  export: (
    dashboardId: string,
    widgetId: string,
    format: 'csv' | 'xlsx' | 'json',
    filters?: Record<string, unknown>
  ): Promise<Blob> =>
    apiClient.post(
      `${BASE_PATH}/${widgetId}/export`,
      { dashboardId, format, filters },
      { responseType: 'blob' }
    ),

  // ============ 图表数据处理 ============

  /**
   * 获取图表数据
   * POST /api/v1/widgets/chart/data
   */
  getChartData: (
    datasetId: string,
    config: ChartWidgetConfig['chartConfig'],
    filters?: Record<string, unknown>
  ): Promise<QueryResult> =>
    apiClient.post<QueryResult>(`${BASE_PATH}/chart/data`, {
      datasetId,
      config,
      filters,
    }),

  /**
   * 获取图表预览数据
   * POST /api/v1/widgets/chart/preview
   */
  previewChartData: (
    datasetId: string,
    config: ChartWidgetConfig['chartConfig'],
    limit?: number
  ): Promise<QueryResult> =>
    apiClient.post<QueryResult>(`${BASE_PATH}/chart/preview`, {
      datasetId,
      config,
      limit: limit ?? 100,
    }),

  // ============ 表格数据处理 ============

  /**
   * 获取表格数据
   * POST /api/v1/widgets/table/data
   */
  getTableData: (
    datasetId: string,
    config: TableWidgetConfig,
    options?: {
      page?: number;
      pageSize?: number;
      sortField?: string;
      sortOrder?: 'asc' | 'desc';
      filters?: Record<string, unknown>;
    }
  ): Promise<{
    columns: string[];
    rows: unknown[][];
    total: number;
    page: number;
    pageSize: number;
  }> =>
    apiClient.post(`${BASE_PATH}/table/data`, {
      datasetId,
      config,
      ...options,
    }),

  // ============ KPI 数据处理 ============

  /**
   * 获取 KPI 数据
   * POST /api/v1/widgets/kpi/data
   */
  getKpiData: (
    datasetId: string,
    config: KpiWidgetConfig,
    filters?: Record<string, unknown>
  ): Promise<{
    value: number;
    comparison?: {
      previousValue: number;
      changePercent: number;
      changeAbsolute: number;
    };
    sparkline?: {
      labels: string[];
      values: number[];
    };
  }> =>
    apiClient.post(`${BASE_PATH}/kpi/data`, {
      datasetId,
      config,
      filters,
    }),

  // ============ 过滤器选项 ============

  /**
   * 获取过滤器选项
   * POST /api/v1/widgets/filter/options
   */
  getFilterOptions: (
    datasetId: string,
    fieldId: string,
    options?: {
      search?: string;
      cascadeFilters?: Record<string, unknown>;
      limit?: number;
    }
  ): Promise<{
    options: Array<{
      label: string;
      value: unknown;
      count?: number;
    }>;
    hasMore: boolean;
    total: number;
  }> =>
    apiClient.post(`${BASE_PATH}/filter/options`, {
      datasetId,
      fieldId,
      ...options,
    }),

  /**
   * 搜索过滤器选项
   * POST /api/v1/widgets/filter/search
   */
  searchFilterOptions: (
    datasetId: string,
    fieldId: string,
    search: string,
    limit?: number
  ): Promise<Array<{
    label: string;
    value: unknown;
    count?: number;
  }>> =>
    apiClient.post(`${BASE_PATH}/filter/search`, {
      datasetId,
      fieldId,
      search,
      limit: limit ?? 50,
    }),

  // ============ Widget 配置验证 ============

  /**
   * 验证 Widget 配置
   * POST /api/v1/widgets/validate
   */
  validateConfig: (widget: WidgetLayout): Promise<{
    valid: boolean;
    errors: Array<{
      field: string;
      message: string;
    }>;
    warnings: Array<{
      field: string;
      message: string;
    }>;
  }> =>
    apiClient.post(`${BASE_PATH}/validate`, widget),

  /**
   * 获取 Widget 字段建议
   * POST /api/v1/widgets/suggestions
   */
  getFieldSuggestions: (
    datasetId: string,
    widgetType: string
  ): Promise<{
    dimensions: Array<{
      fieldId: string;
      fieldName: string;
      recommended: boolean;
      reason?: string;
    }>;
    measures: Array<{
      fieldId: string;
      fieldName: string;
      aggregation: string;
      recommended: boolean;
      reason?: string;
    }>;
  }> =>
    apiClient.post(`${BASE_PATH}/suggestions`, { datasetId, widgetType }),

  // ============ Widget 组件数据适配方法 ============

  /**
   * 获取图表 Widget 数据（供 ChartWidget 组件使用）
   * 封装了数据获取和转换逻辑
   * @param widgetId Widget ID
   * @param datasetId 数据集 ID
   * @param config 配置
   * @param filters 筛选条件（来自仪表板全局筛选器）
   */
  getChartWidgetData: async (
    widgetId: string,
    datasetId?: string,
    config?: unknown,
    filters?: Record<string, unknown>
  ): Promise<{
    xAxisData?: string[];
    yAxisData?: string[];
    series?: Array<{
      name: string;
      data: unknown[];
      type?: string;
    }>;
    indicators?: Array<{ name: string; max: number }>;
    value?: number;
    heatmapData?: Array<[number, number, number]>;
  }> => {
    if (!datasetId) {
      return { series: [] };
    }

    const result = await apiClient.post<QueryResult>(`${BASE_PATH}/chart/data`, {
      datasetId,
      config,
      filters,
    });

    // 转换 QueryResult 为图表数据格式
    if (!result.rows || result.rows.length === 0) {
      return { series: [] };
    }

    // 假设第一列是 X 轴，其他列是系列数据
    const columns = result.columns || [];
    const rows = result.rows || [];

    const xAxisData = rows.map((row) => String(row[0]));
    const series = columns.slice(1).map((col, index) => ({
      name: col.name || `系列${index + 1}`,
      data: rows.map((row) => row[index + 1]),
      type: 'bar',
    }));

    return { xAxisData, series };
  },

  /**
   * 获取表格 Widget 数据（供 TableWidget 组件使用）
   * @param widgetId Widget ID
   * @param datasetId 数据集 ID
   * @param config 配置
   * @param filters 筛选条件（来自仪表板全局筛选器）
   */
  getTableWidgetData: async (
    widgetId: string,
    datasetId?: string,
    config?: unknown,
    filters?: Record<string, unknown>
  ): Promise<Record<string, unknown>[]> => {
    if (!datasetId) {
      return [];
    }

    const result = await apiClient.post<{
      columns: string[];
      rows: unknown[][];
      total: number;
    }>(`${BASE_PATH}/table/data`, {
      datasetId,
      config,
      filters,
    });

    // 转换为对象数组格式
    const columns = result.columns || [];
    const rows = result.rows || [];

    return rows.map((row) => {
      const obj: Record<string, unknown> = {};
      columns.forEach((col, index) => {
        obj[col] = row[index];
      });
      return obj;
    });
  },

  /**
   * 获取 KPI Widget 数据（供 KPIWidget 组件使用）
   * @param widgetId Widget ID
   * @param datasetId 数据集 ID
   * @param config 配置
   * @param filters 筛选条件（来自仪表板全局筛选器）
   */
  getKPIWidgetData: async (
    widgetId: string,
    datasetId?: string,
    config?: unknown,
    filters?: Record<string, unknown>
  ): Promise<{
    value: number;
    previousValue?: number;
    trend?: 'up' | 'down' | 'stable';
    sparklineData?: number[];
  }> => {
    if (!datasetId) {
      return { value: 0 };
    }

    const result = await apiClient.post<{
      value: number;
      comparison?: {
        previousValue: number;
        changePercent: number;
      };
      sparkline?: {
        values: number[];
      };
    }>(`${BASE_PATH}/kpi/data`, {
      datasetId,
      config,
      filters,
    });

    let trend: 'up' | 'down' | 'stable' = 'stable';
    if (result.comparison) {
      if (result.comparison.changePercent > 0) trend = 'up';
      else if (result.comparison.changePercent < 0) trend = 'down';
    }

    return {
      value: result.value,
      previousValue: result.comparison?.previousValue,
      trend,
      sparklineData: result.sparkline?.values,
    };
  },
};
