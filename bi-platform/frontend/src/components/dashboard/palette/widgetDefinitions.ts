/**
 * Widget 定义配置
 * 定义可用的 Widget 类型及其属性
 */

import type { WidgetType, Size } from '@/types';

// Widget 定义
export interface WidgetDefinition {
  type: WidgetType;
  name: string;
  description: string;
  icon: string;
  category: WidgetCategory;
  defaultSize: Size;
  minSize: Size;
  maxSize?: Size;
  configurable: boolean;
  requiresDataset: boolean;
}

// Widget 类别
export type WidgetCategory = 'chart' | 'data' | 'filter' | 'content';

// Widget 类别信息
export const WIDGET_CATEGORIES: Record<WidgetCategory, { name: string; order: number }> = {
  chart: { name: '图表', order: 1 },
  data: { name: '数据', order: 2 },
  filter: { name: '筛选器', order: 3 },
  content: { name: '内容', order: 4 },
};

// Widget 定义列表
export const WIDGET_DEFINITIONS: WidgetDefinition[] = [
  // 图表类
  {
    type: 'chart',
    name: '柱状图',
    description: '展示分类数据对比',
    icon: '📊',
    category: 'chart',
    defaultSize: { width: 6, height: 4 },
    minSize: { width: 3, height: 3 },
    configurable: true,
    requiresDataset: true,
  },
  {
    type: 'chart',
    name: '折线图',
    description: '展示趋势变化',
    icon: '📈',
    category: 'chart',
    defaultSize: { width: 6, height: 4 },
    minSize: { width: 3, height: 3 },
    configurable: true,
    requiresDataset: true,
  },
  {
    type: 'chart',
    name: '饼图',
    description: '展示占比分布',
    icon: '🥧',
    category: 'chart',
    defaultSize: { width: 4, height: 4 },
    minSize: { width: 3, height: 3 },
    configurable: true,
    requiresDataset: true,
  },
  {
    type: 'chart',
    name: '面积图',
    description: '展示累计趋势',
    icon: '📉',
    category: 'chart',
    defaultSize: { width: 6, height: 4 },
    minSize: { width: 3, height: 3 },
    configurable: true,
    requiresDataset: true,
  },
  {
    type: 'chart',
    name: '散点图',
    description: '展示数据分布',
    icon: '⚬',
    category: 'chart',
    defaultSize: { width: 6, height: 4 },
    minSize: { width: 4, height: 3 },
    configurable: true,
    requiresDataset: true,
  },
  {
    type: 'chart',
    name: '雷达图',
    description: '多维度对比',
    icon: '🕸️',
    category: 'chart',
    defaultSize: { width: 4, height: 4 },
    minSize: { width: 3, height: 3 },
    configurable: true,
    requiresDataset: true,
  },
  {
    type: 'chart',
    name: '漏斗图',
    description: '展示转化流程',
    icon: '🔻',
    category: 'chart',
    defaultSize: { width: 4, height: 5 },
    minSize: { width: 3, height: 4 },
    configurable: true,
    requiresDataset: true,
  },
  {
    type: 'chart',
    name: '仪表盘',
    description: '展示进度指标',
    icon: '⏱️',
    category: 'chart',
    defaultSize: { width: 3, height: 3 },
    minSize: { width: 2, height: 2 },
    configurable: true,
    requiresDataset: true,
  },
  {
    type: 'chart',
    name: '热力图',
    description: '展示密度分布',
    icon: '🔥',
    category: 'chart',
    defaultSize: { width: 6, height: 4 },
    minSize: { width: 4, height: 3 },
    configurable: true,
    requiresDataset: true,
  },

  // 数据类
  {
    type: 'kpi',
    name: 'KPI 卡片',
    description: '展示关键指标',
    icon: '🎯',
    category: 'data',
    defaultSize: { width: 3, height: 2 },
    minSize: { width: 2, height: 2 },
    configurable: true,
    requiresDataset: true,
  },
  {
    type: 'table',
    name: '数据表格',
    description: '展示明细数据',
    icon: '📋',
    category: 'data',
    defaultSize: { width: 8, height: 6 },
    minSize: { width: 4, height: 3 },
    configurable: true,
    requiresDataset: true,
  },

  // 筛选器类
  {
    type: 'filter',
    name: '下拉筛选器',
    description: '单选/多选筛选',
    icon: '🔽',
    category: 'filter',
    defaultSize: { width: 3, height: 1 },
    minSize: { width: 2, height: 1 },
    maxSize: { width: 6, height: 2 },
    configurable: true,
    requiresDataset: true,
  },
  {
    type: 'filter',
    name: '日期筛选器',
    description: '日期范围选择',
    icon: '📅',
    category: 'filter',
    defaultSize: { width: 4, height: 1 },
    minSize: { width: 3, height: 1 },
    maxSize: { width: 6, height: 2 },
    configurable: true,
    requiresDataset: true,
  },
  {
    type: 'filter',
    name: '搜索筛选器',
    description: '关键词搜索',
    icon: '🔍',
    category: 'filter',
    defaultSize: { width: 3, height: 1 },
    minSize: { width: 2, height: 1 },
    maxSize: { width: 6, height: 1 },
    configurable: true,
    requiresDataset: true,
  },

  // 内容类
  {
    type: 'text',
    name: '文本框',
    description: '显示文本内容',
    icon: '📝',
    category: 'content',
    defaultSize: { width: 4, height: 2 },
    minSize: { width: 2, height: 1 },
    configurable: true,
    requiresDataset: false,
  },
  {
    type: 'image',
    name: '图片',
    description: '显示图片',
    icon: '🖼️',
    category: 'content',
    defaultSize: { width: 4, height: 3 },
    minSize: { width: 2, height: 2 },
    configurable: true,
    requiresDataset: false,
  },
  {
    type: 'container',
    name: '容器',
    description: '组合多个组件',
    icon: '📦',
    category: 'content',
    defaultSize: { width: 12, height: 6 },
    minSize: { width: 4, height: 2 },
    configurable: true,
    requiresDataset: false,
  },
];

/**
 * 按类别分组 Widget 定义
 */
export function getWidgetsByCategory(): Map<WidgetCategory, WidgetDefinition[]> {
  const grouped = new Map<WidgetCategory, WidgetDefinition[]>();

  for (const widget of WIDGET_DEFINITIONS) {
    const existing = grouped.get(widget.category) ?? [];
    existing.push(widget);
    grouped.set(widget.category, existing);
  }

  return grouped;
}

/**
 * 获取 Widget 定义
 */
export function getWidgetDefinition(type: WidgetType, name?: string): WidgetDefinition | undefined {
  return WIDGET_DEFINITIONS.find(
    (w) => w.type === type && (!name || w.name === name)
  );
}

/**
 * 获取默认尺寸
 */
export function getDefaultSize(type: WidgetType): Size {
  const def = WIDGET_DEFINITIONS.find((w) => w.type === type);
  return def?.defaultSize ?? { width: 4, height: 3 };
}
