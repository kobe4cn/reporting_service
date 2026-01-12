/**
 * 数据治理服务 API
 * 对接后端: /api/v1/governance/*
 */

import { apiClient } from './api';
import type {
  PageResponse,
  DataAsset,
  DataAssetSummary,
  DataAssetSearchParams,
  DataAssetSearchResponse,
  CatalogTree,
  CatalogNode,
  LineageGraph,
  LineageQueryParams,
  DataAssetTag,
  TagCategory,
  CreateTagRequest,
  UpdateTagRequest,
  UpdateAssetTagsRequest,
  UpdateAssetMetadataRequest,
  AssetQualityReport,
  AssetUsageStats,
  RelatedAsset,
  ColumnInfo,
} from '@/types';

const BASE_PATH = '/governance';

// ============ 数据目录 ============

export const catalogService = {
  /**
   * 获取目录树
   * GET /api/v1/governance/catalog/tree
   */
  getTree: (params?: {
    rootId?: string;
    depth?: number;
    includeEmpty?: boolean;
  }): Promise<CatalogTree> =>
    apiClient.get<CatalogTree>(`${BASE_PATH}/catalog/tree`, { params }),

  /**
   * 获取目录节点
   * GET /api/v1/governance/catalog/nodes/:id
   */
  getNode: (id: string): Promise<CatalogNode> =>
    apiClient.get<CatalogNode>(`${BASE_PATH}/catalog/nodes/${id}`),

  /**
   * 获取子节点
   * GET /api/v1/governance/catalog/nodes/:id/children
   */
  getChildren: (
    id: string,
    params?: { page?: number; pageSize?: number }
  ): Promise<PageResponse<CatalogNode>> =>
    apiClient.get<PageResponse<CatalogNode>>(
      `${BASE_PATH}/catalog/nodes/${id}/children`,
      { params }
    ),

  /**
   * 刷新目录
   * POST /api/v1/governance/catalog/refresh
   */
  refresh: (datasourceId?: string): Promise<{ message: string; nodesUpdated: number }> =>
    apiClient.post(`${BASE_PATH}/catalog/refresh`, { datasourceId }),
};

// ============ 数据资产 ============

export const assetService = {
  /**
   * 搜索数据资产
   * POST /api/v1/governance/assets/search
   */
  search: (params: DataAssetSearchParams): Promise<DataAssetSearchResponse> =>
    apiClient.post<DataAssetSearchResponse>(`${BASE_PATH}/assets/search`, params),

  /**
   * 获取资产列表
   * GET /api/v1/governance/assets
   */
  list: (params?: {
    page?: number;
    pageSize?: number;
    type?: string;
    status?: string;
  }): Promise<PageResponse<DataAssetSummary>> =>
    apiClient.get<PageResponse<DataAssetSummary>>(`${BASE_PATH}/assets`, { params }),

  /**
   * 获取资产详情
   * GET /api/v1/governance/assets/:id
   */
  getById: (id: string): Promise<DataAsset> =>
    apiClient.get<DataAsset>(`${BASE_PATH}/assets/${id}`),

  /**
   * 获取资产列信息
   * GET /api/v1/governance/assets/:id/columns
   */
  getColumns: (id: string): Promise<ColumnInfo[]> =>
    apiClient.get<ColumnInfo[]>(`${BASE_PATH}/assets/${id}/columns`),

  /**
   * 更新资产元数据
   * PATCH /api/v1/governance/assets/:id/metadata
   */
  updateMetadata: (id: string, data: UpdateAssetMetadataRequest): Promise<DataAsset> =>
    apiClient.patch<DataAsset>(`${BASE_PATH}/assets/${id}/metadata`, data),

  /**
   * 获取资产标签
   * GET /api/v1/governance/assets/:id/tags
   */
  getTags: (id: string): Promise<DataAssetTag[]> =>
    apiClient.get<DataAssetTag[]>(`${BASE_PATH}/assets/${id}/tags`),

  /**
   * 更新资产标签
   * PUT /api/v1/governance/assets/:id/tags
   */
  updateTags: (id: string, data: UpdateAssetTagsRequest): Promise<DataAssetTag[]> =>
    apiClient.put<DataAssetTag[]>(`${BASE_PATH}/assets/${id}/tags`, data),

  /**
   * 获取资产质量报告
   * GET /api/v1/governance/assets/:id/quality
   */
  getQualityReport: (id: string): Promise<AssetQualityReport> =>
    apiClient.get<AssetQualityReport>(`${BASE_PATH}/assets/${id}/quality`),

  /**
   * 获取资产使用统计
   * GET /api/v1/governance/assets/:id/usage
   */
  getUsageStats: (id: string): Promise<AssetUsageStats> =>
    apiClient.get<AssetUsageStats>(`${BASE_PATH}/assets/${id}/usage`),

  /**
   * 获取相关资产
   * GET /api/v1/governance/assets/:id/related
   */
  getRelated: (
    id: string,
    params?: { limit?: number; types?: string[] }
  ): Promise<RelatedAsset[]> =>
    apiClient.get<RelatedAsset[]>(`${BASE_PATH}/assets/${id}/related`, { params }),

  /**
   * 收藏资产
   * POST /api/v1/governance/assets/:id/bookmark
   */
  bookmark: (id: string): Promise<{ bookmarked: boolean }> =>
    apiClient.post(`${BASE_PATH}/assets/${id}/bookmark`),

  /**
   * 取消收藏
   * DELETE /api/v1/governance/assets/:id/bookmark
   */
  unbookmark: (id: string): Promise<{ bookmarked: boolean }> =>
    apiClient.delete(`${BASE_PATH}/assets/${id}/bookmark`),
};

// ============ 数据血缘 ============

export const lineageService = {
  /**
   * 获取血缘关系图
   * GET /api/v1/governance/lineage/:assetId
   */
  getLineage: (params: LineageQueryParams): Promise<LineageGraph> =>
    apiClient.get<LineageGraph>(`${BASE_PATH}/lineage/${params.assetId}`, {
      params: {
        direction: params.direction || 'both',
        depth: params.depth || 3,
        includeColumns: params.includeColumns || false,
      },
    }),

  /**
   * 获取上游资产
   * GET /api/v1/governance/lineage/:assetId/upstream
   */
  getUpstream: (
    assetId: string,
    depth?: number
  ): Promise<LineageGraph> =>
    apiClient.get<LineageGraph>(`${BASE_PATH}/lineage/${assetId}/upstream`, {
      params: { depth: depth || 3 },
    }),

  /**
   * 获取下游资产
   * GET /api/v1/governance/lineage/:assetId/downstream
   */
  getDownstream: (
    assetId: string,
    depth?: number
  ): Promise<LineageGraph> =>
    apiClient.get<LineageGraph>(`${BASE_PATH}/lineage/${assetId}/downstream`, {
      params: { depth: depth || 3 },
    }),

  /**
   * 获取列级血缘
   * GET /api/v1/governance/lineage/:assetId/columns/:columnId
   */
  getColumnLineage: (
    assetId: string,
    columnId: string,
    direction?: 'upstream' | 'downstream' | 'both'
  ): Promise<LineageGraph> =>
    apiClient.get<LineageGraph>(
      `${BASE_PATH}/lineage/${assetId}/columns/${columnId}`,
      { params: { direction: direction || 'both' } }
    ),

  /**
   * 刷新血缘关系
   * POST /api/v1/governance/lineage/refresh
   */
  refresh: (assetId?: string): Promise<{ message: string; edgesUpdated: number }> =>
    apiClient.post(`${BASE_PATH}/lineage/refresh`, { assetId }),
};

// ============ 标签管理 ============

export const tagService = {
  /**
   * 获取所有标签
   * GET /api/v1/governance/tags
   */
  list: (params?: {
    category?: string;
    search?: string;
  }): Promise<DataAssetTag[]> =>
    apiClient.get<DataAssetTag[]>(`${BASE_PATH}/tags`, { params }),

  /**
   * 获取标签分类
   * GET /api/v1/governance/tags/categories
   */
  getCategories: (): Promise<TagCategory[]> =>
    apiClient.get<TagCategory[]>(`${BASE_PATH}/tags/categories`),

  /**
   * 创建标签
   * POST /api/v1/governance/tags
   */
  create: (data: CreateTagRequest): Promise<DataAssetTag> =>
    apiClient.post<DataAssetTag>(`${BASE_PATH}/tags`, data),

  /**
   * 更新标签
   * PUT /api/v1/governance/tags/:id
   */
  update: (id: string, data: UpdateTagRequest): Promise<DataAssetTag> =>
    apiClient.put<DataAssetTag>(`${BASE_PATH}/tags/${id}`, data),

  /**
   * 删除标签
   * DELETE /api/v1/governance/tags/:id
   */
  delete: (id: string): Promise<{ message: string }> =>
    apiClient.delete(`${BASE_PATH}/tags/${id}`),

  /**
   * 获取标签使用统计
   * GET /api/v1/governance/tags/:id/usage
   */
  getUsage: (id: string): Promise<{ assetCount: number; assets: DataAssetSummary[] }> =>
    apiClient.get(`${BASE_PATH}/tags/${id}/usage`),
};

// ============ 热门与推荐 ============

export const recommendationService = {
  /**
   * 获取热门资产
   * GET /api/v1/governance/recommendations/popular
   */
  getPopular: (params?: {
    type?: string;
    limit?: number;
    period?: 'day' | 'week' | 'month';
  }): Promise<DataAssetSummary[]> =>
    apiClient.get<DataAssetSummary[]>(`${BASE_PATH}/recommendations/popular`, { params }),

  /**
   * 获取最近访问
   * GET /api/v1/governance/recommendations/recent
   */
  getRecent: (limit?: number): Promise<DataAssetSummary[]> =>
    apiClient.get<DataAssetSummary[]>(`${BASE_PATH}/recommendations/recent`, {
      params: { limit: limit || 10 },
    }),

  /**
   * 获取收藏资产
   * GET /api/v1/governance/recommendations/bookmarks
   */
  getBookmarks: (params?: {
    page?: number;
    pageSize?: number;
  }): Promise<PageResponse<DataAssetSummary>> =>
    apiClient.get<PageResponse<DataAssetSummary>>(
      `${BASE_PATH}/recommendations/bookmarks`,
      { params }
    ),

  /**
   * 获取推荐资产
   * GET /api/v1/governance/recommendations/suggested
   */
  getSuggested: (limit?: number): Promise<DataAssetSummary[]> =>
    apiClient.get<DataAssetSummary[]>(`${BASE_PATH}/recommendations/suggested`, {
      params: { limit: limit || 10 },
    }),
};

// 统一导出
export const governanceService = {
  catalog: catalogService,
  assets: assetService,
  lineage: lineageService,
  tags: tagService,
  recommendations: recommendationService,
};

export default governanceService;
