/**
 * 流作业卡片组件
 * 展示单个流作业的状态和基本信息
 */

import React from 'react';
import {
  Box,
  Button,
  Container,
  SpaceBetween,
  StatusIndicator,
  Badge,
  ProgressBar,
  Popover,
  ButtonDropdown,
} from '@cloudscape-design/components';
import type {
  StreamJob,
  StreamJobStatus,
  StreamJobHealth,
} from '@/types';
import {
  getStreamJobStatusInfo,
  getStreamJobHealthInfo,
  STREAM_SOURCE_TYPES,
  STREAM_SINK_TYPES,
} from '@/types/streaming';

export interface StreamJobCardProps {
  job: StreamJob;
  onEdit?: (job: StreamJob) => void;
  onStart?: (job: StreamJob) => void;
  onStop?: (job: StreamJob) => void;
  onPause?: (job: StreamJob) => void;
  onResume?: (job: StreamJob) => void;
  onDelete?: (job: StreamJob) => void;
  onDuplicate?: (job: StreamJob) => void;
  onViewMetrics?: (job: StreamJob) => void;
  loading?: boolean;
}

/** 获取状态指示器类型 */
function getStatusIndicatorType(
  status: StreamJobStatus
): 'success' | 'info' | 'warning' | 'error' | 'stopped' | 'pending' | 'in-progress' {
  const typeMap: Record<
    StreamJobStatus,
    'success' | 'info' | 'warning' | 'error' | 'stopped' | 'pending' | 'in-progress'
  > = {
    draft: 'stopped',
    pending: 'pending',
    running: 'success',
    paused: 'info',
    stopped: 'stopped',
    failed: 'error',
    completed: 'success',
  };
  return typeMap[status];
}

/** 获取健康状态指示器类型 */
function getHealthIndicatorType(
  health: StreamJobHealth
): 'success' | 'info' | 'warning' | 'error' {
  const typeMap: Record<StreamJobHealth, 'success' | 'info' | 'warning' | 'error'> = {
    healthy: 'success',
    degraded: 'warning',
    unhealthy: 'error',
    unknown: 'info',
  };
  return typeMap[health];
}

/** 格式化数字 */
function formatNumber(num: number): string {
  if (num >= 1000000) {
    return `${(num / 1000000).toFixed(1)}M`;
  }
  if (num >= 1000) {
    return `${(num / 1000).toFixed(1)}K`;
  }
  return num.toString();
}

/** 格式化时间 */
function formatTime(dateStr: string | undefined): string {
  if (!dateStr) return '-';
  const date = new Date(dateStr);
  return date.toLocaleString('zh-CN', {
    month: '2-digit',
    day: '2-digit',
    hour: '2-digit',
    minute: '2-digit',
  });
}

export default function StreamJobCard({
  job,
  onEdit,
  onStart,
  onStop,
  onPause,
  onResume,
  onDelete,
  onDuplicate,
  onViewMetrics,
  loading = false,
}: StreamJobCardProps) {
  const statusInfo = getStreamJobStatusInfo(job.status);
  const healthInfo = getStreamJobHealthInfo(job.health);

  const sourceTypeInfo = STREAM_SOURCE_TYPES.find(
    (t) => t.type === job.source.type
  );
  const sinkTypeInfo = STREAM_SINK_TYPES.find(
    (t) => t.type === job.sink.type
  );

  const isRunning = job.status === 'running';
  const isPaused = job.status === 'paused';
  const canStart = ['draft', 'stopped', 'failed', 'completed'].includes(job.status);
  const canStop = ['running', 'paused', 'pending'].includes(job.status);
  const canPause = job.status === 'running';
  const canResume = job.status === 'paused';

  // 操作菜单项
  const actionItems = [
    {
      id: 'edit',
      text: '编辑',
      disabled: isRunning || isPaused,
    },
    {
      id: 'duplicate',
      text: '复制',
    },
    {
      id: 'metrics',
      text: '查看指标',
    },
    {
      id: 'divider-1',
      text: '-',
    },
    {
      id: 'delete',
      text: '删除',
      disabled: isRunning || isPaused,
    },
  ];

  const handleActionClick = (itemId: string) => {
    switch (itemId) {
      case 'edit':
        onEdit?.(job);
        break;
      case 'duplicate':
        onDuplicate?.(job);
        break;
      case 'metrics':
        onViewMetrics?.(job);
        break;
      case 'delete':
        onDelete?.(job);
        break;
    }
  };

  return (
    <Container
      header={
        <Box>
          <SpaceBetween direction="horizontal" size="xs" alignItems="center">
            <Box variant="h3">{job.name}</Box>
            <StatusIndicator type={getStatusIndicatorType(job.status)}>
              {statusInfo.label}
            </StatusIndicator>
          </SpaceBetween>
          {job.description && (
            <Box variant="small" color="text-body-secondary" margin={{ top: 'xxs' }}>
              {job.description}
            </Box>
          )}
        </Box>
      }
      footer={
        <SpaceBetween direction="horizontal" size="xs">
          {canStart && (
            <Button
              variant="primary"
              onClick={() => onStart?.(job)}
              loading={loading}
              iconName="caret-right-filled"
            >
              启动
            </Button>
          )}
          {canPause && (
            <Button
              onClick={() => onPause?.(job)}
              loading={loading}
              iconName="pause"
            >
              暂停
            </Button>
          )}
          {canResume && (
            <Button
              variant="primary"
              onClick={() => onResume?.(job)}
              loading={loading}
              iconName="caret-right-filled"
            >
              恢复
            </Button>
          )}
          {canStop && (
            <Button
              onClick={() => onStop?.(job)}
              loading={loading}
              iconName="close"
            >
              停止
            </Button>
          )}
          <ButtonDropdown
            items={actionItems}
            onItemClick={({ detail }) => handleActionClick(detail.id)}
          >
            更多
          </ButtonDropdown>
        </SpaceBetween>
      }
    >
      <SpaceBetween size="m">
        {/* 数据流向 */}
        <Box>
          <Box variant="awsui-key-label">数据流向</Box>
          <SpaceBetween direction="horizontal" size="xs" alignItems="center">
            <Badge color="blue">{sourceTypeInfo?.name || job.source.type}</Badge>
            <Box color="text-body-secondary">-&gt;</Box>
            {job.processors.length > 0 && (
              <>
                <Popover
                  position="top"
                  size="medium"
                  triggerType="text"
                  content={
                    <SpaceBetween size="xs">
                      {job.processors.map((p, idx) => (
                        <Box key={idx}>
                          {idx + 1}. {p.name} ({p.type})
                        </Box>
                      ))}
                    </SpaceBetween>
                  }
                >
                  <Badge color="grey">
                    {job.processors.length} 个处理器
                  </Badge>
                </Popover>
                <Box color="text-body-secondary">-&gt;</Box>
              </>
            )}
            {job.windowAggregate?.enabled && (
              <>
                <Badge color="green">
                  {job.windowAggregate.window.type === 'tumbling'
                    ? '滚动窗口'
                    : job.windowAggregate.window.type === 'sliding'
                    ? '滑动窗口'
                    : '会话窗口'}
                </Badge>
                <Box color="text-body-secondary">-&gt;</Box>
              </>
            )}
            <Badge color="blue">{sinkTypeInfo?.name || job.sink.type}</Badge>
          </SpaceBetween>
        </Box>

        {/* 运行指标 */}
        {job.metrics && (isRunning || isPaused) && (
          <Box>
            <Box variant="awsui-key-label">运行指标</Box>
            <SpaceBetween direction="horizontal" size="l">
              <Box>
                <Box variant="small" color="text-body-secondary">
                  输入消息
                </Box>
                <Box variant="h4">{formatNumber(job.metrics.messagesIn)}</Box>
              </Box>
              <Box>
                <Box variant="small" color="text-body-secondary">
                  输出消息
                </Box>
                <Box variant="h4">{formatNumber(job.metrics.messagesOut)}</Box>
              </Box>
              <Box>
                <Box variant="small" color="text-body-secondary">
                  吞吐量
                </Box>
                <Box variant="h4">{formatNumber(job.metrics.throughput)}/s</Box>
              </Box>
              <Box>
                <Box variant="small" color="text-body-secondary">
                  延迟
                </Box>
                <Box variant="h4">{job.metrics.latencyMs}ms</Box>
              </Box>
            </SpaceBetween>
          </Box>
        )}

        {/* 健康状态和背压 */}
        {(isRunning || isPaused) && (
          <SpaceBetween direction="horizontal" size="l">
            <Box>
              <Box variant="awsui-key-label">健康状态</Box>
              <StatusIndicator type={getHealthIndicatorType(job.health)}>
                {healthInfo.label}
              </StatusIndicator>
            </Box>
            {job.metrics?.backpressure !== undefined && (
              <Box>
                <Box variant="awsui-key-label">背压</Box>
                <ProgressBar
                  value={job.metrics.backpressure}
                  additionalInfo={`${job.metrics.backpressure}%`}
                  status={
                    job.metrics.backpressure > 80
                      ? 'error'
                      : job.metrics.backpressure > 50
                      ? 'in-progress'
                      : 'success'
                  }
                />
              </Box>
            )}
          </SpaceBetween>
        )}

        {/* 时间信息 */}
        <SpaceBetween direction="horizontal" size="l">
          <Box>
            <Box variant="small" color="text-body-secondary">
              创建时间
            </Box>
            <Box>{formatTime(job.createdAt)}</Box>
          </Box>
          {job.startedAt && (
            <Box>
              <Box variant="small" color="text-body-secondary">
                启动时间
              </Box>
              <Box>{formatTime(job.startedAt)}</Box>
            </Box>
          )}
          {job.stoppedAt && !isRunning && (
            <Box>
              <Box variant="small" color="text-body-secondary">
                停止时间
              </Box>
              <Box>{formatTime(job.stoppedAt)}</Box>
            </Box>
          )}
        </SpaceBetween>

        {/* 标签 */}
        {job.tags && job.tags.length > 0 && (
          <Box>
            <SpaceBetween direction="horizontal" size="xs">
              {job.tags.map((tag) => (
                <Badge key={tag} color="grey">
                  {tag}
                </Badge>
              ))}
            </SpaceBetween>
          </Box>
        )}
      </SpaceBetween>
    </Container>
  );
}
