/**
 * 可视化模板组件
 * 提供预置的图表配置模板，支持快速创建常见可视化
 */

import React, { useState, useMemo, useCallback } from 'react';
import {
  Box,
  Button,
  Cards,
  Container,
  Header,
  SpaceBetween,
  TextFilter,
  Select,
  Badge,
  Modal,
  FormField,
  Input,
  ColumnLayout,
  Tabs,
  Icon,
} from '@cloudscape-design/components';
import type { ChartType } from '@/types';

// ECharts 配置对象 - 使用宽松类型以支持所有 ECharts 选项
export type EChartsConfigOverride = Record<string, unknown>;

// ============ 模板类型定义 ============

// 扩展的图表类型，包含一些特殊类型
export type TemplateChartType = ChartType | 'map' | 'kpi';

export interface ChartTemplate {
  id: string;
  name: string;
  description: string;
  category: TemplateCategory;
  chartType: TemplateChartType;
  thumbnail?: string;
  config: EChartsConfigOverride;
  requiredFields: TemplateField[];
  optionalFields?: TemplateField[];
  tags: string[];
  popularity?: number;
  isNew?: boolean;
}

export interface TemplateField {
  name: string;
  label: string;
  type: 'dimension' | 'measure' | 'date' | 'any';
  description?: string;
  defaultAggregation?: string;
}

export type TemplateCategory =
  | 'comparison'      // 对比分析
  | 'trend'           // 趋势分析
  | 'distribution'    // 分布分析
  | 'composition'     // 构成分析
  | 'relationship'    // 关系分析
  | 'kpi'             // KPI 展示
  | 'geo'             // 地理分析
  | 'advanced';       // 高级分析

// ============ 预置模板 ============

export const CHART_TEMPLATES: ChartTemplate[] = [
  // 对比分析
  {
    id: 'bar-comparison',
    name: '柱状对比图',
    description: '用于比较不同类别的数值大小，适合展示销售额、数量等指标的对比',
    category: 'comparison',
    chartType: 'bar',
    tags: ['对比', '柱状图', '类别'],
    popularity: 95,
    config: {
      legend: { show: true, position: 'top' },
      grid: { left: '10%', right: '10%', bottom: '15%' },
    },
    requiredFields: [
      { name: 'dimension', label: '分类维度', type: 'dimension', description: '如：产品类别、地区' },
      { name: 'measure', label: '度量值', type: 'measure', description: '如：销售额、数量', defaultAggregation: 'sum' },
    ],
    optionalFields: [
      { name: 'series', label: '系列', type: 'dimension', description: '用于分组对比' },
    ],
  },
  {
    id: 'horizontal-bar',
    name: '条形对比图',
    description: '横向展示类别对比，适合类别名称较长的场景',
    category: 'comparison',
    chartType: 'bar',
    tags: ['对比', '条形图', '排名'],
    popularity: 85,
    config: {
      legend: { show: true, position: 'top' },
      xAxis: { type: 'value' },
      yAxis: { type: 'category' },
    },
    requiredFields: [
      { name: 'dimension', label: '分类维度', type: 'dimension' },
      { name: 'measure', label: '度量值', type: 'measure', defaultAggregation: 'sum' },
    ],
  },
  {
    id: 'grouped-bar',
    name: '分组柱状图',
    description: '多系列并排对比，适合展示多个指标的类别对比',
    category: 'comparison',
    chartType: 'bar',
    tags: ['对比', '柱状图', '多系列'],
    popularity: 80,
    config: {
      legend: { show: true, position: 'top' },
    },
    requiredFields: [
      { name: 'dimension', label: '分类维度', type: 'dimension' },
      { name: 'measure1', label: '度量值 1', type: 'measure', defaultAggregation: 'sum' },
      { name: 'measure2', label: '度量值 2', type: 'measure', defaultAggregation: 'sum' },
    ],
  },

  // 趋势分析
  {
    id: 'line-trend',
    name: '趋势折线图',
    description: '展示数据随时间的变化趋势，适合销售趋势、用户增长等场景',
    category: 'trend',
    chartType: 'line',
    tags: ['趋势', '折线图', '时间'],
    popularity: 98,
    config: {
      legend: { show: true, position: 'top' },
      xAxis: { type: 'category' },
      smooth: true,
    },
    requiredFields: [
      { name: 'date', label: '时间维度', type: 'date', description: '如：日期、月份' },
      { name: 'measure', label: '度量值', type: 'measure', defaultAggregation: 'sum' },
    ],
    optionalFields: [
      { name: 'series', label: '系列', type: 'dimension' },
    ],
  },
  {
    id: 'area-trend',
    name: '面积趋势图',
    description: '展示趋势同时强调总量，适合展示累计值的变化',
    category: 'trend',
    chartType: 'area',
    tags: ['趋势', '面积图', '累计'],
    popularity: 75,
    config: {
      legend: { show: true, position: 'top' },
      areaStyle: { opacity: 0.3 },
    },
    requiredFields: [
      { name: 'date', label: '时间维度', type: 'date' },
      { name: 'measure', label: '度量值', type: 'measure', defaultAggregation: 'sum' },
    ],
  },
  {
    id: 'stacked-area',
    name: '堆叠面积图',
    description: '展示多个系列的趋势和总量构成',
    category: 'trend',
    chartType: 'area',
    tags: ['趋势', '面积图', '堆叠'],
    popularity: 70,
    config: {
      legend: { show: true, position: 'top' },
      stack: 'total',
      areaStyle: { opacity: 0.5 },
    },
    requiredFields: [
      { name: 'date', label: '时间维度', type: 'date' },
      { name: 'series', label: '系列维度', type: 'dimension' },
      { name: 'measure', label: '度量值', type: 'measure', defaultAggregation: 'sum' },
    ],
  },

  // 分布分析
  {
    id: 'pie-distribution',
    name: '饼图',
    description: '展示各部分占总体的比例，适合展示市场份额、构成比例',
    category: 'distribution',
    chartType: 'pie',
    tags: ['分布', '饼图', '比例'],
    popularity: 90,
    config: {
      legend: { show: true, position: 'right' },
      label: { show: true, formatter: '{b}: {d}%' },
    },
    requiredFields: [
      { name: 'dimension', label: '分类维度', type: 'dimension' },
      { name: 'measure', label: '度量值', type: 'measure', defaultAggregation: 'sum' },
    ],
  },
  {
    id: 'donut-distribution',
    name: '环形图',
    description: '带中心区域的饼图，可在中心展示总计或关键指标',
    category: 'distribution',
    chartType: 'pie',
    tags: ['分布', '环形图', '比例'],
    popularity: 85,
    config: {
      legend: { show: true, position: 'right' },
      radius: ['40%', '70%'],
    },
    requiredFields: [
      { name: 'dimension', label: '分类维度', type: 'dimension' },
      { name: 'measure', label: '度量值', type: 'measure', defaultAggregation: 'sum' },
    ],
  },
  {
    id: 'histogram',
    name: '直方图',
    description: '展示数据的频率分布，适合分析数值的分布特征',
    category: 'distribution',
    chartType: 'bar',
    tags: ['分布', '直方图', '频率'],
    popularity: 65,
    config: {
      barWidth: '99%',
      xAxis: { type: 'category' },
    },
    requiredFields: [
      { name: 'bins', label: '分组区间', type: 'any' },
      { name: 'count', label: '频次', type: 'measure', defaultAggregation: 'count' },
    ],
  },

  // 构成分析
  {
    id: 'stacked-bar',
    name: '堆叠柱状图',
    description: '展示各类别中各部分的构成和总量',
    category: 'composition',
    chartType: 'bar',
    tags: ['构成', '堆叠', '柱状图'],
    popularity: 80,
    config: {
      stack: 'total',
      legend: { show: true, position: 'top' },
    },
    requiredFields: [
      { name: 'dimension', label: '分类维度', type: 'dimension' },
      { name: 'series', label: '系列维度', type: 'dimension' },
      { name: 'measure', label: '度量值', type: 'measure', defaultAggregation: 'sum' },
    ],
  },
  {
    id: 'percent-bar',
    name: '百分比堆叠柱状图',
    description: '展示各类别中各部分的相对占比',
    category: 'composition',
    chartType: 'bar',
    tags: ['构成', '百分比', '柱状图'],
    popularity: 75,
    config: {
      stack: 'total',
      stackType: 'percent',
      legend: { show: true, position: 'top' },
    },
    requiredFields: [
      { name: 'dimension', label: '分类维度', type: 'dimension' },
      { name: 'series', label: '系列维度', type: 'dimension' },
      { name: 'measure', label: '度量值', type: 'measure', defaultAggregation: 'sum' },
    ],
  },
  {
    id: 'treemap',
    name: '树图',
    description: '层级结构的面积占比展示，适合展示多层级数据',
    category: 'composition',
    chartType: 'treemap',
    tags: ['构成', '树图', '层级'],
    popularity: 60,
    config: {
      roam: false,
      nodeClick: 'zoomToNode',
    },
    requiredFields: [
      { name: 'dimension', label: '层级维度', type: 'dimension' },
      { name: 'measure', label: '度量值', type: 'measure', defaultAggregation: 'sum' },
    ],
    optionalFields: [
      { name: 'subDimension', label: '子层级', type: 'dimension' },
    ],
  },

  // 关系分析
  {
    id: 'scatter-relationship',
    name: '散点图',
    description: '展示两个变量之间的关系，发现相关性和异常点',
    category: 'relationship',
    chartType: 'scatter',
    tags: ['关系', '散点图', '相关性'],
    popularity: 70,
    config: {
      symbolSize: 10,
    },
    requiredFields: [
      { name: 'xMeasure', label: 'X 轴度量', type: 'measure' },
      { name: 'yMeasure', label: 'Y 轴度量', type: 'measure' },
    ],
    optionalFields: [
      { name: 'series', label: '分类', type: 'dimension' },
      { name: 'size', label: '大小', type: 'measure' },
    ],
  },
  {
    id: 'bubble-relationship',
    name: '气泡图',
    description: '散点图的扩展，气泡大小表示第三个维度',
    category: 'relationship',
    chartType: 'scatter',
    tags: ['关系', '气泡图', '三维'],
    popularity: 55,
    config: {
      symbolSize: (data: number[]) => Math.sqrt(data[2]) * 5,
    },
    requiredFields: [
      { name: 'xMeasure', label: 'X 轴度量', type: 'measure' },
      { name: 'yMeasure', label: 'Y 轴度量', type: 'measure' },
      { name: 'sizeMeasure', label: '大小度量', type: 'measure' },
    ],
    optionalFields: [
      { name: 'series', label: '分类', type: 'dimension' },
    ],
  },
  {
    id: 'heatmap',
    name: '热力图',
    description: '用颜色深浅表示两个维度交叉的数值大小',
    category: 'relationship',
    chartType: 'heatmap',
    tags: ['关系', '热力图', '矩阵'],
    popularity: 60,
    isNew: true,
    config: {
      visualMap: {
        calculable: true,
        orient: 'horizontal',
        left: 'center',
      },
    },
    requiredFields: [
      { name: 'xDimension', label: 'X 轴维度', type: 'dimension' },
      { name: 'yDimension', label: 'Y 轴维度', type: 'dimension' },
      { name: 'measure', label: '度量值', type: 'measure', defaultAggregation: 'sum' },
    ],
  },

  // KPI 展示
  {
    id: 'kpi-card',
    name: 'KPI 卡片',
    description: '突出展示单个关键指标，支持同环比对比',
    category: 'kpi',
    chartType: 'kpi',
    tags: ['KPI', '卡片', '指标'],
    popularity: 95,
    config: {
      showTrend: true,
      showTarget: true,
    },
    requiredFields: [
      { name: 'measure', label: '指标值', type: 'measure', defaultAggregation: 'sum' },
    ],
    optionalFields: [
      { name: 'compareValue', label: '对比值', type: 'measure' },
      { name: 'target', label: '目标值', type: 'measure' },
    ],
  },
  {
    id: 'gauge',
    name: '仪表盘',
    description: '展示指标完成进度，适合目标达成率展示',
    category: 'kpi',
    chartType: 'gauge',
    tags: ['KPI', '仪表盘', '进度'],
    popularity: 75,
    config: {
      min: 0,
      max: 100,
      splitNumber: 5,
    },
    requiredFields: [
      { name: 'value', label: '当前值', type: 'measure' },
    ],
    optionalFields: [
      { name: 'target', label: '目标值', type: 'measure' },
    ],
  },
  {
    id: 'sparkline',
    name: '迷你趋势图',
    description: '紧凑的趋势展示，适合表格或卡片内嵌使用',
    category: 'kpi',
    chartType: 'line',
    tags: ['KPI', '迷你图', '趋势'],
    popularity: 70,
    config: {
      grid: { left: 0, right: 0, top: 0, bottom: 0 },
      xAxis: { show: false },
      yAxis: { show: false },
      height: 40,
    },
    requiredFields: [
      { name: 'date', label: '时间维度', type: 'date' },
      { name: 'measure', label: '度量值', type: 'measure' },
    ],
  },

  // 地理分析
  {
    id: 'china-map',
    name: '中国地图',
    description: '在中国地图上展示各省份的数据分布',
    category: 'geo',
    chartType: 'map',
    tags: ['地理', '地图', '中国'],
    popularity: 65,
    config: {
      map: 'china',
      roam: true,
      visualMap: {
        show: true,
        left: 'right',
      },
    },
    requiredFields: [
      { name: 'region', label: '地区', type: 'dimension', description: '省份名称' },
      { name: 'measure', label: '度量值', type: 'measure', defaultAggregation: 'sum' },
    ],
  },
  {
    id: 'scatter-geo',
    name: '地理散点图',
    description: '在地图上用气泡展示地理位置的数据',
    category: 'geo',
    chartType: 'scatter',
    tags: ['地理', '散点', '位置'],
    popularity: 50,
    config: {
      coordinateSystem: 'geo',
    },
    requiredFields: [
      { name: 'longitude', label: '经度', type: 'measure' },
      { name: 'latitude', label: '纬度', type: 'measure' },
      { name: 'measure', label: '度量值', type: 'measure' },
    ],
  },

  // 高级分析
  {
    id: 'funnel',
    name: '漏斗图',
    description: '展示流程各阶段的转化情况，适合销售漏斗、用户转化分析',
    category: 'advanced',
    chartType: 'funnel',
    tags: ['高级', '漏斗', '转化'],
    popularity: 80,
    config: {
      sort: 'descending',
      label: { show: true, position: 'inside' },
    },
    requiredFields: [
      { name: 'stage', label: '阶段', type: 'dimension' },
      { name: 'value', label: '数值', type: 'measure', defaultAggregation: 'sum' },
    ],
  },
  {
    id: 'radar',
    name: '雷达图',
    description: '多维度综合评估，适合能力评估、产品对比',
    category: 'advanced',
    chartType: 'radar',
    tags: ['高级', '雷达', '多维'],
    popularity: 60,
    config: {
      shape: 'polygon',
    },
    requiredFields: [
      { name: 'indicator', label: '指标维度', type: 'dimension' },
      { name: 'value', label: '数值', type: 'measure' },
    ],
    optionalFields: [
      { name: 'series', label: '对比系列', type: 'dimension' },
    ],
  },
  {
    id: 'sankey',
    name: '桑基图',
    description: '展示流量的流向和分配，适合用户路径、资金流向分析',
    category: 'advanced',
    chartType: 'sankey',
    tags: ['高级', '桑基', '流向'],
    popularity: 45,
    isNew: true,
    config: {
      orient: 'horizontal',
      nodeAlign: 'justify',
    },
    requiredFields: [
      { name: 'source', label: '来源', type: 'dimension' },
      { name: 'target', label: '目标', type: 'dimension' },
      { name: 'value', label: '流量', type: 'measure', defaultAggregation: 'sum' },
    ],
  },
  {
    id: 'waterfall',
    name: '瀑布图',
    description: '展示数值的累加/累减过程，适合利润分解、预算分析',
    category: 'advanced',
    chartType: 'bar',
    tags: ['高级', '瀑布', '增减'],
    popularity: 50,
    config: {
      stack: 'waterfall',
    },
    requiredFields: [
      { name: 'category', label: '类别', type: 'dimension' },
      { name: 'value', label: '增减值', type: 'measure' },
    ],
  },
];

// ============ 模板类别定义 ============

export const TEMPLATE_CATEGORIES: Array<{
  id: TemplateCategory;
  label: string;
  description: string;
  icon: string;
}> = [
  { id: 'comparison', label: '对比分析', description: '比较不同类别的数值', icon: 'view-horizontal' },
  { id: 'trend', label: '趋势分析', description: '展示数据随时间变化', icon: 'trending-up' },
  { id: 'distribution', label: '分布分析', description: '展示数据的分布特征', icon: 'view-full' },
  { id: 'composition', label: '构成分析', description: '展示整体的组成部分', icon: 'settings' },
  { id: 'relationship', label: '关系分析', description: '发现变量间的关联', icon: 'connection' },
  { id: 'kpi', label: 'KPI 展示', description: '突出展示关键指标', icon: 'status-positive' },
  { id: 'geo', label: '地理分析', description: '基于地理位置的分析', icon: 'location' },
  { id: 'advanced', label: '高级分析', description: '复杂的分析图表', icon: 'search' },
];

// ============ 组件 Props ============

export interface ChartTemplateGalleryProps {
  onSelectTemplate?: (template: ChartTemplate) => void;
  onPreviewTemplate?: (template: ChartTemplate) => void;
  initialCategory?: TemplateCategory;
  showPreview?: boolean;
}

// ============ 模板画廊组件 ============

export function ChartTemplateGallery({
  onSelectTemplate,
  onPreviewTemplate,
  initialCategory,
  showPreview = true,
}: ChartTemplateGalleryProps) {
  const [filterText, setFilterText] = useState('');
  const [selectedCategory, setSelectedCategory] = useState<TemplateCategory | 'all'>(
    initialCategory || 'all'
  );
  const [selectedTemplate, setSelectedTemplate] = useState<ChartTemplate | null>(null);
  const [showDetailModal, setShowDetailModal] = useState(false);

  // 过滤模板
  const filteredTemplates = useMemo(() => {
    let templates = CHART_TEMPLATES;

    if (selectedCategory !== 'all') {
      templates = templates.filter(t => t.category === selectedCategory);
    }

    if (filterText) {
      const lower = filterText.toLowerCase();
      templates = templates.filter(t =>
        t.name.toLowerCase().includes(lower) ||
        t.description.toLowerCase().includes(lower) ||
        t.tags.some(tag => tag.toLowerCase().includes(lower))
      );
    }

    // 按热度排序
    return templates.sort((a, b) => (b.popularity || 0) - (a.popularity || 0));
  }, [selectedCategory, filterText]);

  const handleSelectTemplate = useCallback((template: ChartTemplate) => {
    setSelectedTemplate(template);
    setShowDetailModal(true);
  }, []);

  const handleConfirmTemplate = useCallback(() => {
    if (selectedTemplate) {
      onSelectTemplate?.(selectedTemplate);
      setShowDetailModal(false);
    }
  }, [selectedTemplate, onSelectTemplate]);

  return (
    <Container
      header={
        <Header
          variant="h2"
          description="选择预置模板快速创建可视化"
        >
          图表模板库
        </Header>
      }
    >
      <SpaceBetween size="l">
        {/* 筛选区域 */}
        <ColumnLayout columns={2}>
          <TextFilter
            filteringText={filterText}
            onChange={({ detail }) => setFilterText(detail.filteringText)}
            filteringPlaceholder="搜索模板..."
          />
          <Select
            selectedOption={{
              value: selectedCategory,
              label: selectedCategory === 'all' ? '全部类别' :
                TEMPLATE_CATEGORIES.find(c => c.id === selectedCategory)?.label || selectedCategory,
            }}
            onChange={({ detail }) =>
              setSelectedCategory(detail.selectedOption.value as TemplateCategory | 'all')
            }
            options={[
              { value: 'all', label: '全部类别' },
              ...TEMPLATE_CATEGORIES.map(c => ({ value: c.id, label: c.label })),
            ]}
          />
        </ColumnLayout>

        {/* 类别标签 */}
        <Tabs
          activeTabId={selectedCategory}
          onChange={({ detail }) =>
            setSelectedCategory(detail.activeTabId as TemplateCategory | 'all')
          }
          tabs={[
            { id: 'all', label: '全部' },
            ...TEMPLATE_CATEGORIES.map(c => ({
              id: c.id,
              label: c.label,
            })),
          ]}
        />

        {/* 模板卡片 */}
        <Cards
          items={filteredTemplates}
          cardDefinition={{
            header: (item) => (
              <SpaceBetween direction="horizontal" size="xs">
                <span>{item.name}</span>
                {item.isNew && <Badge color="green">新</Badge>}
              </SpaceBetween>
            ),
            sections: [
              {
                id: 'description',
                content: (item) => (
                  <Box color="text-body-secondary">{item.description}</Box>
                ),
              },
              {
                id: 'meta',
                content: (item) => (
                  <SpaceBetween size="xs">
                    <SpaceBetween direction="horizontal" size="xs">
                      {item.tags.slice(0, 3).map(tag => (
                        <Badge key={tag} color="grey">{tag}</Badge>
                      ))}
                    </SpaceBetween>
                    <Box fontSize="body-s" color="text-body-secondary">
                      需要 {item.requiredFields.length} 个字段
                    </Box>
                  </SpaceBetween>
                ),
              },
              {
                id: 'actions',
                content: (item) => (
                  <SpaceBetween direction="horizontal" size="xs">
                    <Button onClick={() => handleSelectTemplate(item)}>
                      使用模板
                    </Button>
                    {showPreview && (
                      <Button
                        variant="link"
                        onClick={() => onPreviewTemplate?.(item)}
                      >
                        预览
                      </Button>
                    )}
                  </SpaceBetween>
                ),
              },
            ],
          }}
          empty={
            <Box textAlign="center" color="text-body-secondary" padding="l">
              <Icon name="search" size="big" />
              <Box margin={{ top: 's' }}>未找到匹配的模板</Box>
            </Box>
          }
        />
      </SpaceBetween>

      {/* 模板详情弹窗 */}
      <Modal
        visible={showDetailModal}
        onDismiss={() => setShowDetailModal(false)}
        header={selectedTemplate?.name}
        size="large"
        footer={
          <Box float="right">
            <SpaceBetween direction="horizontal" size="xs">
              <Button onClick={() => setShowDetailModal(false)}>取消</Button>
              <Button variant="primary" onClick={handleConfirmTemplate}>
                使用此模板
              </Button>
            </SpaceBetween>
          </Box>
        }
      >
        {selectedTemplate && (
          <SpaceBetween size="l">
            <Box>{selectedTemplate.description}</Box>

            <FormField label="图表类型">
              <Badge>{selectedTemplate.chartType}</Badge>
            </FormField>

            <FormField label="必需字段">
              <SpaceBetween size="xs">
                {selectedTemplate.requiredFields.map(field => (
                  <div key={field.name}>
                    <strong>{field.label}</strong>
                    <Box color="text-body-secondary" fontSize="body-s">
                      类型: {field.type}
                      {field.description && ` - ${field.description}`}
                    </Box>
                  </div>
                ))}
              </SpaceBetween>
            </FormField>

            {selectedTemplate.optionalFields && selectedTemplate.optionalFields.length > 0 && (
              <FormField label="可选字段">
                <SpaceBetween size="xs">
                  {selectedTemplate.optionalFields.map(field => (
                    <div key={field.name}>
                      <strong>{field.label}</strong>
                      <Box color="text-body-secondary" fontSize="body-s">
                        类型: {field.type}
                        {field.description && ` - ${field.description}`}
                      </Box>
                    </div>
                  ))}
                </SpaceBetween>
              </FormField>
            )}

            <FormField label="标签">
              <SpaceBetween direction="horizontal" size="xs">
                {selectedTemplate.tags.map(tag => (
                  <Badge key={tag}>{tag}</Badge>
                ))}
              </SpaceBetween>
            </FormField>
          </SpaceBetween>
        )}
      </Modal>
    </Container>
  );
}

// ============ 辅助函数 ============

export function getTemplatesByCategory(category: TemplateCategory): ChartTemplate[] {
  return CHART_TEMPLATES.filter(t => t.category === category);
}

export function getTemplateById(id: string): ChartTemplate | undefined {
  return CHART_TEMPLATES.find(t => t.id === id);
}

export function getPopularTemplates(limit = 10): ChartTemplate[] {
  return [...CHART_TEMPLATES]
    .sort((a, b) => (b.popularity || 0) - (a.popularity || 0))
    .slice(0, limit);
}

export function searchTemplates(query: string): ChartTemplate[] {
  const lower = query.toLowerCase();
  return CHART_TEMPLATES.filter(t =>
    t.name.toLowerCase().includes(lower) ||
    t.description.toLowerCase().includes(lower) ||
    t.tags.some(tag => tag.toLowerCase().includes(lower))
  );
}
