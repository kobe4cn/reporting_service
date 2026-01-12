/**
 * Store mocks for testing
 */

import { vi } from 'vitest';

// Mock UI Store
export const mockUIStore = {
  theme: 'system' as const,
  resolvedTheme: 'light' as const,
  sidebarCollapsed: false,
  breadcrumbs: [],
  notifications: [],
  setTheme: vi.fn(),
  toggleSidebar: vi.fn(),
  setSidebarCollapsed: vi.fn(),
  addNotification: vi.fn(),
  removeNotification: vi.fn(),
  clearNotifications: vi.fn(),
  setBreadcrumbs: vi.fn(),
};

// Mock Dashboard Store
export const mockDashboardStore = {
  currentDashboard: null,
  widgets: [],
  selection: { widgetIds: [] },
  isDirty: false,
  isEditing: false,
  history: { past: [], future: [] },
  setDashboard: vi.fn(),
  setWidgets: vi.fn(),
  addWidget: vi.fn(),
  removeWidget: vi.fn(),
  updateWidget: vi.fn(),
  selectWidget: vi.fn(),
  clearSelection: vi.fn(),
  setEditing: vi.fn(),
  undo: vi.fn(),
  redo: vi.fn(),
  canUndo: false,
  canRedo: false,
};

// Mock Auth Store
export const mockAuthStore = {
  user: null,
  token: null,
  isAuthenticated: false,
  isLoading: false,
  error: null,
  login: vi.fn(),
  logout: vi.fn(),
  refreshToken: vi.fn(),
  checkAuth: vi.fn(),
};

// 重置所有 mock
export function resetAllMocks() {
  vi.clearAllMocks();
}

// Mock zustand stores
vi.mock('@/stores', () => ({
  useUIStore: vi.fn(() => mockUIStore),
  useDashboardStore: Object.assign(vi.fn(() => mockDashboardStore), {
    getState: () => mockDashboardStore,
  }),
  useAuthStore: vi.fn(() => mockAuthStore),
}));
