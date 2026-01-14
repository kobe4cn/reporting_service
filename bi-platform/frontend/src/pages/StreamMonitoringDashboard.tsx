/**
 * 流监控仪表板页面
 * 提供流作业的实时监控和历史指标查看
 */

import React, { useState, useEffect, useCallback, useMemo } from 'react';
import {
  AppLayout,
  ContentLayout,
  Header,
  SpaceBetween,
  Container,
  Grid,
  Select,
  DateRangePicker,
  Button,
  Box,
  Tabs,
  Table,
  StatusIndicator,
  ProgressBar,
  Alert,
  BreadcrumbGroup,
  ColumnLayout,
  KeyValuePairs,
  Badge,
  Toggle,
  Spinner,
  FormField,
} from '@cloudscape-design/components';
import type { SelectProps, DateRangePickerProps } from '@cloudscape-design/components';
import StreamMetricsCards from '@/components/streaming/StreamMetricsCards';
import StreamThroughputChart from '@/components/streaming/StreamThroughputChart';
import StreamLatencyChart from '@/components/streaming/StreamLatencyChart';
import StreamBackpressureIndicator from '@/components/streaming/StreamBackpressureIndicator';
import StreamCheckpointTimeline from '@/components/streaming/StreamCheckpointTimeline';
import type {
  StreamJob,
  StreamJobMetrics,
  StreamJobCheckpoint,
  StreamJobError,
} from '@/types';
import type { BackpressureLevel, BackpressureDataPoint } from '@/components/streaming/types';
import { streamJobService } from '@/services/streamJob.service';
import {
  getStreamJobStatusInfo,
  getStreamJobHealthInfo,
} from '@/types/streaming';

// 将数值背压转换为背压级别
function getBackpressureLevelFromValue(value: number | undefined): BackpressureLevel {
  if (value === undefined || value === 0) return 'none';
  if (value < 0.3) return 'low';
  if (value < 0.6) return 'medium';
  if (value < 0.8) return 'high';
  return 'critical';
}

// 刷新间隔选项
const REFRESH_INTERVAL_OPTIONS: SelectProps.Option[] = [
  { value: '0', label: '手动刷新' },
  { value: '5000', label: '5 秒' },
  { value: '10000', label: '10 秒' },
  { value: '30000', label: '30 秒' },
  { value: '60000', label: '1 分钟' },
];

export default function StreamMonitoringDashboard() {
  // 作业选择
  const [jobs, setJobs] = useState<StreamJob[]>([]);
  const [selectedJobId, setSelectedJobId] = useState<string | null>(null);
  const [loadingJobs, setLoadingJobs] = useState(true);

  // 监控数据
  const [metrics, setMetrics] = useState<any>(null);
  const [throughputData, setThroughputData] = useState<any[]>([]);
  const [latencyData, setLatencyData] = useState<any[]>([]);
  const [backpressureData, setBackpressureData] = useState<BackpressureDataPoint[]>([]);
  const [checkpoints, setCheckpoints] = useState<any[]>([]);
  const [errorLogs, setErrorLogs] = useState<any[]>([]);
  const [loading, setLoading] = useState(false);

  // 控制选项
  const [refreshInterval, setRefreshInterval] = useState<SelectProps.Option | null>(
    REFRESH_INTERVAL_OPTIONS[2]
  );
  const [autoRefresh, setAutoRefresh] = useState(true);
  const [dateRange, setDateRange] = useState<DateRangePickerProps.Value | null>(null);

  // 加载作业列表
  useEffect(() => {
    const loadJobs = async () => {
      setLoadingJobs(true);
      try {
        const response = await streamJobService.list({ status: 'running' });
        setJobs(response.items);
        if (response.items.length > 0 && !selectedJobId) {
          setSelectedJobId(response.items[0].id);
        }
      } catch (err) {
        console.error('加载作业列表失败', err);
        setJobs([]);
      } finally {
        setLoadingJobs(false);
      }
    };

    loadJobs();
  }, []);

  // 加载监控数据
  const loadMonitoringData = useCallback(async () => {
    if (!selectedJobId) return;

    setLoading(true);
    try {
      // 并行获取所有监控数据
      const [metricsRes, metricsHistoryRes, checkpointRes, errorsRes] = await Promise.allSettled([
        streamJobService.getMetrics(selectedJobId),
        streamJobService.getMetricsHistory(selectedJobId, { interval: 'minute' }),
        streamJobService.getCheckpoints(selectedJobId),
        streamJobService.getErrors(selectedJobId, { pageSize: 20 }),
      ]);

      // 设置当前指标
      if (metricsRes.status === 'fulfilled') {
        setMetrics(metricsRes.value);
      } else {
        setMetrics(null);
      }

      // 从指标历史数据构建图表数据
      if (metricsHistoryRes.status === 'fulfilled' && metricsHistoryRes.value.length > 0) {
        const history = metricsHistoryRes.value;

        // 转换为吞吐量数据
        setThroughputData(history.map((h) => ({
          timestamp: h.timestamp,
          messagesPerSecond: h.throughput || 0,
          bytesPerSecond: (h.throughput || 0) * 1000,
          recordsProcessed: h.messagesOut || 0,
        })));

        // 转换为延迟数据
        setLatencyData(history.map((h) => ({
          timestamp: h.timestamp,
          avgLatency: h.latencyMs || 0,
          p50Latency: (h.latencyMs || 0) * 0.8,
          p95Latency: (h.latencyMs || 0) * 1.2,
          p99Latency: (h.latencyMs || 0) * 1.5,
          maxLatency: (h.latencyMs || 0) * 2,
        })));

        // 转换为背压数据
        setBackpressureData(history.map((h) => ({
          timestamp: h.timestamp,
          level: getBackpressureLevelFromValue(h.backpressure),
          bufferUsagePercent: (h.backpressure || 0) * 100,
          pendingRecords: 0,
          blockedTime: 0,
        })));
      } else {
        setThroughputData([]);
        setLatencyData([]);
        setBackpressureData([]);
      }

      // 设置检查点数据
      if (checkpointRes.status === 'fulfilled') {
        setCheckpoints(checkpointRes.value);
      } else {
        setCheckpoints([]);
      }

      // 设置错误日志
      if (errorsRes.status === 'fulfilled') {
        setErrorLogs(errorsRes.value.items);
      } else {
        setErrorLogs([]);
      }
    } catch (err) {
      console.error('加载监控数据失败', err);
      setMetrics(null);
      setThroughputData([]);
      setLatencyData([]);
      setBackpressureData([]);
      setCheckpoints([]);
      setErrorLogs([]);
    } finally {
      setLoading(false);
    }
  }, [selectedJobId]);

  // 初次加载和切换作业时加载数据
  useEffect(() => {
    if (selectedJobId) {
      loadMonitoringData();
    }
  }, [selectedJobId, loadMonitoringData]);

  // 自动刷新
  useEffect(() => {
    if (!autoRefresh || !refreshInterval?.value || refreshInterval.value === '0') {
      return;
    }

    const intervalMs = parseInt(refreshInterval.value);
    const timer = setInterval(() => {
      loadMonitoringData();
    }, intervalMs);

    return () => clearInterval(timer);
  }, [autoRefresh, refreshInterval, loadMonitoringData]);

  // 作业选项
  const jobOptions: SelectProps.Option[] = useMemo(
    () =>
      jobs.map((job) => ({
        value: job.id,
        label: job.name,
        description: `状态: ${getStreamJobStatusInfo(job.status).label}`,
      })),
    [jobs]
  );

  const selectedJob = useMemo(
    () => jobs.find((j) => j.id === selectedJobId),
    [jobs, selectedJobId]
  );

  // 错误日志表格列定义
  const errorLogColumns = [
    {
      id: 'timestamp',
      header: '时间',
      cell: (item: any) => new Date(item.timestamp).toLocaleString('zh-CN'),
      width: 180,
    },
    {
      id: 'level',
      header: '级别',
      cell: (item: any) => (
        <StatusIndicator type={item.level === 'error' ? 'error' : 'warning'}>
          {item.level.toUpperCase()}
        </StatusIndicator>
      ),
      width: 100,
    },
    {
      id: 'message',
      header: '消息',
      cell: (item: any) => item.message,
    },
    {
      id: 'taskName',
      header: '任务',
      cell: (item: any) => item.taskName,
      width: 120,
    },
  ];

  // 检查点表格列定义
  const checkpointColumns = [
    {
      id: 'timestamp',
      header: '时间',
      cell: (item: any) => new Date(item.timestamp).toLocaleString('zh-CN'),
      width: 180,
    },
    {
      id: 'id',
      header: 'ID',
      cell: (item: any) => item.id,
      width: 120,
    },
    {
      id: 'duration',
      header: '耗时',
      cell: (item: any) => `${item.duration} ms`,
      width: 100,
    },
    {
      id: 'size',
      header: '大小',
      cell: (item: any) => `${(item.size / 1024 / 1024).toFixed(2)} MB`,
      width: 100,
    },
    {
      id: 'status',
      header: '状态',
      cell: (item: any) => (
        <StatusIndicator type={item.status === 'completed' ? 'success' : 'error'}>
          {item.status === 'completed' ? '成功' : '失败'}
        </StatusIndicator>
      ),
      width: 100,
    },
  ];

  return (
    <AppLayout
      contentType="default"
      content={
        <ContentLayout
          header={
            <Header
              variant="h1"
              description="实时监控流处理作业的性能和健康状态"
              actions={
                <SpaceBetween direction="horizontal" size="xs">
                  <Toggle
                    checked={autoRefresh}
                    onChange={({ detail }) => setAutoRefresh(detail.checked)}
                  >
                    自动刷新
                  </Toggle>
                  <Select
                    selectedOption={refreshInterval}
                    onChange={({ detail }) => setRefreshInterval(detail.selectedOption)}
                    options={REFRESH_INTERVAL_OPTIONS}
                    disabled={!autoRefresh}
                  />
                  <Button
                    iconName="refresh"
                    onClick={loadMonitoringData}
                    loading={loading}
                  >
                    刷新
                  </Button>
                </SpaceBetween>
              }
            >
              流监控仪表板
            </Header>
          }
        >
          <SpaceBetween size="l">
            {/* 作业选择器 */}
            <Container>
              <Grid gridDefinition={[{ colspan: 4 }, { colspan: 8 }]}>
                <FormField label="选择作业">
                  <Select
                    selectedOption={
                      selectedJobId
                        ? jobOptions.find((o) => o.value === selectedJobId) || null
                        : null
                    }
                    onChange={({ detail }) =>
                      setSelectedJobId(detail.selectedOption.value || null)
                    }
                    options={jobOptions}
                    placeholder="选择要监控的作业"
                    loadingText="加载中..."
                    statusType={loadingJobs ? 'loading' : undefined}
                  />
                </FormField>

                {selectedJob && (
                  <Box padding={{ top: 'l' }}>
                    <SpaceBetween direction="horizontal" size="m">
                      <KeyValuePairs
                        columns={4}
                        items={[
                          {
                            label: '状态',
                            value: (
                              <Badge
                                color={getStreamJobStatusInfo(selectedJob.status).color}
                              >
                                {getStreamJobStatusInfo(selectedJob.status).label}
                              </Badge>
                            ),
                          },
                          {
                            label: '健康',
                            value: (
                              <Badge
                                color={getStreamJobHealthInfo(selectedJob.health).color}
                              >
                                {getStreamJobHealthInfo(selectedJob.health).label}
                              </Badge>
                            ),
                          },
                          {
                            label: '数据源',
                            value: selectedJob.source.type.toUpperCase(),
                          },
                          {
                            label: '目标',
                            value: selectedJob.sink.type.toUpperCase(),
                          },
                        ]}
                      />
                    </SpaceBetween>
                  </Box>
                )}
              </Grid>
            </Container>

            {!selectedJobId ? (
              <Alert type="info">请选择一个流作业以查看监控数据</Alert>
            ) : loading && !metrics ? (
              <Box textAlign="center" padding="xxl">
                <Spinner size="large" />
                <Box margin={{ top: 's' }}>加载监控数据...</Box>
              </Box>
            ) : (
              <>
                {/* 指标卡片 */}
                <StreamMetricsCards metrics={metrics} loading={loading} />

                {/* 图表区域 */}
                <Tabs
                  tabs={[
                    {
                      id: 'throughput',
                      label: '吞吐量',
                      content: (
                        <Container>
                          <StreamThroughputChart
                            data={throughputData}
                            height={350}
                            loading={loading}
                          />
                        </Container>
                      ),
                    },
                    {
                      id: 'latency',
                      label: '延迟分布',
                      content: (
                        <Container>
                          <StreamLatencyChart
                            data={latencyData}
                            height={350}
                            loading={loading}
                          />
                        </Container>
                      ),
                    },
                    {
                      id: 'backpressure',
                      label: '背压监控',
                      content: (
                        <Container header={<Header variant="h2">背压状态</Header>}>
                          <StreamBackpressureIndicator
                            data={backpressureData}
                            currentLevel={(metrics?.backpressure as BackpressureLevel) || 'none'}
                            bufferUsage={metrics?.bufferUsage || 0}
                          />
                        </Container>
                      ),
                    },
                    {
                      id: 'checkpoints',
                      label: '检查点',
                      content: (
                        <Container
                          header={
                            <Header variant="h2" counter={`(${checkpoints.length})`}>
                              检查点历史
                            </Header>
                          }
                        >
                          <Table
                            items={checkpoints}
                            columnDefinitions={checkpointColumns}
                            variant="embedded"
                            stripedRows
                          />
                        </Container>
                      ),
                    },
                    {
                      id: 'errors',
                      label: '错误日志',
                      content: (
                        <Container
                          header={
                            <Header variant="h2" counter={`(${errorLogs.length})`}>
                              最近错误
                            </Header>
                          }
                        >
                          <Table
                            items={errorLogs.sort(
                              (a, b) =>
                                new Date(b.timestamp).getTime() -
                                new Date(a.timestamp).getTime()
                            )}
                            columnDefinitions={errorLogColumns}
                            variant="embedded"
                            stripedRows
                          />
                        </Container>
                      ),
                    },
                  ]}
                />

                {/* 资源使用情况 */}
                <Container header={<Header variant="h2">资源使用</Header>}>
                  <ColumnLayout columns={2}>
                    <Box>
                      <Box fontSize="body-s" color="text-status-inactive">
                        CPU 使用率
                      </Box>
                      <ProgressBar
                        value={(metrics?.cpuUsage || 0) * 100}
                        variant="standalone"
                        status={
                          metrics?.cpuUsage > 0.9
                            ? 'error'
                            : metrics?.cpuUsage > 0.7
                            ? 'in-progress'
                            : 'success'
                        }
                        description={`${((metrics?.cpuUsage || 0) * 100).toFixed(1)}%`}
                      />
                    </Box>
                    <Box>
                      <Box fontSize="body-s" color="text-status-inactive">
                        内存使用率
                      </Box>
                      <ProgressBar
                        value={(metrics?.memoryUsage || 0) * 100}
                        variant="standalone"
                        status={
                          metrics?.memoryUsage > 0.9
                            ? 'error'
                            : metrics?.memoryUsage > 0.7
                            ? 'in-progress'
                            : 'success'
                        }
                        description={`${((metrics?.memoryUsage || 0) * 100).toFixed(1)}%`}
                      />
                    </Box>
                  </ColumnLayout>
                </Container>
              </>
            )}
          </SpaceBetween>
        </ContentLayout>
      }
      breadcrumbs={
        <BreadcrumbGroup
          items={[
            { text: '首页', href: '/' },
            { text: '流处理', href: '/streaming' },
            { text: '监控仪表板', href: '/streaming/monitoring' },
          ]}
        />
      }
      navigationHide
      toolsHide
    />
  );
}
