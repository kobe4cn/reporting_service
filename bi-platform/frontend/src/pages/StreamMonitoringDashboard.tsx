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

// 模拟指标数据生成
function generateMockMetrics() {
  return {
    throughput: Math.random() * 10000 + 5000,
    throughputTrend: (Math.random() - 0.5) * 20,
    avgLatency: Math.random() * 50 + 10,
    latencyTrend: (Math.random() - 0.5) * 30,
    backpressure: ['none', 'low', 'medium', 'high', 'critical'][Math.floor(Math.random() * 5)] as any,
    bufferUsage: Math.random() * 0.8,
    totalLag: Math.floor(Math.random() * 10000),
    lagTrend: (Math.random() - 0.5) * 15,
    lastCheckpointDuration: Math.floor(Math.random() * 5000),
    checkpointFailureRate: Math.random() * 0.1,
    errorRate: Math.random() * 0.03,
    errorCount: Math.floor(Math.random() * 100),
    uptime: Math.floor(Math.random() * 86400000),
    cpuUsage: Math.random() * 0.8,
    memoryUsage: Math.random() * 0.7,
    status: 'running' as const,
  };
}

// 模拟吞吐量数据
function generateThroughputData(points: number = 60) {
  const now = Date.now();
  return Array.from({ length: points }, (_, i) => ({
    timestamp: new Date(now - (points - i) * 1000).toISOString(),
    messagesPerSecond: Math.random() * 10000 + 5000,
    bytesPerSecond: Math.random() * 10000000 + 5000000,
    recordsProcessed: Math.floor(Math.random() * 100000),
  }));
}

// 模拟延迟数据
function generateLatencyData(points: number = 60) {
  const now = Date.now();
  return Array.from({ length: points }, (_, i) => ({
    timestamp: new Date(now - (points - i) * 1000).toISOString(),
    avgLatency: Math.random() * 50 + 10,
    p50Latency: Math.random() * 40 + 8,
    p95Latency: Math.random() * 80 + 30,
    p99Latency: Math.random() * 120 + 50,
    maxLatency: Math.random() * 200 + 80,
  }));
}

// 模拟检查点数据
function generateCheckpointData(count: number = 10) {
  const now = Date.now();
  return Array.from({ length: count }, (_, i) => ({
    id: `cp-${i}`,
    jobId: 'job-1',
    timestamp: new Date(now - (count - i) * 60000).toISOString(),
    duration: Math.floor(Math.random() * 5000),
    size: Math.floor(Math.random() * 10000000),
    status: Math.random() > 0.1 ? 'completed' : 'failed',
  }));
}

// 模拟错误日志数据
function generateErrorLogs(count: number = 20) {
  const errorTypes = [
    'Connection timeout',
    'Deserialization error',
    'Out of memory',
    'Kafka consumer lag',
    'Checkpoint failed',
    'Task manager lost',
  ];
  const now = Date.now();
  return Array.from({ length: count }, (_, i) => ({
    timestamp: new Date(now - Math.random() * 3600000).toISOString(),
    level: Math.random() > 0.7 ? 'error' : 'warning',
    message: errorTypes[Math.floor(Math.random() * errorTypes.length)],
    taskName: `task-${Math.floor(Math.random() * 10)}`,
    stackTrace: 'at com.example.StreamProcessor.process(StreamProcessor.java:123)',
  }));
}

// 模拟背压数据
function generateBackpressureData(points: number = 60): BackpressureDataPoint[] {
  const levels: BackpressureLevel[] = ['none', 'low', 'medium', 'high', 'critical'];
  const now = Date.now();
  return Array.from({ length: points }, (_, i) => ({
    timestamp: new Date(now - (points - i) * 1000).toISOString(),
    level: levels[Math.floor(Math.random() * 3)] as BackpressureLevel,
    bufferUsagePercent: Math.random() * 60,
    pendingRecords: Math.floor(Math.random() * 10000),
    blockedTime: Math.floor(Math.random() * 100),
  }));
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
        // 使用模拟数据
        const mockJobs = [
          {
            id: 'job-1',
            name: '实时订单处理',
            status: 'running' as const,
            health: 'healthy' as const,
            source: { type: 'kafka' as const, bootstrapServers: '', topic: '', consumerGroup: '', offsetReset: 'latest' as const },
            processors: [],
            sink: { type: 'clickhouse' as const, host: '', port: 8123, database: '', table: '' },
          },
          {
            id: 'job-2',
            name: '用户行为分析',
            status: 'running' as const,
            health: 'degraded' as const,
            source: { type: 'kafka' as const, bootstrapServers: '', topic: '', consumerGroup: '', offsetReset: 'latest' as const },
            processors: [],
            sink: { type: 'elasticsearch' as const, hosts: [], index: '' },
          },
        ] as unknown as StreamJob[];
        setJobs(mockJobs);
        if (!selectedJobId) {
          setSelectedJobId(mockJobs[0].id);
        }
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
      // 尝试从 API 获取数据
      const [metricsRes, checkpointRes] = await Promise.allSettled([
        streamJobService.getMetrics(selectedJobId),
        streamJobService.getCheckpoints(selectedJobId),
      ]);

      // 如果 API 失败，使用模拟数据
      setMetrics(metricsRes.status === 'fulfilled' ? metricsRes.value : generateMockMetrics());
      setThroughputData(generateThroughputData());
      setLatencyData(generateLatencyData());
      setBackpressureData(generateBackpressureData());
      setCheckpoints(
        checkpointRes.status === 'fulfilled' ? checkpointRes.value : generateCheckpointData()
      );
      setErrorLogs(generateErrorLogs());
    } catch (err) {
      // 使用模拟数据
      setMetrics(generateMockMetrics());
      setThroughputData(generateThroughputData());
      setLatencyData(generateLatencyData());
      setBackpressureData(generateBackpressureData());
      setCheckpoints(generateCheckpointData());
      setErrorLogs(generateErrorLogs());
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

// 需要导入 FormField
import { FormField } from '@cloudscape-design/components';
