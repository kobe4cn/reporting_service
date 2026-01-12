/**
 * 钻取分析上下文
 * 管理仪表板的钻取状态和导航
 */

import React, { createContext, useContext, useCallback, useMemo, useState, ReactNode } from 'react';

// 钻取层级定义
export interface DrillLevel {
  dimension: string;      // 维度字段 ID
  dimensionName: string;  // 维度显示名称
  value: any;             // 当前值
  valueLabel: string;     // 值的显示标签
  filters?: Record<string, any>; // 附加筛选条件
}

// 钻取路径
export interface DrillPath {
  widgetId: string;
  levels: DrillLevel[];
}

// 钻取配置
export interface DrillConfig {
  enabled: boolean;
  hierarchy: string[];    // 钻取层级顺序: ['year', 'quarter', 'month', 'day']
  maxDepth?: number;      // 最大钻取深度
}

// 钻取上下文状态
interface DrillDownContextState {
  // 当前各 widget 的钻取路径
  drillPaths: Map<string, DrillPath>;
  // 全局钻取配置
  configs: Map<string, DrillConfig>;
  // 钻取操作
  drillDown: (widgetId: string, level: DrillLevel) => void;
  drillUp: (widgetId: string, toLevel?: number) => void;
  resetDrill: (widgetId: string) => void;
  resetAllDrills: () => void;
  // 配置操作
  setDrillConfig: (widgetId: string, config: DrillConfig) => void;
  // 查询方法
  getDrillPath: (widgetId: string) => DrillLevel[];
  getDrillFilters: (widgetId: string) => Record<string, any>;
  canDrillDown: (widgetId: string) => boolean;
  canDrillUp: (widgetId: string) => boolean;
  getCurrentLevel: (widgetId: string) => number;
}

const DrillDownContext = createContext<DrillDownContextState | null>(null);

interface DrillDownProviderProps {
  children: ReactNode;
}

export function DrillDownProvider({ children }: DrillDownProviderProps) {
  const [drillPaths, setDrillPaths] = useState<Map<string, DrillPath>>(new Map());
  const [configs, setConfigs] = useState<Map<string, DrillConfig>>(new Map());

  // 执行钻取下钻
  const drillDown = useCallback((widgetId: string, level: DrillLevel) => {
    setDrillPaths(prev => {
      const next = new Map(prev);
      const existing = next.get(widgetId);
      const config = configs.get(widgetId);

      // 检查是否超过最大深度
      const currentDepth = existing?.levels.length || 0;
      if (config?.maxDepth && currentDepth >= config.maxDepth) {
        console.warn(`Widget ${widgetId} has reached max drill depth`);
        return prev;
      }

      if (existing) {
        next.set(widgetId, {
          ...existing,
          levels: [...existing.levels, level],
        });
      } else {
        next.set(widgetId, {
          widgetId,
          levels: [level],
        });
      }
      return next;
    });
  }, [configs]);

  // 执行钻取上钻
  const drillUp = useCallback((widgetId: string, toLevel?: number) => {
    setDrillPaths(prev => {
      const next = new Map(prev);
      const existing = next.get(widgetId);

      if (!existing || existing.levels.length === 0) {
        return prev;
      }

      if (toLevel !== undefined) {
        // 钻取到指定层级
        next.set(widgetId, {
          ...existing,
          levels: existing.levels.slice(0, toLevel),
        });
      } else {
        // 上钻一层
        next.set(widgetId, {
          ...existing,
          levels: existing.levels.slice(0, -1),
        });
      }

      // 如果没有层级了，删除整个路径
      if (next.get(widgetId)!.levels.length === 0) {
        next.delete(widgetId);
      }

      return next;
    });
  }, []);

  // 重置单个 widget 的钻取
  const resetDrill = useCallback((widgetId: string) => {
    setDrillPaths(prev => {
      const next = new Map(prev);
      next.delete(widgetId);
      return next;
    });
  }, []);

  // 重置所有钻取
  const resetAllDrills = useCallback(() => {
    setDrillPaths(new Map());
  }, []);

  // 设置钻取配置
  const setDrillConfig = useCallback((widgetId: string, config: DrillConfig) => {
    setConfigs(prev => {
      const next = new Map(prev);
      next.set(widgetId, config);
      return next;
    });
  }, []);

  // 获取钻取路径
  const getDrillPath = useCallback((widgetId: string): DrillLevel[] => {
    return drillPaths.get(widgetId)?.levels || [];
  }, [drillPaths]);

  // 获取钻取产生的筛选条件
  const getDrillFilters = useCallback((widgetId: string): Record<string, any> => {
    const path = drillPaths.get(widgetId);
    if (!path) return {};

    const filters: Record<string, any> = {};
    path.levels.forEach(level => {
      filters[level.dimension] = level.value;
      if (level.filters) {
        Object.assign(filters, level.filters);
      }
    });
    return filters;
  }, [drillPaths]);

  // 检查是否可以继续下钻
  const canDrillDown = useCallback((widgetId: string): boolean => {
    const config = configs.get(widgetId);
    if (!config?.enabled) return false;

    const currentPath = drillPaths.get(widgetId);
    const currentDepth = currentPath?.levels.length || 0;

    if (config.maxDepth && currentDepth >= config.maxDepth) {
      return false;
    }

    // 检查层级结构中是否还有下一级
    if (config.hierarchy.length > 0) {
      return currentDepth < config.hierarchy.length;
    }

    return true;
  }, [drillPaths, configs]);

  // 检查是否可以上钻
  const canDrillUp = useCallback((widgetId: string): boolean => {
    const path = drillPaths.get(widgetId);
    return (path?.levels.length || 0) > 0;
  }, [drillPaths]);

  // 获取当前钻取层级
  const getCurrentLevel = useCallback((widgetId: string): number => {
    return drillPaths.get(widgetId)?.levels.length || 0;
  }, [drillPaths]);

  const value = useMemo(() => ({
    drillPaths,
    configs,
    drillDown,
    drillUp,
    resetDrill,
    resetAllDrills,
    setDrillConfig,
    getDrillPath,
    getDrillFilters,
    canDrillDown,
    canDrillUp,
    getCurrentLevel,
  }), [
    drillPaths,
    configs,
    drillDown,
    drillUp,
    resetDrill,
    resetAllDrills,
    setDrillConfig,
    getDrillPath,
    getDrillFilters,
    canDrillDown,
    canDrillUp,
    getCurrentLevel,
  ]);

  return (
    <DrillDownContext.Provider value={value}>
      {children}
    </DrillDownContext.Provider>
  );
}

// Hook 使用钻取上下文
export function useDrillDown() {
  const context = useContext(DrillDownContext);
  if (!context) {
    throw new Error('useDrillDown must be used within DrillDownProvider');
  }
  return context;
}

// Hook 获取特定 widget 的钻取状态
export function useWidgetDrill(widgetId: string) {
  const {
    drillDown,
    drillUp,
    resetDrill,
    getDrillPath,
    getDrillFilters,
    canDrillDown,
    canDrillUp,
    getCurrentLevel,
    setDrillConfig,
  } = useDrillDown();

  return useMemo(() => ({
    path: getDrillPath(widgetId),
    filters: getDrillFilters(widgetId),
    level: getCurrentLevel(widgetId),
    canDrillDown: canDrillDown(widgetId),
    canDrillUp: canDrillUp(widgetId),
    drillDown: (level: DrillLevel) => drillDown(widgetId, level),
    drillUp: (toLevel?: number) => drillUp(widgetId, toLevel),
    reset: () => resetDrill(widgetId),
    setConfig: (config: DrillConfig) => setDrillConfig(widgetId, config),
  }), [
    widgetId,
    getDrillPath,
    getDrillFilters,
    getCurrentLevel,
    canDrillDown,
    canDrillUp,
    drillDown,
    drillUp,
    resetDrill,
    setDrillConfig,
  ]);
}
