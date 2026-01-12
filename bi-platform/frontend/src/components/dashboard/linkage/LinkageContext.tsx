/**
 * 图表联动上下文
 * 管理仪表板中图表之间的交互联动
 */

import React, { createContext, useContext, useCallback, useMemo, useState, ReactNode } from 'react';

// 联动类型
export type LinkageType = 'filter' | 'highlight' | 'both';

// 联动事件
export interface LinkageEvent {
  sourceWidgetId: string;
  field: string;
  value: any;
  valueLabel?: string;
  type: LinkageType;
  timestamp: number;
}

// 联动配置
export interface LinkageConfig {
  widgetId: string;
  enabled: boolean;
  type: LinkageType;
  sourceFields: string[];  // 作为源时，哪些字段可以触发联动
  targetFields: string[];  // 作为目标时，响应哪些字段的联动
  targetWidgets?: string[]; // 指定目标 widgets，空表示全部
}

// 高亮状态
export interface HighlightState {
  field: string;
  value: any;
  sourceWidgetId: string;
}

// 联动上下文状态
interface LinkageContextState {
  // 当前活跃的联动事件
  activeEvent: LinkageEvent | null;
  // 各 widget 的联动配置
  configs: Map<string, LinkageConfig>;
  // 高亮状态
  highlightState: HighlightState | null;
  // 筛选状态 (widget -> field -> value)
  filterStates: Map<string, Record<string, any>>;

  // 触发联动
  triggerLinkage: (event: Omit<LinkageEvent, 'timestamp'>) => void;
  // 清除联动
  clearLinkage: (sourceWidgetId?: string) => void;
  // 设置配置
  setLinkageConfig: (config: LinkageConfig) => void;
  // 移除配置
  removeLinkageConfig: (widgetId: string) => void;
  // 查询方法
  getLinkageConfig: (widgetId: string) => LinkageConfig | undefined;
  isWidgetLinked: (widgetId: string) => boolean;
  getFilterForWidget: (widgetId: string) => Record<string, any>;
  shouldHighlight: (widgetId: string, field: string, value: any) => boolean;
}

const LinkageContext = createContext<LinkageContextState | null>(null);

interface LinkageProviderProps {
  children: ReactNode;
}

export function LinkageProvider({ children }: LinkageProviderProps) {
  const [activeEvent, setActiveEvent] = useState<LinkageEvent | null>(null);
  const [configs, setConfigs] = useState<Map<string, LinkageConfig>>(new Map());
  const [highlightState, setHighlightState] = useState<HighlightState | null>(null);
  const [filterStates, setFilterStates] = useState<Map<string, Record<string, any>>>(new Map());

  // 触发联动
  const triggerLinkage = useCallback((event: Omit<LinkageEvent, 'timestamp'>) => {
    const fullEvent: LinkageEvent = {
      ...event,
      timestamp: Date.now(),
    };
    setActiveEvent(fullEvent);

    // 根据联动类型更新状态
    if (event.type === 'highlight' || event.type === 'both') {
      setHighlightState({
        field: event.field,
        value: event.value,
        sourceWidgetId: event.sourceWidgetId,
      });
    }

    if (event.type === 'filter' || event.type === 'both') {
      // 更新所有目标 widget 的筛选状态
      const sourceConfig = configs.get(event.sourceWidgetId);

      setFilterStates(prev => {
        const next = new Map(prev);

        // 遍历所有配置的 widgets
        configs.forEach((config, widgetId) => {
          // 跳过源 widget
          if (widgetId === event.sourceWidgetId) return;
          // 检查是否是目标 widget
          if (sourceConfig?.targetWidgets &&
              !sourceConfig.targetWidgets.includes(widgetId)) return;
          // 检查目标字段是否匹配
          if (!config.targetFields.includes(event.field)) return;

          // 更新筛选状态
          const existing = next.get(widgetId) || {};
          next.set(widgetId, {
            ...existing,
            [event.field]: event.value,
          });
        });

        return next;
      });
    }
  }, [configs]);

  // 清除联动
  const clearLinkage = useCallback((sourceWidgetId?: string) => {
    if (sourceWidgetId) {
      // 只清除指定源的联动
      if (activeEvent?.sourceWidgetId === sourceWidgetId) {
        setActiveEvent(null);
      }
      if (highlightState?.sourceWidgetId === sourceWidgetId) {
        setHighlightState(null);
      }
      // 清除相关的筛选状态
      setFilterStates(prev => {
        const next = new Map(prev);
        next.forEach((filters, widgetId) => {
          const sourceConfig = configs.get(sourceWidgetId);
          if (sourceConfig) {
            sourceConfig.sourceFields.forEach(field => {
              delete filters[field];
            });
            if (Object.keys(filters).length === 0) {
              next.delete(widgetId);
            } else {
              next.set(widgetId, filters);
            }
          }
        });
        return next;
      });
    } else {
      // 清除所有联动
      setActiveEvent(null);
      setHighlightState(null);
      setFilterStates(new Map());
    }
  }, [activeEvent, highlightState, configs]);

  // 设置联动配置
  const setLinkageConfig = useCallback((config: LinkageConfig) => {
    setConfigs(prev => {
      const next = new Map(prev);
      next.set(config.widgetId, config);
      return next;
    });
  }, []);

  // 移除联动配置
  const removeLinkageConfig = useCallback((widgetId: string) => {
    setConfigs(prev => {
      const next = new Map(prev);
      next.delete(widgetId);
      return next;
    });
    // 同时清除该 widget 的筛选状态
    setFilterStates(prev => {
      const next = new Map(prev);
      next.delete(widgetId);
      return next;
    });
  }, []);

  // 获取联动配置
  const getLinkageConfig = useCallback((widgetId: string) => {
    return configs.get(widgetId);
  }, [configs]);

  // 检查 widget 是否处于联动状态
  const isWidgetLinked = useCallback((widgetId: string): boolean => {
    return filterStates.has(widgetId) ||
           (highlightState !== null && highlightState.sourceWidgetId !== widgetId);
  }, [filterStates, highlightState]);

  // 获取 widget 的筛选条件
  const getFilterForWidget = useCallback((widgetId: string): Record<string, any> => {
    return filterStates.get(widgetId) || {};
  }, [filterStates]);

  // 检查是否应该高亮
  const shouldHighlight = useCallback((widgetId: string, field: string, value: any): boolean => {
    if (!highlightState) return false;
    if (highlightState.sourceWidgetId === widgetId) return false;

    const config = configs.get(widgetId);
    if (!config?.enabled || !config.targetFields.includes(field)) return false;

    return highlightState.field === field && highlightState.value === value;
  }, [highlightState, configs]);

  const value = useMemo(() => ({
    activeEvent,
    configs,
    highlightState,
    filterStates,
    triggerLinkage,
    clearLinkage,
    setLinkageConfig,
    removeLinkageConfig,
    getLinkageConfig,
    isWidgetLinked,
    getFilterForWidget,
    shouldHighlight,
  }), [
    activeEvent,
    configs,
    highlightState,
    filterStates,
    triggerLinkage,
    clearLinkage,
    setLinkageConfig,
    removeLinkageConfig,
    getLinkageConfig,
    isWidgetLinked,
    getFilterForWidget,
    shouldHighlight,
  ]);

  return (
    <LinkageContext.Provider value={value}>
      {children}
    </LinkageContext.Provider>
  );
}

// Hook 使用联动上下文
export function useLinkage() {
  const context = useContext(LinkageContext);
  if (!context) {
    throw new Error('useLinkage must be used within LinkageProvider');
  }
  return context;
}

// Hook 获取特定 widget 的联动状态
export function useWidgetLinkage(widgetId: string) {
  const {
    activeEvent,
    highlightState,
    triggerLinkage,
    clearLinkage,
    setLinkageConfig,
    getLinkageConfig,
    isWidgetLinked,
    getFilterForWidget,
    shouldHighlight,
  } = useLinkage();

  return useMemo(() => ({
    isLinked: isWidgetLinked(widgetId),
    filters: getFilterForWidget(widgetId),
    config: getLinkageConfig(widgetId),
    isSource: activeEvent?.sourceWidgetId === widgetId,
    highlightState: highlightState?.sourceWidgetId !== widgetId ? highlightState : null,
    // 操作方法
    trigger: (field: string, value: any, type: LinkageType = 'filter', valueLabel?: string) =>
      triggerLinkage({ sourceWidgetId: widgetId, field, value, valueLabel, type }),
    clear: () => clearLinkage(widgetId),
    setConfig: (config: Omit<LinkageConfig, 'widgetId'>) =>
      setLinkageConfig({ ...config, widgetId }),
    shouldHighlight: (field: string, value: any) => shouldHighlight(widgetId, field, value),
  }), [
    widgetId,
    activeEvent,
    highlightState,
    isWidgetLinked,
    getFilterForWidget,
    getLinkageConfig,
    triggerLinkage,
    clearLinkage,
    setLinkageConfig,
    shouldHighlight,
  ]);
}
