/**
 * useDashboards hook 测试
 */

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { renderHook, waitFor } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import React from 'react';
import { useDashboards, useDashboard, useDashboardMutations } from '../useDashboards';
import * as dashboardService from '@/services/dashboard.service';
import type { Dashboard, PageResponse } from '@/types';

// Mock dashboard service
vi.mock('@/services/dashboard.service', () => ({
  getDashboards: vi.fn(),
  getDashboard: vi.fn(),
  createDashboard: vi.fn(),
  updateDashboard: vi.fn(),
  deleteDashboard: vi.fn(),
}));

const createWrapper = () => {
  const queryClient = new QueryClient({
    defaultOptions: {
      queries: {
        retry: false,
      },
    },
  });
  return ({ children }: { children: React.ReactNode }) =>
    React.createElement(QueryClientProvider, { client: queryClient }, children);
};

describe('useDashboards', () => {
  const mockDashboard: Dashboard = {
    id: 'dash-1',
    tenantId: 'tenant-1',
    workspaceId: 'ws-1',
    name: 'Test Dashboard',
    description: 'Test description',
    layout: {
      widgets: [],
      filters: [],
      gridConfig: { columns: 12, rowHeight: 50, gap: 16 },
    },
    status: 'published',
    createdBy: 'user-1',
    createdAt: new Date().toISOString(),
    updatedAt: new Date().toISOString(),
  };

  const mockPageResponse: PageResponse<Dashboard> = {
    items: [mockDashboard],
    total: 1,
    page: 1,
    pageSize: 20,
    totalPages: 1,
  };

  beforeEach(() => {
    vi.clearAllMocks();
  });

  describe('useDashboards', () => {
    it('应该获取仪表板列表', async () => {
      vi.mocked(dashboardService.getDashboards).mockResolvedValue(mockPageResponse);

      const { result } = renderHook(() => useDashboards({ page: 1, pageSize: 20 }), {
        wrapper: createWrapper(),
      });

      await waitFor(() => expect(result.current.isSuccess).toBe(true));

      expect(result.current.data).toEqual(mockPageResponse);
      expect(dashboardService.getDashboards).toHaveBeenCalledWith({ page: 1, pageSize: 20 });
    });

    it('应该处理加载状态', () => {
      vi.mocked(dashboardService.getDashboards).mockImplementation(
        () => new Promise(() => {})
      );

      const { result } = renderHook(() => useDashboards({ page: 1, pageSize: 20 }), {
        wrapper: createWrapper(),
      });

      expect(result.current.isLoading).toBe(true);
    });

    it('应该处理错误状态', async () => {
      const error = new Error('Failed to fetch');
      vi.mocked(dashboardService.getDashboards).mockRejectedValue(error);

      const { result } = renderHook(() => useDashboards({ page: 1, pageSize: 20 }), {
        wrapper: createWrapper(),
      });

      await waitFor(() => expect(result.current.isError).toBe(true));

      expect(result.current.error).toBeDefined();
    });
  });

  describe('useDashboard', () => {
    it('应该获取单个仪表板', async () => {
      vi.mocked(dashboardService.getDashboard).mockResolvedValue(mockDashboard);

      const { result } = renderHook(() => useDashboard('dash-1'), {
        wrapper: createWrapper(),
      });

      await waitFor(() => expect(result.current.isSuccess).toBe(true));

      expect(result.current.data).toEqual(mockDashboard);
      expect(dashboardService.getDashboard).toHaveBeenCalledWith('dash-1');
    });

    it('id 为空时不应该发起请求', () => {
      const { result } = renderHook(() => useDashboard(''), {
        wrapper: createWrapper(),
      });

      expect(result.current.isLoading).toBe(false);
      expect(dashboardService.getDashboard).not.toHaveBeenCalled();
    });
  });

  describe('useDashboardMutations', () => {
    it('createDashboard 应该创建仪表板', async () => {
      vi.mocked(dashboardService.createDashboard).mockResolvedValue(mockDashboard);

      const { result } = renderHook(() => useDashboardMutations(), {
        wrapper: createWrapper(),
      });

      const createData = {
        name: 'New Dashboard',
        description: 'New description',
      };

      result.current.createDashboard.mutate(createData);

      await waitFor(() => expect(result.current.createDashboard.isSuccess).toBe(true));

      expect(dashboardService.createDashboard).toHaveBeenCalledWith(createData);
    });

    it('updateDashboard 应该更新仪表板', async () => {
      vi.mocked(dashboardService.updateDashboard).mockResolvedValue(mockDashboard);

      const { result } = renderHook(() => useDashboardMutations(), {
        wrapper: createWrapper(),
      });

      const updateData = {
        id: 'dash-1',
        name: 'Updated Dashboard',
      };

      result.current.updateDashboard.mutate(updateData);

      await waitFor(() => expect(result.current.updateDashboard.isSuccess).toBe(true));

      expect(dashboardService.updateDashboard).toHaveBeenCalledWith('dash-1', {
        name: 'Updated Dashboard',
      });
    });

    it('deleteDashboard 应该删除仪表板', async () => {
      vi.mocked(dashboardService.deleteDashboard).mockResolvedValue(undefined);

      const { result } = renderHook(() => useDashboardMutations(), {
        wrapper: createWrapper(),
      });

      result.current.deleteDashboard.mutate('dash-1');

      await waitFor(() => expect(result.current.deleteDashboard.isSuccess).toBe(true));

      expect(dashboardService.deleteDashboard).toHaveBeenCalledWith('dash-1');
    });
  });
});
