/**
 * 仪表板状态管理
 * 核心 Store，管理仪表板编辑器状态
 */

import { create } from 'zustand';
import { immer } from 'zustand/middleware/immer';
import type {
  Dashboard,
  DashboardLayout,
  WidgetLayout,
  Position,
  Size,
  DashboardFilterConfig,
} from '@/types';

// 编辑器模式
export type EditorMode = 'view' | 'edit' | 'preview';

// 选中状态
export interface Selection {
  widgetIds: string[];
  isMultiSelect: boolean;
}

// 撤销/重做历史
export interface HistoryState {
  past: DashboardLayout[];
  future: DashboardLayout[];
}

// 剪贴板
export interface Clipboard {
  widgets: WidgetLayout[];
  operation: 'copy' | 'cut' | null;
}

// 拖拽状态
export interface DragState {
  isDragging: boolean;
  dragType: 'move' | 'resize' | 'add' | null;
  sourceWidgetId: string | null;
  ghostPosition: Position | null;
  ghostSize: Size | null;
}

// Store 状态
export interface DashboardState {
  // 当前仪表板
  dashboard: Dashboard | null;
  originalDashboard: Dashboard | null;

  // 编辑器状态
  mode: EditorMode;
  isDirty: boolean;
  isSaving: boolean;
  lastSavedAt: string | null;

  // 选择状态
  selection: Selection;

  // 历史记录
  history: HistoryState;

  // 剪贴板
  clipboard: Clipboard;

  // 拖拽状态
  drag: DragState;

  // 过滤器值
  filterValues: Record<string, unknown>;

  // 缩放
  zoom: number;

  // 网格显示
  showGrid: boolean;

  // 配置面板
  configPanelOpen: boolean;
  configPanelWidgetId: string | null;

  // Actions
  setDashboard: (dashboard: Dashboard | null) => void;
  setMode: (mode: EditorMode) => void;
  setZoom: (zoom: number) => void;
  setShowGrid: (show: boolean) => void;

  // Widget 操作
  addWidget: (widget: WidgetLayout) => void;
  updateWidget: (widgetId: string, updates: Partial<WidgetLayout>) => void;
  removeWidget: (widgetId: string) => void;
  duplicateWidget: (widgetId: string) => void;
  moveWidget: (widgetId: string, position: Position) => void;
  resizeWidget: (widgetId: string, size: Size) => void;
  batchUpdateWidgets: (updates: Array<{ id: string; position?: Position; size?: Size }>) => void;

  // 选择操作
  selectWidget: (widgetId: string, multiSelect?: boolean) => void;
  selectWidgets: (widgetIds: string[]) => void;
  clearSelection: () => void;

  // 剪贴板操作
  copyWidgets: () => void;
  cutWidgets: () => void;
  pasteWidgets: (offset?: Position) => void;

  // 历史操作
  undo: () => void;
  redo: () => void;
  canUndo: () => boolean;
  canRedo: () => boolean;
  saveToHistory: () => void;

  // 拖拽操作
  startDrag: (type: DragState['dragType'], sourceWidgetId?: string) => void;
  updateDrag: (position: Position, size?: Size) => void;
  endDrag: () => void;

  // 过滤器操作
  setFilterValue: (filterId: string, value: unknown) => void;
  clearFilterValues: () => void;

  // 配置面板
  openConfigPanel: (widgetId: string) => void;
  closeConfigPanel: () => void;

  // 保存操作
  markDirty: () => void;
  markSaved: () => void;
  resetToOriginal: () => void;
}

// 最大历史记录数
const MAX_HISTORY_LENGTH = 50;

export const useDashboardStore = create<DashboardState>()(
  immer((set, get) => ({
    // 初始状态
    dashboard: null,
    originalDashboard: null,
    mode: 'view',
    isDirty: false,
    isSaving: false,
    lastSavedAt: null,
    selection: { widgetIds: [], isMultiSelect: false },
    history: { past: [], future: [] },
    clipboard: { widgets: [], operation: null },
    drag: {
      isDragging: false,
      dragType: null,
      sourceWidgetId: null,
      ghostPosition: null,
      ghostSize: null,
    },
    filterValues: {},
    zoom: 1,
    showGrid: true,
    configPanelOpen: false,
    configPanelWidgetId: null,

    // 设置仪表板
    setDashboard: (dashboard) => {
      set((state) => {
        state.dashboard = dashboard;
        state.originalDashboard = dashboard ? JSON.parse(JSON.stringify(dashboard)) : null;
        state.isDirty = false;
        state.selection = { widgetIds: [], isMultiSelect: false };
        state.history = { past: [], future: [] };
        state.filterValues = {};
      });
    },

    setMode: (mode) => {
      set((state) => {
        state.mode = mode;
        if (mode === 'view') {
          state.selection = { widgetIds: [], isMultiSelect: false };
        }
      });
    },

    setZoom: (zoom) => {
      set((state) => {
        state.zoom = Math.max(0.25, Math.min(2, zoom));
      });
    },

    setShowGrid: (show) => {
      set((state) => {
        state.showGrid = show;
      });
    },

    // Widget 操作
    addWidget: (widget) => {
      set((state) => {
        if (state.dashboard) {
          state.saveToHistory();
          state.dashboard.layout.widgets.push(widget);
          state.isDirty = true;
          state.selection = { widgetIds: [widget.id], isMultiSelect: false };
        }
      });
    },

    updateWidget: (widgetId, updates) => {
      set((state) => {
        if (state.dashboard) {
          const widget = state.dashboard.layout.widgets.find((w) => w.id === widgetId);
          if (widget) {
            state.saveToHistory();
            Object.assign(widget, updates);
            state.isDirty = true;
          }
        }
      });
    },

    removeWidget: (widgetId) => {
      set((state) => {
        if (state.dashboard) {
          state.saveToHistory();
          state.dashboard.layout.widgets = state.dashboard.layout.widgets.filter(
            (w) => w.id !== widgetId
          );
          state.selection.widgetIds = state.selection.widgetIds.filter((id) => id !== widgetId);
          state.isDirty = true;
        }
      });
    },

    duplicateWidget: (widgetId) => {
      set((state) => {
        if (state.dashboard) {
          const widget = state.dashboard.layout.widgets.find((w) => w.id === widgetId);
          if (widget) {
            state.saveToHistory();
            const newWidget: WidgetLayout = {
              ...JSON.parse(JSON.stringify(widget)),
              id: `widget_${Date.now()}_${Math.random().toString(36).substr(2, 9)}`,
              position: {
                x: widget.position.x + 1,
                y: widget.position.y + 1,
              },
            };
            state.dashboard.layout.widgets.push(newWidget);
            state.selection = { widgetIds: [newWidget.id], isMultiSelect: false };
            state.isDirty = true;
          }
        }
      });
    },

    moveWidget: (widgetId, position) => {
      set((state) => {
        if (state.dashboard) {
          const widget = state.dashboard.layout.widgets.find((w) => w.id === widgetId);
          if (widget) {
            widget.position = position;
            state.isDirty = true;
          }
        }
      });
    },

    resizeWidget: (widgetId, size) => {
      set((state) => {
        if (state.dashboard) {
          const widget = state.dashboard.layout.widgets.find((w) => w.id === widgetId);
          if (widget) {
            widget.size = size;
            state.isDirty = true;
          }
        }
      });
    },

    batchUpdateWidgets: (updates) => {
      set((state) => {
        if (state.dashboard) {
          state.saveToHistory();
          for (const update of updates) {
            const widget = state.dashboard.layout.widgets.find((w) => w.id === update.id);
            if (widget) {
              if (update.position) widget.position = update.position;
              if (update.size) widget.size = update.size;
            }
          }
          state.isDirty = true;
        }
      });
    },

    // 选择操作
    selectWidget: (widgetId, multiSelect = false) => {
      set((state) => {
        if (multiSelect) {
          const index = state.selection.widgetIds.indexOf(widgetId);
          if (index >= 0) {
            state.selection.widgetIds.splice(index, 1);
          } else {
            state.selection.widgetIds.push(widgetId);
          }
          state.selection.isMultiSelect = true;
        } else {
          state.selection = { widgetIds: [widgetId], isMultiSelect: false };
        }
      });
    },

    selectWidgets: (widgetIds) => {
      set((state) => {
        state.selection = { widgetIds: [...widgetIds], isMultiSelect: widgetIds.length > 1 };
      });
    },

    clearSelection: () => {
      set((state) => {
        state.selection = { widgetIds: [], isMultiSelect: false };
      });
    },

    // 剪贴板操作
    copyWidgets: () => {
      const { dashboard, selection } = get();
      if (dashboard && selection.widgetIds.length > 0) {
        const widgets = dashboard.layout.widgets.filter((w) =>
          selection.widgetIds.includes(w.id)
        );
        set((state) => {
          state.clipboard = {
            widgets: JSON.parse(JSON.stringify(widgets)),
            operation: 'copy',
          };
        });
      }
    },

    cutWidgets: () => {
      const { dashboard, selection } = get();
      if (dashboard && selection.widgetIds.length > 0) {
        const widgets = dashboard.layout.widgets.filter((w) =>
          selection.widgetIds.includes(w.id)
        );
        set((state) => {
          state.clipboard = {
            widgets: JSON.parse(JSON.stringify(widgets)),
            operation: 'cut',
          };
        });
      }
    },

    pasteWidgets: (offset = { x: 1, y: 1 }) => {
      set((state) => {
        if (state.dashboard && state.clipboard.widgets.length > 0) {
          state.saveToHistory();
          const newWidgetIds: string[] = [];

          for (const widget of state.clipboard.widgets) {
            const newWidget: WidgetLayout = {
              ...JSON.parse(JSON.stringify(widget)),
              id: `widget_${Date.now()}_${Math.random().toString(36).substr(2, 9)}`,
              position: {
                x: widget.position.x + offset.x,
                y: widget.position.y + offset.y,
              },
            };
            state.dashboard.layout.widgets.push(newWidget);
            newWidgetIds.push(newWidget.id);
          }

          // 剪切后清空剪贴板
          if (state.clipboard.operation === 'cut') {
            for (const widget of state.clipboard.widgets) {
              state.dashboard.layout.widgets = state.dashboard.layout.widgets.filter(
                (w) => w.id !== widget.id
              );
            }
            state.clipboard = { widgets: [], operation: null };
          }

          state.selection = { widgetIds: newWidgetIds, isMultiSelect: newWidgetIds.length > 1 };
          state.isDirty = true;
        }
      });
    },

    // 历史操作
    undo: () => {
      set((state) => {
        if (state.dashboard && state.history.past.length > 0) {
          const previousLayout = state.history.past.pop()!;
          state.history.future.push(JSON.parse(JSON.stringify(state.dashboard.layout)));
          state.dashboard.layout = previousLayout;
          state.isDirty = true;
        }
      });
    },

    redo: () => {
      set((state) => {
        if (state.dashboard && state.history.future.length > 0) {
          const nextLayout = state.history.future.pop()!;
          state.history.past.push(JSON.parse(JSON.stringify(state.dashboard.layout)));
          state.dashboard.layout = nextLayout;
          state.isDirty = true;
        }
      });
    },

    canUndo: () => get().history.past.length > 0,

    canRedo: () => get().history.future.length > 0,

    saveToHistory: () => {
      const { dashboard, history } = get();
      if (dashboard) {
        set((state) => {
          state.history.past.push(JSON.parse(JSON.stringify(dashboard.layout)));
          // 限制历史记录长度
          if (state.history.past.length > MAX_HISTORY_LENGTH) {
            state.history.past.shift();
          }
          // 清空重做历史
          state.history.future = [];
        });
      }
    },

    // 拖拽操作
    startDrag: (type, sourceWidgetId) => {
      set((state) => {
        state.drag = {
          isDragging: true,
          dragType: type,
          sourceWidgetId: sourceWidgetId ?? null,
          ghostPosition: null,
          ghostSize: null,
        };
      });
    },

    updateDrag: (position, size) => {
      set((state) => {
        state.drag.ghostPosition = position;
        if (size) state.drag.ghostSize = size;
      });
    },

    endDrag: () => {
      set((state) => {
        state.drag = {
          isDragging: false,
          dragType: null,
          sourceWidgetId: null,
          ghostPosition: null,
          ghostSize: null,
        };
      });
    },

    // 过滤器操作
    setFilterValue: (filterId, value) => {
      set((state) => {
        state.filterValues[filterId] = value;
      });
    },

    clearFilterValues: () => {
      set((state) => {
        state.filterValues = {};
      });
    },

    // 配置面板
    openConfigPanel: (widgetId) => {
      set((state) => {
        state.configPanelOpen = true;
        state.configPanelWidgetId = widgetId;
      });
    },

    closeConfigPanel: () => {
      set((state) => {
        state.configPanelOpen = false;
        state.configPanelWidgetId = null;
      });
    },

    // 保存操作
    markDirty: () => {
      set((state) => {
        state.isDirty = true;
      });
    },

    markSaved: () => {
      set((state) => {
        state.isDirty = false;
        state.lastSavedAt = new Date().toISOString();
        if (state.dashboard) {
          state.originalDashboard = JSON.parse(JSON.stringify(state.dashboard));
        }
      });
    },

    resetToOriginal: () => {
      set((state) => {
        if (state.originalDashboard) {
          state.dashboard = JSON.parse(JSON.stringify(state.originalDashboard));
          state.isDirty = false;
          state.selection = { widgetIds: [], isMultiSelect: false };
          state.history = { past: [], future: [] };
        }
      });
    },
  }))
);

// Selectors
export const selectSelectedWidgets = (state: DashboardState): WidgetLayout[] => {
  if (!state.dashboard) return [];
  return state.dashboard.layout.widgets.filter((w) =>
    state.selection.widgetIds.includes(w.id)
  );
};

export const selectWidgetById = (state: DashboardState, widgetId: string): WidgetLayout | undefined => {
  return state.dashboard?.layout.widgets.find((w) => w.id === widgetId);
};
