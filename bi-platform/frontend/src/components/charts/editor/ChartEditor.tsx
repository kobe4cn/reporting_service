/**
 * 增强版图表编辑器组件
 * 提供图表类型选择、数据映射、样式配置和实时预览功能
 */

import React, { useState, useCallback, useMemo, useEffect } from 'react';
import {
  Container,
  Header,
  Tabs,
  SpaceBetween,
  Button,
  Alert,
  Box,
  Toggle,
  FormField,
  Input,
  Select,
  type SelectProps,
} from '@cloudscape-design/components';
import type {
  ChartType,
  ChartConfig,
  ChartData,
  ChartCategory,
  DimensionMapping,
  MeasureMapping,
} from '@/types/chart';
import { CHART_TYPE_INFO, getChartTypesByCategory } from '@/types/chart';
import ChartDataMapper from './ChartDataMapper';
import ChartStyleEditor from './ChartStyleEditor';

/**
 * 图表编辑器 Props 接口
 */
export interface ChartEditorProps {
  /** 初始图表配置 */
  initialConfig?: Partial<ChartConfig>;
  /** 可用的数据字段列表 */
  availableFields?: DataField[];
  /** 预览数据 */
  previewData?: ChartData;
  /** 保存回调 */
  onSave?: (config: ChartConfig) => void;
  /** 取消回调 */
  onCancel?: () => void;
  /** 配置变更回调 */
  onChange?: (config: ChartConfig) => void;
  /** 是否只读模式 */
  readOnly?: boolean;
  /** 数据集 ID */
  datasetId?: string;
}

/**
 * 数据字段定义
 */
export interface DataField {
  id: string;
  name: string;
  type: 'dimension' | 'measure';
  dataType: 'string' | 'number' | 'date' | 'boolean';
  description?: string;
}

/**
 * 配置验证结果
 */
interface ValidationResult {
  valid: boolean;
  errors: string[];
  warnings: string[];
}

/**
 * 图表类别显示名称映射
 */
const CATEGORY_LABELS: Record<ChartCategory, string> = {
  basic: '基础图表',
  advanced: '高级图表',
  combo: '组合图表',
  map: '地图',
  table: '表格',
  kpi: 'KPI',
  special: '特殊图表',
};

/**
 * 图表类型图标 SVG 组件
 * 用于在图表类型选择器中显示图标
 */
const ChartTypeIcon: React.FC<{ type: ChartType; size?: number }> = ({
  type,
  size = 32,
}) => {
  // 简化的图表图标 - 使用 CSS 伪图标表示
  const iconStyles: React.CSSProperties = {
    width: size,
    height: size,
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    backgroundColor: '#f0f4f8',
    borderRadius: 4,
    fontSize: size * 0.4,
    color: '#0972d3',
    fontWeight: 'bold',
  };

  // 图表类型简写
  const typeAbbr: Record<string, string> = {
    bar: 'BAR',
    line: 'LINE',
    pie: 'PIE',
    area: 'AREA',
    scatter: 'DOT',
    heatmap: 'HEAT',
    treemap: 'TREE',
    funnel: 'FUN',
    radar: 'RAD',
    gauge: 'GAU',
    kpi: 'KPI',
    table: 'TBL',
    donut: 'DON',
    sankey: 'SNK',
    sunburst: 'SUN',
    waterfall: 'WTF',
    boxplot: 'BOX',
    histogram: 'HIS',
    bubble: 'BUB',
    combo: 'CMB',
    dual_axis: 'DUA',
    word_cloud: 'WRD',
    network: 'NET',
    timeline: 'TML',
    parallel: 'PAR',
    calendar: 'CAL',
    sparkline: 'SPK',
    pivot_table: 'PVT',
    matrix: 'MTX',
    choropleth_map: 'MAP',
    bubble_map: 'BMP',
    heatmap_map: 'HMP',
  };

  return (
    <div style={iconStyles}>
      {typeAbbr[type] || type.substring(0, 3).toUpperCase()}
    </div>
  );
};

/**
 * 简单的图表预览组件
 * 内联实现，展示配置效果的示意预览
 */
const ChartPreview: React.FC<{
  config: ChartConfig;
  data?: ChartData;
  width?: number;
  height?: number;
}> = ({ config, data, width = 400, height = 300 }) => {
  const containerStyle: React.CSSProperties = {
    width: '100%',
    height: height,
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    backgroundColor: config.style?.backgroundColor || '#ffffff',
    borderRadius: config.style?.borderRadius || 8,
    border: '1px solid #e9ebed',
    overflow: 'hidden',
  };

  // 根据图表类型渲染不同的预览示意
  const renderPreviewContent = () => {
    const chartType = config.type;
    const colors = config.style?.colorPalette || ['#0972d3', '#2ea597', '#8b5cf6', '#ec4899'];

    // 如果有真实数据，尝试展示
    if (data?.series && data.series.length > 0) {
      return renderDataPreview(chartType, data, colors);
    }

    // 无数据时的占位预览
    return renderPlaceholderPreview(chartType, colors);
  };

  // 渲染有数据的预览
  const renderDataPreview = (
    chartType: ChartType,
    chartData: ChartData,
    colors: string[]
  ) => {
    const series = chartData.series || [];
    const categories = chartData.categories || [];

    switch (chartType) {
      case 'bar':
      case 'bar_stacked':
      case 'bar_horizontal':
      case 'stacked_bar':
      case 'grouped_bar': {
        // 柱状图预览
        const maxValue = Math.max(...series.flatMap((s) => s.data));
        const barWidth = Math.min(30, (width - 80) / (categories.length || 5));
        const isHorizontal = chartType === 'bar_horizontal';

        return (
          <svg width={width - 40} height={height - 40} viewBox={`0 0 ${width - 40} ${height - 40}`}>
            {series.slice(0, 1).map((s, si) =>
              s.data.slice(0, 6).map((value, i) => {
                const barHeight = (value / maxValue) * (height - 80);
                if (isHorizontal) {
                  return (
                    <rect
                      key={`${si}-${i}`}
                      x={20}
                      y={20 + i * (barWidth + 8)}
                      width={barHeight}
                      height={barWidth}
                      fill={colors[si % colors.length]}
                      rx={2}
                    />
                  );
                }
                return (
                  <rect
                    key={`${si}-${i}`}
                    x={20 + i * (barWidth + 8)}
                    y={height - 60 - barHeight}
                    width={barWidth}
                    height={barHeight}
                    fill={colors[si % colors.length]}
                    rx={2}
                  />
                );
              })
            )}
          </svg>
        );
      }

      case 'line':
      case 'line_smooth':
      case 'area':
      case 'area_stacked':
      case 'stacked_area': {
        // 折线图/面积图预览
        const maxValue = Math.max(...series.flatMap((s) => s.data));
        const points = series[0]?.data.slice(0, 8).map((value, i, arr) => {
          const x = 20 + (i / (arr.length - 1 || 1)) * (width - 80);
          const y = height - 60 - (value / maxValue) * (height - 80);
          return `${x},${y}`;
        });

        const isSmooth = chartType === 'line_smooth';
        const showArea = chartType.includes('area');

        return (
          <svg width={width - 40} height={height - 40} viewBox={`0 0 ${width - 40} ${height - 40}`}>
            {showArea && points && (
              <polygon
                points={`20,${height - 60} ${points.join(' ')} ${width - 60},${height - 60}`}
                fill={colors[0]}
                opacity={0.3}
              />
            )}
            {points && (
              <polyline
                points={points.join(' ')}
                fill="none"
                stroke={colors[0]}
                strokeWidth={2}
                strokeLinejoin={isSmooth ? 'round' : 'miter'}
              />
            )}
            {points?.map((point, i) => {
              const [x, y] = point.split(',').map(Number);
              return (
                <circle
                  key={i}
                  cx={x}
                  cy={y}
                  r={4}
                  fill={colors[0]}
                />
              );
            })}
          </svg>
        );
      }

      case 'pie':
      case 'donut': {
        // 饼图/环形图预览
        const total = series[0]?.data.reduce((a, b) => a + b, 0) || 1;
        const radius = Math.min(width, height) / 2 - 40;
        const innerRadius = chartType === 'donut' ? radius * 0.6 : 0;
        let startAngle = -Math.PI / 2;

        return (
          <svg width={width - 40} height={height - 40} viewBox={`0 0 ${width - 40} ${height - 40}`}>
            <g transform={`translate(${(width - 40) / 2}, ${(height - 40) / 2})`}>
              {series[0]?.data.slice(0, 6).map((value, i) => {
                const angle = (value / total) * Math.PI * 2;
                const endAngle = startAngle + angle;

                const x1 = Math.cos(startAngle) * radius;
                const y1 = Math.sin(startAngle) * radius;
                const x2 = Math.cos(endAngle) * radius;
                const y2 = Math.sin(endAngle) * radius;

                const ix1 = Math.cos(startAngle) * innerRadius;
                const iy1 = Math.sin(startAngle) * innerRadius;
                const ix2 = Math.cos(endAngle) * innerRadius;
                const iy2 = Math.sin(endAngle) * innerRadius;

                const largeArc = angle > Math.PI ? 1 : 0;

                const path = innerRadius > 0
                  ? `M ${ix1} ${iy1} L ${x1} ${y1} A ${radius} ${radius} 0 ${largeArc} 1 ${x2} ${y2} L ${ix2} ${iy2} A ${innerRadius} ${innerRadius} 0 ${largeArc} 0 ${ix1} ${iy1}`
                  : `M 0 0 L ${x1} ${y1} A ${radius} ${radius} 0 ${largeArc} 1 ${x2} ${y2} Z`;

                startAngle = endAngle;

                return (
                  <path
                    key={i}
                    d={path}
                    fill={colors[i % colors.length]}
                  />
                );
              })}
            </g>
          </svg>
        );
      }

      default:
        return renderPlaceholderPreview(chartType, colors);
    }
  };

  // 渲染占位预览
  const renderPlaceholderPreview = (chartType: ChartType, colors: string[]) => {
    const typeInfo = CHART_TYPE_INFO[chartType];

    return (
      <div
        style={{
          display: 'flex',
          flexDirection: 'column',
          alignItems: 'center',
          justifyContent: 'center',
          gap: 16,
          padding: 24,
          textAlign: 'center',
        }}
      >
        <ChartTypeIcon type={chartType} size={64} />
        <div>
          <Box fontSize="heading-m" fontWeight="bold">
            {typeInfo?.name || chartType}
          </Box>
          <Box fontSize="body-s" color="text-status-inactive">
            {config.dimensions?.length || 0} 个维度, {config.measures?.length || 0} 个度量
          </Box>
        </div>
        {(!config.dimensions?.length && !config.measures?.length) && (
          <Box fontSize="body-s" color="text-status-inactive">
            请配置数据映射以预览图表
          </Box>
        )}
      </div>
    );
  };

  return (
    <div style={containerStyle}>
      {renderPreviewContent()}
    </div>
  );
};

/**
 * 图表类型选择器组件
 */
const ChartTypeSelector: React.FC<{
  selectedType: ChartType;
  onSelect: (type: ChartType) => void;
  category?: ChartCategory;
}> = ({ selectedType, onSelect, category }) => {
  const [selectedCategory, setSelectedCategory] = useState<ChartCategory>(
    category || 'basic'
  );

  const chartsByCategory = useMemo(() => getChartTypesByCategory(), []);

  const categories = Object.keys(chartsByCategory) as ChartCategory[];

  return (
    <SpaceBetween size="m">
      {/* 类别选择 */}
      <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap' }}>
        {categories.map((cat) => (
          <Button
            key={cat}
            variant={selectedCategory === cat ? 'primary' : 'normal'}
            onClick={() => setSelectedCategory(cat)}
          >
            {CATEGORY_LABELS[cat]}
          </Button>
        ))}
      </div>

      {/* 图表类型网格 */}
      <div
        style={{
          display: 'grid',
          gridTemplateColumns: 'repeat(auto-fill, minmax(100px, 1fr))',
          gap: 12,
        }}
      >
        {chartsByCategory[selectedCategory]?.map((info) => (
          <div
            key={info.type}
            onClick={() => onSelect(info.type)}
            style={{
              padding: 12,
              borderRadius: 8,
              border: `2px solid ${
                selectedType === info.type ? '#0972d3' : '#e9ebed'
              }`,
              backgroundColor:
                selectedType === info.type ? '#f0f7ff' : '#ffffff',
              cursor: 'pointer',
              display: 'flex',
              flexDirection: 'column',
              alignItems: 'center',
              gap: 8,
              transition: 'all 0.2s ease',
            }}
            onMouseEnter={(e) => {
              if (selectedType !== info.type) {
                e.currentTarget.style.borderColor = '#539fe5';
              }
            }}
            onMouseLeave={(e) => {
              if (selectedType !== info.type) {
                e.currentTarget.style.borderColor = '#e9ebed';
              }
            }}
          >
            <ChartTypeIcon type={info.type} size={40} />
            <Box fontSize="body-s" textAlign="center">
              {info.name}
            </Box>
          </div>
        ))}
      </div>
    </SpaceBetween>
  );
};

/**
 * 交互配置编辑器
 */
const ChartInteractionEditor: React.FC<{
  config: ChartConfig;
  onChange: (config: Partial<ChartConfig>) => void;
}> = ({ config, onChange }) => {
  const interactions = config.interactions || {};

  const handleToggle = (key: keyof typeof interactions, value: boolean) => {
    onChange({
      interactions: {
        ...interactions,
        [key]: value,
      },
    });
  };

  const clickActionOptions: SelectProps['options'] = [
    { label: '无', value: 'none' },
    { label: '钻取', value: 'drill_down' },
    { label: '筛选', value: 'filter' },
    { label: '导航', value: 'navigate' },
    { label: '自定义', value: 'custom' },
  ];

  return (
    <SpaceBetween size="l">
      <FormField label="启用缩放">
        <Toggle
          checked={interactions.enableZoom || false}
          onChange={(e) => handleToggle('enableZoom', e.detail.checked)}
        />
      </FormField>

      <FormField label="启用框选">
        <Toggle
          checked={interactions.enableBrush || false}
          onChange={(e) => handleToggle('enableBrush', e.detail.checked)}
        />
      </FormField>

      <FormField label="启用钻取">
        <Toggle
          checked={interactions.enableDrillDown || false}
          onChange={(e) => handleToggle('enableDrillDown', e.detail.checked)}
        />
      </FormField>

      <FormField label="启用联动筛选">
        <Toggle
          checked={interactions.enableCrossFilter || false}
          onChange={(e) => handleToggle('enableCrossFilter', e.detail.checked)}
        />
      </FormField>

      <FormField label="点击动作">
        <Select
          selectedOption={
            clickActionOptions.find(
              (o) => o.value === (interactions.clickAction || 'none')
            ) || null
          }
          options={clickActionOptions}
          onChange={(e) =>
            onChange({
              interactions: {
                ...interactions,
                clickAction: e.detail.selectedOption.value as typeof interactions.clickAction,
              },
            })
          }
        />
      </FormField>
    </SpaceBetween>
  );
};

/**
 * 增强版图表编辑器主组件
 */
export const ChartEditor: React.FC<ChartEditorProps> = ({
  initialConfig,
  availableFields = [],
  previewData,
  onSave,
  onCancel,
  onChange,
  readOnly = false,
  datasetId,
}) => {
  // 图表配置状态
  const [config, setConfig] = useState<ChartConfig>(() => ({
    type: initialConfig?.type || 'bar',
    title: initialConfig?.title || '',
    subtitle: initialConfig?.subtitle || '',
    dimensions: initialConfig?.dimensions || [],
    measures: initialConfig?.measures || [],
    style: initialConfig?.style || {
      colorPalette: ['#0972d3', '#2ea597', '#8b5cf6', '#ec4899', '#f59e0b'],
      backgroundColor: '#ffffff',
      borderRadius: 8,
      animation: true,
    },
    interactions: initialConfig?.interactions || {
      enableZoom: false,
      enableBrush: false,
      enableDrillDown: false,
      enableCrossFilter: true,
      clickAction: 'filter',
    },
    legend: initialConfig?.legend || {
      show: true,
      position: 'bottom',
    },
    tooltip: initialConfig?.tooltip || {
      show: true,
      trigger: 'item',
    },
    ...initialConfig,
  }));

  // 当前激活的标签页
  const [activeTabId, setActiveTabId] = useState('data');

  // 验证结果
  const [validation, setValidation] = useState<ValidationResult>({
    valid: true,
    errors: [],
    warnings: [],
  });

  // 配置变更时触发回调
  useEffect(() => {
    onChange?.(config);
  }, [config, onChange]);

  // 更新配置的工具函数
  const updateConfig = useCallback((updates: Partial<ChartConfig>) => {
    setConfig((prev) => ({
      ...prev,
      ...updates,
    }));
  }, []);

  // 验证配置完整性
  const validateConfig = useCallback((): ValidationResult => {
    const errors: string[] = [];
    const warnings: string[] = [];

    const typeInfo = CHART_TYPE_INFO[config.type];

    if (!typeInfo) {
      errors.push('无效的图表类型');
      return { valid: false, errors, warnings };
    }

    // 验证维度数量
    const dimensionCount = config.dimensions?.length || 0;
    if (dimensionCount < typeInfo.minDimensions) {
      errors.push(
        `${typeInfo.name}至少需要 ${typeInfo.minDimensions} 个维度，当前配置了 ${dimensionCount} 个`
      );
    }
    if (dimensionCount > typeInfo.maxDimensions) {
      warnings.push(
        `${typeInfo.name}最多支持 ${typeInfo.maxDimensions} 个维度，当前配置了 ${dimensionCount} 个`
      );
    }

    // 验证度量数量
    const measureCount = config.measures?.length || 0;
    if (measureCount < typeInfo.minMeasures) {
      errors.push(
        `${typeInfo.name}至少需要 ${typeInfo.minMeasures} 个度量，当前配置了 ${measureCount} 个`
      );
    }
    if (measureCount > typeInfo.maxMeasures) {
      warnings.push(
        `${typeInfo.name}最多支持 ${typeInfo.maxMeasures} 个度量，当前配置了 ${measureCount} 个`
      );
    }

    // 地图类型需要地理数据
    if (typeInfo.requiresGeoData) {
      warnings.push('此图表类型需要地理数据支持');
    }

    return {
      valid: errors.length === 0,
      errors,
      warnings,
    };
  }, [config]);

  // 配置变更时重新验证
  useEffect(() => {
    const result = validateConfig();
    setValidation(result);
  }, [validateConfig]);

  // 处理图表类型变更
  const handleTypeChange = useCallback(
    (type: ChartType) => {
      updateConfig({ type });
    },
    [updateConfig]
  );

  // 处理样式变更 - 适配 ChartStyleEditor 的 ChartStyle 类型
  const handleStyleChange = useCallback(
    (style: unknown) => {
      // ChartStyleEditor 返回的是 ChartStyle 类型，需要转换为 ChartStyleConfig
      updateConfig({ style: style as ChartConfig['style'] });
    },
    [updateConfig]
  );

  // 处理交互配置变更
  const handleInteractionChange = useCallback(
    (updates: Partial<ChartConfig>) => {
      updateConfig(updates);
    },
    [updateConfig]
  );

  // 处理保存
  const handleSave = useCallback(() => {
    const result = validateConfig();
    if (!result.valid) {
      setValidation(result);
      return;
    }
    onSave?.(config);
  }, [config, onSave, validateConfig]);

  // 处理数据映射组件的变更回调
  const handleDataMapperChange = useCallback(
    (data: { datasetId: string; dimensions: DimensionMapping[]; measures: MeasureMapping[] }) => {
      updateConfig({
        dimensions: data.dimensions,
        measures: data.measures,
      });
    },
    [updateConfig]
  );

  // 标签页配置
  const tabs = [
    {
      id: 'data',
      label: '数据',
      content: (
        <ChartDataMapper
          chartType={config.type}
          datasetId={datasetId}
          dimensions={config.dimensions}
          measures={config.measures}
          onChange={handleDataMapperChange}
          disabled={readOnly}
        />
      ),
    },
    {
      id: 'style',
      label: '样式',
      content: (
        <ChartStyleEditor
          chartType={config.type}
          config={config}
          onChange={handleStyleChange}
          disabled={readOnly}
        />
      ),
    },
    {
      id: 'interaction',
      label: '交互',
      content: (
        <ChartInteractionEditor
          config={config}
          onChange={handleInteractionChange}
        />
      ),
    },
  ];

  return (
    <div
      style={{
        display: 'flex',
        height: '100%',
        minHeight: 600,
        gap: 0,
      }}
    >
      {/* 左侧配置面板 */}
      <div
        style={{
          width: 400,
          minWidth: 360,
          maxWidth: 480,
          borderRight: '1px solid #e9ebed',
          display: 'flex',
          flexDirection: 'column',
          overflow: 'hidden',
        }}
      >
        <Container
          header={
            <Header
              variant="h2"
              description="配置图表类型、数据映射和样式"
            >
              图表配置
            </Header>
          }
        >
          <SpaceBetween size="l">
            {/* 图表标题输入 */}
            <FormField label="图表标题">
              <Input
                value={config.title || ''}
                onChange={(e) => updateConfig({ title: e.detail.value })}
                placeholder="输入图表标题"
                disabled={readOnly}
              />
            </FormField>

            {/* 图表类型选择 */}
            <FormField label="图表类型">
              <ChartTypeSelector
                selectedType={config.type}
                onSelect={handleTypeChange}
              />
            </FormField>
          </SpaceBetween>
        </Container>

        {/* 配置标签页 */}
        <div style={{ flex: 1, overflow: 'auto' }}>
          <Tabs
            activeTabId={activeTabId}
            onChange={({ detail }) => setActiveTabId(detail.activeTabId)}
            tabs={tabs}
          />
        </div>

        {/* 验证提示 */}
        {(validation.errors.length > 0 || validation.warnings.length > 0) && (
          <div style={{ padding: 16 }}>
            <SpaceBetween size="s">
              {validation.errors.map((error, i) => (
                <Alert key={`error-${i}`} type="error">
                  {error}
                </Alert>
              ))}
              {validation.warnings.map((warning, i) => (
                <Alert key={`warning-${i}`} type="warning">
                  {warning}
                </Alert>
              ))}
            </SpaceBetween>
          </div>
        )}

        {/* 底部操作按钮 */}
        <div
          style={{
            padding: 16,
            borderTop: '1px solid #e9ebed',
            backgroundColor: '#fafafa',
          }}
        >
          <SpaceBetween direction="horizontal" size="s">
            <Button onClick={onCancel}>取消</Button>
            <Button
              variant="primary"
              onClick={handleSave}
              disabled={!validation.valid || readOnly}
            >
              保存
            </Button>
          </SpaceBetween>
        </div>
      </div>

      {/* 右侧预览面板 */}
      <div
        style={{
          flex: 1,
          display: 'flex',
          flexDirection: 'column',
          backgroundColor: '#f9fafb',
          overflow: 'hidden',
        }}
      >
        <Container
          header={
            <Header
              variant="h2"
              actions={
                <SpaceBetween direction="horizontal" size="xs">
                  <Button iconName="refresh" variant="icon" ariaLabel="刷新预览" />
                  <Button iconName="expand" variant="icon" ariaLabel="全屏预览" />
                </SpaceBetween>
              }
            >
              实时预览
            </Header>
          }
        >
          <div style={{ padding: 16 }}>
            {/* 图表标题预览 */}
            {config.title && (
              <Box fontSize="heading-l" fontWeight="bold" margin={{ bottom: 's' }}>
                {config.title}
              </Box>
            )}
            {config.subtitle && (
              <Box fontSize="body-s" color="text-status-inactive" margin={{ bottom: 'm' }}>
                {config.subtitle}
              </Box>
            )}

            {/* 图表预览 */}
            <ChartPreview
              config={config}
              data={previewData}
              height={400}
            />

            {/* 配置摘要 */}
            <Box margin={{ top: 'l' }}>
              <SpaceBetween size="xs">
                <Box fontSize="body-s" color="text-status-inactive">
                  图表类型: {CHART_TYPE_INFO[config.type]?.name || config.type}
                </Box>
                <Box fontSize="body-s" color="text-status-inactive">
                  维度: {config.dimensions?.length || 0} | 度量: {config.measures?.length || 0}
                </Box>
                {config.legend?.show && (
                  <Box fontSize="body-s" color="text-status-inactive">
                    图例位置: {config.legend.position === 'top' ? '顶部' :
                              config.legend.position === 'bottom' ? '底部' :
                              config.legend.position === 'left' ? '左侧' : '右侧'}
                  </Box>
                )}
              </SpaceBetween>
            </Box>
          </div>
        </Container>
      </div>
    </div>
  );
};

export default ChartEditor;
