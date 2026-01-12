/**
 * 智能图表推荐组件
 * 根据数据特征自动推荐最合适的图表类型
 */

import React, { useMemo } from 'react';
import {
  Container,
  Header,
  SpaceBetween,
  Box,
  Cards,
  Badge,
  Button,
  ColumnLayout,
  Alert,
  Icon,
  ProgressBar,
} from '@cloudscape-design/components';

// 字段类型
export type FieldType = 'dimension' | 'measure' | 'date' | 'geo' | 'text';

// 数据字段信息
export interface DataFieldInfo {
  name: string;
  type: FieldType;
  cardinality?: number;
  minValue?: number;
  maxValue?: number;
  hasNegative?: boolean;
  dateRange?: { start: string; end: string };
  sampleValues?: unknown[];
}

// 图表类型
export type ChartType =
  | 'bar'
  | 'line'
  | 'area'
  | 'pie'
  | 'donut'
  | 'scatter'
  | 'heatmap'
  | 'treemap'
  | 'funnel'
  | 'gauge'
  | 'radar'
  | 'sankey'
  | 'map'
  | 'table'
  | 'kpi'
  | 'histogram'
  | 'boxplot'
  | 'waterfall'
  | 'combo';

// 图表推荐
export interface ChartRecommendation {
  chartType: ChartType;
  score: number;
  confidence: 'high' | 'medium' | 'low';
  reasons: string[];
  suggestedMapping: {
    xAxis?: string;
    yAxis?: string;
    category?: string;
    value?: string[];
    size?: string;
    color?: string;
  };
}

// 图表类型配置
const CHART_TYPE_CONFIG: Record<
  ChartType,
  {
    name: string;
    description: string;
    icon: string;
    suitableFor: string[];
  }
> = {
  bar: {
    name: '柱状图',
    description: '比较不同类别的数值大小',
    icon: 'bar-chart',
    suitableFor: ['分类比较', '排名', '对比分析'],
  },
  line: {
    name: '折线图',
    description: '展示数据随时间的变化趋势',
    icon: 'line-chart',
    suitableFor: ['趋势分析', '时间序列', '变化追踪'],
  },
  area: {
    name: '面积图',
    description: '强调数量随时间变化的程度',
    icon: 'area-chart',
    suitableFor: ['趋势分析', '累计变化', '占比变化'],
  },
  pie: {
    name: '饼图',
    description: '展示各部分占整体的比例',
    icon: 'pie-chart',
    suitableFor: ['占比分析', '构成分析'],
  },
  donut: {
    name: '环形图',
    description: '展示占比，中心可显示总计',
    icon: 'pie-chart',
    suitableFor: ['占比分析', '进度展示'],
  },
  scatter: {
    name: '散点图',
    description: '展示两个变量之间的关系',
    icon: 'scatter-chart',
    suitableFor: ['相关性分析', '分布分析', '异常检测'],
  },
  heatmap: {
    name: '热力图',
    description: '用颜色深浅展示数据分布',
    icon: 'heatmap',
    suitableFor: ['密度分析', '矩阵数据', '时间模式'],
  },
  treemap: {
    name: '树图',
    description: '展示层级结构中的占比',
    icon: 'treemap',
    suitableFor: ['层级占比', '分类占比', '空间利用'],
  },
  funnel: {
    name: '漏斗图',
    description: '展示转化流程中的阶段比例',
    icon: 'funnel',
    suitableFor: ['转化分析', '流程分析', '漏斗转化'],
  },
  gauge: {
    name: '仪表盘',
    description: '展示单一指标的完成度',
    icon: 'gauge',
    suitableFor: ['目标达成', 'KPI 监控', '进度展示'],
  },
  radar: {
    name: '雷达图',
    description: '多维度对比分析',
    icon: 'radar',
    suitableFor: ['多维评估', '能力图谱', '综合对比'],
  },
  sankey: {
    name: '桑基图',
    description: '展示流量和转化关系',
    icon: 'sankey',
    suitableFor: ['流量分析', '能量流动', '转化路径'],
  },
  map: {
    name: '地图',
    description: '展示地理空间分布',
    icon: 'map',
    suitableFor: ['地理分布', '区域分析', '位置可视化'],
  },
  table: {
    name: '表格',
    description: '展示详细数据记录',
    icon: 'table',
    suitableFor: ['明细数据', '多字段展示', '精确数值'],
  },
  kpi: {
    name: 'KPI 卡片',
    description: '突出显示关键指标',
    icon: 'key-metrics',
    suitableFor: ['关键指标', '数值突出', '趋势提示'],
  },
  histogram: {
    name: '直方图',
    description: '展示数值分布频率',
    icon: 'histogram',
    suitableFor: ['分布分析', '频率统计', '区间分析'],
  },
  boxplot: {
    name: '箱线图',
    description: '展示数据分布和异常值',
    icon: 'boxplot',
    suitableFor: ['分布比较', '异常检测', '统计分析'],
  },
  waterfall: {
    name: '瀑布图',
    description: '展示数值的增减变化',
    icon: 'waterfall',
    suitableFor: ['增减分析', '财务分析', '变化追踪'],
  },
  combo: {
    name: '组合图',
    description: '混合多种图表类型',
    icon: 'combo',
    suitableFor: ['双轴对比', '混合分析', '多维展示'],
  },
};

/**
 * 智能图表推荐引擎
 */
export function recommendCharts(fields: DataFieldInfo[]): ChartRecommendation[] {
  const recommendations: ChartRecommendation[] = [];

  const dimensions = fields.filter(f => f.type === 'dimension');
  const measures = fields.filter(f => f.type === 'measure');
  const dateFields = fields.filter(f => f.type === 'date');
  const geoFields = fields.filter(f => f.type === 'geo');

  // 单个度量 + 无维度 = KPI 卡片
  if (measures.length === 1 && dimensions.length === 0) {
    recommendations.push({
      chartType: 'kpi',
      score: 95,
      confidence: 'high',
      reasons: ['单一度量适合用 KPI 卡片突出显示'],
      suggestedMapping: { value: [measures[0].name] },
    });
  }

  // 单个度量 + 单个维度
  if (measures.length === 1 && dimensions.length === 1) {
    const dim = dimensions[0];
    const measure = measures[0];

    // 低基数维度 + 度量 = 柱状图或饼图
    if (dim.cardinality && dim.cardinality <= 10) {
      recommendations.push({
        chartType: 'bar',
        score: 90,
        confidence: 'high',
        reasons: ['分类数量适中，柱状图适合比较不同类别'],
        suggestedMapping: { xAxis: dim.name, yAxis: measure.name },
      });

      recommendations.push({
        chartType: 'pie',
        score: 85,
        confidence: 'high',
        reasons: ['分类数量适中，饼图适合展示占比'],
        suggestedMapping: { category: dim.name, value: [measure.name] },
      });
    }

    // 高基数维度 = 柱状图（排序后取 Top N）
    if (dim.cardinality && dim.cardinality > 10) {
      recommendations.push({
        chartType: 'bar',
        score: 85,
        confidence: 'medium',
        reasons: ['分类较多，建议使用柱状图展示 Top N'],
        suggestedMapping: { xAxis: dim.name, yAxis: measure.name },
      });

      recommendations.push({
        chartType: 'treemap',
        score: 80,
        confidence: 'medium',
        reasons: ['分类较多，树图可以展示层级占比'],
        suggestedMapping: { category: dim.name, value: [measure.name] },
      });
    }
  }

  // 有日期字段 = 折线图或面积图
  if (dateFields.length > 0 && measures.length > 0) {
    recommendations.push({
      chartType: 'line',
      score: 92,
      confidence: 'high',
      reasons: ['包含时间维度，折线图最适合展示趋势'],
      suggestedMapping: {
        xAxis: dateFields[0].name,
        yAxis: measures[0].name,
        color: dimensions[0]?.name,
      },
    });

    recommendations.push({
      chartType: 'area',
      score: 88,
      confidence: 'high',
      reasons: ['包含时间维度，面积图可以强调数量变化'],
      suggestedMapping: {
        xAxis: dateFields[0].name,
        yAxis: measures[0].name,
        color: dimensions[0]?.name,
      },
    });
  }

  // 多个度量 = 组合图或雷达图
  if (measures.length >= 2) {
    if (dimensions.length === 1 && dimensions[0].cardinality && dimensions[0].cardinality <= 8) {
      recommendations.push({
        chartType: 'radar',
        score: 85,
        confidence: 'medium',
        reasons: ['多个度量 + 少量维度，雷达图适合多维对比'],
        suggestedMapping: {
          category: dimensions[0].name,
          value: measures.map(m => m.name),
        },
      });
    }

    recommendations.push({
      chartType: 'combo',
      score: 80,
      confidence: 'medium',
      reasons: ['多个度量可以用组合图展示不同刻度的指标'],
      suggestedMapping: {
        xAxis: dimensions[0]?.name || dateFields[0]?.name,
        yAxis: measures[0].name,
        value: measures.map(m => m.name),
      },
    });
  }

  // 两个度量 = 散点图
  if (measures.length >= 2) {
    recommendations.push({
      chartType: 'scatter',
      score: 78,
      confidence: 'medium',
      reasons: ['两个度量可以用散点图分析相关性'],
      suggestedMapping: {
        xAxis: measures[0].name,
        yAxis: measures[1].name,
        size: measures[2]?.name,
        color: dimensions[0]?.name,
      },
    });
  }

  // 有地理字段 = 地图
  if (geoFields.length > 0 && measures.length > 0) {
    recommendations.push({
      chartType: 'map',
      score: 95,
      confidence: 'high',
      reasons: ['包含地理维度，地图最适合展示空间分布'],
      suggestedMapping: {
        category: geoFields[0].name,
        value: [measures[0].name],
      },
    });
  }

  // 有负值 = 瀑布图
  if (measures.some(m => m.hasNegative)) {
    recommendations.push({
      chartType: 'waterfall',
      score: 82,
      confidence: 'medium',
      reasons: ['数据包含正负值，瀑布图适合展示增减变化'],
      suggestedMapping: {
        xAxis: dimensions[0]?.name,
        yAxis: measures.find(m => m.hasNegative)?.name,
      },
    });
  }

  // 多个字段 = 表格
  if (fields.length >= 4) {
    recommendations.push({
      chartType: 'table',
      score: 70,
      confidence: 'low',
      reasons: ['字段较多，表格可以展示完整数据'],
      suggestedMapping: {
        value: fields.map(f => f.name),
      },
    });
  }

  // 按分数排序
  return recommendations.sort((a, b) => b.score - a.score);
}

export interface ChartRecommenderProps {
  /** 数据字段列表 */
  fields: DataFieldInfo[];
  /** 选择图表类型回调 */
  onSelectChart?: (chartType: ChartType, mapping: ChartRecommendation['suggestedMapping']) => void;
  /** 最大推荐数量 */
  maxRecommendations?: number;
  /** 是否显示详情 */
  showDetails?: boolean;
}

export function ChartRecommender({
  fields,
  onSelectChart,
  maxRecommendations = 5,
  showDetails = true,
}: ChartRecommenderProps) {
  // 生成推荐
  const recommendations = useMemo(
    () => recommendCharts(fields).slice(0, maxRecommendations),
    [fields, maxRecommendations]
  );

  // 置信度颜色
  const getConfidenceColor = (confidence: ChartRecommendation['confidence']) => {
    switch (confidence) {
      case 'high':
        return 'green';
      case 'medium':
        return 'blue';
      case 'low':
        return 'grey';
    }
  };

  if (fields.length === 0) {
    return (
      <Alert type="info">
        请先选择数据字段，系统将自动推荐最适合的图表类型
      </Alert>
    );
  }

  if (recommendations.length === 0) {
    return (
      <Alert type="warning">
        无法为当前字段组合生成推荐，请尝试添加更多字段
      </Alert>
    );
  }

  return (
    <Container
      header={
        <Header variant="h2" description="基于您的数据特征，系统推荐以下图表类型">
          智能图表推荐
        </Header>
      }
    >
      <Cards
        items={recommendations}
        cardDefinition={{
          header: (item) => (
            <SpaceBetween direction="horizontal" size="xs">
              <Box fontWeight="bold">{CHART_TYPE_CONFIG[item.chartType].name}</Box>
              <Badge color={getConfidenceColor(item.confidence)}>
                {item.confidence === 'high' ? '强烈推荐' :
                 item.confidence === 'medium' ? '推荐' : '可选'}
              </Badge>
            </SpaceBetween>
          ),
          sections: [
            {
              id: 'score',
              content: (item) => (
                <ProgressBar
                  value={item.score}
                  label="匹配度"
                  variant="standalone"
                />
              ),
            },
            {
              id: 'description',
              content: (item) => (
                <Box color="text-body-secondary">
                  {CHART_TYPE_CONFIG[item.chartType].description}
                </Box>
              ),
            },
            ...(showDetails
              ? [
                  {
                    id: 'reasons',
                    header: '推荐理由',
                    content: (item: ChartRecommendation) => (
                      <SpaceBetween size="xxs">
                        {item.reasons.map((reason, i) => (
                          <Box key={i} fontSize="body-s">
                            • {reason}
                          </Box>
                        ))}
                      </SpaceBetween>
                    ),
                  },
                  {
                    id: 'mapping',
                    header: '建议映射',
                    content: (item: ChartRecommendation) => (
                      <ColumnLayout columns={2}>
                        {Object.entries(item.suggestedMapping)
                          .filter(([, v]) => v !== undefined)
                          .map(([key, value]) => (
                            <div key={key}>
                              <Box variant="awsui-key-label">{key}</Box>
                              <Box>
                                {Array.isArray(value) ? value.join(', ') : value}
                              </Box>
                            </div>
                          ))}
                      </ColumnLayout>
                    ),
                  },
                ]
              : []),
            {
              id: 'action',
              content: (item) => (
                <Button
                  variant="primary"
                  onClick={() =>
                    onSelectChart?.(item.chartType, item.suggestedMapping)
                  }
                >
                  使用此图表
                </Button>
              ),
            },
          ],
        }}
      />
    </Container>
  );
}

/**
 * 紧凑型推荐列表
 */
export interface ChartRecommenderCompactProps {
  fields: DataFieldInfo[];
  onSelectChart?: (chartType: ChartType) => void;
  selectedChart?: ChartType;
}

export function ChartRecommenderCompact({
  fields,
  onSelectChart,
  selectedChart,
}: ChartRecommenderCompactProps) {
  const recommendations = useMemo(
    () => recommendCharts(fields).slice(0, 3),
    [fields]
  );

  if (recommendations.length === 0) return null;

  return (
    <Box padding={{ vertical: 'xs' }}>
      <Box variant="awsui-key-label" padding={{ bottom: 'xxs' }}>
        推荐图表
      </Box>
      <SpaceBetween direction="horizontal" size="xs">
        {recommendations.map((rec) => (
          <Button
            key={rec.chartType}
            variant={selectedChart === rec.chartType ? 'primary' : 'normal'}
            onClick={() => onSelectChart?.(rec.chartType)}
          >
            {CHART_TYPE_CONFIG[rec.chartType].name}
            <Badge color={rec.confidence === 'high' ? 'green' : 'grey'}>
              {rec.score}%
            </Badge>
          </Button>
        ))}
      </SpaceBetween>
    </Box>
  );
}

export default ChartRecommender;
