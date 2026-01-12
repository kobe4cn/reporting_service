/**
 * uiStore 测试
 */

import { describe, it, expect, beforeEach, vi } from 'vitest';
import { useUIStore } from '../uiStore';

describe('uiStore', () => {
  beforeEach(() => {
    // 重置 store 状态
    useUIStore.setState({
      theme: 'system',
      resolvedTheme: 'light',
      sidebarCollapsed: false,
      breadcrumbs: [],
      notifications: [],
    });
  });

  describe('theme', () => {
    it('setTheme 应该设置主题', () => {
      useUIStore.getState().setTheme('dark');
      expect(useUIStore.getState().theme).toBe('dark');

      useUIStore.getState().setTheme('light');
      expect(useUIStore.getState().theme).toBe('light');
    });

    it('setTheme 为 light 时 resolvedTheme 应该是 light', () => {
      useUIStore.getState().setTheme('light');
      expect(useUIStore.getState().resolvedTheme).toBe('light');
    });

    it('setTheme 为 dark 时 resolvedTheme 应该是 dark', () => {
      useUIStore.getState().setTheme('dark');
      expect(useUIStore.getState().resolvedTheme).toBe('dark');
    });
  });

  describe('sidebar', () => {
    it('toggleSidebar 应该切换侧边栏状态', () => {
      expect(useUIStore.getState().sidebarCollapsed).toBe(false);

      useUIStore.getState().toggleSidebar();
      expect(useUIStore.getState().sidebarCollapsed).toBe(true);

      useUIStore.getState().toggleSidebar();
      expect(useUIStore.getState().sidebarCollapsed).toBe(false);
    });

    it('setSidebarCollapsed 应该直接设置状态', () => {
      useUIStore.getState().setSidebarCollapsed(true);
      expect(useUIStore.getState().sidebarCollapsed).toBe(true);

      useUIStore.getState().setSidebarCollapsed(false);
      expect(useUIStore.getState().sidebarCollapsed).toBe(false);
    });
  });

  describe('breadcrumbs', () => {
    it('setBreadcrumbs 应该设置面包屑', () => {
      const breadcrumbs = [
        { text: '首页', href: '/' },
        { text: '仪表板', href: '/dashboards' },
      ];

      useUIStore.getState().setBreadcrumbs(breadcrumbs);
      expect(useUIStore.getState().breadcrumbs).toEqual(breadcrumbs);
    });

    it('setBreadcrumbs 空数组应该清空面包屑', () => {
      useUIStore.setState({
        breadcrumbs: [{ text: '首页', href: '/' }],
      });

      useUIStore.getState().setBreadcrumbs([]);
      expect(useUIStore.getState().breadcrumbs).toHaveLength(0);
    });
  });

  describe('notifications', () => {
    it('addNotification 应该添加通知', () => {
      useUIStore.getState().addNotification({
        type: 'success',
        content: 'Test notification',
      });

      const notifications = useUIStore.getState().notifications;
      expect(notifications).toHaveLength(1);
      expect(notifications[0].content).toBe('Test notification');
      expect(notifications[0].type).toBe('success');
    });

    it('addNotification 应该自动生成 id', () => {
      useUIStore.getState().addNotification({
        type: 'info',
        content: 'Test',
      });

      const notification = useUIStore.getState().notifications[0];
      expect(notification.id).toBeDefined();
    });

    it('addNotification 应该使用提供的 id', () => {
      useUIStore.getState().addNotification({
        id: 'custom-id',
        type: 'info',
        content: 'Test',
      });

      const notification = useUIStore.getState().notifications[0];
      expect(notification.id).toBe('custom-id');
    });

    it('removeNotification 应该移除指定通知', () => {
      useUIStore.getState().addNotification({
        id: 'notif-1',
        type: 'info',
        content: 'Test 1',
      });
      useUIStore.getState().addNotification({
        id: 'notif-2',
        type: 'info',
        content: 'Test 2',
      });

      useUIStore.getState().removeNotification('notif-1');

      const notifications = useUIStore.getState().notifications;
      expect(notifications).toHaveLength(1);
      expect(notifications[0].id).toBe('notif-2');
    });

    it('clearNotifications 应该清空所有通知', () => {
      useUIStore.getState().addNotification({ type: 'info', content: 'Test 1' });
      useUIStore.getState().addNotification({ type: 'info', content: 'Test 2' });

      useUIStore.getState().clearNotifications();

      expect(useUIStore.getState().notifications).toHaveLength(0);
    });

    it('通知应该支持多种类型', () => {
      const types = ['success', 'error', 'warning', 'info'] as const;

      types.forEach((type) => {
        useUIStore.getState().addNotification({ type, content: `${type} notification` });
      });

      const notifications = useUIStore.getState().notifications;
      expect(notifications).toHaveLength(4);
      types.forEach((type, index) => {
        expect(notifications[index].type).toBe(type);
      });
    });
  });
});
