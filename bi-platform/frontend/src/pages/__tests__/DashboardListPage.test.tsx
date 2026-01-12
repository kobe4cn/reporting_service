/**
 * DashboardListPage 测试
 */

import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import { BrowserRouter } from 'react-router-dom';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import React from 'react';
import { DashboardListPage } from '../DashboardListPage';
import * as dashboardService from '@/services/dashboard.service';
import type { Dashboard, PageResponse } from '@/types';

// Mock services
vi.mock('@/services/dashboard.service', () => ({
  getDashboards: vi.fn(),
  deleteDashboard: vi.fn(),
  duplicateDashboard: vi.fn(),
}));

// Mock stores
vi.mock('@/stores', () => ({
  useUIStore: vi.fn(() => ({
    resolvedTheme: 'light',
    setBreadcrumbs: vi.fn(),
  })),
  useAuthStore: vi.fn(() => ({
    user: { id: 'user-1', name: 'Test User' },
  })),
}));

const createWrapper = () => {
  const queryClient = new QueryClient({
    defaultOptions: {
      queries: { retry: false },
    },
  });

  return ({ children }: { children: React.ReactNode }) =>
    React.createElement(
      QueryClientProvider,
      { client: queryClient },
      React.createElement(BrowserRouter, null, children)
    );
};

describe('DashboardListPage', () => {
  const mockDashboards: Dashboard[] = [
    {
      id: 'dash-1',
      tenantId: 'tenant-1',
      workspaceId: 'ws-1',
      name: '销售仪表板',
      description: '显示销售数据',
      layout: { widgets: [], filters: [], gridConfig: { columns: 12, rowHeight: 50, gap: 16 } },
      status: 'published',
      createdBy: 'user-1',
      createdAt: new Date().toISOString(),
      updatedAt: new Date().toISOString(),
    },
    {
      id: 'dash-2',
      tenantId: 'tenant-1',
      workspaceId: 'ws-1',
      name: '运营仪表板',
      description: '显示运营数据',
      layout: { widgets: [], filters: [], gridConfig: { columns: 12, rowHeight: 50, gap: 16 } },
      status: 'draft',
      createdBy: 'user-1',
      createdAt: new Date().toISOString(),
      updatedAt: new Date().toISOString(),
    },
  ];

  const mockPageResponse: PageResponse<Dashboard> = {
    items: mockDashboards,
    total: 2,
    page: 1,
    pageSize: 20,
    totalPages: 1,
  };

  beforeEach(() => {
    vi.clearAllMocks();
    vi.mocked(dashboardService.getDashboards).mockResolvedValue(mockPageResponse);
  });

  it('应该渲染页面标题', async () => {
    render(<DashboardListPage />, { wrapper: createWrapper() });

    expect(screen.getByText('仪表板')).toBeInTheDocument();
  });

  it('应该显示仪表板列表', async () => {
    render(<DashboardListPage />, { wrapper: createWrapper() });

    await waitFor(() => {
      expect(screen.getByText('销售仪表板')).toBeInTheDocument();
      expect(screen.getByText('运营仪表板')).toBeInTheDocument();
    });
  });

  it('应该显示创建按钮', () => {
    render(<DashboardListPage />, { wrapper: createWrapper() });

    expect(screen.getByText('创建仪表板')).toBeInTheDocument();
  });

  it('应该支持搜索过滤', async () => {
    render(<DashboardListPage />, { wrapper: createWrapper() });

    await waitFor(() => {
      expect(screen.getByText('销售仪表板')).toBeInTheDocument();
    });

    const searchInput = screen.getByPlaceholderText('搜索仪表板...');
    fireEvent.change(searchInput, { target: { value: '销售' } });

    // 搜索后应该过滤结果
    await waitFor(() => {
      expect(screen.getByText('销售仪表板')).toBeInTheDocument();
    });
  });

  it('应该显示状态标签', async () => {
    render(<DashboardListPage />, { wrapper: createWrapper() });

    await waitFor(() => {
      expect(screen.getByText('已发布')).toBeInTheDocument();
      expect(screen.getByText('草稿')).toBeInTheDocument();
    });
  });

  it('加载中应该显示加载指示器', () => {
    vi.mocked(dashboardService.getDashboards).mockImplementation(
      () => new Promise(() => {})
    );

    render(<DashboardListPage />, { wrapper: createWrapper() });

    expect(screen.getByText(/加载中|Loading/i)).toBeInTheDocument();
  });

  it('空列表应该显示空状态', async () => {
    vi.mocked(dashboardService.getDashboards).mockResolvedValue({
      items: [],
      total: 0,
      page: 1,
      pageSize: 20,
      totalPages: 0,
    });

    render(<DashboardListPage />, { wrapper: createWrapper() });

    await waitFor(() => {
      expect(screen.getByText(/暂无仪表板|没有数据/i)).toBeInTheDocument();
    });
  });

  it('删除应该弹出确认对话框', async () => {
    render(<DashboardListPage />, { wrapper: createWrapper() });

    await waitFor(() => {
      expect(screen.getByText('销售仪表板')).toBeInTheDocument();
    });

    // 找到删除按钮并点击
    const deleteButtons = screen.getAllByRole('button', { name: /删除/i });
    fireEvent.click(deleteButtons[0]);

    // 应该显示确认对话框
    await waitFor(() => {
      expect(screen.getByText(/确认删除|确定要删除/i)).toBeInTheDocument();
    });
  });

  it('确认删除应该调用删除服务', async () => {
    vi.mocked(dashboardService.deleteDashboard).mockResolvedValue(undefined);

    render(<DashboardListPage />, { wrapper: createWrapper() });

    await waitFor(() => {
      expect(screen.getByText('销售仪表板')).toBeInTheDocument();
    });

    // 点击删除按钮
    const deleteButtons = screen.getAllByRole('button', { name: /删除/i });
    fireEvent.click(deleteButtons[0]);

    // 确认删除
    await waitFor(() => {
      const confirmButton = screen.getByRole('button', { name: /确认|确定/i });
      fireEvent.click(confirmButton);
    });

    await waitFor(() => {
      expect(dashboardService.deleteDashboard).toHaveBeenCalledWith('dash-1');
    });
  });

  it('复制仪表板应该调用复制服务', async () => {
    vi.mocked(dashboardService.duplicateDashboard).mockResolvedValue({
      ...mockDashboards[0],
      id: 'dash-3',
      name: '销售仪表板 (副本)',
    });

    render(<DashboardListPage />, { wrapper: createWrapper() });

    await waitFor(() => {
      expect(screen.getByText('销售仪表板')).toBeInTheDocument();
    });

    // 找到复制按钮并点击
    const duplicateButtons = screen.getAllByRole('button', { name: /复制/i });
    fireEvent.click(duplicateButtons[0]);

    await waitFor(() => {
      expect(dashboardService.duplicateDashboard).toHaveBeenCalledWith('dash-1');
    });
  });

  it('应该支持分页', async () => {
    const manyDashboards = Array.from({ length: 25 }, (_, i) => ({
      ...mockDashboards[0],
      id: `dash-${i}`,
      name: `仪表板 ${i + 1}`,
    }));

    vi.mocked(dashboardService.getDashboards).mockResolvedValue({
      items: manyDashboards.slice(0, 20),
      total: 25,
      page: 1,
      pageSize: 20,
      totalPages: 2,
    });

    render(<DashboardListPage />, { wrapper: createWrapper() });

    await waitFor(() => {
      expect(screen.getByText('仪表板 1')).toBeInTheDocument();
    });

    // 应该显示分页控件
    expect(screen.getByText(/1.*\/.*2|下一页/i)).toBeInTheDocument();
  });
});
