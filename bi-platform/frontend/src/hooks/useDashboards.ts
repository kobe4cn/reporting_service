/**
 * 仪表板查询 Hooks
 */

import { useQuery, useInfiniteQuery } from '@tanstack/react-query';
import { dashboardService, type DashboardListParams } from '@/services';

// Query Keys
export const dashboardKeys = {
  all: ['dashboards'] as const,
  lists: () => [...dashboardKeys.all, 'list'] as const,
  list: (params?: DashboardListParams) => [...dashboardKeys.lists(), params] as const,
  details: () => [...dashboardKeys.all, 'detail'] as const,
  detail: (id: string) => [...dashboardKeys.details(), id] as const,
  widgets: (id: string) => [...dashboardKeys.detail(id), 'widgets'] as const,
  versions: (id: string) => [...dashboardKeys.detail(id), 'versions'] as const,
  version: (id: string, version: number) =>
    [...dashboardKeys.versions(id), version] as const,
  share: (id: string) => [...dashboardKeys.detail(id), 'share'] as const,
  subscriptions: (id: string) => [...dashboardKeys.detail(id), 'subscriptions'] as const,
  recent: () => [...dashboardKeys.all, 'recent'] as const,
  favorites: () => [...dashboardKeys.all, 'favorites'] as const,
};

/**
 * 获取仪表板列表
 */
export function useDashboards(params?: DashboardListParams) {
  return useQuery({
    queryKey: dashboardKeys.list(params),
    queryFn: () => dashboardService.list(params),
  });
}

/**
 * 获取仪表板列表 (无限滚动)
 */
export function useDashboardsInfinite(params?: Omit<DashboardListParams, 'page'>) {
  return useInfiniteQuery({
    queryKey: dashboardKeys.list(params),
    queryFn: ({ pageParam = 1 }) =>
      dashboardService.list({ ...params, page: pageParam }),
    getNextPageParam: (lastPage, pages) => {
      const totalPages = Math.ceil(lastPage.total / (params?.pageSize ?? 20));
      return pages.length < totalPages ? pages.length + 1 : undefined;
    },
    initialPageParam: 1,
  });
}

/**
 * 获取仪表板详情
 */
export function useDashboard(id: string, enabled = true) {
  return useQuery({
    queryKey: dashboardKeys.detail(id),
    queryFn: () => dashboardService.getById(id),
    enabled: enabled && !!id,
  });
}

/**
 * 获取仪表板 Widgets
 */
export function useDashboardWidgets(id: string, enabled = true) {
  return useQuery({
    queryKey: dashboardKeys.widgets(id),
    queryFn: () => dashboardService.getWidgets(id),
    enabled: enabled && !!id,
  });
}

/**
 * 获取仪表板版本列表
 */
export function useDashboardVersions(id: string, enabled = true) {
  return useQuery({
    queryKey: dashboardKeys.versions(id),
    queryFn: () => dashboardService.getVersions(id),
    enabled: enabled && !!id,
  });
}

/**
 * 获取仪表板特定版本
 */
export function useDashboardVersion(id: string, version: number, enabled = true) {
  return useQuery({
    queryKey: dashboardKeys.version(id, version),
    queryFn: () => dashboardService.getVersion(id, version),
    enabled: enabled && !!id && version > 0,
  });
}

/**
 * 获取仪表板分享设置
 */
export function useDashboardShare(id: string, enabled = true) {
  return useQuery({
    queryKey: dashboardKeys.share(id),
    queryFn: () => dashboardService.getShareSettings(id),
    enabled: enabled && !!id,
  });
}

/**
 * 获取仪表板订阅列表
 */
export function useDashboardSubscriptions(id: string, enabled = true) {
  return useQuery({
    queryKey: dashboardKeys.subscriptions(id),
    queryFn: () => dashboardService.getSubscriptions(id),
    enabled: enabled && !!id,
  });
}

/**
 * 获取最近访问的仪表板
 */
export function useRecentDashboards(limit?: number) {
  return useQuery({
    queryKey: dashboardKeys.recent(),
    queryFn: () => dashboardService.getRecent(limit),
    staleTime: 60 * 1000, // 1 分钟
  });
}

/**
 * 获取收藏的仪表板
 */
export function useFavoriteDashboards() {
  return useQuery({
    queryKey: dashboardKeys.favorites(),
    queryFn: () => dashboardService.getFavorites(),
  });
}
