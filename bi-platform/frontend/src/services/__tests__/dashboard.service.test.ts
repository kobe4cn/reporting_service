/**
 * dashboard.service 测试
 */

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import axios from 'axios';
import {
  getDashboards,
  getDashboard,
  createDashboard,
  updateDashboard,
  deleteDashboard,
  publishDashboard,
  duplicateDashboard,
} from '../dashboard.service';
import type { Dashboard, PageResponse } from '@/types';

// Mock axios
vi.mock('axios', () => ({
  default: {
    get: vi.fn(),
    post: vi.fn(),
    put: vi.fn(),
    patch: vi.fn(),
    delete: vi.fn(),
    create: vi.fn(() => ({
      get: vi.fn(),
      post: vi.fn(),
      put: vi.fn(),
      patch: vi.fn(),
      delete: vi.fn(),
      interceptors: {
        request: { use: vi.fn() },
        response: { use: vi.fn() },
      },
    })),
  },
}));

describe('dashboard.service', () => {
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
    status: 'draft',
    createdBy: 'user-1',
    createdAt: new Date().toISOString(),
    updatedAt: new Date().toISOString(),
  };

  beforeEach(() => {
    vi.clearAllMocks();
  });

  describe('getDashboards', () => {
    it('应该获取仪表板列表', async () => {
      const mockResponse: PageResponse<Dashboard> = {
        items: [mockDashboard],
        total: 1,
        page: 1,
        pageSize: 20,
        totalPages: 1,
      };

      vi.mocked(axios.get).mockResolvedValue({ data: mockResponse });

      const result = await getDashboards({ page: 1, pageSize: 20 });

      expect(axios.get).toHaveBeenCalledWith('/api/v1/dashboards', {
        params: { page: 1, pageSize: 20 },
      });
      expect(result).toEqual(mockResponse);
    });

    it('应该支持过滤参数', async () => {
      const mockResponse: PageResponse<Dashboard> = {
        items: [],
        total: 0,
        page: 1,
        pageSize: 20,
        totalPages: 0,
      };

      vi.mocked(axios.get).mockResolvedValue({ data: mockResponse });

      await getDashboards({ page: 1, pageSize: 20, status: 'published' });

      expect(axios.get).toHaveBeenCalledWith('/api/v1/dashboards', {
        params: { page: 1, pageSize: 20, status: 'published' },
      });
    });
  });

  describe('getDashboard', () => {
    it('应该获取单个仪表板', async () => {
      vi.mocked(axios.get).mockResolvedValue({ data: mockDashboard });

      const result = await getDashboard('dash-1');

      expect(axios.get).toHaveBeenCalledWith('/api/v1/dashboards/dash-1');
      expect(result).toEqual(mockDashboard);
    });

    it('不存在的仪表板应该抛出错误', async () => {
      vi.mocked(axios.get).mockRejectedValue({
        response: { status: 404, data: { message: 'Not found' } },
      });

      await expect(getDashboard('not-exist')).rejects.toThrow();
    });
  });

  describe('createDashboard', () => {
    it('应该创建仪表板', async () => {
      vi.mocked(axios.post).mockResolvedValue({ data: mockDashboard });

      const createData = {
        name: 'New Dashboard',
        description: 'New description',
      };

      const result = await createDashboard(createData);

      expect(axios.post).toHaveBeenCalledWith('/api/v1/dashboards', createData);
      expect(result).toEqual(mockDashboard);
    });
  });

  describe('updateDashboard', () => {
    it('应该更新仪表板', async () => {
      const updatedDashboard = { ...mockDashboard, name: 'Updated Name' };
      vi.mocked(axios.put).mockResolvedValue({ data: updatedDashboard });

      const result = await updateDashboard('dash-1', { name: 'Updated Name' });

      expect(axios.put).toHaveBeenCalledWith('/api/v1/dashboards/dash-1', {
        name: 'Updated Name',
      });
      expect(result.name).toBe('Updated Name');
    });
  });

  describe('deleteDashboard', () => {
    it('应该删除仪表板', async () => {
      vi.mocked(axios.delete).mockResolvedValue({ data: {} });

      await deleteDashboard('dash-1');

      expect(axios.delete).toHaveBeenCalledWith('/api/v1/dashboards/dash-1');
    });
  });

  describe('publishDashboard', () => {
    it('应该发布仪表板', async () => {
      const publishedDashboard = { ...mockDashboard, status: 'published' as const };
      vi.mocked(axios.post).mockResolvedValue({ data: publishedDashboard });

      const result = await publishDashboard('dash-1');

      expect(axios.post).toHaveBeenCalledWith('/api/v1/dashboards/dash-1/publish');
      expect(result.status).toBe('published');
    });
  });

  describe('duplicateDashboard', () => {
    it('应该复制仪表板', async () => {
      const duplicatedDashboard = { ...mockDashboard, id: 'dash-2', name: 'Test Dashboard (Copy)' };
      vi.mocked(axios.post).mockResolvedValue({ data: duplicatedDashboard });

      const result = await duplicateDashboard('dash-1');

      expect(axios.post).toHaveBeenCalledWith('/api/v1/dashboards/dash-1/duplicate');
      expect(result.id).not.toBe('dash-1');
    });

    it('应该支持自定义名称', async () => {
      const duplicatedDashboard = { ...mockDashboard, id: 'dash-2', name: 'My Copy' };
      vi.mocked(axios.post).mockResolvedValue({ data: duplicatedDashboard });

      const result = await duplicateDashboard('dash-1', 'My Copy');

      expect(axios.post).toHaveBeenCalledWith('/api/v1/dashboards/dash-1/duplicate', {
        name: 'My Copy',
      });
      expect(result.name).toBe('My Copy');
    });
  });
});
