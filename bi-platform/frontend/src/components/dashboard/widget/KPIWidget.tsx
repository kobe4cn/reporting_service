/**
 * KPI Widget 组件
 * 渲染关键指标卡片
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

/**
 * KPI Widget 组件
 */
export const KPIWidget: React.FC<KPIWidgetProps> = ({
  widget,
  width,
  height,
}) => {
  const config = widget.config as KpiWidgetConfig | undefined;

  // 获取 KPI 数据
  const { data, isLoading, error } = useWidgetKPIData(
    widget.id,
    config?.datasetId ?? widget.datasetId,
    config
  );

  // 计算内容区域高度（减去头部）
  const contentHeight = height - 48;

  // 构建 comparison 对象
  const comparison = useMemo(() => {
    if (!data?.previousValue) return undefined;
    return {
      previousValue: data.previousValue,
      showPercentage: config?.comparison?.showPercentage ?? true,
      showAbsolute: config?.comparison?.showAbsolute,
      invertColors: config?.comparison?.invertColors,
    };
  }, [data?.previousValue, config?.comparison]);

  // 构建 sparkline
  const sparkline = useMemo(() => {
    if (!config?.sparkline?.enabled || !data?.sparklineData) return undefined;
    return (
      <SparklineChart
        data={data.sparklineData}
        width={width - 48}
        height={40}
        type={config?.sparkline?.type || 'line'}
        color={config?.sparkline?.color}
      />
    );
  }, [config?.sparkline, data?.sparklineData, width]);

  return (
    <WidgetContent
      isLoading={isLoading}
      error={error?.message}
      isEmpty={data === undefined || data === null}
      emptyMessage="请配置数据源"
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
          prefix={config?.prefix}
          suffix={config?.suffix}
          decimals={config?.decimals ?? 0}
          comparison={comparison}
          sparkline={sparkline}
          thresholds={config?.thresholds?.map((t) => ({
            value: t.value,
            color: t.color,
          }))}
        />
      </div>
    </WidgetContent>
  );
};

export default KPIWidget;
