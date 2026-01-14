/**
 * KPI Widget 组件
 * 渲染关键指标卡片
 *
 * 支持两种配置格式：
 * 1. 旧格式: KpiWidgetConfig 标准格式
 * 2. 新格式: 包含 measureFieldId, aggregation, unit, precision 等
 */

import React, { useMemo } from 'react';
import type { WidgetLayout, KpiWidgetConfig } from '@/types';
import { useWidgetKPIData } from '@/hooks';
import { WidgetContent } from './WidgetContent';
import { KPICard, SparklineChart } from '@/components/charts';

export interface KPIWidgetProps {
  widget: WidgetLayout;
  width: number;
  height: number;
}

// 扩展配置类型，支持新配置格式
interface ExtendedKPIConfig extends Record<string, unknown> {
  measureFieldId?: string;
  aggregation?: string;
  unit?: string;
  precision?: number;
  showSparkline?: boolean;
  showComparison?: boolean;
  comparisonDimension?: string;
}

/**
 * KPI Widget 组件
 */
export const KPIWidget: React.FC<KPIWidgetProps> = ({
  widget,
  width,
  height,
}) => {
  const rawConfig = widget.config as (KpiWidgetConfig & ExtendedKPIConfig) | undefined;

  // 合并新旧配置格式
  const mergedConfig = useMemo(() => ({
    datasetId: rawConfig?.datasetId ?? widget.datasetId,
    measureFieldId: rawConfig?.measureFieldId ?? rawConfig?.measureFieldId,
    aggregation: rawConfig?.aggregation ?? 'sum',
    prefix: rawConfig?.prefix ?? '',
    suffix: rawConfig?.suffix ?? (rawConfig?.unit || ''),
    decimals: rawConfig?.decimals ?? rawConfig?.precision ?? 0,
    showSparkline: rawConfig?.sparkline?.enabled ?? rawConfig?.showSparkline ?? false,
    showComparison: rawConfig?.comparison?.enabled ?? rawConfig?.showComparison ?? false,
    sparkline: rawConfig?.sparkline,
    comparison: rawConfig?.comparison,
    thresholds: rawConfig?.thresholds,
  }), [rawConfig, widget.datasetId]);

  // 获取 KPI 数据
  const { data, isLoading, error } = useWidgetKPIData(
    widget.id,
    mergedConfig.datasetId,
    mergedConfig
  );

  // 计算内容区域高度（减去头部）
  const contentHeight = height - 48;

  // 构建 comparison 对象
  const comparison = useMemo(() => {
    if (!mergedConfig.showComparison || !data?.previousValue) return undefined;
    return {
      previousValue: data.previousValue,
      showPercentage: mergedConfig.comparison?.showPercentage ?? true,
      showAbsolute: mergedConfig.comparison?.showAbsolute,
      invertColors: mergedConfig.comparison?.invertColors,
    };
  }, [data?.previousValue, mergedConfig]);

  // 构建 sparkline
  const sparkline = useMemo(() => {
    if (!mergedConfig.showSparkline || !data?.sparklineData) return undefined;
    return (
      <SparklineChart
        data={data.sparklineData}
        width={width - 48}
        height={40}
        type={mergedConfig.sparkline?.type || 'line'}
        color={mergedConfig.sparkline?.color}
      />
    );
  }, [mergedConfig, data?.sparklineData, width]);

  return (
    <WidgetContent
      isLoading={isLoading}
      error={error?.message}
      isEmpty={data === undefined || data === null}
      emptyMessage="请配置数据源和度量字段"
      minHeight={contentHeight}
    >
      <div
        style={{
          height: contentHeight,
          display: 'flex',
          flexDirection: 'column',
          alignItems: 'center',
          justifyContent: 'center',
          padding: 16,
        }}
      >
        <KPICard
          title={widget.title || '指标'}
          value={data?.value ?? 0}
          prefix={mergedConfig.prefix}
          suffix={mergedConfig.suffix}
          decimals={mergedConfig.decimals}
          comparison={comparison}
          sparkline={sparkline}
          thresholds={mergedConfig.thresholds?.map((t) => ({
            value: t.value,
            color: t.color,
          }))}
        />
      </div>
    </WidgetContent>
  );
};

export default KPIWidget;
