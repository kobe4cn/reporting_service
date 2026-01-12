/**
 * 图表样式编辑器组件
 * 提供图表外观和交互样式的配置界面
 */

import React, { useCallback, useMemo } from 'react';
import {
  ExpandableSection,
  FormField,
  Input,
  Select,
  Toggle,
  SpaceBetween,
  Box,
  Grid,
  type SelectProps,
} from '@cloudscape-design/components';
import type { ChartType, LegendConfig, AxisConfig, ChartStyleConfig, ChartConfig } from '@/types';

// 图例位置选项
const LEGEND_POSITION_OPTIONS: SelectProps.Option[] = [
  { label: '顶部', value: 'top' },
  { label: '底部', value: 'bottom' },
  { label: '左侧', value: 'left' },
  { label: '右侧', value: 'right' },
];

// 图例对齐方式选项
const LEGEND_ORIENT_OPTIONS: SelectProps.Option[] = [
  { label: '水平', value: 'horizontal' },
  { label: '垂直', value: 'vertical' },
];

// 标签位置选项
const LABEL_POSITION_OPTIONS: SelectProps.Option[] = [
  { label: '内部', value: 'inside' },
  { label: '外部', value: 'outside' },
  { label: '顶部', value: 'top' },
];

// 坐标轴类型选项
const AXIS_TYPE_OPTIONS: SelectProps.Option[] = [
  { label: '分类轴', value: 'category' },
  { label: '数值轴', value: 'value' },
  { label: '时间轴', value: 'time' },
  { label: '对数轴', value: 'log' },
];

// 网格线样式选项
const GRID_LINE_STYLE_OPTIONS: SelectProps.Option[] = [
  { label: '实线', value: 'solid' },
  { label: '虚线', value: 'dashed' },
  { label: '点线', value: 'dotted' },
];

// 预设调色板
const COLOR_PALETTES: Record<string, { name: string; colors: string[] }> = {
  default: {
    name: '默认',
    colors: ['#0972d3', '#2ea597', '#8b5cf6', '#ec4899', '#f59e0b', '#10b981', '#6366f1', '#ef4444'],
  },
  ocean: {
    name: '海洋',
    colors: ['#0ea5e9', '#06b6d4', '#14b8a6', '#10b981', '#22c55e', '#84cc16', '#6366f1', '#8b5cf6'],
  },
  sunset: {
    name: '日落',
    colors: ['#f97316', '#fb923c', '#fbbf24', '#facc15', '#f43f5e', '#ec4899', '#d946ef', '#a855f7'],
  },
  forest: {
    name: '森林',
    colors: ['#22c55e', '#16a34a', '#15803d', '#14532d', '#84cc16', '#65a30d', '#4d7c0f', '#3f6212'],
  },
  monochrome: {
    name: '单色',
    colors: ['#1e293b', '#334155', '#475569', '#64748b', '#94a3b8', '#cbd5e1', '#e2e8f0', '#f1f5f9'],
  },
  warm: {
    name: '暖色',
    colors: ['#dc2626', '#ea580c', '#d97706', '#ca8a04', '#f43f5e', '#fb7185', '#fda4af', '#fecdd3'],
  },
  cool: {
    name: '冷色',
    colors: ['#2563eb', '#3b82f6', '#60a5fa', '#93c5fd', '#0891b2', '#06b6d4', '#22d3ee', '#67e8f9'],
  },
  vibrant: {
    name: '鲜艳',
    colors: ['#ef4444', '#f97316', '#eab308', '#22c55e', '#06b6d4', '#3b82f6', '#8b5cf6', '#ec4899'],
  },
};

// 图例配置
export interface LegendStyle extends LegendConfig {
  show?: boolean;
}

// 坐标轴标签配置
export interface AxisLabelStyle {
  show?: boolean;
  rotate?: number;
  formatter?: string;
  fontSize?: number;
}

// 坐标轴样式配置
export interface AxisStyle extends AxisConfig {
  labelStyle?: AxisLabelStyle;
}

// 标签配置
export interface LabelStyle {
  show?: boolean;
  position?: 'inside' | 'outside' | 'top';
  fontSize?: number;
  color?: string;
}

// 网格配置
export interface GridStyle {
  show?: boolean;
  color?: string;
  lineStyle?: 'solid' | 'dashed' | 'dotted';
}

// 动画配置
export interface AnimationStyle {
  enabled?: boolean;
  duration?: number;
}

// 完整的图表样式配置
export interface ChartStyle {
  legend?: LegendStyle;
  xAxis?: AxisStyle;
  yAxis?: AxisStyle;
  label?: LabelStyle;
  grid?: GridStyle;
  animation?: AnimationStyle;
  primaryColor?: string;
  colorPalette?: string;
  customColors?: string[];
}

// 组件 Props - 支持两种使用方式
export interface ChartStyleEditorProps {
  /** 当前图表类型（方式一：独立使用时传入） */
  chartType?: ChartType;
  /** 当前样式配置（方式一：独立使用时传入） */
  style?: ChartStyle;
  /** 样式变更回调（方式一：独立使用时传入） */
  onChange?: (style: ChartStyle) => void;
  /** 是否禁用编辑（方式一） */
  disabled?: boolean;
  /** 完整图表配置（方式二：与 ChartEditor 集成使用） */
  config?: ChartConfig;
  /** 是否只读模式（方式二：与 ChartEditor 集成使用） */
  readOnly?: boolean;
}

/**
 * 根据图表类型判断是否支持特定功能
 */
const getChartFeatures = (chartType: ChartType) => {
  // 支持图例的图表类型
  const supportsLegend = ![
    'kpi', 'gauge', 'sparkline', 'table', 'pivot_table', 'matrix',
  ].includes(chartType);

  // 支持坐标轴的图表类型（笛卡尔坐标系图表）
  const supportsAxis = [
    'bar', 'bar_stacked', 'bar_horizontal', 'stacked_bar', 'grouped_bar',
    'line', 'line_smooth', 'area', 'area_stacked', 'stacked_area',
    'scatter', 'bubble', 'boxplot', 'histogram', 'waterfall',
    'combo', 'dual_axis', 'heatmap', 'parallel',
  ].includes(chartType);

  // 支持数据标签的图表类型
  const supportsLabel = ![
    'table', 'pivot_table', 'matrix', 'kpi', 'sparkline',
    'network', 'sankey', 'timeline',
  ].includes(chartType);

  // 支持网格线的图表类型
  const supportsGrid = supportsAxis;

  return {
    supportsLegend,
    supportsAxis,
    supportsLabel,
    supportsGrid,
  };
};

/**
 * 从 ChartConfig 中提取 ChartStyle
 */
const extractStyleFromConfig = (config: ChartConfig): ChartStyle => {
  return {
    legend: config.legend ? { ...config.legend } : undefined,
    xAxis: config.xAxis ? { ...config.xAxis } : undefined,
    yAxis: config.yAxis ? { ...config.yAxis } : undefined,
    label: config.showLabel !== undefined ? { show: config.showLabel } : undefined,
    animation: config.style?.animation !== undefined
      ? { enabled: config.style.animation, duration: config.style.animationDuration }
      : undefined,
    primaryColor: config.style?.colorPalette?.[0],
    colorPalette: undefined, // colorPalette 在 ChartStyleConfig 中是数组，这里是字符串标识符
    customColors: config.style?.colorPalette,
  };
};

/**
 * 将 ChartStyle 转换回 ChartStyleConfig（用于与 ChartConfig 集成）
 */
const convertToStyleConfig = (chartStyle: ChartStyle): ChartStyleConfig => {
  const colorPalette = chartStyle.customColors || (chartStyle.colorPalette
    ? COLOR_PALETTES[chartStyle.colorPalette]?.colors
    : undefined);

  return {
    colorPalette,
    animation: chartStyle.animation?.enabled,
    animationDuration: chartStyle.animation?.duration,
  };
};

/**
 * 图表样式编辑器组件
 */
export const ChartStyleEditor: React.FC<ChartStyleEditorProps> = ({
  chartType,
  style,
  onChange,
  disabled,
  config,
  readOnly,
}) => {
  // 支持两种使用方式：独立使用或与 ChartConfig 集成
  const effectiveChartType = chartType || config?.type || 'bar';
  const effectiveStyle = style || (config ? extractStyleFromConfig(config) : {});
  const effectiveDisabled = disabled || readOnly || false;

  // 获取当前图表类型支持的功能
  const features = useMemo(() => getChartFeatures(effectiveChartType), [effectiveChartType]);

  // 统一的样式变更处理
  const handleStyleChange = useCallback(
    (newStyle: ChartStyle) => {
      if (onChange) {
        onChange(newStyle);
      }
      // 注意：如果使用 config 方式，调用者需要在外部处理 config 的更新
    },
    [onChange]
  );

  // 更新样式的通用方法
  const updateStyle = useCallback(
    <K extends keyof ChartStyle>(key: K, value: ChartStyle[K]) => {
      handleStyleChange({
        ...effectiveStyle,
        [key]: value,
      });
    },
    [effectiveStyle, handleStyleChange]
  );

  // 更新嵌套样式的方法
  const updateNestedStyle = useCallback(
    <K extends keyof ChartStyle>(
      key: K,
      nestedKey: string,
      value: unknown
    ) => {
      const currentValue = effectiveStyle[key] as Record<string, unknown> | undefined;
      handleStyleChange({
        ...effectiveStyle,
        [key]: {
          ...currentValue,
          [nestedKey]: value,
        },
      });
    },
    [effectiveStyle, handleStyleChange]
  );

  // 当前颜色方案
  const currentPalette = effectiveStyle.colorPalette || 'default';
  const paletteColors = COLOR_PALETTES[currentPalette]?.colors || COLOR_PALETTES.default.colors;

  return (
    <SpaceBetween size="l">
      {/* 图例设置 */}
      {features.supportsLegend && (
        <ExpandableSection headerText="图例设置" defaultExpanded>
          <SpaceBetween size="m">
            <FormField label="显示图例">
              <Toggle
                checked={effectiveStyle.legend?.show !== false}
                onChange={({ detail }) =>
                  updateNestedStyle('legend', 'show', detail.checked)
                }
                disabled={effectiveDisabled}
              >
                {effectiveStyle.legend?.show !== false ? '显示' : '隐藏'}
              </Toggle>
            </FormField>

            {effectiveStyle.legend?.show !== false && (
              <>
                <FormField label="位置">
                  <Select
                    selectedOption={
                      LEGEND_POSITION_OPTIONS.find(
                        (opt) => opt.value === (effectiveStyle.legend?.position || 'top')
                      ) || LEGEND_POSITION_OPTIONS[0]
                    }
                    options={LEGEND_POSITION_OPTIONS}
                    onChange={({ detail }) =>
                      updateNestedStyle(
                        'legend',
                        'position',
                        detail.selectedOption.value
                      )
                    }
                    disabled={effectiveDisabled}
                  />
                </FormField>

                <FormField label="排列方式">
                  <Select
                    selectedOption={
                      LEGEND_ORIENT_OPTIONS.find(
                        (opt) => opt.value === (effectiveStyle.legend?.orient || 'horizontal')
                      ) || LEGEND_ORIENT_OPTIONS[0]
                    }
                    options={LEGEND_ORIENT_OPTIONS}
                    onChange={({ detail }) =>
                      updateNestedStyle(
                        'legend',
                        'orient',
                        detail.selectedOption.value
                      )
                    }
                    disabled={effectiveDisabled}
                  />
                </FormField>
              </>
            )}
          </SpaceBetween>
        </ExpandableSection>
      )}

      {/* 坐标轴设置 */}
      {features.supportsAxis && (
        <ExpandableSection headerText="坐标轴设置" defaultExpanded={false}>
          <SpaceBetween size="m">
            {/* X 轴设置 */}
            <Box fontWeight="bold" fontSize="body-s">X 轴</Box>
            <Grid gridDefinition={[{ colspan: 6 }, { colspan: 6 }]}>
              <FormField label="显示">
                <Toggle
                  checked={effectiveStyle.xAxis?.show !== false}
                  onChange={({ detail }) =>
                    updateNestedStyle('xAxis', 'show', detail.checked)
                  }
                  disabled={effectiveDisabled}
                >
                  {effectiveStyle.xAxis?.show !== false ? '显示' : '隐藏'}
                </Toggle>
              </FormField>

              <FormField label="轴类型">
                <Select
                  selectedOption={
                    AXIS_TYPE_OPTIONS.find(
                      (opt) => opt.value === (effectiveStyle.xAxis?.type || 'category')
                    ) || AXIS_TYPE_OPTIONS[0]
                  }
                  options={AXIS_TYPE_OPTIONS}
                  onChange={({ detail }) =>
                    updateNestedStyle('xAxis', 'type', detail.selectedOption.value)
                  }
                  disabled={effectiveDisabled || effectiveStyle.xAxis?.show === false}
                />
              </FormField>
            </Grid>

            <FormField label="X 轴标题">
              <Input
                value={effectiveStyle.xAxis?.name || ''}
                onChange={({ detail }) =>
                  updateNestedStyle('xAxis', 'name', detail.value)
                }
                placeholder="输入轴标题"
                disabled={effectiveDisabled || effectiveStyle.xAxis?.show === false}
              />
            </FormField>

            <FormField label="标签旋转角度">
              <Input
                type="number"
                value={String(effectiveStyle.xAxis?.axisLabel?.rotate || 0)}
                onChange={({ detail }) => {
                  const currentAxisLabel = effectiveStyle.xAxis?.axisLabel || {};
                  updateNestedStyle('xAxis', 'axisLabel', {
                    ...currentAxisLabel,
                    rotate: parseInt(detail.value) || 0,
                  });
                }}
                disabled={effectiveDisabled || effectiveStyle.xAxis?.show === false}
              />
            </FormField>

            {/* Y 轴设置 */}
            <Box fontWeight="bold" fontSize="body-s" margin={{ top: 'm' }}>Y 轴</Box>
            <Grid gridDefinition={[{ colspan: 6 }, { colspan: 6 }]}>
              <FormField label="显示">
                <Toggle
                  checked={effectiveStyle.yAxis?.show !== false}
                  onChange={({ detail }) =>
                    updateNestedStyle('yAxis', 'show', detail.checked)
                  }
                  disabled={effectiveDisabled}
                >
                  {effectiveStyle.yAxis?.show !== false ? '显示' : '隐藏'}
                </Toggle>
              </FormField>

              <FormField label="轴类型">
                <Select
                  selectedOption={
                    AXIS_TYPE_OPTIONS.find(
                      (opt) => opt.value === (effectiveStyle.yAxis?.type || 'value')
                    ) || AXIS_TYPE_OPTIONS[1]
                  }
                  options={AXIS_TYPE_OPTIONS}
                  onChange={({ detail }) =>
                    updateNestedStyle('yAxis', 'type', detail.selectedOption.value)
                  }
                  disabled={effectiveDisabled || effectiveStyle.yAxis?.show === false}
                />
              </FormField>
            </Grid>

            <FormField label="Y 轴标题">
              <Input
                value={effectiveStyle.yAxis?.name || ''}
                onChange={({ detail }) =>
                  updateNestedStyle('yAxis', 'name', detail.value)
                }
                placeholder="输入轴标题"
                disabled={effectiveDisabled || effectiveStyle.yAxis?.show === false}
              />
            </FormField>

            <Grid gridDefinition={[{ colspan: 6 }, { colspan: 6 }]}>
              <FormField label="最小值">
                <Input
                  value={
                    effectiveStyle.yAxis?.min === 'auto' || effectiveStyle.yAxis?.min === undefined
                      ? ''
                      : String(effectiveStyle.yAxis.min)
                  }
                  onChange={({ detail }) =>
                    updateNestedStyle(
                      'yAxis',
                      'min',
                      detail.value === '' ? 'auto' : parseFloat(detail.value)
                    )
                  }
                  placeholder="自动"
                  type="number"
                  disabled={effectiveDisabled || effectiveStyle.yAxis?.show === false}
                />
              </FormField>

              <FormField label="最大值">
                <Input
                  value={
                    effectiveStyle.yAxis?.max === 'auto' || effectiveStyle.yAxis?.max === undefined
                      ? ''
                      : String(effectiveStyle.yAxis.max)
                  }
                  onChange={({ detail }) =>
                    updateNestedStyle(
                      'yAxis',
                      'max',
                      detail.value === '' ? 'auto' : parseFloat(detail.value)
                    )
                  }
                  placeholder="自动"
                  type="number"
                  disabled={effectiveDisabled || effectiveStyle.yAxis?.show === false}
                />
              </FormField>
            </Grid>
          </SpaceBetween>
        </ExpandableSection>
      )}

      {/* 标签设置 */}
      {features.supportsLabel && (
        <ExpandableSection headerText="标签设置" defaultExpanded={false}>
          <SpaceBetween size="m">
            <FormField label="显示数据标签">
              <Toggle
                checked={effectiveStyle.label?.show === true}
                onChange={({ detail }) =>
                  updateNestedStyle('label', 'show', detail.checked)
                }
                disabled={effectiveDisabled}
              >
                {effectiveStyle.label?.show === true ? '显示' : '隐藏'}
              </Toggle>
            </FormField>

            {effectiveStyle.label?.show && (
              <>
                <FormField label="标签位置">
                  <Select
                    selectedOption={
                      LABEL_POSITION_OPTIONS.find(
                        (opt) => opt.value === (effectiveStyle.label?.position || 'outside')
                      ) || LABEL_POSITION_OPTIONS[1]
                    }
                    options={LABEL_POSITION_OPTIONS}
                    onChange={({ detail }) =>
                      updateNestedStyle(
                        'label',
                        'position',
                        detail.selectedOption.value
                      )
                    }
                    disabled={effectiveDisabled}
                  />
                </FormField>

                <FormField label="字体大小">
                  <Input
                    type="number"
                    value={String(effectiveStyle.label?.fontSize || 12)}
                    onChange={({ detail }) =>
                      updateNestedStyle('label', 'fontSize', parseInt(detail.value) || 12)
                    }
                    disabled={effectiveDisabled}
                  />
                </FormField>

                <FormField label="标签颜色">
                  <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                    <input
                      type="color"
                      value={effectiveStyle.label?.color || '#666666'}
                      onChange={(e) =>
                        updateNestedStyle('label', 'color', e.target.value)
                      }
                      disabled={effectiveDisabled}
                      style={{
                        width: 36,
                        height: 36,
                        padding: 0,
                        border: '1px solid #e9ebed',
                        borderRadius: 4,
                        cursor: effectiveDisabled ? 'not-allowed' : 'pointer',
                      }}
                    />
                    <Input
                      value={effectiveStyle.label?.color || '#666666'}
                      onChange={({ detail }) =>
                        updateNestedStyle('label', 'color', detail.value)
                      }
                      placeholder="#666666"
                      disabled={effectiveDisabled}
                    />
                  </div>
                </FormField>
              </>
            )}
          </SpaceBetween>
        </ExpandableSection>
      )}

      {/* 颜色配置 */}
      <ExpandableSection headerText="颜色配置" defaultExpanded>
        <SpaceBetween size="m">
          <FormField label="主色调">
            <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
              <input
                type="color"
                value={effectiveStyle.primaryColor || '#0972d3'}
                onChange={(e) => updateStyle('primaryColor', e.target.value)}
                disabled={effectiveDisabled}
                style={{
                  width: 36,
                  height: 36,
                  padding: 0,
                  border: '1px solid #e9ebed',
                  borderRadius: 4,
                  cursor: effectiveDisabled ? 'not-allowed' : 'pointer',
                }}
              />
              <Input
                value={effectiveStyle.primaryColor || '#0972d3'}
                onChange={({ detail }) => updateStyle('primaryColor', detail.value)}
                placeholder="#0972d3"
                disabled={effectiveDisabled}
              />
            </div>
          </FormField>

          <FormField label="颜色方案">
            <Select
              selectedOption={{
                label: COLOR_PALETTES[currentPalette]?.name || '默认',
                value: currentPalette,
              }}
              options={Object.entries(COLOR_PALETTES).map(([key, palette]) => ({
                label: palette.name,
                value: key,
              }))}
              onChange={({ detail }) =>
                updateStyle('colorPalette', detail.selectedOption.value as string)
              }
              disabled={effectiveDisabled}
            />
          </FormField>

          {/* 颜色方案预览 */}
          <Box>
            <Box fontSize="body-s" color="text-body-secondary" margin={{ bottom: 'xs' }}>
              颜色预览
            </Box>
            <div style={{ display: 'flex', gap: 4 }}>
              {paletteColors.map((color, index) => (
                <div
                  key={index}
                  style={{
                    width: 24,
                    height: 24,
                    backgroundColor: color,
                    borderRadius: 4,
                    border: '1px solid rgba(0,0,0,0.1)',
                  }}
                  title={color}
                />
              ))}
            </div>
          </Box>
        </SpaceBetween>
      </ExpandableSection>

      {/* 动画设置 */}
      <ExpandableSection headerText="动画设置" defaultExpanded={false}>
        <SpaceBetween size="m">
          <FormField label="启用动画">
            <Toggle
              checked={effectiveStyle.animation?.enabled !== false}
              onChange={({ detail }) =>
                updateNestedStyle('animation', 'enabled', detail.checked)
              }
              disabled={effectiveDisabled}
            >
              {effectiveStyle.animation?.enabled !== false ? '启用' : '禁用'}
            </Toggle>
          </FormField>

          {effectiveStyle.animation?.enabled !== false && (
            <FormField
              label="动画持续时间"
              description="单位：毫秒"
            >
              <Input
                type="number"
                value={String(effectiveStyle.animation?.duration || 1000)}
                onChange={({ detail }) =>
                  updateNestedStyle(
                    'animation',
                    'duration',
                    parseInt(detail.value) || 1000
                  )
                }
                disabled={effectiveDisabled}
              />
            </FormField>
          )}
        </SpaceBetween>
      </ExpandableSection>

      {/* 网格设置 */}
      {features.supportsGrid && (
        <ExpandableSection headerText="网格设置" defaultExpanded={false}>
          <SpaceBetween size="m">
            <FormField label="显示网格线">
              <Toggle
                checked={effectiveStyle.grid?.show !== false}
                onChange={({ detail }) =>
                  updateNestedStyle('grid', 'show', detail.checked)
                }
                disabled={effectiveDisabled}
              >
                {effectiveStyle.grid?.show !== false ? '显示' : '隐藏'}
              </Toggle>
            </FormField>

            {effectiveStyle.grid?.show !== false && (
              <>
                <FormField label="网格线颜色">
                  <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                    <input
                      type="color"
                      value={effectiveStyle.grid?.color || '#e9ebed'}
                      onChange={(e) =>
                        updateNestedStyle('grid', 'color', e.target.value)
                      }
                      disabled={effectiveDisabled}
                      style={{
                        width: 36,
                        height: 36,
                        padding: 0,
                        border: '1px solid #e9ebed',
                        borderRadius: 4,
                        cursor: effectiveDisabled ? 'not-allowed' : 'pointer',
                      }}
                    />
                    <Input
                      value={effectiveStyle.grid?.color || '#e9ebed'}
                      onChange={({ detail }) =>
                        updateNestedStyle('grid', 'color', detail.value)
                      }
                      placeholder="#e9ebed"
                      disabled={effectiveDisabled}
                    />
                  </div>
                </FormField>

                <FormField label="网格线样式">
                  <Select
                    selectedOption={
                      GRID_LINE_STYLE_OPTIONS.find(
                        (opt) => opt.value === (effectiveStyle.grid?.lineStyle || 'dashed')
                      ) || GRID_LINE_STYLE_OPTIONS[1]
                    }
                    options={GRID_LINE_STYLE_OPTIONS}
                    onChange={({ detail }) =>
                      updateNestedStyle(
                        'grid',
                        'lineStyle',
                        detail.selectedOption.value
                      )
                    }
                    disabled={effectiveDisabled}
                  />
                </FormField>
              </>
            )}
          </SpaceBetween>
        </ExpandableSection>
      )}
    </SpaceBetween>
  );
};

export default ChartStyleEditor;
