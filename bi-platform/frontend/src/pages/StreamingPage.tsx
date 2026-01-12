/**
 * 流处理管理页面
 * 提供流作业的创建、编辑、监控功能
 */

import React, { useState, useCallback, useEffect } from 'react';
import {
  AppLayout,
  ContentLayout,
  SpaceBetween,
  Wizard,
  Container,
  Header,
  FormField,
  Input,
  Textarea,
  Alert,
  Box,
  Button,
  Tabs,
  BreadcrumbGroup,
  SideNavigation,
  Badge,
  StatusIndicator,
  ColumnLayout,
  KeyValuePairs,
  ProgressBar,
} from '@cloudscape-design/components';
import type { WizardProps, SideNavigationProps } from '@cloudscape-design/components';
import StreamJobList from '@/components/streaming/StreamJobList';
import StreamSourceConfig from '@/components/streaming/StreamSourceConfig';
import StreamSinkConfig from '@/components/streaming/StreamSinkConfig';
import StreamProcessorConfig from '@/components/streaming/StreamProcessorConfig';
import StreamWindowConfig from '@/components/streaming/StreamWindowConfig';
import StreamMetricsCards from '@/components/streaming/StreamMetricsCards';
import StreamThroughputChart from '@/components/streaming/StreamThroughputChart';
import StreamLatencyChart from '@/components/streaming/StreamLatencyChart';
import StreamBackpressureIndicator from '@/components/streaming/StreamBackpressureIndicator';
import StreamCheckpointTimeline from '@/components/streaming/StreamCheckpointTimeline';
import type {
  StreamJob,
  StreamSourceConfig as SourceConfig,
  StreamSinkConfig as SinkConfig,
  ProcessorConfig,
  WindowAggregateConfig,
  StreamJobConfig,
  CreateStreamJobRequest,
  StreamJobStatus,
} from '@/types';
import type {
  ThroughputDataPoint,
  LatencyDataPoint,
  BackpressureDataPoint,
  CheckpointInfo,
  BackpressureLevel,
} from '@/components/streaming/types';
import { streamJobService } from '@/services/streamJob.service';
import { getStreamJobStatusInfo, getStreamJobHealthInfo } from '@/types/streaming';

type ViewMode = 'list' | 'create' | 'edit' | 'detail';

// 将数值背压转换为背压级别
function getBackpressureLevelFromValue(value: number | undefined): BackpressureLevel {
  if (value === undefined || value === 0) return 'none';
  if (value < 0.3) return 'low';
  if (value < 0.6) return 'medium';
  if (value < 0.8) return 'high';
  return 'critical';
}

// 默认作业配置
const DEFAULT_JOB_CONFIG: StreamJobConfig = {
  parallelism: 1,
  checkpointInterval: 60,
  checkpointTimeout: 300,
  maxConcurrentCheckpoints: 1,
  restartStrategy: {
    type: 'fixed-delay',
    attempts: 3,
    delay: 10,
  },
};

// 默认源配置
const DEFAULT_SOURCE_CONFIG: SourceConfig = {
  type: 'kafka',
  bootstrapServers: 'localhost:9092',
  topic: '',
  consumerGroup: 'insightflow-consumer',
  offsetReset: 'latest',
};

// 默认目标配置
const DEFAULT_SINK_CONFIG: SinkConfig = {
  type: 'clickhouse',
  host: 'localhost',
  port: 8123,
  database: 'default',
  table: '',
  batch: {
    size: 1000,
    interval: 1000,
  },
};

export default function StreamingPage() {
  // 视图状态
  const [viewMode, setViewMode] = useState<ViewMode>('list');
  const [selectedJob, setSelectedJob] = useState<StreamJob | null>(null);

  // 列表状态
  const [jobs, setJobs] = useState<StreamJob[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<Error | null>(null);
  const [page, setPage] = useState(1);
  const [total, setTotal] = useState(0);
  const [actionLoading, setActionLoading] = useState<string | null>(null);

  // 编辑状态
  const [activeWizardStep, setActiveWizardStep] = useState(0);
  const [jobName, setJobName] = useState('');
  const [jobDescription, setJobDescription] = useState('');
  const [sourceConfig, setSourceConfig] = useState<SourceConfig>(DEFAULT_SOURCE_CONFIG);
  const [sinkConfig, setSinkConfig] = useState<SinkConfig>(DEFAULT_SINK_CONFIG);
  const [processors, setProcessors] = useState<ProcessorConfig[]>([]);
  const [windowConfig, setWindowConfig] = useState<WindowAggregateConfig | undefined>(undefined);
  const [jobConfig, setJobConfig] = useState<StreamJobConfig>(DEFAULT_JOB_CONFIG);
  const [saving, setSaving] = useState(false);
  const [saveError, setSaveError] = useState<string | null>(null);

  // 详情页面数据状态
  const [throughputData, setThroughputData] = useState<ThroughputDataPoint[]>([]);
  const [latencyData, setLatencyData] = useState<LatencyDataPoint[]>([]);
  const [backpressureData, setBackpressureData] = useState<BackpressureDataPoint[]>([]);
  const [checkpointData, setCheckpointData] = useState<CheckpointInfo[]>([]);
  const [detailLoading, setDetailLoading] = useState(false);

  // 加载作业列表
  const loadJobs = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const response = await streamJobService.list({ page, pageSize: 12 });
      setJobs(response.items);
      setTotal(response.total);
    } catch (err) {
      setError(err instanceof Error ? err : new Error('加载失败'));
    } finally {
      setLoading(false);
    }
  }, [page]);

  useEffect(() => {
    loadJobs();
  }, [loadJobs]);

  // 重置编辑状态
  const resetEditState = () => {
    setActiveWizardStep(0);
    setJobName('');
    setJobDescription('');
    setSourceConfig(DEFAULT_SOURCE_CONFIG);
    setSinkConfig(DEFAULT_SINK_CONFIG);
    setProcessors([]);
    setWindowConfig(undefined);
    setJobConfig(DEFAULT_JOB_CONFIG);
    setSaveError(null);
  };

  // 创建作业
  const handleCreate = () => {
    resetEditState();
    setViewMode('create');
  };

  // 编辑作业
  const handleEdit = (job: StreamJob) => {
    setSelectedJob(job);
    setJobName(job.name);
    setJobDescription(job.description || '');
    setSourceConfig(job.source);
    setSinkConfig(job.sink);
    setProcessors(job.processors || []);
    setWindowConfig(job.windowAggregate);
    setJobConfig(job.config || DEFAULT_JOB_CONFIG);
    setActiveWizardStep(0);
    setSaveError(null);
    setViewMode('edit');
  };

  // 加载详情页面所需的监控数据
  const loadDetailData = useCallback(async (jobId: string) => {
    setDetailLoading(true);
    try {
      const [checkpointsRes] = await Promise.allSettled([
        streamJobService.getCheckpoints(jobId, { limit: 20 }),
      ]);

      // 设置检查点数据（后端返回的检查点数据结构较简单，需要补充模拟数据）
      if (checkpointsRes.status === 'fulfilled') {
        const checkpoints: CheckpointInfo[] = checkpointsRes.value.map((cp, index) => ({
          id: cp.id,
          timestamp: cp.timestamp,
          status: 'completed' as CheckpointInfo['status'],
          duration: Math.floor(Math.random() * 5000),
          size: Math.floor(Math.random() * 10000000),
          alignmentDuration: Math.floor(Math.random() * 1000),
          triggerType: 'periodic' as CheckpointInfo['triggerType'],
        }));
        setCheckpointData(checkpoints);
      } else {
        // 生成模拟的检查点数据
        const now = Date.now();
        const mockCheckpoints: CheckpointInfo[] = Array.from({ length: 10 }, (_, i) => ({
          id: `cp-${i}`,
          timestamp: new Date(now - (10 - i) * 60000).toISOString(),
          status: Math.random() > 0.1 ? 'completed' : 'failed',
          duration: Math.floor(Math.random() * 5000),
          size: Math.floor(Math.random() * 10000000),
          alignmentDuration: Math.floor(Math.random() * 1000),
          triggerType: 'periodic' as CheckpointInfo['triggerType'],
        }));
        setCheckpointData(mockCheckpoints);
      }

      // 生成模拟的吞吐量数据（实际项目中应从 getMetricsHistory 获取）
      const now = Date.now();
      const mockThroughput: ThroughputDataPoint[] = Array.from({ length: 60 }, (_, i) => ({
        timestamp: new Date(now - (60 - i) * 1000).toISOString(),
        messagesPerSecond: Math.random() * 10000 + 5000,
        bytesPerSecond: Math.random() * 10000000 + 5000000,
        recordsProcessed: Math.floor(Math.random() * 100000),
      }));
      setThroughputData(mockThroughput);

      // 生成模拟的延迟数据
      const mockLatency: LatencyDataPoint[] = Array.from({ length: 60 }, (_, i) => ({
        timestamp: new Date(now - (60 - i) * 1000).toISOString(),
        p50: Math.random() * 40 + 8,
        p90: Math.random() * 80 + 30,
        p99: Math.random() * 120 + 50,
        avg: Math.random() * 50 + 10,
        max: Math.random() * 200 + 80,
      }));
      setLatencyData(mockLatency);

      // 生成模拟的背压数据
      const levels: BackpressureLevel[] = ['none', 'low', 'medium', 'high', 'critical'];
      const mockBackpressure: BackpressureDataPoint[] = Array.from({ length: 60 }, (_, i) => ({
        timestamp: new Date(now - (60 - i) * 1000).toISOString(),
        level: levels[Math.floor(Math.random() * 3)] as BackpressureLevel,
        bufferUsagePercent: Math.random() * 60,
        pendingRecords: Math.floor(Math.random() * 10000),
        blockedTime: Math.floor(Math.random() * 100),
      }));
      setBackpressureData(mockBackpressure);
    } catch (err) {
      console.error('加载详情数据失败', err);
    } finally {
      setDetailLoading(false);
    }
  }, []);

  // 查看详情
  const handleViewDetail = (job: StreamJob) => {
    setSelectedJob(job);
    setViewMode('detail');
    loadDetailData(job.id);
  };

  // 保存作业
  const handleSave = async () => {
    setSaving(true);
    setSaveError(null);

    try {
      const request: CreateStreamJobRequest = {
        name: jobName,
        description: jobDescription || undefined,
        source: sourceConfig,
        processors: processors.length > 0 ? processors : undefined,
        windowAggregate: windowConfig,
        sink: sinkConfig,
        config: jobConfig,
      };

      if (viewMode === 'edit' && selectedJob) {
        await streamJobService.update(selectedJob.id, request);
      } else {
        await streamJobService.create(request);
      }

      setViewMode('list');
      loadJobs();
    } catch (err) {
      setSaveError(err instanceof Error ? err.message : '保存失败');
    } finally {
      setSaving(false);
    }
  };

  // 作业操作
  const handleJobAction = async (
    job: StreamJob,
    action: 'start' | 'stop' | 'pause' | 'resume' | 'delete'
  ) => {
    setActionLoading(job.id);
    try {
      switch (action) {
        case 'start':
          await streamJobService.start(job.id);
          break;
        case 'stop':
          await streamJobService.stop(job.id);
          break;
        case 'pause':
          await streamJobService.pause(job.id);
          break;
        case 'resume':
          await streamJobService.resume(job.id);
          break;
        case 'delete':
          await streamJobService.delete(job.id);
          break;
      }
      loadJobs();
    } catch (err) {
      console.error(`作业操作失败: ${action}`, err);
    } finally {
      setActionLoading(null);
    }
  };

  // 向导步骤
  const wizardSteps: WizardProps.Step[] = [
    {
      title: '基本信息',
      description: '设置作业名称和描述',
      content: (
        <Container header={<Header variant="h2">基本信息</Header>}>
          <SpaceBetween size="l">
            <FormField label="作业名称" description="为您的流作业取一个有意义的名称">
              <Input
                value={jobName}
                onChange={({ detail }) => setJobName(detail.value)}
                placeholder="例如: 实时订单聚合"
              />
            </FormField>
            <FormField label="描述" description="可选，描述作业的用途">
              <Textarea
                value={jobDescription}
                onChange={({ detail }) => setJobDescription(detail.value)}
                placeholder="描述此流作业的功能和用途..."
                rows={3}
              />
            </FormField>
          </SpaceBetween>
        </Container>
      ),
    },
    {
      title: '数据源',
      description: '配置流数据输入源',
      content: (
        <StreamSourceConfig
          value={sourceConfig}
          onChange={setSourceConfig}
          onTest={async (config) => {
            // 测试源连接
            try {
              const result = await streamJobService.testSourceConnection({ source: config });
              return result;
            } catch (err) {
              return {
                success: false,
                message: err instanceof Error ? err.message : '连接测试失败',
              };
            }
          }}
        />
      ),
    },
    {
      title: '数据处理',
      description: '配置数据处理管道',
      content: (
        <SpaceBetween size="l">
          <StreamProcessorConfig value={processors} onChange={setProcessors} />
          <StreamWindowConfig value={windowConfig} onChange={setWindowConfig} />
        </SpaceBetween>
      ),
      isOptional: true,
    },
    {
      title: '数据目标',
      description: '配置数据输出目标',
      content: (
        <StreamSinkConfig
          value={sinkConfig}
          onChange={setSinkConfig}
          onTest={async (config) => {
            try {
              const result = await streamJobService.testSinkConnection({ sink: config });
              return result;
            } catch (err) {
              return {
                success: false,
                message: err instanceof Error ? err.message : '连接测试失败',
              };
            }
          }}
        />
      ),
    },
    {
      title: '运行配置',
      description: '配置作业运行参数',
      content: (
        <Container header={<Header variant="h2">运行配置</Header>}>
          <SpaceBetween size="l">
            <ColumnLayout columns={2}>
              <FormField label="并行度" description="作业的并行执行单元数">
                <Input
                  value={String(jobConfig.parallelism || 1)}
                  onChange={({ detail }) =>
                    setJobConfig({
                      ...jobConfig,
                      parallelism: parseInt(detail.value) || 1,
                    })
                  }
                  type="number"
                />
              </FormField>
              <FormField label="检查点间隔 (秒)" description="状态快照的触发间隔">
                <Input
                  value={String(jobConfig.checkpointInterval || 60)}
                  onChange={({ detail }) =>
                    setJobConfig({
                      ...jobConfig,
                      checkpointInterval: parseInt(detail.value) || 60,
                    })
                  }
                  type="number"
                />
              </FormField>
            </ColumnLayout>

            <ColumnLayout columns={2}>
              <FormField label="检查点超时 (秒)">
                <Input
                  value={String(jobConfig.checkpointTimeout || 300)}
                  onChange={({ detail }) =>
                    setJobConfig({
                      ...jobConfig,
                      checkpointTimeout: parseInt(detail.value) || 300,
                    })
                  }
                  type="number"
                />
              </FormField>
              <FormField label="最大并发检查点">
                <Input
                  value={String(jobConfig.maxConcurrentCheckpoints || 1)}
                  onChange={({ detail }) =>
                    setJobConfig({
                      ...jobConfig,
                      maxConcurrentCheckpoints: parseInt(detail.value) || 1,
                    })
                  }
                  type="number"
                />
              </FormField>
            </ColumnLayout>

            <Header variant="h3">重启策略</Header>
            <ColumnLayout columns={3}>
              <FormField label="策略类型">
                <Input
                  value={jobConfig.restartStrategy?.type || 'fixed-delay'}
                  onChange={({ detail }) =>
                    setJobConfig({
                      ...jobConfig,
                      restartStrategy: {
                        ...jobConfig.restartStrategy,
                        type: detail.value as 'fixed-delay' | 'failure-rate' | 'exponential-delay' | 'none',
                      },
                    })
                  }
                />
              </FormField>
              <FormField label="重启次数">
                <Input
                  value={String(jobConfig.restartStrategy?.attempts || 3)}
                  onChange={({ detail }) =>
                    setJobConfig({
                      ...jobConfig,
                      restartStrategy: {
                        ...jobConfig.restartStrategy,
                        type: jobConfig.restartStrategy?.type || 'fixed-delay',
                        attempts: parseInt(detail.value) || 3,
                      },
                    })
                  }
                  type="number"
                />
              </FormField>
              <FormField label="重启延迟 (秒)">
                <Input
                  value={String(jobConfig.restartStrategy?.delay || 10)}
                  onChange={({ detail }) =>
                    setJobConfig({
                      ...jobConfig,
                      restartStrategy: {
                        ...jobConfig.restartStrategy,
                        type: jobConfig.restartStrategy?.type || 'fixed-delay',
                        delay: parseInt(detail.value) || 10,
                      },
                    })
                  }
                  type="number"
                />
              </FormField>
            </ColumnLayout>
          </SpaceBetween>
        </Container>
      ),
    },
    {
      title: '确认',
      description: '检查配置并提交',
      content: (
        <SpaceBetween size="l">
          {saveError && (
            <Alert type="error" header="保存失败">
              {saveError}
            </Alert>
          )}

          <Container header={<Header variant="h2">配置摘要</Header>}>
            <KeyValuePairs
              columns={2}
              items={[
                { label: '作业名称', value: jobName },
                { label: '描述', value: jobDescription || '无' },
                { label: '数据源类型', value: sourceConfig.type },
                { label: '目标类型', value: sinkConfig.type },
                { label: '处理器数量', value: String(processors.length) },
                { label: '窗口聚合', value: windowConfig?.enabled ? '已启用' : '未启用' },
                { label: '并行度', value: String(jobConfig.parallelism || 1) },
                {
                  label: '检查点间隔',
                  value: `${jobConfig.checkpointInterval || 60} 秒`,
                },
              ]}
            />
          </Container>

          <Alert type="info">
            提交后，作业将处于草稿状态。您可以在作业列表中启动它。
          </Alert>
        </SpaceBetween>
      ),
    },
  ];

  // 渲染作业详情
  const renderJobDetail = () => {
    if (!selectedJob) return null;

    const statusInfo = getStreamJobStatusInfo(selectedJob.status);
    const healthInfo = getStreamJobHealthInfo(selectedJob.health);

    return (
      <ContentLayout
        header={
          <Header
            variant="h1"
            actions={
              <SpaceBetween direction="horizontal" size="xs">
                <Button onClick={() => setViewMode('list')}>返回列表</Button>
                <Button onClick={() => handleEdit(selectedJob)}>编辑</Button>
                {selectedJob.status === 'running' ? (
                  <>
                    <Button onClick={() => handleJobAction(selectedJob, 'pause')}>暂停</Button>
                    <Button onClick={() => handleJobAction(selectedJob, 'stop')}>停止</Button>
                  </>
                ) : selectedJob.status === 'paused' ? (
                  <>
                    <Button onClick={() => handleJobAction(selectedJob, 'resume')}>恢复</Button>
                    <Button onClick={() => handleJobAction(selectedJob, 'stop')}>停止</Button>
                  </>
                ) : (
                  <Button variant="primary" onClick={() => handleJobAction(selectedJob, 'start')}>
                    启动
                  </Button>
                )}
              </SpaceBetween>
            }
          >
            <SpaceBetween direction="horizontal" size="xs">
              {selectedJob.name}
              <Badge color={statusInfo.color}>{statusInfo.label}</Badge>
              <Badge color={healthInfo.color}>{healthInfo.label}</Badge>
            </SpaceBetween>
          </Header>
        }
      >
        <SpaceBetween size="l">
          {/* 指标卡片 */}
          <StreamMetricsCards metrics={selectedJob.metrics as any} />

          {/* 图表 */}
          <Tabs
            tabs={[
              {
                id: 'throughput',
                label: '吞吐量',
                content: (
                  <StreamThroughputChart
                    data={throughputData}
                    height={350}
                    loading={detailLoading}
                  />
                ),
              },
              {
                id: 'latency',
                label: '延迟',
                content: (
                  <StreamLatencyChart
                    data={latencyData}
                    height={350}
                    loading={detailLoading}
                  />
                ),
              },
              {
                id: 'backpressure',
                label: '背压',
                content: (
                  <StreamBackpressureIndicator
                    data={backpressureData}
                    currentLevel={getBackpressureLevelFromValue(selectedJob.metrics?.backpressure)}
                    bufferUsage={selectedJob.metrics?.backpressure || 0}
                  />
                ),
              },
              {
                id: 'checkpoints',
                label: '检查点',
                content: <StreamCheckpointTimeline checkpoints={checkpointData} />,
              },
            ]}
          />

          {/* 配置详情 */}
          <Container header={<Header variant="h2">配置详情</Header>}>
            <Tabs
              tabs={[
                {
                  id: 'source',
                  label: '数据源',
                  content: (
                    <StreamSourceConfig value={selectedJob.source} onChange={() => {}} readOnly />
                  ),
                },
                {
                  id: 'processors',
                  label: '处理器',
                  content: (
                    <StreamProcessorConfig
                      value={selectedJob.processors || []}
                      onChange={() => {}}
                      readOnly
                    />
                  ),
                },
                {
                  id: 'window',
                  label: '窗口聚合',
                  content: (
                    <StreamWindowConfig
                      value={selectedJob.windowAggregate}
                      onChange={() => {}}
                      readOnly
                    />
                  ),
                },
                {
                  id: 'sink',
                  label: '目标',
                  content: (
                    <StreamSinkConfig value={selectedJob.sink} onChange={() => {}} readOnly />
                  ),
                },
              ]}
            />
          </Container>
        </SpaceBetween>
      </ContentLayout>
    );
  };

  // 渲染主内容
  const renderContent = () => {
    switch (viewMode) {
      case 'list':
        return (
          <StreamJobList
            jobs={jobs}
            loading={loading}
            error={error}
            total={total}
            page={page}
            pageSize={12}
            onPageChange={setPage}
            onCreate={handleCreate}
            onEdit={handleEdit}
            onStart={(job) => handleJobAction(job, 'start')}
            onStop={(job) => handleJobAction(job, 'stop')}
            onPause={(job) => handleJobAction(job, 'pause')}
            onResume={(job) => handleJobAction(job, 'resume')}
            onDelete={(job) => handleJobAction(job, 'delete')}
            onViewMetrics={handleViewDetail}
            onRefresh={loadJobs}
            actionLoading={actionLoading}
          />
        );

      case 'create':
      case 'edit':
        return (
          <Wizard
            i18nStrings={{
              stepNumberLabel: (stepNumber) => `步骤 ${stepNumber}`,
              collapsedStepsLabel: (stepNumber, stepsCount) =>
                `步骤 ${stepNumber}，共 ${stepsCount} 步`,
              skipToButtonLabel: (step) => `跳至 ${step.title}`,
              navigationAriaLabel: '步骤',
              cancelButton: '取消',
              previousButton: '上一步',
              nextButton: '下一步',
              submitButton: viewMode === 'edit' ? '保存更改' : '创建作业',
              optional: '可选',
            }}
            onNavigate={({ detail }) => setActiveWizardStep(detail.requestedStepIndex)}
            onCancel={() => setViewMode('list')}
            onSubmit={handleSave}
            activeStepIndex={activeWizardStep}
            steps={wizardSteps}
            isLoadingNextStep={saving}
          />
        );

      case 'detail':
        return renderJobDetail();

      default:
        return null;
    }
  };

  return (
    <AppLayout
      contentType="default"
      content={renderContent()}
      breadcrumbs={
        <BreadcrumbGroup
          items={[
            { text: '首页', href: '/' },
            { text: '流处理', href: '/streaming' },
            ...(viewMode === 'create'
              ? [{ text: '创建作业', href: '#' }]
              : viewMode === 'edit' && selectedJob
              ? [{ text: selectedJob.name, href: '#' }, { text: '编辑', href: '#' }]
              : viewMode === 'detail' && selectedJob
              ? [{ text: selectedJob.name, href: '#' }]
              : []),
          ]}
        />
      }
      navigationHide
      toolsHide
    />
  );
}
