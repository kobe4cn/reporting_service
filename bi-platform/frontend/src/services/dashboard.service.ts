/**
 * 仪表板服务 API
 * 对接后端: /api/v1/dashboards/*
 */

import { apiClient } from './api';
import type {
  PageRequest,
  PageResponse,
  Dashboard,
  DashboardStatus,
  CreateDashboardRequest,
  UpdateDashboardRequest,
  AddWidgetRequest,
  UpdateWidgetRequest,
  UpdateWidgetPositionsRequest,
  DuplicateDashboardRequest,
  PublishDashboardRequest,
  DashboardVersion,
  DashboardShareSettings,
  DashboardExportOptions,
  DashboardSubscription,
  WidgetLayout,
} from '@/types';

const BASE_PATH = '/dashboards';

// 仪表板列表查询参数
export interface DashboardListParams extends PageRequest {
  status?: DashboardStatus;
  search?: string;
  tags?: string[];
}

export const dashboardService = {
  /**
   * 获取仪表板列表
   * GET /api/v1/dashboards
   */
  list: (params?: DashboardListParams): Promise<PageResponse<Dashboard>> =>
    apiClient.get<PageResponse<Dashboard>>(BASE_PATH, { params }),

  /**
   * 获取仪表板详情
   * GET /api/v1/dashboards/:id
   */
  getById: (id: string): Promise<Dashboard> =>
    apiClient.get<Dashboard>(`${BASE_PATH}/${id}`),

  /**
   * 创建仪表板
   * POST /api/v1/dashboards
   */
  create: (data: CreateDashboardRequest): Promise<Dashboard> =>
    apiClient.post<Dashboard>(BASE_PATH, data),

  /**
   * 更新仪表板
   * PUT /api/v1/dashboards/:id
   */
  update: (id: string, data: UpdateDashboardRequest): Promise<Dashboard> =>
    apiClient.put<Dashboard>(`${BASE_PATH}/${id}`, data),

  /**
   * 删除仪表板
   * DELETE /api/v1/dashboards/:id
   */
  delete: (id: string): Promise<{ message: string; id: string }> =>
    apiClient.delete(`${BASE_PATH}/${id}`),

  /**
   * 复制仪表板
   * POST /api/v1/dashboards/:id/duplicate
   */
  duplicate: (id: string, data: DuplicateDashboardRequest): Promise<Dashboard> =>
    apiClient.post<Dashboard>(`${BASE_PATH}/${id}/duplicate`, data),

  /**
   * 发布仪表板
   * POST /api/v1/dashboards/:id/publish
   */
  publish: (id: string, data?: PublishDashboardRequest): Promise<Dashboard> =>
    apiClient.post<Dashboard>(`${BASE_PATH}/${id}/publish`, data),

  /**
   * 取消发布仪表板
   * POST /api/v1/dashboards/:id/unpublish
   */
  unpublish: (id: string): Promise<Dashboard> =>
    apiClient.post<Dashboard>(`${BASE_PATH}/${id}/unpublish`),

  // ============ 版本管理 ============

  /**
   * 获取版本列表
   * GET /api/v1/dashboards/:id/versions
   */
  getVersions: (id: string): Promise<DashboardVersion[]> =>
    apiClient.get<DashboardVersion[]>(`${BASE_PATH}/${id}/versions`),

  /**
   * 获取特定版本
   * GET /api/v1/dashboards/:id/versions/:version
   */
  getVersion: (id: string, version: number): Promise<Dashboard> =>
    apiClient.get<Dashboard>(`${BASE_PATH}/${id}/versions/${version}`),

  /**
   * 回滚到指定版本
   * POST /api/v1/dashboards/:id/versions/:version/rollback
   */
  rollbackToVersion: (id: string, version: number): Promise<Dashboard> =>
    apiClient.post<Dashboard>(`${BASE_PATH}/${id}/versions/${version}/rollback`),

  // ============ Widget 管理 ============

  /**
   * 获取 Widget 列表
   * GET /api/v1/dashboards/:id/widgets
   */
  getWidgets: (id: string): Promise<WidgetLayout[]> =>
    apiClient.get<WidgetLayout[]>(`${BASE_PATH}/${id}/widgets`),

  /**
   * 添加 Widget
   * POST /api/v1/dashboards/:id/widgets
   */
  addWidget: (id: string, data: AddWidgetRequest): Promise<WidgetLayout> =>
    apiClient.post<WidgetLayout>(`${BASE_PATH}/${id}/widgets`, data),

  /**
   * 更新 Widget
   * PUT /api/v1/dashboards/:id/widgets/:widgetId
   */
  updateWidget: (id: string, widgetId: string, data: UpdateWidgetRequest): Promise<WidgetLayout> =>
    apiClient.put<WidgetLayout>(`${BASE_PATH}/${id}/widgets/${widgetId}`, data),

  /**
   * 删除 Widget
   * DELETE /api/v1/dashboards/:id/widgets/:widgetId
   */
  deleteWidget: (id: string, widgetId: string): Promise<void> =>
    apiClient.delete(`${BASE_PATH}/${id}/widgets/${widgetId}`),

  /**
   * 批量更新 Widget 位置
   * PUT /api/v1/dashboards/:id/widgets/positions
   */
  updateWidgetPositions: (id: string, data: UpdateWidgetPositionsRequest): Promise<WidgetLayout[]> =>
    apiClient.put<WidgetLayout[]>(`${BASE_PATH}/${id}/widgets/positions`, data),

  /**
   * 复制 Widget
   * POST /api/v1/dashboards/:id/widgets/:widgetId/duplicate
   */
  duplicateWidget: (id: string, widgetId: string): Promise<WidgetLayout> =>
    apiClient.post<WidgetLayout>(`${BASE_PATH}/${id}/widgets/${widgetId}/duplicate`),

  // ============ 分享管理 ============

  /**
   * 获取分享设置
   * GET /api/v1/dashboards/:id/share
   */
  getShareSettings: (id: string): Promise<DashboardShareSettings> =>
    apiClient.get<DashboardShareSettings>(`${BASE_PATH}/${id}/share`),

  /**
   * 更新分享设置
   * PUT /api/v1/dashboards/:id/share
   */
  updateShareSettings: (id: string, data: Partial<DashboardShareSettings>): Promise<DashboardShareSettings> =>
    apiClient.put<DashboardShareSettings>(`${BASE_PATH}/${id}/share`, data),

  /**
   * 生成公开链接
   * POST /api/v1/dashboards/:id/share/public-link
   */
  generatePublicLink: (id: string, expiresIn?: number): Promise<{ url: string; expiresAt: string }> =>
    apiClient.post(`${BASE_PATH}/${id}/share/public-link`, { expiresIn }),

  /**
   * 撤销公开链接
   * DELETE /api/v1/dashboards/:id/share/public-link
   */
  revokePublicLink: (id: string): Promise<void> =>
    apiClient.delete(`${BASE_PATH}/${id}/share/public-link`),

  // ============ 导出功能 ============

  /**
   * 导出仪表板
   * POST /api/v1/dashboards/:id/export
   */
  export: (id: string, options: DashboardExportOptions): Promise<Blob> =>
    apiClient.post(`${BASE_PATH}/${id}/export`, options, {
      responseType: 'blob',
    }),

  /**
   * 获取导出状态
   * GET /api/v1/dashboards/:id/export/:taskId
   */
  getExportStatus: (id: string, taskId: string): Promise<{
    status: 'pending' | 'processing' | 'completed' | 'failed';
    progress?: number;
    downloadUrl?: string;
    error?: string;
  }> =>
    apiClient.get(`${BASE_PATH}/${id}/export/${taskId}`),

  // ============ 订阅管理 ============

  /**
   * 获取订阅列表
   * GET /api/v1/dashboards/:id/subscriptions
   */
  getSubscriptions: (id: string): Promise<DashboardSubscription[]> =>
    apiClient.get<DashboardSubscription[]>(`${BASE_PATH}/${id}/subscriptions`),

  /**
   * 创建订阅
   * POST /api/v1/dashboards/:id/subscriptions
   */
  createSubscription: (id: string, data: Omit<DashboardSubscription, 'id' | 'dashboardId' | 'userId' | 'lastSent' | 'nextSend'>): Promise<DashboardSubscription> =>
    apiClient.post<DashboardSubscription>(`${BASE_PATH}/${id}/subscriptions`, data),

  /**
   * 更新订阅
   * PUT /api/v1/dashboards/:id/subscriptions/:subId
   */
  updateSubscription: (id: string, subId: string, data: Partial<DashboardSubscription>): Promise<DashboardSubscription> =>
    apiClient.put<DashboardSubscription>(`${BASE_PATH}/${id}/subscriptions/${subId}`, data),

  /**
   * 删除订阅
   * DELETE /api/v1/dashboards/:id/subscriptions/:subId
   */
  deleteSubscription: (id: string, subId: string): Promise<void> =>
    apiClient.delete(`${BASE_PATH}/${id}/subscriptions/${subId}`),

  // ============ 其他功能 ============

  /**
   * 刷新仪表板数据
   * POST /api/v1/dashboards/:id/refresh
   */
  refresh: (id: string): Promise<{
    status: string;
    refreshedAt: string;
    widgetResults: Record<string, { success: boolean; error?: string }>;
  }> =>
    apiClient.post(`${BASE_PATH}/${id}/refresh`),

  /**
   * 获取仪表板缩略图
   * GET /api/v1/dashboards/:id/thumbnail
   */
  getThumbnail: (id: string): Promise<string> =>
    apiClient.get<string>(`${BASE_PATH}/${id}/thumbnail`),

  /**
   * 更新仪表板缩略图
   * POST /api/v1/dashboards/:id/thumbnail
   */
  updateThumbnail: (id: string, imageData: string): Promise<{ thumbnailUrl: string }> =>
    apiClient.post(`${BASE_PATH}/${id}/thumbnail`, { imageData }),

  /**
   * 获取最近访问的仪表板
   * GET /api/v1/dashboards/recent
   */
  getRecent: (limit?: number): Promise<Dashboard[]> =>
    apiClient.get<Dashboard[]>(`${BASE_PATH}/recent`, { params: { limit } }),

  /**
   * 获取收藏的仪表板
   * GET /api/v1/dashboards/favorites
   */
  getFavorites: (): Promise<Dashboard[]> =>
    apiClient.get<Dashboard[]>(`${BASE_PATH}/favorites`),

  /**
   * 收藏仪表板
   * POST /api/v1/dashboards/:id/favorite
   */
  addToFavorites: (id: string): Promise<void> =>
    apiClient.post(`${BASE_PATH}/${id}/favorite`),

  /**
   * 取消收藏
   * DELETE /api/v1/dashboards/:id/favorite
   */
  removeFromFavorites: (id: string): Promise<void> =>
    apiClient.delete(`${BASE_PATH}/${id}/favorite`),
};
