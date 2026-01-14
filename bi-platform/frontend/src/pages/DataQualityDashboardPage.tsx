/**
 * 数据质量仪表板页面
 * 提供数据质量监控、规则管理、检查结果查看和异常告警功能
 */

import { useState, useEffect, useMemo } from 'react';
import {
  AppLayout,
  BreadcrumbGroup,
  ContentLayout,
  Header,
  SpaceBetween,
  Container,
  Grid,
  Box,
  Tabs,
  Button,
  StatusIndicator,
  ColumnLayout,
  Select,
  DateRangePicker,
  Alert,
  ProgressBar,
  Table,
  Badge,
  Link,
  Flashbar,
  Modal,
  FormField,
  Input,
  Textarea,
} from '@cloudscape-design/components';
import type { DateRangePickerProps, FlashbarProps } from '@cloudscape-design/components';
import ReactECharts from 'echarts-for-react';
import type { EChartsOption } from 'echarts';

import {
  QualityScoreCard,
  QualityRuleList,
  QualityRuleEditor,
  QualityCheckResults,
} from '@/components/governance';
import type {
  QualityRule,
  QualityRuleInput,
  QualityCheckResult,
  QualityScoreOverview,
  QualityTrendPoint,
  QualityAnomaly,
  DimensionScore,
  QualityRuleType,
  AlertStatus,
} from '@/types/dataQuality';
import {
  QUALITY_RULE_TYPE_META,
  SEVERITY_LABELS,
  ALERT_STATUS_LABELS,
  ANOMALY_TYPE_LABELS,
} from '@/types/dataQuality';

import { dataQualityService } from '@/services/dataQuality.service';
import { datasetService } from '@/services/dataset.service';

// ==================== 子组件 ====================

/**
 * 质量趋势图表
 */
function QualityTrendChart({
  data,
  selectedDimensions,
}: {
  data: QualityTrendPoint[];
  selectedDimensions: QualityRuleType[];
}) {
  const chartOption: EChartsOption = useMemo(() => {
    const xAxisData = data.map((d) => {
      const date = new Date(d.timestamp);
      return `${date.getMonth() + 1}/${date.getDate()}`;
    });

    const series: EChartsOption['series'] = [
      {
        name: '综合得分',
        type: 'line',
        data: data.map((d) => d.overallScore),
        smooth: true,
        lineStyle: { width: 3 },
        itemStyle: { color: '#0073bb' },
        areaStyle: {
          color: {
            type: 'linear',
            x: 0, y: 0, x2: 0, y2: 1,
            colorStops: [
              { offset: 0, color: 'rgba(0, 115, 187, 0.3)' },
              { offset: 1, color: 'rgba(0, 115, 187, 0.05)' },
            ],
          },
        },
      },
    ];

    // 添加选中的维度趋势线
    selectedDimensions.forEach((dim) => {
      const meta = QUALITY_RULE_TYPE_META[dim];
      series.push({
        name: meta.label,
        type: 'line',
        data: data.map((d) => d.dimensionScores[dim]),
        smooth: true,
        lineStyle: { width: 2, type: 'dashed' },
        itemStyle: { color: meta.color },
      });
    });

    return {
      tooltip: {
        trigger: 'axis',
        backgroundColor: 'rgba(255, 255, 255, 0.95)',
        borderColor: '#e9ebed',
        textStyle: { color: '#16191f' },
      },
      legend: {
        data: ['综合得分', ...selectedDimensions.map((d) => QUALITY_RULE_TYPE_META[d].label)],
        bottom: 0,
      },
      grid: {
        left: '3%',
        right: '4%',
        bottom: '15%',
        top: '10%',
        containLabel: true,
      },
      xAxis: {
        type: 'category',
        data: xAxisData,
        axisLine: { lineStyle: { color: '#e9ebed' } },
        axisLabel: { color: '#5f6b7a' },
      },
      yAxis: {
        type: 'value',
        min: 60,
        max: 100,
        axisLine: { show: false },
        axisLabel: { color: '#5f6b7a', formatter: '{value}分' },
        splitLine: { lineStyle: { color: '#e9ebed', type: 'dashed' } },
      },
      series,
    };
  }, [data, selectedDimensions]);

  return (
    <Box padding="m">
      <ReactECharts option={chartOption} style={{ height: 350 }} />
    </Box>
  );
}

/**
 * 维度得分雷达图
 */
function DimensionRadarChart({ dimensions }: { dimensions: DimensionScore[] }) {
  const chartOption: EChartsOption = useMemo(() => {
    const indicator = dimensions.map((d) => ({
      name: QUALITY_RULE_TYPE_META[d.dimension].label,
      max: 100,
    }));

    const values = dimensions.map((d) => d.score);

    return {
      tooltip: {
        trigger: 'item',
      },
      radar: {
        indicator,
        shape: 'polygon',
        radius: '65%',
        splitNumber: 4,
        axisName: {
          color: '#5f6b7a',
          fontSize: 12,
        },
        splitArea: {
          areaStyle: {
            color: ['rgba(0, 115, 187, 0.05)', 'rgba(0, 115, 187, 0.1)', 'rgba(0, 115, 187, 0.15)', 'rgba(0, 115, 187, 0.2)'],
          },
        },
        axisLine: {
          lineStyle: { color: '#e9ebed' },
        },
        splitLine: {
          lineStyle: { color: '#e9ebed' },
        },
      },
      series: [
        {
          type: 'radar',
          data: [
            {
              value: values,
              name: '质量维度',
              areaStyle: {
                color: 'rgba(0, 115, 187, 0.3)',
              },
              lineStyle: {
                color: '#0073bb',
                width: 2,
              },
              itemStyle: {
                color: '#0073bb',
              },
            },
          ],
        },
      ],
    };
  }, [dimensions]);

  return (
    <Box padding="m">
      <ReactECharts option={chartOption} style={{ height: 300 }} />
    </Box>
  );
}

/**
 * 异常告警卡片
 */
function AnomalyAlertCard({
  anomaly,
  onAcknowledge,
  onResolve,
  onViewDetails,
}: {
  anomaly: QualityAnomaly;
  onAcknowledge?: () => void;
  onResolve?: () => void;
  onViewDetails?: () => void;
}) {
  const levelConfig: Record<string, { type: 'error' | 'warning' | 'info'; color: string }> = {
    critical: { type: 'error', color: '#d13212' },
    warning: { type: 'warning', color: '#ec7211' },
    info: { type: 'info', color: '#0073bb' },
  };

  const { type } = levelConfig[anomaly.alertLevel];

  return (
    <Container>
      <SpaceBetween size="s">
        <SpaceBetween direction="horizontal" size="xs" alignItems="center">
          <StatusIndicator type={type}>
            {anomaly.alertLevel === 'critical' ? '严重' : anomaly.alertLevel === 'warning' ? '警告' : '信息'}
          </StatusIndicator>
          <Box fontWeight="bold">{anomaly.title}</Box>
          <Badge color={anomaly.status === 'open' ? 'red' : anomaly.status === 'acknowledged' ? 'blue' : 'green'}>
            {ALERT_STATUS_LABELS[anomaly.status]}
          </Badge>
        </SpaceBetween>

        <Box color="text-body-secondary" fontSize="body-s">
          {anomaly.description}
        </Box>

        <ColumnLayout columns={3}>
          <Box>
            <Box color="text-body-secondary" fontSize="body-s">数据集</Box>
            <Box>{anomaly.datasetName}</Box>
          </Box>
          <Box>
            <Box color="text-body-secondary" fontSize="body-s">检测时间</Box>
            <Box>{new Date(anomaly.detectedAt).toLocaleString('zh-CN')}</Box>
          </Box>
          <Box>
            <Box color="text-body-secondary" fontSize="body-s">异常类型</Box>
            <Box>{ANOMALY_TYPE_LABELS[anomaly.anomalyType]}</Box>
          </Box>
        </ColumnLayout>

        {(anomaly.previousValue !== undefined || anomaly.currentValue !== undefined) && (
          <Box>
            <Box color="text-body-secondary" fontSize="body-s">数值变化</Box>
            <SpaceBetween direction="horizontal" size="xs">
              {anomaly.previousValue !== undefined && <Box>之前: {anomaly.previousValue}</Box>}
              <Box>→</Box>
              {anomaly.currentValue !== undefined && <Box>当前: {anomaly.currentValue}</Box>}
            </SpaceBetween>
          </Box>
        )}

        <SpaceBetween direction="horizontal" size="xs">
          {anomaly.status === 'open' && onAcknowledge && (
            <Button onClick={onAcknowledge}>确认告警</Button>
          )}
          {anomaly.status !== 'resolved' && onResolve && (
            <Button variant="primary" onClick={onResolve}>标记解决</Button>
          )}
          {onViewDetails && (
            <Button variant="inline-link" onClick={onViewDetails}>查看详情</Button>
          )}
        </SpaceBetween>
      </SpaceBetween>
    </Container>
  );
}

/**
 * 维度得分列表
 */
function DimensionScoreList({ dimensions }: { dimensions: DimensionScore[] }) {
  return (
    <SpaceBetween size="m">
      {dimensions.map((dim) => {
        const meta = QUALITY_RULE_TYPE_META[dim.dimension];
        return (
          <Box key={dim.dimension}>
            <SpaceBetween direction="horizontal" size="xs" alignItems="center">
              <Box fontWeight="bold" color="text-body-secondary" fontSize="body-s">
                {meta.label}
              </Box>
              <StatusIndicator type={dim.trend === 'up' ? 'success' : dim.trend === 'down' ? 'error' : 'info'}>
                {dim.trend === 'up' ? `+${dim.changePercent}%` : dim.trend === 'down' ? `${dim.changePercent}%` : '持平'}
              </StatusIndicator>
            </SpaceBetween>
            <ProgressBar
              value={dim.score}
              additionalInfo={`${dim.passedCount}/${dim.ruleCount} 规则通过`}
              status={dim.score < 80 ? 'error' : dim.score < 90 ? 'in-progress' : undefined}
            />
          </Box>
        );
      })}
    </SpaceBetween>
  );
}

// ==================== 主组件 ====================

// 初始空数据
const emptyScoreOverview: QualityScoreOverview = {
  overallScore: 0,
  trend: 'stable',
  changePercent: 0,
  dimensionScores: [],
  lastUpdatedAt: new Date().toISOString(),
  totalRules: 0,
  activeRules: 0,
  passedRules: 0,
  failedRules: 0,
  warningRules: 0,
};

export default function DataQualityDashboardPage() {
  // 状态管理
  const [activeTab, setActiveTab] = useState('overview');
  const [scoreOverview, setScoreOverview] = useState<QualityScoreOverview>(emptyScoreOverview);
  const [trendData, setTrendData] = useState<QualityTrendPoint[]>([]);
  const [rules, setRules] = useState<QualityRule[]>([]);
  const [checkResults, setCheckResults] = useState<QualityCheckResult[]>([]);
  const [anomalies, setAnomalies] = useState<QualityAnomaly[]>([]);
  const [loading, setLoading] = useState(true);

  // 筛选状态
  const [selectedDataset, setSelectedDataset] = useState<{ label: string; value: string } | null>(null);
  const [dateRange, setDateRange] = useState<DateRangePickerProps.Value | null>({
    type: 'relative',
    amount: 30,
    unit: 'day',
  });
  const [selectedDimensions, setSelectedDimensions] = useState<QualityRuleType[]>([]);

  // 编辑器状态
  const [ruleEditorVisible, setRuleEditorVisible] = useState(false);
  const [editingRule, setEditingRule] = useState<QualityRule | null>(null);

  // 解决异常弹窗
  const [resolveModalVisible, setResolveModalVisible] = useState(false);
  const [resolvingAnomaly, setResolvingAnomaly] = useState<QualityAnomaly | null>(null);
  const [resolution, setResolution] = useState('');

  // 通知消息
  const [flashItems, setFlashItems] = useState<FlashbarProps.MessageDefinition[]>([]);

  // 数据集选项
  const [datasetOptions, setDatasetOptions] = useState<{ label: string; value: string }[]>([
    { label: '全部数据集', value: '' },
  ]);

  // 加载数据集列表
  useEffect(() => {
    const loadDatasets = async () => {
      try {
        const response = await datasetService.list({ pageSize: 100 });
        const options = [
          { label: '全部数据集', value: '' },
          ...response.items.map((ds) => ({ label: ds.name, value: ds.id })),
        ];
        setDatasetOptions(options);
      } catch (error) {
        console.error('Failed to load datasets:', error);
      }
    };
    loadDatasets();
  }, []);

  // 加载质量数据
  useEffect(() => {
    const loadData = async () => {
      setLoading(true);
      try {
        const datasetId = selectedDataset?.value || undefined;

        // 计算日期范围
        let startDate: string | undefined;
        let endDate: string | undefined;
        if (dateRange?.type === 'relative') {
          const now = new Date();
          endDate = now.toISOString();
          const start = new Date(now);
          start.setDate(start.getDate() - (dateRange.amount || 30));
          startDate = start.toISOString();
        }

        // 并行加载所有数据
        const [overview, trend, rulesData, resultsData, anomaliesData] = await Promise.all([
          dataQualityService.getScoreOverview(datasetId),
          startDate && endDate
            ? dataQualityService.getQualityTrend({
                datasetId,
                dateRange: { start: startDate, end: endDate },
                granularity: 'day',
              })
            : Promise.resolve([]),
          dataQualityService.listRules({ datasetId, pageSize: 100 }),
          dataQualityService.listCheckResults({ datasetId, pageSize: 100 }),
          dataQualityService.listAnomalies({ datasetId, pageSize: 100 }),
        ]);

        setScoreOverview(overview);
        setTrendData(trend);
        setRules(rulesData.items);
        setCheckResults(resultsData.items);
        setAnomalies(anomaliesData.items);
      } catch (error) {
        console.error('Failed to load quality data:', error);
        setFlashItems([
          {
            type: 'error',
            content: '加载数据质量信息失败',
            dismissible: true,
            onDismiss: () => setFlashItems([]),
          },
        ]);
      } finally {
        setLoading(false);
      }
    };
    loadData();
  }, [selectedDataset, dateRange]);

  // 运行全部检查
  const handleRunAllChecks = async () => {
    setLoading(true);
    try {
      const datasetId = selectedDataset?.value || undefined;
      const ruleIds = rules.filter(r => r.status === 'enabled').map(r => r.id);

      const result = await dataQualityService.runChecks({
        ruleIds,
        datasetId,
      });

      setFlashItems([
        {
          type: 'success',
          content: `质量检查已启动，共执行 ${ruleIds.length} 条规则`,
          dismissible: true,
          onDismiss: () => setFlashItems([]),
        },
      ]);

      // 重新加载检查结果
      const resultsData = await dataQualityService.listCheckResults({
        datasetId,
        pageSize: 100
      });
      setCheckResults(resultsData.items);
    } catch (error: any) {
      setFlashItems([
        {
          type: 'error',
          content: `质量检查失败: ${error.message}`,
          dismissible: true,
          onDismiss: () => setFlashItems([]),
        },
      ]);
    } finally {
      setLoading(false);
    }
  };

  // 创建规则
  const handleCreateRule = () => {
    setEditingRule(null);
    setRuleEditorVisible(true);
  };

  // 编辑规则
  const handleEditRule = (rule: QualityRule) => {
    setEditingRule(rule);
    setRuleEditorVisible(true);
  };

  // 保存规则
  const handleSaveRule = async (input: QualityRuleInput) => {
    try {
      if (editingRule) {
        await dataQualityService.updateRule(editingRule.id, input);
      } else {
        await dataQualityService.createRule(input);
      }

      // 重新加载规则列表
      const rulesData = await dataQualityService.listRules({
        datasetId: selectedDataset?.value || undefined,
        pageSize: 100,
      });
      setRules(rulesData.items);

      setFlashItems([
        {
          type: 'success',
          content: editingRule ? '规则已更新' : '规则已创建',
          dismissible: true,
          onDismiss: () => setFlashItems([]),
        },
      ]);
      setRuleEditorVisible(false);
    } catch (error: any) {
      setFlashItems([
        {
          type: 'error',
          content: `保存规则失败: ${error.message}`,
          dismissible: true,
          onDismiss: () => setFlashItems([]),
        },
      ]);
    }
  };

  // 确认异常
  const handleAcknowledgeAnomaly = async (anomaly: QualityAnomaly) => {
    try {
      await dataQualityService.acknowledgeAnomaly(anomaly.id);
      setAnomalies((prev) =>
        prev.map((a) =>
          a.id === anomaly.id ? { ...a, status: 'acknowledged' as AlertStatus } : a
        )
      );
      setFlashItems([
        {
          type: 'info',
          content: '告警已确认',
          dismissible: true,
          onDismiss: () => setFlashItems([]),
        },
      ]);
    } catch (error: any) {
      setFlashItems([
        {
          type: 'error',
          content: `确认告警失败: ${error.message}`,
          dismissible: true,
          onDismiss: () => setFlashItems([]),
        },
      ]);
    }
  };

  // 打开解决弹窗
  const handleOpenResolveModal = (anomaly: QualityAnomaly) => {
    setResolvingAnomaly(anomaly);
    setResolution('');
    setResolveModalVisible(true);
  };

  // 解决异常
  const handleResolveAnomaly = async () => {
    if (!resolvingAnomaly) return;

    try {
      await dataQualityService.resolveAnomaly(resolvingAnomaly.id, resolution);
      setAnomalies((prev) =>
        prev.map((a) =>
          a.id === resolvingAnomaly.id
            ? { ...a, status: 'resolved' as AlertStatus, resolution, resolvedAt: new Date().toISOString() }
            : a
        )
      );
      setResolveModalVisible(false);
      setFlashItems([
        {
          type: 'success',
          content: '告警已解决',
          dismissible: true,
          onDismiss: () => setFlashItems([]),
        },
      ]);
    } catch (error: any) {
      setFlashItems([
        {
          type: 'error',
          content: `解决告警失败: ${error.message}`,
          dismissible: true,
          onDismiss: () => setFlashItems([]),
        },
      ]);
    }
  };

  // 统计摘要
  const alertStats = useMemo(() => {
    return {
      total: anomalies.length,
      open: anomalies.filter((a) => a.status === 'open').length,
      critical: anomalies.filter((a) => a.alertLevel === 'critical' && a.status !== 'resolved').length,
    };
  }, [anomalies]);

  return (
    <>
    <AppLayout
      contentType="default"
      breadcrumbs={
        <BreadcrumbGroup
          items={[
            { text: '首页', href: '/' },
            { text: '数据治理', href: '/governance' },
            { text: '数据质量', href: '/governance/quality' },
          ]}
        />
      }
      content={
        <ContentLayout
          header={
            <Header
              variant="h1"
              description="监控和管理数据质量，配置质量规则，查看检查结果和异常告警"
              actions={
                <SpaceBetween direction="horizontal" size="xs">
                  <Button onClick={handleCreateRule} iconName="add-plus">
                    新建规则
                  </Button>
                  <Button variant="primary" onClick={handleRunAllChecks} loading={loading}>
                    运行全部检查
                  </Button>
                </SpaceBetween>
              }
            >
              数据质量仪表板
            </Header>
          }
        >
          <SpaceBetween size="l">
            {/* 通知消息 */}
            <Flashbar items={flashItems} />

            {/* 待处理告警提示 */}
            {alertStats.critical > 0 && (
              <Alert type="error" header={`${alertStats.critical} 个严重告警待处理`}>
                存在严重的数据质量问题需要立即处理，请查看告警详情并采取措施。
              </Alert>
            )}

            {/* 筛选器 */}
            <Container>
              <SpaceBetween direction="horizontal" size="l">
                <FormField label="数据集">
                  <Select
                    selectedOption={selectedDataset}
                    onChange={({ detail }) => setSelectedDataset(detail.selectedOption as { label: string; value: string })}
                    options={datasetOptions}
                    placeholder="选择数据集"
                  />
                </FormField>
                <FormField label="时间范围">
                  <DateRangePicker
                    value={dateRange}
                    onChange={({ detail }) => setDateRange(detail.value)}
                    isValidRange={() => ({ valid: true })}
                    relativeOptions={[
                      { key: 'day-7', amount: 7, unit: 'day', type: 'relative' },
                      { key: 'day-30', amount: 30, unit: 'day', type: 'relative' },
                      { key: 'day-90', amount: 90, unit: 'day', type: 'relative' },
                    ]}
                    placeholder="选择时间范围"
                    i18nStrings={{
                      relativeModeTitle: '相对时间',
                      absoluteModeTitle: '绝对时间',
                      relativeRangeSelectionHeading: '选择时间范围',
                      cancelButtonLabel: '取消',
                      applyButtonLabel: '应用',
                      customRelativeRangeOptionLabel: '自定义',
                      customRelativeRangeDurationLabel: '时长',
                      customRelativeRangeDurationPlaceholder: '输入时长',
                      customRelativeRangeOptionDescription: '设置自定义时间范围',
                      customRelativeRangeUnitLabel: '单位',
                      formatRelativeRange: (e) => `过去 ${e.amount} ${e.unit === 'day' ? '天' : e.unit === 'week' ? '周' : '月'}`,
                      formatUnit: (unit, value) =>
                        unit === 'day' ? (value === 1 ? '天' : '天') :
                        unit === 'week' ? (value === 1 ? '周' : '周') : '月',
                      dateTimeConstraintText: '',
                      startDateLabel: '开始日期',
                      startTimeLabel: '开始时间',
                      endDateLabel: '结束日期',
                      endTimeLabel: '结束时间',
                      clearButtonLabel: '清除',
                      todayAriaLabel: '今天',
                      nextMonthAriaLabel: '下个月',
                      previousMonthAriaLabel: '上个月',
                      renderSelectedAbsoluteRangeAriaLive: () => '',
                    }}
                  />
                </FormField>
              </SpaceBetween>
            </Container>

            {/* 主要内容区域 */}
            <Tabs
              activeTabId={activeTab}
              onChange={({ detail }) => setActiveTab(detail.activeTabId)}
              tabs={[
                {
                  id: 'overview',
                  label: '质量概览',
                  content: (
                    <SpaceBetween size="l">
                      {/* 综合得分和统计 */}
                      <Grid
                        gridDefinition={[
                          { colspan: { default: 12, l: 4 } },
                          { colspan: { default: 12, l: 8 } },
                        ]}
                      >
                        {/* 综合得分卡片 */}
                        <Container header={<Header variant="h2">综合质量得分</Header>}>
                          <SpaceBetween size="l">
                            <Box textAlign="center">
                              <Box
                                fontSize="display-l"
                                fontWeight="bold"
                                color={
                                  scoreOverview.overallScore >= 90
                                    ? 'text-status-success'
                                    : scoreOverview.overallScore >= 70
                                    ? 'text-status-warning'
                                    : 'text-status-error'
                                }
                              >
                                {scoreOverview.overallScore}
                              </Box>
                              <SpaceBetween direction="horizontal" size="xs" alignItems="center">
                                <StatusIndicator
                                  type={
                                    scoreOverview.trend === 'up'
                                      ? 'success'
                                      : scoreOverview.trend === 'down'
                                      ? 'error'
                                      : 'info'
                                  }
                                >
                                  {scoreOverview.trend === 'up'
                                    ? `+${scoreOverview.changePercent}%`
                                    : scoreOverview.trend === 'down'
                                    ? `${scoreOverview.changePercent}%`
                                    : '持平'}
                                </StatusIndicator>
                                <Box color="text-body-secondary">较上期</Box>
                              </SpaceBetween>
                            </Box>

                            <ColumnLayout columns={2}>
                              <Box textAlign="center">
                                <Box fontSize="heading-l" fontWeight="bold">
                                  {scoreOverview.totalRules}
                                </Box>
                                <Box color="text-body-secondary">总规则数</Box>
                              </Box>
                              <Box textAlign="center">
                                <Box fontSize="heading-l" fontWeight="bold">
                                  {scoreOverview.activeRules}
                                </Box>
                                <Box color="text-body-secondary">启用规则</Box>
                              </Box>
                              <Box textAlign="center">
                                <Box fontSize="heading-l" fontWeight="bold" color="text-status-success">
                                  {scoreOverview.passedRules}
                                </Box>
                                <Box color="text-body-secondary">通过</Box>
                              </Box>
                              <Box textAlign="center">
                                <Box fontSize="heading-l" fontWeight="bold" color="text-status-error">
                                  {scoreOverview.failedRules}
                                </Box>
                                <Box color="text-body-secondary">失败</Box>
                              </Box>
                            </ColumnLayout>

                            <Box color="text-body-secondary" fontSize="body-s">
                              最后更新: {new Date(scoreOverview.lastUpdatedAt).toLocaleString('zh-CN')}
                            </Box>
                          </SpaceBetween>
                        </Container>

                        {/* 质量趋势图 */}
                        <Container
                          header={
                            <Header
                              variant="h2"
                              description="过去30天的数据质量分数变化趋势"
                            >
                              质量趋势
                            </Header>
                          }
                        >
                          <QualityTrendChart data={trendData} selectedDimensions={selectedDimensions} />
                        </Container>
                      </Grid>

                      {/* 维度得分 */}
                      <Grid
                        gridDefinition={[
                          { colspan: { default: 12, l: 6 } },
                          { colspan: { default: 12, l: 6 } },
                        ]}
                      >
                        <Container header={<Header variant="h2">维度得分详情</Header>}>
                          <DimensionScoreList dimensions={scoreOverview.dimensionScores} />
                        </Container>
                        <Container header={<Header variant="h2">维度雷达图</Header>}>
                          <DimensionRadarChart dimensions={scoreOverview.dimensionScores} />
                        </Container>
                      </Grid>
                    </SpaceBetween>
                  ),
                },
                {
                  id: 'rules',
                  label: `质量规则 (${rules.length})`,
                  content: (
                    <QualityRuleList
                      rules={rules}
                      loading={loading}
                      onEditRule={handleEditRule}
                      onDeleteRule={async (rule) => {
                        try {
                          await dataQualityService.deleteRule(rule.id);
                          setRules((prev) => prev.filter((r) => r.id !== rule.id));
                          setFlashItems([{
                            type: 'success',
                            content: '规则已删除',
                            dismissible: true,
                            onDismiss: () => setFlashItems([]),
                          }]);
                        } catch (error: any) {
                          setFlashItems([{
                            type: 'error',
                            content: `删除规则失败: ${error.message}`,
                            dismissible: true,
                            onDismiss: () => setFlashItems([]),
                          }]);
                        }
                      }}
                      onToggleStatus={async (rule, enabled) => {
                        try {
                          await dataQualityService.toggleRuleStatus(rule.id, enabled);
                          setRules((prev) =>
                            prev.map((r) =>
                              r.id === rule.id ? { ...r, status: enabled ? 'enabled' : 'disabled' } : r
                            )
                          );
                        } catch (error: any) {
                          setFlashItems([{
                            type: 'error',
                            content: `更新规则状态失败: ${error.message}`,
                            dismissible: true,
                            onDismiss: () => setFlashItems([]),
                          }]);
                        }
                      }}
                      onRunRule={async (rule) => {
                        try {
                          setFlashItems([{
                            type: 'info',
                            content: '正在执行质量检查...',
                            dismissible: true,
                            onDismiss: () => setFlashItems([]),
                          }]);
                          const result = await dataQualityService.runRuleCheck(rule.id);
                          // 更新检查结果列表
                          setCheckResults((prev) => [result, ...prev.filter(r => r.ruleId !== rule.id)]);
                          setFlashItems([{
                            type: 'success',
                            content: `规则检查完成，得分: ${result.score}`,
                            dismissible: true,
                            onDismiss: () => setFlashItems([]),
                          }]);
                        } catch (error: any) {
                          setFlashItems([{
                            type: 'error',
                            content: `执行检查失败: ${error.message}`,
                            dismissible: true,
                            onDismiss: () => setFlashItems([]),
                          }]);
                        }
                      }}
                    />
                  ),
                },
                {
                  id: 'results',
                  label: `检查结果 (${checkResults.length})`,
                  content: (
                    <QualityCheckResults
                      results={checkResults}
                      loading={loading}
                      totalCount={checkResults.length}
                      onViewRule={(ruleId) => {
                        const rule = rules.find((r) => r.id === ruleId);
                        if (rule) handleEditRule(rule);
                      }}
                      onRerunCheck={async (resultId) => {
                        try {
                          const result = checkResults.find(r => r.id === resultId);
                          if (!result) return;

                          setFlashItems([{
                            type: 'info',
                            content: '正在重新执行检查...',
                            dismissible: true,
                            onDismiss: () => setFlashItems([]),
                          }]);

                          const newResult = await dataQualityService.runRuleCheck(result.ruleId);
                          setCheckResults((prev) => [newResult, ...prev.filter(r => r.id !== resultId)]);

                          setFlashItems([{
                            type: 'success',
                            content: `检查完成，得分: ${newResult.score}`,
                            dismissible: true,
                            onDismiss: () => setFlashItems([]),
                          }]);
                        } catch (error: any) {
                          setFlashItems([{
                            type: 'error',
                            content: `重新执行检查失败: ${error.message}`,
                            dismissible: true,
                            onDismiss: () => setFlashItems([]),
                          }]);
                        }
                      }}
                    />
                  ),
                },
                {
                  id: 'alerts',
                  label: (
                    <SpaceBetween direction="horizontal" size="xs">
                      <span>异常告警</span>
                      {alertStats.open > 0 && (
                        <Badge color="red">{alertStats.open}</Badge>
                      )}
                    </SpaceBetween>
                  ),
                  content: (
                    <SpaceBetween size="l">
                      {/* 告警统计 */}
                      <Container>
                        <ColumnLayout columns={4}>
                          <Box textAlign="center" padding="s">
                            <Box fontSize="heading-xl" fontWeight="bold">
                              {alertStats.total}
                            </Box>
                            <Box color="text-body-secondary">总告警数</Box>
                          </Box>
                          <Box textAlign="center" padding="s">
                            <Box fontSize="heading-xl" fontWeight="bold" color="text-status-error">
                              {alertStats.open}
                            </Box>
                            <Box color="text-body-secondary">待处理</Box>
                          </Box>
                          <Box textAlign="center" padding="s">
                            <Box fontSize="heading-xl" fontWeight="bold" color="text-status-error">
                              {alertStats.critical}
                            </Box>
                            <Box color="text-body-secondary">严重</Box>
                          </Box>
                          <Box textAlign="center" padding="s">
                            <Box
                              fontSize="heading-xl"
                              fontWeight="bold"
                              color="text-status-success"
                            >
                              {anomalies.filter((a) => a.status === 'resolved').length}
                            </Box>
                            <Box color="text-body-secondary">已解决</Box>
                          </Box>
                        </ColumnLayout>
                      </Container>

                      {/* 告警列表 */}
                      <SpaceBetween size="m">
                        {anomalies
                          .filter((a) => a.status !== 'resolved')
                          .sort((a, b) => {
                            // 严重级别排序
                            const levelOrder = { critical: 0, warning: 1, info: 2 };
                            return levelOrder[a.alertLevel] - levelOrder[b.alertLevel];
                          })
                          .map((anomaly) => (
                            <AnomalyAlertCard
                              key={anomaly.id}
                              anomaly={anomaly}
                              onAcknowledge={
                                anomaly.status === 'open'
                                  ? () => handleAcknowledgeAnomaly(anomaly)
                                  : undefined
                              }
                              onResolve={() => handleOpenResolveModal(anomaly)}
                            />
                          ))}

                        {anomalies.filter((a) => a.status !== 'resolved').length === 0 && (
                          <Box textAlign="center" padding="xl" color="text-body-secondary">
                            <SpaceBetween size="m">
                              <Box fontWeight="bold">暂无待处理告警</Box>
                              <Box>所有数据质量告警均已处理</Box>
                            </SpaceBetween>
                          </Box>
                        )}
                      </SpaceBetween>

                      {/* 已解决告警 */}
                      {anomalies.filter((a) => a.status === 'resolved').length > 0 && (
                        <Container header={<Header variant="h3">已解决告警</Header>}>
                          <Table
                            items={anomalies.filter((a) => a.status === 'resolved')}
                            columnDefinitions={[
                              {
                                id: 'title',
                                header: '告警标题',
                                cell: (item) => item.title,
                              },
                              {
                                id: 'level',
                                header: '级别',
                                cell: (item) => (
                                  <Badge
                                    color={
                                      item.alertLevel === 'critical'
                                        ? 'red'
                                        : item.alertLevel === 'warning'
                                        ? 'blue'
                                        : 'grey'
                                    }
                                  >
                                    {item.alertLevel === 'critical' ? '严重' : item.alertLevel === 'warning' ? '警告' : '信息'}
                                  </Badge>
                                ),
                              },
                              {
                                id: 'dataset',
                                header: '数据集',
                                cell: (item) => item.datasetName,
                              },
                              {
                                id: 'resolution',
                                header: '解决方案',
                                cell: (item) => item.resolution || '--',
                              },
                              {
                                id: 'resolvedAt',
                                header: '解决时间',
                                cell: (item) =>
                                  item.resolvedAt
                                    ? new Date(item.resolvedAt).toLocaleString('zh-CN')
                                    : '--',
                              },
                            ]}
                            variant="embedded"
                          />
                        </Container>
                      )}
                    </SpaceBetween>
                  ),
                },
              ]}
            />
          </SpaceBetween>
        </ContentLayout>
      }
      navigationHide
    />

    {/* 规则编辑器 */}
    <QualityRuleEditor
        rule={editingRule}
        visible={ruleEditorVisible}
        onClose={() => setRuleEditorVisible(false)}
        onSave={handleSaveRule}
        datasets={[
          {
            id: 'ds-1',
            name: '销售订单',
            tables: [
              { name: 'orders', fields: ['order_id', 'customer_id', 'amount', 'status', 'created_at'] },
            ],
          },
          {
            id: 'ds-2',
            name: '客户信息',
            tables: [
              { name: 'customers', fields: ['id', 'name', 'email', 'phone', 'address'] },
            ],
          },
          {
            id: 'ds-3',
            name: '产品目录',
            tables: [
              { name: 'products', fields: ['id', 'name', 'price', 'cost', 'category'] },
            ],
          },
        ]}
      />

      {/* 解决异常弹窗 */}
      <Modal
        visible={resolveModalVisible}
        onDismiss={() => setResolveModalVisible(false)}
        header="解决告警"
        footer={
          <Box float="right">
            <SpaceBetween direction="horizontal" size="xs">
              <Button onClick={() => setResolveModalVisible(false)}>取消</Button>
              <Button variant="primary" onClick={handleResolveAnomaly}>
                确认解决
              </Button>
            </SpaceBetween>
          </Box>
        }
      >
        <SpaceBetween size="l">
          {resolvingAnomaly && (
            <Alert type="info">
              <strong>{resolvingAnomaly.title}</strong>
              <br />
              {resolvingAnomaly.description}
            </Alert>
          )}
          <FormField label="解决方案" description="请描述采取的解决措施">
            <Textarea
              value={resolution}
              onChange={({ detail }) => setResolution(detail.value)}
              placeholder="描述您采取的措施..."
              rows={4}
            />
          </FormField>
        </SpaceBetween>
      </Modal>
    </>
  );
}
