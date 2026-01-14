/**
 * Widget 配置面板
 *
 * 提供完整的 Widget 配置功能：
 * - 基础信息配置（标题、副标题）
 * - 数据集绑定
 * - 维度/度量字段选择
 * - 图表类型和样式配置
 */

import React, { useState, useCallback, useEffect, useMemo } from 'react';
import {
  SpaceBetween,
  FormField,
  Input,
  Select,
  Toggle,
  Textarea,
  ExpandableSection,
  Box,
  Button,
  Tabs,
  Multiselect,
  Alert,
  Spinner,
  ColumnLayout,
  Badge,
  TokenGroup,
} from '@cloudscape-design/components';
import type { SelectProps, MultiselectProps } from '@cloudscape-design/components';
import type { WidgetLayout, ChartType, WidgetType } from '@/types';
import type { FieldConfig, Dataset } from '@/types/dataset';
import type { AggregationType } from '@/types/chart';
import { useDashboardStore, useUIStore } from '@/stores';
import { useDatasets, useDataset } from '@/hooks';

export interface WidgetConfigPanelProps {
  widget: WidgetLayout;
  onClose: () => void;
}

// 图表类型选项
const CHART_TYPE_OPTIONS: { label: string; value: ChartType; description: string }[] = [
  { label: '柱状图', value: 'bar', description: '适合展示分类数据对比' },
  { label: '折线图', value: 'line', description: '适合展示趋势变化' },
  { label: '面积图', value: 'area', description: '适合展示趋势和累积量' },
  { label: '饼图', value: 'pie', description: '适合展示占比分布' },
  { label: '散点图', value: 'scatter', description: '适合展示相关性分析' },
  { label: '雷达图', value: 'radar', description: '适合多维度对比' },
  { label: '漏斗图', value: 'funnel', description: '适合展示转化流程' },
  { label: '仪表盘', value: 'gauge', description: '适合展示完成度' },
  { label: '热力图', value: 'heatmap', description: '适合展示密度分布' },
];

// 聚合方式选项
const AGGREGATION_OPTIONS: { label: string; value: AggregationType }[] = [
  { label: '求和', value: 'sum' },
  { label: '平均值', value: 'avg' },
  { label: '计数', value: 'count' },
  { label: '去重计数', value: 'count_distinct' },
  { label: '最大值', value: 'max' },
  { label: '最小值', value: 'min' },
  { label: '首个值', value: 'first' },
];

// 筛选器类型选项
const FILTER_TYPE_OPTIONS: SelectProps.Option[] = [
  { label: '下拉单选', value: 'dropdown' },
  { label: '下拉多选', value: 'multi_select' },
  { label: '日期选择', value: 'date_picker' },
  { label: '日期范围', value: 'date_range' },
  { label: '搜索框', value: 'search' },
  { label: '滑块', value: 'slider' },
];

/**
 * 从数据集中提取所有字段（包括计算字段）
 */
function extractFields(dataset: Dataset | undefined): FieldConfig[] {
  if (!dataset?.schemaConfig) return [];

  const fields: FieldConfig[] = [];

  // 从所有表中提取字段
  for (const table of dataset.schemaConfig.tables || []) {
    for (const field of table.fields || []) {
      fields.push({
        ...field,
        // 添加表名前缀以区分同名字段
        displayName: dataset.schemaConfig.tables.length > 1
          ? `${table.alias || table.name}.${field.displayName}`
          : field.displayName,
      });
    }
  }

  // 添加计算字段
  for (const calcField of dataset.schemaConfig.calculatedFields || []) {
    fields.push({
      id: calcField.id,
      name: calcField.name,
      sourceColumn: calcField.expression,
      displayName: calcField.displayName,
      dataType: calcField.dataType,
      fieldType: calcField.fieldType,
      hidden: false,
    });
  }

  return fields.filter(f => !f.hidden);
}

/**
 * Widget 配置面板
 */
export const WidgetConfigPanel: React.FC<WidgetConfigPanelProps> = ({
  widget,
  onClose,
}) => {
  const { resolvedTheme } = useUIStore();
  const { updateWidget } = useDashboardStore();
  const { data: datasetsResponse } = useDatasets();

  // 当前选中的数据集 ID
  const [selectedDatasetId, setSelectedDatasetId] = useState<string>(
    widget.datasetId || ''
  );

  // 获取选中数据集的详情
  const { data: selectedDataset, isLoading: datasetLoading } = useDataset(
    selectedDatasetId,
    !!selectedDatasetId
  );

  // 本地配置状态
  const [localConfig, setLocalConfig] = useState<Record<string, unknown>>(
    (widget.config as Record<string, unknown>) || {}
  );
  const [localTitle, setLocalTitle] = useState(widget.title || '');
  const [localSubtitle, setLocalSubtitle] = useState(widget.subtitle || '');

  // 字段选择状态
  const [selectedDimensions, setSelectedDimensions] = useState<string[]>(
    (localConfig.dimensions as string[]) || []
  );
  const [selectedMeasures, setSelectedMeasures] = useState<string[]>(
    (localConfig.measures as string[]) || []
  );
  const [selectedColumns, setSelectedColumns] = useState<string[]>(
    (localConfig.columns as string[])?.map((c: any) => c.fieldId || c.field || c) || []
  );
  const [selectedMeasureField, setSelectedMeasureField] = useState<string>(
    (localConfig.measureFieldId as string) || ''
  );
  const [selectedFilterField, setSelectedFilterField] = useState<string>(
    (localConfig.fieldId as string) || ''
  );
  const [selectedAggregation, setSelectedAggregation] = useState<AggregationType>(
    (localConfig.aggregation as AggregationType) || 'sum'
  );

  // 提取字段列表
  const allFields = useMemo(() => extractFields(selectedDataset), [selectedDataset]);

  // 分类字段：维度和度量
  const dimensionFields = useMemo(
    () => allFields.filter(f => f.fieldType === 'dimension' || f.fieldType === 'attribute'),
    [allFields]
  );
  const measureFields = useMemo(
    () => allFields.filter(f => f.fieldType === 'measure'),
    [allFields]
  );

  // 更新本地配置
  const updateLocalConfig = useCallback((key: string, value: unknown) => {
    setLocalConfig((prev) => ({ ...prev, [key]: value }));
  }, []);

  // 保存配置
  const handleSave = useCallback(() => {
    const updatedConfig = { ...localConfig };

    // 根据 Widget 类型设置字段配置
    switch (widget.type) {
      case 'chart':
        updatedConfig.dimensions = selectedDimensions;
        updatedConfig.measures = selectedMeasures;
        break;
      case 'table':
        updatedConfig.columns = selectedColumns.map(fieldId => {
          const field = allFields.find(f => f.id === fieldId);
          return {
            fieldId,
            field: fieldId,
            label: field?.displayName || fieldId,
            sortable: true,
          };
        });
        break;
      case 'kpi':
        updatedConfig.measureFieldId = selectedMeasureField;
        updatedConfig.aggregation = selectedAggregation;
        break;
      case 'filter':
        updatedConfig.fieldId = selectedFilterField;
        break;
    }

    updateWidget(widget.id, {
      title: localTitle,
      subtitle: localSubtitle,
      datasetId: selectedDatasetId,
      config: updatedConfig,
    });
    onClose();
  }, [
    widget.id, widget.type, localTitle, localSubtitle, localConfig,
    selectedDatasetId, selectedDimensions, selectedMeasures,
    selectedColumns, selectedMeasureField, selectedFilterField,
    selectedAggregation, allFields, updateWidget, onClose
  ]);

  // 数据集选项
  const datasetOptions: SelectProps.Option[] = useMemo(() => {
    const items = datasetsResponse?.items ?? (Array.isArray(datasetsResponse) ? datasetsResponse : []);
    return items.map((ds: Dataset) => ({
      label: ds.name,
      value: ds.id,
      description: ds.description,
    }));
  }, [datasetsResponse]);

  // 维度字段选项
  const dimensionOptions: MultiselectProps.Option[] = useMemo(() =>
    dimensionFields.map(f => ({
      label: f.displayName,
      value: f.id,
      description: `${f.dataType} | ${f.name}`,
    })),
    [dimensionFields]
  );

  // 度量字段选项
  const measureOptions: MultiselectProps.Option[] = useMemo(() =>
    measureFields.map(f => ({
      label: f.displayName,
      value: f.id,
      description: `${f.aggregation || 'sum'} | ${f.dataType}`,
    })),
    [measureFields]
  );

  // 所有字段选项（用于表格列选择）
  const allFieldOptions: MultiselectProps.Option[] = useMemo(() =>
    allFields.map(f => ({
      label: f.displayName,
      value: f.id,
      description: `${f.fieldType} | ${f.dataType}`,
      tags: [f.fieldType === 'measure' ? '度量' : '维度'],
    })),
    [allFields]
  );

  // 辅助函数
  const getBoolean = (key: string, defaultValue: boolean): boolean => {
    const value = localConfig[key];
    return typeof value === 'boolean' ? value : defaultValue;
  };

  const getString = (key: string, defaultValue = ''): string => {
    const value = localConfig[key];
    return typeof value === 'string' ? value : defaultValue;
  };

  const getNumber = (key: string, defaultValue: number): number => {
    const value = localConfig[key];
    return typeof value === 'number' ? value : defaultValue;
  };

  // 渲染数据配置（数据集+字段选择）
  const renderDataConfig = () => {
    // 文本和图片类型不需要数据配置
    if (widget.type === 'text' || widget.type === 'image') {
      return (
        <Alert type="info">
          此组件类型不需要绑定数据集
        </Alert>
      );
    }

    return (
      <SpaceBetween size="l">
        {/* 数据集选择 */}
        <FormField
          label="数据集"
          description="选择要绑定的数据集，Widget 将从该数据集获取数据"
        >
          <Select
            selectedOption={
              selectedDatasetId
                ? datasetOptions.find((o) => o.value === selectedDatasetId) || null
                : null
            }
            onChange={(e) => {
              setSelectedDatasetId(e.detail.selectedOption?.value || '');
              // 重置字段选择
              setSelectedDimensions([]);
              setSelectedMeasures([]);
              setSelectedColumns([]);
              setSelectedMeasureField('');
              setSelectedFilterField('');
            }}
            options={datasetOptions}
            placeholder="请选择数据集..."
            filteringType="auto"
            statusType={datasetOptions.length === 0 ? 'loading' : undefined}
            loadingText="加载数据集中..."
            empty="暂无可用数据集"
          />
        </FormField>

        {/* 字段加载状态 */}
        {datasetLoading && selectedDatasetId && (
          <Box textAlign="center" padding="m">
            <Spinner size="normal" />
            <Box margin={{ top: 'xs' }}>加载字段信息...</Box>
          </Box>
        )}

        {/* 字段选择区域 */}
        {selectedDatasetId && !datasetLoading && renderFieldSelection()}
      </SpaceBetween>
    );
  };

  // 渲染字段选择（根据 Widget 类型不同）
  const renderFieldSelection = () => {
    if (allFields.length === 0) {
      return (
        <Alert type="warning">
          所选数据集暂无可用字段，请先配置数据集
        </Alert>
      );
    }

    switch (widget.type) {
      case 'chart':
        return renderChartFieldSelection();
      case 'table':
        return renderTableFieldSelection();
      case 'kpi':
        return renderKPIFieldSelection();
      case 'filter':
        return renderFilterFieldSelection();
      default:
        return null;
    }
  };

  // 图表字段选择
  const renderChartFieldSelection = () => (
    <SpaceBetween size="m">
      <ExpandableSection headerText="字段配置" defaultExpanded>
        <SpaceBetween size="m">
          {/* 维度选择 */}
          <FormField
            label="维度（分类字段）"
            description="选择用于分组/分类的字段，如时间、地区、类别等"
            constraintText={`已选择 ${selectedDimensions.length} 个维度`}
          >
            <Multiselect
              selectedOptions={dimensionOptions.filter(o =>
                selectedDimensions.includes(o.value as string)
              )}
              onChange={(e) =>
                setSelectedDimensions(e.detail.selectedOptions.map(o => o.value as string))
              }
              options={dimensionOptions}
              placeholder="选择维度字段..."
              filteringType="auto"
              tokenLimit={3}
              hideTokens={false}
            />
          </FormField>

          {/* 已选维度预览 */}
          {selectedDimensions.length > 0 && (
            <TokenGroup
              items={selectedDimensions.map(id => {
                const field = dimensionFields.find(f => f.id === id);
                return {
                  label: field?.displayName || id,
                  dismissLabel: `移除 ${field?.displayName}`,
                };
              })}
              onDismiss={({ detail }) => {
                setSelectedDimensions(prev =>
                  prev.filter((_, i) => i !== detail.itemIndex)
                );
              }}
            />
          )}

          {/* 度量选择 */}
          <FormField
            label="度量（数值字段）"
            description="选择要计算/聚合的数值字段，如销售额、数量等"
            constraintText={`已选择 ${selectedMeasures.length} 个度量`}
          >
            <Multiselect
              selectedOptions={measureOptions.filter(o =>
                selectedMeasures.includes(o.value as string)
              )}
              onChange={(e) =>
                setSelectedMeasures(e.detail.selectedOptions.map(o => o.value as string))
              }
              options={measureOptions}
              placeholder="选择度量字段..."
              filteringType="auto"
              tokenLimit={3}
            />
          </FormField>

          {/* 已选度量预览 */}
          {selectedMeasures.length > 0 && (
            <TokenGroup
              items={selectedMeasures.map(id => {
                const field = measureFields.find(f => f.id === id);
                return {
                  label: field?.displayName || id,
                  dismissLabel: `移除 ${field?.displayName}`,
                };
              })}
              onDismiss={({ detail }) => {
                setSelectedMeasures(prev =>
                  prev.filter((_, i) => i !== detail.itemIndex)
                );
              }}
            />
          )}
        </SpaceBetween>
      </ExpandableSection>

      {/* 字段统计 */}
      <ColumnLayout columns={2} variant="text-grid">
        <div>
          <Box color="text-label">可用维度</Box>
          <Box fontSize="heading-l">{dimensionFields.length}</Box>
        </div>
        <div>
          <Box color="text-label">可用度量</Box>
          <Box fontSize="heading-l">{measureFields.length}</Box>
        </div>
      </ColumnLayout>
    </SpaceBetween>
  );

  // 表格字段选择
  const renderTableFieldSelection = () => (
    <SpaceBetween size="m">
      <FormField
        label="显示列"
        description="选择要在表格中显示的字段"
        constraintText={`已选择 ${selectedColumns.length} 列`}
      >
        <Multiselect
          selectedOptions={allFieldOptions.filter(o =>
            selectedColumns.includes(o.value as string)
          )}
          onChange={(e) =>
            setSelectedColumns(e.detail.selectedOptions.map(o => o.value as string))
          }
          options={allFieldOptions}
          placeholder="选择要显示的列..."
          filteringType="auto"
          tokenLimit={5}
        />
      </FormField>

      {selectedColumns.length > 0 && (
        <Box>
          <Box color="text-label" margin={{ bottom: 'xs' }}>列顺序（拖拽调整）</Box>
          <TokenGroup
            items={selectedColumns.map(id => {
              const field = allFields.find(f => f.id === id);
              return {
                label: field?.displayName || id,
                description: field?.fieldType === 'measure' ? '度量' : '维度',
                dismissLabel: `移除 ${field?.displayName}`,
              };
            })}
            onDismiss={({ detail }) => {
              setSelectedColumns(prev =>
                prev.filter((_, i) => i !== detail.itemIndex)
              );
            }}
          />
        </Box>
      )}
    </SpaceBetween>
  );

  // KPI 字段选择
  const renderKPIFieldSelection = () => (
    <SpaceBetween size="m">
      <FormField
        label="度量字段"
        description="选择要展示的指标字段"
      >
        <Select
          selectedOption={
            selectedMeasureField
              ? measureOptions.find(o => o.value === selectedMeasureField) || null
              : null
          }
          onChange={(e) =>
            setSelectedMeasureField(e.detail.selectedOption?.value as string || '')
          }
          options={measureOptions}
          placeholder="选择度量字段..."
          filteringType="auto"
        />
      </FormField>

      <FormField
        label="聚合方式"
        description="选择如何计算该指标"
      >
        <Select
          selectedOption={
            AGGREGATION_OPTIONS.find(o => o.value === selectedAggregation) ||
            AGGREGATION_OPTIONS[0]
          }
          onChange={(e) =>
            setSelectedAggregation(e.detail.selectedOption?.value as AggregationType || 'sum')
          }
          options={AGGREGATION_OPTIONS}
        />
      </FormField>

      {/* 对比维度（可选） */}
      <FormField
        label="对比维度（可选）"
        description="选择用于环比/同比计算的时间维度"
      >
        <Select
          selectedOption={
            getString('comparisonDimension')
              ? dimensionOptions.find(o => o.value === getString('comparisonDimension')) || null
              : null
          }
          onChange={(e) =>
            updateLocalConfig('comparisonDimension', e.detail.selectedOption?.value)
          }
          options={dimensionOptions}
          placeholder="选择对比维度..."
          filteringType="auto"
        />
      </FormField>
    </SpaceBetween>
  );

  // 筛选器字段选择
  const renderFilterFieldSelection = () => (
    <SpaceBetween size="m">
      <FormField
        label="筛选字段"
        description="选择用于筛选的字段（通常为维度字段）"
      >
        <Select
          selectedOption={
            selectedFilterField
              ? dimensionOptions.find(o => o.value === selectedFilterField) || null
              : null
          }
          onChange={(e) =>
            setSelectedFilterField(e.detail.selectedOption?.value as string || '')
          }
          options={dimensionOptions}
          placeholder="选择筛选字段..."
          filteringType="auto"
        />
      </FormField>

      <FormField label="筛选器类型">
        <Select
          selectedOption={
            FILTER_TYPE_OPTIONS.find(o => o.value === getString('filterType', 'dropdown')) ||
            FILTER_TYPE_OPTIONS[0]
          }
          onChange={(e) =>
            updateLocalConfig('filterType', e.detail.selectedOption?.value)
          }
          options={FILTER_TYPE_OPTIONS}
        />
      </FormField>

      <FormField label="允许多选">
        <Toggle
          checked={getBoolean('allowMultiple', false)}
          onChange={(e) => updateLocalConfig('allowMultiple', e.detail.checked)}
        />
      </FormField>
    </SpaceBetween>
  );

  // 渲染基础配置
  const renderBasicConfig = () => (
    <SpaceBetween size="m">
      <FormField label="标题">
        <Input
          value={localTitle}
          onChange={(e) => setLocalTitle(e.detail.value)}
          placeholder="输入组件标题..."
        />
      </FormField>

      <FormField label="副标题">
        <Input
          value={localSubtitle}
          onChange={(e) => setLocalSubtitle(e.detail.value)}
          placeholder="输入副标题（可选）..."
        />
      </FormField>

      <ColumnLayout columns={2}>
        <FormField label="组件类型">
          <Badge color="blue">{getWidgetTypeLabel(widget.type)}</Badge>
        </FormField>
        <FormField label="组件 ID">
          <Box color="text-body-secondary" fontSize="body-s">{widget.id}</Box>
        </FormField>
      </ColumnLayout>
    </SpaceBetween>
  );

  // 渲染图表样式配置
  const renderChartStyleConfig = () => {
    const chartType = getString('chartType', 'bar');
    return (
      <SpaceBetween size="m">
        <FormField label="图表类型">
          <Select
            selectedOption={
              CHART_TYPE_OPTIONS.find((o) => o.value === chartType) ||
              CHART_TYPE_OPTIONS[0]
            }
            onChange={(e) =>
              updateLocalConfig('chartType', e.detail.selectedOption?.value)
            }
            options={CHART_TYPE_OPTIONS}
          />
        </FormField>

        <ExpandableSection headerText="显示选项" defaultExpanded>
          <SpaceBetween size="s">
            <FormField label="显示图例">
              <Toggle
                checked={getBoolean('showLegend', true)}
                onChange={(e) => updateLocalConfig('showLegend', e.detail.checked)}
              />
            </FormField>

            <FormField label="显示数据标签">
              <Toggle
                checked={getBoolean('showLabel', false)}
                onChange={(e) => updateLocalConfig('showLabel', e.detail.checked)}
              />
            </FormField>

            {(chartType === 'line' || chartType === 'area') && (
              <FormField label="平滑曲线">
                <Toggle
                  checked={getBoolean('smooth', false)}
                  onChange={(e) => updateLocalConfig('smooth', e.detail.checked)}
                />
              </FormField>
            )}

            {(chartType === 'bar' || chartType === 'area') && (
              <FormField label="堆叠显示">
                <Toggle
                  checked={getBoolean('stacked', false)}
                  onChange={(e) => updateLocalConfig('stacked', e.detail.checked)}
                />
              </FormField>
            )}

            {chartType === 'bar' && (
              <FormField label="横向显示">
                <Toggle
                  checked={getBoolean('horizontal', false)}
                  onChange={(e) => updateLocalConfig('horizontal', e.detail.checked)}
                />
              </FormField>
            )}

            {chartType === 'pie' && (
              <FormField label="环形图">
                <Toggle
                  checked={getBoolean('donut', false)}
                  onChange={(e) => updateLocalConfig('donut', e.detail.checked)}
                />
              </FormField>
            )}
          </SpaceBetween>
        </ExpandableSection>
      </SpaceBetween>
    );
  };

  // 渲染 KPI 样式配置
  const renderKPIStyleConfig = () => (
    <SpaceBetween size="m">
      <FormField label="单位">
        <Input
          value={getString('unit')}
          onChange={(e) => updateLocalConfig('unit', e.detail.value)}
          placeholder="例如: ¥, %, 个"
        />
      </FormField>

      <ColumnLayout columns={2}>
        <FormField label="前缀">
          <Input
            value={getString('prefix')}
            onChange={(e) => updateLocalConfig('prefix', e.detail.value)}
          />
        </FormField>
        <FormField label="后缀">
          <Input
            value={getString('suffix')}
            onChange={(e) => updateLocalConfig('suffix', e.detail.value)}
          />
        </FormField>
      </ColumnLayout>

      <FormField label="小数位数">
        <Input
          type="number"
          value={String(getNumber('precision', 0))}
          onChange={(e) => updateLocalConfig('precision', parseInt(e.detail.value) || 0)}
        />
      </FormField>

      <FormField label="显示趋势图">
        <Toggle
          checked={getBoolean('showSparkline', false)}
          onChange={(e) => updateLocalConfig('showSparkline', e.detail.checked)}
        />
      </FormField>

      <FormField label="显示同比/环比">
        <Toggle
          checked={getBoolean('showComparison', false)}
          onChange={(e) => updateLocalConfig('showComparison', e.detail.checked)}
        />
      </FormField>
    </SpaceBetween>
  );

  // 渲染表格样式配置
  const renderTableStyleConfig = () => (
    <SpaceBetween size="m">
      <FormField label="每页行数">
        <Input
          type="number"
          value={String(getNumber('pageSize', 10))}
          onChange={(e) => updateLocalConfig('pageSize', parseInt(e.detail.value) || 10)}
        />
      </FormField>

      <FormField label="允许排序">
        <Toggle
          checked={getBoolean('sortable', true)}
          onChange={(e) => updateLocalConfig('sortable', e.detail.checked)}
        />
      </FormField>

      <FormField label="允许筛选">
        <Toggle
          checked={getBoolean('filterable', false)}
          onChange={(e) => updateLocalConfig('filterable', e.detail.checked)}
        />
      </FormField>

      <FormField label="允许选择行">
        <Toggle
          checked={getBoolean('selectable', false)}
          onChange={(e) => updateLocalConfig('selectable', e.detail.checked)}
        />
      </FormField>

      <FormField label="允许导出">
        <Toggle
          checked={getBoolean('exportable', true)}
          onChange={(e) => updateLocalConfig('exportable', e.detail.checked)}
        />
      </FormField>
    </SpaceBetween>
  );

  // 渲染文本配置
  const renderTextConfig = () => (
    <SpaceBetween size="m">
      <FormField label="内容">
        <Textarea
          value={getString('content')}
          onChange={(e) => updateLocalConfig('content', e.detail.value)}
          rows={6}
          placeholder="输入文本内容，支持 Markdown 格式..."
        />
      </FormField>

      <FormField label="格式">
        <Select
          selectedOption={{
            label: getString('format', 'markdown') === 'markdown' ? 'Markdown' : '纯文本',
            value: getString('format', 'markdown'),
          }}
          onChange={(e) => updateLocalConfig('format', e.detail.selectedOption?.value)}
          options={[
            { label: '纯文本', value: 'plain' },
            { label: 'Markdown', value: 'markdown' },
          ]}
        />
      </FormField>

      <ColumnLayout columns={2}>
        <FormField label="字体大小">
          <Input
            type="number"
            value={String(getNumber('fontSize', 14))}
            onChange={(e) => updateLocalConfig('fontSize', parseInt(e.detail.value) || 14)}
          />
        </FormField>
        <FormField label="文本对齐">
          <Select
            selectedOption={{
              label: getString('textAlign', 'left') === 'center' ? '居中' :
                     getString('textAlign', 'left') === 'right' ? '右对齐' : '左对齐',
              value: getString('textAlign', 'left'),
            }}
            onChange={(e) => updateLocalConfig('textAlign', e.detail.selectedOption?.value)}
            options={[
              { label: '左对齐', value: 'left' },
              { label: '居中', value: 'center' },
              { label: '右对齐', value: 'right' },
            ]}
          />
        </FormField>
      </ColumnLayout>
    </SpaceBetween>
  );

  // 渲染图片配置
  const renderImageConfig = () => (
    <SpaceBetween size="m">
      <FormField label="图片地址">
        <Input
          value={getString('src')}
          onChange={(e) => updateLocalConfig('src', e.detail.value)}
          placeholder="输入图片 URL..."
        />
      </FormField>

      <FormField label="替代文本">
        <Input
          value={getString('alt')}
          onChange={(e) => updateLocalConfig('alt', e.detail.value)}
          placeholder="图片描述（无障碍访问）..."
        />
      </FormField>

      <FormField label="填充模式">
        <Select
          selectedOption={{
            label: getFitLabel(getString('objectFit', 'contain')),
            value: getString('objectFit', 'contain'),
          }}
          onChange={(e) => updateLocalConfig('objectFit', e.detail.selectedOption?.value)}
          options={[
            { label: '包含 (保持比例)', value: 'contain' },
            { label: '覆盖 (裁剪填充)', value: 'cover' },
            { label: '填充 (拉伸)', value: 'fill' },
            { label: '原始大小', value: 'none' },
          ]}
        />
      </FormField>
    </SpaceBetween>
  );

  // 根据 Widget 类型渲染样式配置
  const renderStyleConfig = () => {
    switch (widget.type) {
      case 'chart':
        return renderChartStyleConfig();
      case 'kpi':
        return renderKPIStyleConfig();
      case 'table':
        return renderTableStyleConfig();
      case 'text':
        return renderTextConfig();
      case 'image':
        return renderImageConfig();
      default:
        return null;
    }
  };

  // 获取 Widget 类型标签
  const getWidgetTypeLabel = (type: WidgetType): string => {
    const labels: Record<WidgetType, string> = {
      chart: '图表',
      table: '表格',
      kpi: 'KPI 指标',
      filter: '筛选器',
      text: '文本',
      image: '图片',
      container: '容器',
    };
    return labels[type] || type;
  };

  // 获取填充模式标签
  const getFitLabel = (fit: string): string => {
    const labels: Record<string, string> = {
      contain: '包含 (保持比例)',
      cover: '覆盖 (裁剪填充)',
      fill: '填充 (拉伸)',
      none: '原始大小',
    };
    return labels[fit] || fit;
  };

  return (
    <div
      style={{
        height: '100%',
        display: 'flex',
        flexDirection: 'column',
        backgroundColor: resolvedTheme === 'dark' ? '#0f1b2a' : '#ffffff',
      }}
    >
      {/* 标题栏 */}
      <div
        style={{
          padding: '16px',
          borderBottom: `1px solid ${resolvedTheme === 'dark' ? '#354150' : '#e9ebed'}`,
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'space-between',
        }}
      >
        <Box fontSize="heading-s" fontWeight="bold">
          配置 {getWidgetTypeLabel(widget.type)}
        </Box>
        <Button variant="icon" iconName="close" onClick={onClose} ariaLabel="关闭" />
      </div>

      {/* 配置内容 */}
      <div style={{ flex: 1, overflow: 'auto', padding: '16px' }}>
        <Tabs
          tabs={[
            {
              id: 'data',
              label: '数据',
              content: renderDataConfig(),
            },
            {
              id: 'basic',
              label: '基础',
              content: renderBasicConfig(),
            },
            {
              id: 'style',
              label: '样式',
              content: renderStyleConfig(),
            },
          ]}
        />
      </div>

      {/* 操作按钮 */}
      <div
        style={{
          padding: '16px',
          borderTop: `1px solid ${resolvedTheme === 'dark' ? '#354150' : '#e9ebed'}`,
          display: 'flex',
          justifyContent: 'space-between',
          alignItems: 'center',
        }}
      >
        <Box color="text-body-secondary" fontSize="body-s">
          {selectedDatasetId ? `已绑定: ${datasetOptions.find(o => o.value === selectedDatasetId)?.label}` : '未绑定数据集'}
        </Box>
        <SpaceBetween direction="horizontal" size="xs">
          <Button onClick={onClose}>取消</Button>
          <Button variant="primary" onClick={handleSave}>
            保存
          </Button>
        </SpaceBetween>
      </div>
    </div>
  );
};

export default WidgetConfigPanel;
