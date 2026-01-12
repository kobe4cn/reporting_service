/**
 * 仪表板相关类型定义
 * 对应后端: backend/shared/domain/src/entities/dashboard.rs
 */

import type { BaseEntity, Status, Position, Size, Margins } from './common';
import type { WidgetLayout, FilterType } from './widget';

// 仪表板状态
export type DashboardStatus = Status;

// 布局类型
export type LayoutType = 'grid' | 'free' | 'responsive';

// 仪表板实体
export interface Dashboard extends BaseEntity {
  name: string;
  description?: string;
  layout: DashboardLayout;
  filters?: DashboardFilters;
  theme?: DashboardTheme;
  status: DashboardStatus;
  thumbnailUrl?: string;
  version: number;
  publishedAt?: string;
  tags?: string[];
}

// 仪表板布局
export interface DashboardLayout {
  layoutType: LayoutType;
  columns: number;
  rowHeight: number;
  margin: [number, number];
  containerPadding: [number, number];
  widgets: WidgetLayout[];
  breakpoints?: LayoutBreakpoints;
}

// 布局断点 (响应式)
export interface LayoutBreakpoints {
  lg: number;
  md: number;
  sm: number;
  xs: number;
  xxs: number;
}

// 仪表板过滤器配置
export interface DashboardFilters {
  filters: DashboardFilterConfig[];
  crossFilterEnabled: boolean;
  globalFiltersPosition: 'top' | 'left' | 'right';
  showFiltersBar: boolean;
}

// 仪表板过滤器配置项
export interface DashboardFilterConfig {
  id: string;
  name: string;
  filterType: FilterType;
  fieldId: string;
  datasetId: string;
  defaultValue?: unknown;
  allowMultiple: boolean;
  required: boolean;
  targetWidgets: string[];
  cascadeFrom?: string;
  visible: boolean;
}

// 仪表板主题
export interface DashboardTheme {
  name: string;
  colors: ThemeColors;
  typography: Typography;
  customCss?: string;
}

// 主题颜色
export interface ThemeColors {
  primary: string;
  secondary: string;
  background: string;
  surface: string;
  text: string;
  textSecondary: string;
  border: string;
  success: string;
  warning: string;
  error: string;
  info: string;
  chartPalette: string[];
}

// 排版设置
export interface Typography {
  fontFamily: string;
  fontSize: {
    small: number;
    medium: number;
    large: number;
    xlarge: number;
  };
  fontWeight: {
    normal: number;
    medium: number;
    bold: number;
  };
  lineHeight: number;
}

// 创建仪表板请求
export interface CreateDashboardRequest {
  name: string;
  description?: string;
  layoutType?: LayoutType;
  tags?: string[];
}

// 更新仪表板请求
export interface UpdateDashboardRequest {
  name?: string;
  description?: string;
  layout?: Partial<DashboardLayout>;
  filters?: Partial<DashboardFilters>;
  theme?: Partial<DashboardTheme>;
  tags?: string[];
}

// 添加 Widget 请求
export interface AddWidgetRequest {
  widgetType: string;
  position: Position;
  size: Size;
  config: Record<string, unknown>;
}

// 更新 Widget 请求
export interface UpdateWidgetRequest {
  position?: Position;
  size?: Size;
  config?: Record<string, unknown>;
  zIndex?: number;
  locked?: boolean;
}

// 批量更新 Widget 位置请求
export interface UpdateWidgetPositionsRequest {
  widgets: Array<{
    id: string;
    position: Position;
    size?: Size;
  }>;
}

// 复制仪表板请求
export interface DuplicateDashboardRequest {
  name: string;
  description?: string;
}

// 发布仪表板请求
export interface PublishDashboardRequest {
  version?: string;
  changelog?: string;
}

// 仪表板版本
export interface DashboardVersion {
  version: number;
  createdAt: string;
  createdBy: string;
  changelog?: string;
  layout: DashboardLayout;
}

// 仪表板分享设置
export interface DashboardShareSettings {
  isPublic: boolean;
  publicUrl?: string;
  password?: string;
  expiresAt?: string;
  allowedDomains?: string[];
  permissions: SharePermission[];
}

// 分享权限
export interface SharePermission {
  type: 'user' | 'group' | 'role';
  id: string;
  permission: 'view' | 'edit' | 'admin';
}

// 仪表板导出选项
export interface DashboardExportOptions {
  format: 'pdf' | 'png' | 'pptx';
  quality?: 'low' | 'medium' | 'high';
  includeFilters?: boolean;
  paperSize?: 'a4' | 'a3' | 'letter' | 'legal';
  orientation?: 'portrait' | 'landscape';
  margins?: Margins;
  header?: string;
  footer?: string;
}

// 仪表板运行时状态
export interface DashboardRuntimeState {
  dashboardId: string;
  filterValues: Record<string, unknown>;
  widgetStates: Record<string, WidgetRuntimeState>;
  drillDownPath: DrillDownContext[];
  lastRefreshed: string;
}

// Widget 运行时状态
export interface WidgetRuntimeState {
  loading: boolean;
  error?: string;
  data?: unknown;
  selectedItems?: unknown[];
  zoomLevel?: number;
}

// 钻取上下文
export interface DrillDownContext {
  widgetId: string;
  fieldId: string;
  value: unknown;
  label: string;
  timestamp: string;
}

// 仪表板事件
export type DashboardEventType =
  | 'filter_change'
  | 'widget_click'
  | 'widget_drill_down'
  | 'widget_refresh'
  | 'dashboard_refresh'
  | 'dashboard_save';

export interface DashboardEvent {
  type: DashboardEventType;
  dashboardId: string;
  widgetId?: string;
  payload: unknown;
  timestamp: string;
}

// 仪表板订阅
export interface DashboardSubscription {
  id: string;
  dashboardId: string;
  userId: string;
  schedule: SubscriptionSchedule;
  format: 'pdf' | 'png' | 'link';
  recipients: string[];
  enabled: boolean;
  lastSent?: string;
  nextSend?: string;
}

// 订阅调度
export interface SubscriptionSchedule {
  frequency: 'daily' | 'weekly' | 'monthly';
  time: string;
  timezone: string;
  dayOfWeek?: number;
  dayOfMonth?: number;
}

// 预定义仪表板主题
export const DASHBOARD_THEMES: Record<string, DashboardTheme> = {
  light: {
    name: 'Light',
    colors: {
      primary: '#0972d3',
      secondary: '#5f6b7a',
      background: '#ffffff',
      surface: '#f9fafb',
      text: '#000716',
      textSecondary: '#5f6b7a',
      border: '#e9ebed',
      success: '#037f0c',
      warning: '#8d6605',
      error: '#d91515',
      info: '#0972d3',
      chartPalette: [
        '#0972d3',
        '#2ea597',
        '#8b5cf6',
        '#ec4899',
        '#f59e0b',
        '#10b981',
        '#6366f1',
        '#ef4444',
      ],
    },
    typography: {
      fontFamily: '"Amazon Ember", "Helvetica Neue", Roboto, Arial, sans-serif',
      fontSize: {
        small: 12,
        medium: 14,
        large: 16,
        xlarge: 20,
      },
      fontWeight: {
        normal: 400,
        medium: 500,
        bold: 700,
      },
      lineHeight: 1.5,
    },
  },
  dark: {
    name: 'Dark',
    colors: {
      primary: '#539fe5',
      secondary: '#8d99a8',
      background: '#0f1b2a',
      surface: '#192534',
      text: '#d1d5db',
      textSecondary: '#8d99a8',
      border: '#354150',
      success: '#29ad32',
      warning: '#e0ca57',
      error: '#eb6f6f',
      info: '#539fe5',
      chartPalette: [
        '#539fe5',
        '#4ecdc4',
        '#a78bfa',
        '#f472b6',
        '#fbbf24',
        '#34d399',
        '#818cf8',
        '#f87171',
      ],
    },
    typography: {
      fontFamily: '"Amazon Ember", "Helvetica Neue", Roboto, Arial, sans-serif',
      fontSize: {
        small: 12,
        medium: 14,
        large: 16,
        xlarge: 20,
      },
      fontWeight: {
        normal: 400,
        medium: 500,
        bold: 700,
      },
      lineHeight: 1.5,
    },
  },
};

// 默认仪表板布局配置
export const DEFAULT_DASHBOARD_LAYOUT: DashboardLayout = {
  layoutType: 'grid',
  columns: 24,
  rowHeight: 30,
  margin: [10, 10],
  containerPadding: [10, 10],
  widgets: [],
  breakpoints: {
    lg: 1200,
    md: 996,
    sm: 768,
    xs: 480,
    xxs: 0,
  },
};

// 创建空仪表板
export function createEmptyDashboard(name: string): Omit<Dashboard, 'id' | 'tenantId' | 'createdBy' | 'createdAt' | 'updatedAt'> {
  return {
    name,
    description: '',
    layout: { ...DEFAULT_DASHBOARD_LAYOUT },
    filters: {
      filters: [],
      crossFilterEnabled: true,
      globalFiltersPosition: 'top',
      showFiltersBar: true,
    },
    theme: DASHBOARD_THEMES.light,
    status: 'draft',
    version: 1,
    tags: [],
  };
}
