/**
 * dashboardStore 测试
 */

import { describe, it, expect, beforeEach } from 'vitest';
import { useDashboardStore } from '../dashboardStore';
import type { Dashboard, WidgetLayout } from '@/types';

describe('dashboardStore', () => {
  beforeEach(() => {
    // 重置 store 状态
    useDashboardStore.setState({
      currentDashboard: null,
      widgets: [],
      selection: { widgetIds: [] },
      isDirty: false,
      isEditing: false,
      history: { past: [], future: [] },
    });
  });

  describe('setDashboard', () => {
    it('应该设置当前仪表板', () => {
      const dashboard: Dashboard = {
        id: 'dash-1',
        tenantId: 'tenant-1',
        workspaceId: 'ws-1',
        name: 'Test Dashboard',
        description: 'Test description',
        layout: { widgets: [], filters: [], gridConfig: { columns: 12, rowHeight: 50, gap: 16 } },
        status: 'draft',
        createdBy: 'user-1',
        createdAt: new Date().toISOString(),
        updatedAt: new Date().toISOString(),
      };

      useDashboardStore.getState().setDashboard(dashboard);

      expect(useDashboardStore.getState().currentDashboard).toEqual(dashboard);
    });

    it('设置仪表板应该重置 dirty 状态', () => {
      useDashboardStore.setState({ isDirty: true });

      const dashboard: Dashboard = {
        id: 'dash-1',
        tenantId: 'tenant-1',
        workspaceId: 'ws-1',
        name: 'Test Dashboard',
        description: '',
        layout: { widgets: [], filters: [], gridConfig: { columns: 12, rowHeight: 50, gap: 16 } },
        status: 'draft',
        createdBy: 'user-1',
        createdAt: new Date().toISOString(),
        updatedAt: new Date().toISOString(),
      };

      useDashboardStore.getState().setDashboard(dashboard);

      expect(useDashboardStore.getState().isDirty).toBe(false);
    });
  });

  describe('widgets 操作', () => {
    const mockWidget: WidgetLayout = {
      id: 'widget-1',
      widgetId: 'w-1',
      x: 0,
      y: 0,
      width: 4,
      height: 3,
      minWidth: 2,
      minHeight: 2,
    };

    it('addWidget 应该添加新 widget', () => {
      useDashboardStore.getState().addWidget(mockWidget);

      const widgets = useDashboardStore.getState().widgets;
      expect(widgets).toHaveLength(1);
      expect(widgets[0]).toEqual(mockWidget);
    });

    it('addWidget 应该设置 isDirty 为 true', () => {
      useDashboardStore.getState().addWidget(mockWidget);

      expect(useDashboardStore.getState().isDirty).toBe(true);
    });

    it('removeWidget 应该移除 widget', () => {
      useDashboardStore.setState({ widgets: [mockWidget] });

      useDashboardStore.getState().removeWidget('widget-1');

      expect(useDashboardStore.getState().widgets).toHaveLength(0);
    });

    it('updateWidget 应该更新 widget 属性', () => {
      useDashboardStore.setState({ widgets: [mockWidget] });

      useDashboardStore.getState().updateWidget('widget-1', { x: 5, y: 5 });

      const updated = useDashboardStore.getState().widgets[0];
      expect(updated.x).toBe(5);
      expect(updated.y).toBe(5);
    });

    it('updateWidget 应该保留未更新的属性', () => {
      useDashboardStore.setState({ widgets: [mockWidget] });

      useDashboardStore.getState().updateWidget('widget-1', { x: 5 });

      const updated = useDashboardStore.getState().widgets[0];
      expect(updated.y).toBe(0);
      expect(updated.width).toBe(4);
    });
  });

  describe('selection 操作', () => {
    const widgets: WidgetLayout[] = [
      { id: 'widget-1', widgetId: 'w-1', x: 0, y: 0, width: 4, height: 3, minWidth: 2, minHeight: 2 },
      { id: 'widget-2', widgetId: 'w-2', x: 4, y: 0, width: 4, height: 3, minWidth: 2, minHeight: 2 },
    ];

    beforeEach(() => {
      useDashboardStore.setState({ widgets });
    });

    it('selectWidget 应该选中 widget', () => {
      useDashboardStore.getState().selectWidget('widget-1');

      expect(useDashboardStore.getState().selection.widgetIds).toContain('widget-1');
    });

    it('selectWidget 多选模式应该累加选择', () => {
      useDashboardStore.getState().selectWidget('widget-1');
      useDashboardStore.getState().selectWidget('widget-2', true);

      const selection = useDashboardStore.getState().selection.widgetIds;
      expect(selection).toContain('widget-1');
      expect(selection).toContain('widget-2');
    });

    it('selectWidget 非多选模式应该替换选择', () => {
      useDashboardStore.getState().selectWidget('widget-1');
      useDashboardStore.getState().selectWidget('widget-2', false);

      const selection = useDashboardStore.getState().selection.widgetIds;
      expect(selection).not.toContain('widget-1');
      expect(selection).toContain('widget-2');
    });

    it('clearSelection 应该清空选择', () => {
      useDashboardStore.getState().selectWidget('widget-1');
      useDashboardStore.getState().selectWidget('widget-2', true);

      useDashboardStore.getState().clearSelection();

      expect(useDashboardStore.getState().selection.widgetIds).toHaveLength(0);
    });
  });

  describe('editing 状态', () => {
    it('setEditing 应该设置编辑状态', () => {
      useDashboardStore.getState().setEditing(true);
      expect(useDashboardStore.getState().isEditing).toBe(true);

      useDashboardStore.getState().setEditing(false);
      expect(useDashboardStore.getState().isEditing).toBe(false);
    });
  });

  describe('历史记录操作', () => {
    const widget1: WidgetLayout = {
      id: 'widget-1',
      widgetId: 'w-1',
      x: 0,
      y: 0,
      width: 4,
      height: 3,
      minWidth: 2,
      minHeight: 2,
    };

    it('操作应该记录到历史', () => {
      useDashboardStore.getState().addWidget(widget1);

      expect(useDashboardStore.getState().history.past.length).toBeGreaterThan(0);
    });

    it('undo 应该恢复上一个状态', () => {
      useDashboardStore.getState().addWidget(widget1);
      expect(useDashboardStore.getState().widgets).toHaveLength(1);

      useDashboardStore.getState().undo();
      expect(useDashboardStore.getState().widgets).toHaveLength(0);
    });

    it('redo 应该恢复撤销的操作', () => {
      useDashboardStore.getState().addWidget(widget1);
      useDashboardStore.getState().undo();
      expect(useDashboardStore.getState().widgets).toHaveLength(0);

      useDashboardStore.getState().redo();
      expect(useDashboardStore.getState().widgets).toHaveLength(1);
    });

    it('canUndo 应该正确反映状态', () => {
      expect(useDashboardStore.getState().canUndo).toBe(false);

      useDashboardStore.getState().addWidget(widget1);
      expect(useDashboardStore.getState().canUndo).toBe(true);
    });

    it('canRedo 应该正确反映状态', () => {
      useDashboardStore.getState().addWidget(widget1);
      expect(useDashboardStore.getState().canRedo).toBe(false);

      useDashboardStore.getState().undo();
      expect(useDashboardStore.getState().canRedo).toBe(true);
    });
  });
});
