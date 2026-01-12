/**
 * UI 状态管理
 * 管理全局 UI 状态：侧边栏、主题、通知等
 */

import { create } from 'zustand';
import { persist } from 'zustand/middleware';

// 主题类型
export type ThemeMode = 'light' | 'dark' | 'system';

// 通知类型
export interface Notification {
  id: string;
  type: 'success' | 'error' | 'warning' | 'info';
  title: string;
  message?: string;
  duration?: number;
  dismissible?: boolean;
  action?: {
    label: string;
    onClick: () => void;
  };
}

// 模态框状态
export interface ModalState {
  id: string;
  isOpen: boolean;
  props?: Record<string, unknown>;
}

// 确认对话框
export interface ConfirmDialog {
  isOpen: boolean;
  title: string;
  message: string;
  confirmText?: string;
  cancelText?: string;
  variant?: 'danger' | 'warning' | 'info';
  onConfirm: () => void;
  onCancel?: () => void;
}

// Store 状态
export interface UIState {
  // 侧边栏
  sidebarCollapsed: boolean;
  sidebarWidth: number;

  // 主题
  themeMode: ThemeMode;
  resolvedTheme: 'light' | 'dark';

  // 全局加载状态
  globalLoading: boolean;
  loadingMessage: string | null;

  // 通知
  notifications: Notification[];

  // 模态框
  modals: Map<string, ModalState>;

  // 确认对话框
  confirmDialog: ConfirmDialog | null;

  // 面包屑
  breadcrumbs: Array<{
    label: string;
    href?: string;
  }>;

  // 页面标题
  pageTitle: string;

  // 快捷键提示
  shortcutsHelpOpen: boolean;

  // Actions
  toggleSidebar: () => void;
  setSidebarCollapsed: (collapsed: boolean) => void;
  setSidebarWidth: (width: number) => void;

  setThemeMode: (mode: ThemeMode) => void;
  resolveTheme: () => void;

  setGlobalLoading: (loading: boolean, message?: string) => void;

  addNotification: (notification: Omit<Notification, 'id'>) => string;
  removeNotification: (id: string) => void;
  clearNotifications: () => void;

  openModal: (id: string, props?: Record<string, unknown>) => void;
  closeModal: (id: string) => void;
  isModalOpen: (id: string) => boolean;

  showConfirmDialog: (dialog: Omit<ConfirmDialog, 'isOpen'>) => void;
  hideConfirmDialog: () => void;

  setBreadcrumbs: (breadcrumbs: UIState['breadcrumbs']) => void;
  setPageTitle: (title: string) => void;

  toggleShortcutsHelp: () => void;
}

// 生成唯一 ID
const generateId = () => `${Date.now()}-${Math.random().toString(36).substr(2, 9)}`;

// 检测系统主题
const getSystemTheme = (): 'light' | 'dark' => {
  if (typeof window !== 'undefined') {
    return window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
  }
  return 'light';
};

export const useUIStore = create<UIState>()(
  persist(
    (set, get) => ({
      // 初始状态
      sidebarCollapsed: false,
      sidebarWidth: 240,
      themeMode: 'system',
      resolvedTheme: getSystemTheme(),
      globalLoading: false,
      loadingMessage: null,
      notifications: [],
      modals: new Map(),
      confirmDialog: null,
      breadcrumbs: [],
      pageTitle: 'InsightFlow BI',
      shortcutsHelpOpen: false,

      // 侧边栏操作
      toggleSidebar: () =>
        set((state) => ({ sidebarCollapsed: !state.sidebarCollapsed })),

      setSidebarCollapsed: (collapsed) =>
        set({ sidebarCollapsed: collapsed }),

      setSidebarWidth: (width) =>
        set({ sidebarWidth: Math.max(200, Math.min(400, width)) }),

      // 主题操作
      setThemeMode: (mode) => {
        set({ themeMode: mode });
        get().resolveTheme();
      },

      resolveTheme: () => {
        const { themeMode } = get();
        const resolved = themeMode === 'system' ? getSystemTheme() : themeMode;
        set({ resolvedTheme: resolved });

        // 更新 document class
        if (typeof document !== 'undefined') {
          document.documentElement.classList.remove('light', 'dark');
          document.documentElement.classList.add(resolved);
        }
      },

      // 全局加载
      setGlobalLoading: (loading, message) =>
        set({ globalLoading: loading, loadingMessage: message ?? null }),

      // 通知操作
      addNotification: (notification) => {
        const id = generateId();
        const newNotification: Notification = {
          ...notification,
          id,
          duration: notification.duration ?? 5000,
          dismissible: notification.dismissible ?? true,
        };

        set((state) => ({
          notifications: [...state.notifications, newNotification],
        }));

        // 自动移除
        if (newNotification.duration && newNotification.duration > 0) {
          setTimeout(() => {
            get().removeNotification(id);
          }, newNotification.duration);
        }

        return id;
      },

      removeNotification: (id) =>
        set((state) => ({
          notifications: state.notifications.filter((n) => n.id !== id),
        })),

      clearNotifications: () => set({ notifications: [] }),

      // 模态框操作
      openModal: (id, props) =>
        set((state) => {
          const newModals = new Map(state.modals);
          newModals.set(id, { id, isOpen: true, props });
          return { modals: newModals };
        }),

      closeModal: (id) =>
        set((state) => {
          const newModals = new Map(state.modals);
          const modal = newModals.get(id);
          if (modal) {
            newModals.set(id, { ...modal, isOpen: false });
          }
          return { modals: newModals };
        }),

      isModalOpen: (id) => {
        const modal = get().modals.get(id);
        return modal?.isOpen ?? false;
      },

      // 确认对话框
      showConfirmDialog: (dialog) =>
        set({
          confirmDialog: { ...dialog, isOpen: true },
        }),

      hideConfirmDialog: () => set({ confirmDialog: null }),

      // 面包屑和标题
      setBreadcrumbs: (breadcrumbs) => set({ breadcrumbs }),

      setPageTitle: (title) => {
        set({ pageTitle: title });
        if (typeof document !== 'undefined') {
          document.title = `${title} | InsightFlow BI`;
        }
      },

      // 快捷键帮助
      toggleShortcutsHelp: () =>
        set((state) => ({ shortcutsHelpOpen: !state.shortcutsHelpOpen })),
    }),
    {
      name: 'ui-storage',
      partialize: (state) => ({
        sidebarCollapsed: state.sidebarCollapsed,
        sidebarWidth: state.sidebarWidth,
        themeMode: state.themeMode,
      }),
    }
  )
);

// 初始化主题
if (typeof window !== 'undefined') {
  // 监听系统主题变化
  window.matchMedia('(prefers-color-scheme: dark)').addEventListener('change', () => {
    const { themeMode, resolveTheme } = useUIStore.getState();
    if (themeMode === 'system') {
      resolveTheme();
    }
  });

  // 初始化解析主题
  useUIStore.getState().resolveTheme();
}

// 便捷方法
export const showSuccessNotification = (title: string, message?: string) =>
  useUIStore.getState().addNotification({ type: 'success', title, message });

export const showErrorNotification = (title: string, message?: string) =>
  useUIStore.getState().addNotification({ type: 'error', title, message });

export const showWarningNotification = (title: string, message?: string) =>
  useUIStore.getState().addNotification({ type: 'warning', title, message });

export const showInfoNotification = (title: string, message?: string) =>
  useUIStore.getState().addNotification({ type: 'info', title, message });
