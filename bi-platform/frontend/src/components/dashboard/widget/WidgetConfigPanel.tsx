/**
 * Widget 配置面板
 * 侧边栏显示 Widget 的配置选项
 */

import React, { useState, useCallback } from 'react';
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
} from '@cloudscape-design/components';
import type { WidgetLayout, ChartType, WidgetType } from '@/types';
import { useDashboardStore, useUIStore } from '@/stores';
import { useDatasets } from '@/hooks';

export interface WidgetConfigPanelProps {
  widget: WidgetLayout;
  onClose: () => void;
}

// 图表类型选项
const CHART_TYPE_OPTIONS: { label: string; value: ChartType }[] = [
  { label: '柱状图', value: 'bar' },
  { label: '折线图', value: 'line' },
  { label: '面积图', value: 'area' },
  { label: '饼图', value: 'pie' },
  { label: '散点图', value: 'scatter' },
  { label: '雷达图', value: 'radar' },
  { label: '漏斗图', value: 'funnel' },
  { label: '仪表盘', value: 'gauge' },
  { label: '热力图', value: 'heatmap' },
];

/**
 * Widget 配置面板
 */
export const WidgetConfigPanel: React.FC<WidgetConfigPanelProps> = ({
  widget,
  onClose,
}) => {
  const { resolvedTheme } = useUIStore();
  const { updateWidget } = useDashboardStore();
  const { data: datasets } = useDatasets();

  // 本地配置状态 - 使用 Record 类型以便动态访问属性
  const [localConfig, setLocalConfig] = useState<Record<string, unknown>>(
    widget.config as Record<string, unknown> || {}
  );
  const [localTitle, setLocalTitle] = useState(widget.title || '');

  // 更新本地配置
  const updateLocalConfig = useCallback((key: string, value: unknown) => {
    setLocalConfig((prev) => ({ ...prev, [key]: value }));
  }, []);

  // 保存配置
  const handleSave = useCallback(() => {
    updateWidget(widget.id, {
      title: localTitle,
      config: localConfig,
    });
    onClose();
  }, [widget.id, localTitle, localConfig, updateWidget, onClose]);

  // 数据集选项 - datasets 是 PageResponse<Dataset> 类型
  const datasetOptions = (datasets?.items ?? (Array.isArray(datasets) ? datasets : []))?.map(
    (ds: { name: string; id: string }) => ({
      label: ds.name,
      value: ds.id,
    })
  ) || [];

  // 辅助函数：安全获取布尔值
  const getBoolean = (key: string, defaultValue: boolean): boolean => {
    const value = localConfig[key];
    return typeof value === 'boolean' ? value : defaultValue;
  };

  // 辅助函数：安全获取字符串值
  const getString = (key: string, defaultValue: string = ''): string => {
    const value = localConfig[key];
    return typeof value === 'string' ? value : defaultValue;
  };

  // 辅助函数：安全获取数字值
  const getNumber = (key: string, defaultValue: number): number => {
    const value = localConfig[key];
    return typeof value === 'number' ? value : defaultValue;
  };

  // 渲染基础配置
  const renderBasicConfig = () => (
    <SpaceBetween size="m">
      <FormField label="标题">
        <Input
          value={localTitle}
          onChange={(e) => setLocalTitle(e.detail.value)}
          placeholder="输入标题..."
        />
      </FormField>

      {widget.type !== 'text' && widget.type !== 'image' && (
        <FormField label="数据集">
          <Select
            selectedOption={
              widget.datasetId
                ? datasetOptions.find((o) => o.value === widget.datasetId) || null
                : null
            }
            onChange={(e) =>
              updateWidget(widget.id, { datasetId: e.detail.selectedOption?.value })
            }
            options={datasetOptions}
            placeholder="选择数据集..."
            filteringType="auto"
          />
        </FormField>
      )}
    </SpaceBetween>
  );

  // 渲染图表配置
  const renderChartConfig = () => {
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

        <ExpandableSection headerText="图表样式" defaultExpanded>
          <SpaceBetween size="s">
            <FormField label="显示图例">
              <Toggle
                checked={getBoolean('showLegend', true)}
                onChange={(e) => updateLocalConfig('showLegend', e.detail.checked)}
              />
            </FormField>

            <FormField label="显示标签">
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

  // 渲染 KPI 配置
  const renderKPIConfig = () => (
    <SpaceBetween size="m">
      <FormField label="单位">
        <Input
          value={getString('unit')}
          onChange={(e) => updateLocalConfig('unit', e.detail.value)}
          placeholder="例如: ¥, %, 个"
        />
      </FormField>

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
    </SpaceBetween>
  );

  // 渲染表格配置
  const renderTableConfig = () => (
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

      <FormField label="允许选择">
        <Toggle
          checked={getBoolean('selectable', false)}
          onChange={(e) => updateLocalConfig('selectable', e.detail.checked)}
        />
      </FormField>
    </SpaceBetween>
  );

  // 渲染文本配置
  const renderTextConfig = () => {
    const format = getString('format', 'plain');
    const textAlign = getString('textAlign', 'left');
    return (
      <SpaceBetween size="m">
        <FormField label="内容">
          <Textarea
            value={getString('content')}
            onChange={(e) => updateLocalConfig('content', e.detail.value)}
            rows={6}
            placeholder="输入文本内容..."
          />
        </FormField>

        <FormField label="格式">
          <Select
            selectedOption={{
              label: format === 'markdown' ? 'Markdown' : '纯文本',
              value: format,
            }}
            onChange={(e) => updateLocalConfig('format', e.detail.selectedOption?.value)}
            options={[
              { label: '纯文本', value: 'plain' },
              { label: 'Markdown', value: 'markdown' },
            ]}
          />
        </FormField>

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
              label: textAlign === 'center' ? '居中' : textAlign === 'right' ? '右对齐' : '左对齐',
              value: textAlign,
            }}
            onChange={(e) => updateLocalConfig('textAlign', e.detail.selectedOption?.value)}
            options={[
              { label: '左对齐', value: 'left' },
              { label: '居中', value: 'center' },
              { label: '右对齐', value: 'right' },
            ]}
          />
        </FormField>
      </SpaceBetween>
    );
  };

  // 渲染图片配置
  const renderImageConfig = () => {
    const objectFit = getString('objectFit', 'contain');
    return (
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
            placeholder="图片描述..."
          />
        </FormField>

        <FormField label="填充模式">
          <Select
            selectedOption={{ label: objectFit, value: objectFit }}
            onChange={(e) => updateLocalConfig('objectFit', e.detail.selectedOption?.value)}
            options={[
              { label: '包含 (contain)', value: 'contain' },
              { label: '覆盖 (cover)', value: 'cover' },
              { label: '填充 (fill)', value: 'fill' },
              { label: '原始 (none)', value: 'none' },
            ]}
          />
        </FormField>
      </SpaceBetween>
    );
  };

  // 渲染筛选器配置
  const renderFilterConfig = () => {
    const filterType = getString('filterType', 'select');
    return (
      <SpaceBetween size="m">
        <FormField label="筛选器类型">
          <Select
            selectedOption={{ label: getFilterTypeLabel(filterType), value: filterType }}
            onChange={(e) => updateLocalConfig('filterType', e.detail.selectedOption?.value)}
            options={[
              { label: '下拉单选', value: 'select' },
              { label: '下拉多选', value: 'multiselect' },
              { label: '日期范围', value: 'dateRange' },
              { label: '搜索框', value: 'search' },
            ]}
          />
        </FormField>

        <FormField label="标签">
          <Input
            value={getString('label')}
            onChange={(e) => updateLocalConfig('label', e.detail.value)}
            placeholder="筛选器标签..."
          />
        </FormField>

        <FormField label="占位文本">
          <Input
            value={getString('placeholder')}
            onChange={(e) => updateLocalConfig('placeholder', e.detail.value)}
            placeholder="请选择..."
          />
        </FormField>
      </SpaceBetween>
    );
  };

  // 获取筛选器类型标签
  const getFilterTypeLabel = (type?: string) => {
    switch (type) {
      case 'select': return '下拉单选';
      case 'multiselect': return '下拉多选';
      case 'dateRange': return '日期范围';
      case 'search': return '搜索框';
      default: return '下拉单选';
    }
  };

  // 根据 Widget 类型渲染对应配置
  const renderTypeConfig = () => {
    switch (widget.type) {
      case 'chart':
        return renderChartConfig();
      case 'kpi':
        return renderKPIConfig();
      case 'table':
        return renderTableConfig();
      case 'text':
        return renderTextConfig();
      case 'image':
        return renderImageConfig();
      case 'filter':
        return renderFilterConfig();
      default:
        return null;
    }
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
      {/* 标题 */}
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
          配置组件
        </Box>
        <Button variant="icon" iconName="close" onClick={onClose} ariaLabel="关闭" />
      </div>

      {/* 配置内容 */}
      <div style={{ flex: 1, overflow: 'auto', padding: '16px' }}>
        <Tabs
          tabs={[
            {
              id: 'basic',
              label: '基础',
              content: renderBasicConfig(),
            },
            {
              id: 'type',
              label: '类型设置',
              content: renderTypeConfig(),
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
          justifyContent: 'flex-end',
          gap: 8,
        }}
      >
        <Button onClick={onClose}>取消</Button>
        <Button variant="primary" onClick={handleSave}>
          保存
        </Button>
      </div>
    </div>
  );
};

export default WidgetConfigPanel;
