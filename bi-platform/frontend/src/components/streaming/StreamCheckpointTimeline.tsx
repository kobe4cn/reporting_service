/**
 * 流检查点时间线组件
 * 展示检查点历史和状态
 */

import React, { useMemo } from 'react';
import {
  Box,
  SpaceBetween,
  StatusIndicator,
  Button,
  Popover,
  ExpandableSection,
} from '@cloudscape-design/components';
import { useUIStore } from '@/stores';
import { formatDateTime, formatDuration, formatFileSize } from '@/utils';
import type { StreamCheckpointTimelineProps, CheckpointInfo, CheckpointStatus } from './types';

// 检查点状态配置
const CHECKPOINT_STATUS_CONFIG: Record<
  CheckpointStatus,
  { label: string; type: 'success' | 'warning' | 'error' | 'info' | 'loading'; color: string }
> = {
  completed: { label: '已完成', type: 'success', color: '#037f0c' },
  in_progress: { label: '进行中', type: 'loading', color: '#0972d3' },
  failed: { label: '失败', type: 'error', color: '#d91515' },
  cancelled: { label: '已取消', type: 'warning', color: '#f59e0b' },
};

// 触发类型配置
const TRIGGER_TYPE_CONFIG: Record<string, { label: string; icon: string }> = {
  periodic: { label: '周期触发', icon: 'schedule' },
  manual: { label: '手动触发', icon: 'touch' },
  savepoint: { label: '保存点', icon: 'bookmark' },
};

/**
 * 单个检查点项组件
 */
interface CheckpointItemProps {
  checkpoint: CheckpointInfo;
  isFirst: boolean;
  isLast: boolean;
  showDetails: boolean;
  onClick?: (checkpoint: CheckpointInfo) => void;
  theme: 'light' | 'dark';
}

function CheckpointItem({
  checkpoint,
  isFirst,
  isLast,
  showDetails,
  onClick,
  theme,
}: CheckpointItemProps) {
  const isDark = theme === 'dark';
  const statusConfig = CHECKPOINT_STATUS_CONFIG[checkpoint.status];
  const triggerConfig = TRIGGER_TYPE_CONFIG[checkpoint.triggerType] || {
    label: '未知',
    icon: 'question',
  };

  const detailContent = (
    <SpaceBetween size="xs">
      <div>
        <Box fontSize="body-s" color="text-status-inactive">
          检查点 ID
        </Box>
        <Box fontSize="body-s" fontWeight="bold">
          {checkpoint.id}
        </Box>
      </div>
      <div>
        <Box fontSize="body-s" color="text-status-inactive">
          触发时间
        </Box>
        <Box fontSize="body-s">
          {formatDateTime(checkpoint.timestamp)}
        </Box>
      </div>
      <div>
        <Box fontSize="body-s" color="text-status-inactive">
          持续时间
        </Box>
        <Box fontSize="body-s">
          {formatDuration(checkpoint.duration)}
        </Box>
      </div>
      <div>
        <Box fontSize="body-s" color="text-status-inactive">
          对齐时间
        </Box>
        <Box fontSize="body-s">
          {formatDuration(checkpoint.alignmentDuration)}
        </Box>
      </div>
      <div>
        <Box fontSize="body-s" color="text-status-inactive">
          检查点大小
        </Box>
        <Box fontSize="body-s">
          {formatFileSize(checkpoint.size)}
        </Box>
      </div>
      <div>
        <Box fontSize="body-s" color="text-status-inactive">
          触发类型
        </Box>
        <Box fontSize="body-s">
          {triggerConfig.label}
        </Box>
      </div>
      {checkpoint.errorMessage && (
        <div>
          <Box fontSize="body-s" color="text-status-error">
            错误信息
          </Box>
          <Box fontSize="body-s" color="text-status-error">
            {checkpoint.errorMessage}
          </Box>
        </div>
      )}
    </SpaceBetween>
  );

  return (
    <div
      style={{
        display: 'flex',
        alignItems: 'flex-start',
        position: 'relative',
        paddingLeft: '24px',
        paddingBottom: isLast ? 0 : '16px',
        cursor: onClick ? 'pointer' : 'default',
      }}
      onClick={() => onClick?.(checkpoint)}
    >
      {/* 时间线 */}
      <div
        style={{
          position: 'absolute',
          left: '6px',
          top: 0,
          bottom: 0,
          width: '2px',
          backgroundColor: isLast ? 'transparent' : isDark ? '#354150' : '#e9ebed',
        }}
      />

      {/* 节点 */}
      <div
        style={{
          position: 'absolute',
          left: 0,
          top: '2px',
          width: '14px',
          height: '14px',
          borderRadius: '50%',
          backgroundColor: statusConfig.color,
          border: `2px solid ${isDark ? '#192534' : '#ffffff'}`,
          boxShadow: `0 0 0 2px ${statusConfig.color}40`,
        }}
      />

      {/* 内容 */}
      <div style={{ flex: 1 }}>
        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
            flexWrap: 'wrap',
            gap: '8px',
          }}
        >
          <SpaceBetween direction="horizontal" size="xs">
            <StatusIndicator type={statusConfig.type}>
              {statusConfig.label}
            </StatusIndicator>
            <Box fontSize="body-s" color="text-body-secondary">
              {triggerConfig.label}
            </Box>
          </SpaceBetween>

          <Box fontSize="body-s" color="text-body-secondary">
            {formatDateTime(checkpoint.timestamp, 'MM-dd HH:mm:ss')}
          </Box>
        </div>

        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            gap: '16px',
            marginTop: '4px',
            flexWrap: 'wrap',
          }}
        >
          <Box fontSize="body-s">
            耗时: <strong>{formatDuration(checkpoint.duration)}</strong>
          </Box>
          <Box fontSize="body-s">
            大小: <strong>{formatFileSize(checkpoint.size)}</strong>
          </Box>
          {checkpoint.status === 'failed' && (
            <Box fontSize="body-s" color="text-status-error">
              {checkpoint.errorMessage || '未知错误'}
            </Box>
          )}
        </div>

        {showDetails && (
          <div style={{ marginTop: '8px' }}>
            <Popover
              triggerType="text"
              content={detailContent}
              header="检查点详情"
              position="right"
            >
              <Button variant="inline-link" iconName="external">
                查看详情
              </Button>
            </Popover>
          </div>
        )}
      </div>
    </div>
  );
}

/**
 * 流检查点时间线
 */
export function StreamCheckpointTimeline({
  checkpoints,
  maxItems = 10,
  showDetails = true,
  onCheckpointClick,
  theme: themeProp,
}: StreamCheckpointTimelineProps) {
  const { resolvedTheme } = useUIStore();
  const theme = themeProp || resolvedTheme;
  const isDark = theme === 'dark';

  // 排序并限制数量
  const sortedCheckpoints = useMemo(() => {
    return [...checkpoints]
      .sort((a, b) => new Date(b.timestamp).getTime() - new Date(a.timestamp).getTime())
      .slice(0, maxItems);
  }, [checkpoints, maxItems]);

  // 统计信息
  const stats = useMemo(() => {
    const completed = checkpoints.filter((c) => c.status === 'completed').length;
    const failed = checkpoints.filter((c) => c.status === 'failed').length;
    const avgDuration =
      checkpoints.length > 0
        ? checkpoints.reduce((sum, c) => sum + c.duration, 0) / checkpoints.length
        : 0;
    const lastCheckpoint = sortedCheckpoints[0];

    return { completed, failed, avgDuration, lastCheckpoint };
  }, [checkpoints, sortedCheckpoints]);

  if (checkpoints.length === 0) {
    return (
      <Box
        textAlign="center"
        padding="l"
        color="text-body-secondary"
      >
        暂无检查点记录
      </Box>
    );
  }

  return (
    <SpaceBetween size="m">
      {/* 统计摘要 */}
      <div
        style={{
          display: 'flex',
          gap: '24px',
          flexWrap: 'wrap',
          padding: '12px 16px',
          backgroundColor: isDark ? '#192534' : '#f4f4f4',
          borderRadius: '8px',
        }}
      >
        <Box>
          <Box fontSize="body-s" color="text-status-inactive">
            总检查点数
          </Box>
          <Box fontSize="heading-m" fontWeight="bold">
            {checkpoints.length}
          </Box>
        </Box>
        <Box>
          <Box fontSize="body-s" color="text-status-inactive">
            成功 / 失败
          </Box>
          <Box fontSize="heading-m" fontWeight="bold">
            <span style={{ color: '#037f0c' }}>{stats.completed}</span>
            {' / '}
            <span style={{ color: stats.failed > 0 ? '#d91515' : undefined }}>
              {stats.failed}
            </span>
          </Box>
        </Box>
        <Box>
          <Box fontSize="body-s" color="text-status-inactive">
            平均耗时
          </Box>
          <Box fontSize="heading-m" fontWeight="bold">
            {formatDuration(stats.avgDuration)}
          </Box>
        </Box>
        {stats.lastCheckpoint && (
          <Box>
            <Box fontSize="body-s" color="text-status-inactive">
              上次检查点
            </Box>
            <Box fontSize="heading-m" fontWeight="bold">
              {formatDateTime(stats.lastCheckpoint.timestamp, 'HH:mm:ss')}
            </Box>
          </Box>
        )}
      </div>

      {/* 时间线 */}
      <div
        style={{
          padding: '16px',
          backgroundColor: isDark ? '#192534' : '#ffffff',
          borderRadius: '8px',
          border: `1px solid ${isDark ? '#354150' : '#e9ebed'}`,
        }}
      >
        <Box fontSize="heading-s" fontWeight="bold" padding={{ bottom: 'm' }}>
          检查点历史
        </Box>

        {sortedCheckpoints.map((checkpoint, index) => (
          <CheckpointItem
            key={checkpoint.id}
            checkpoint={checkpoint}
            isFirst={index === 0}
            isLast={index === sortedCheckpoints.length - 1}
            showDetails={showDetails}
            onClick={onCheckpointClick}
            theme={theme}
          />
        ))}

        {checkpoints.length > maxItems && (
          <Box textAlign="center" padding={{ top: 'm' }}>
            <Box fontSize="body-s" color="text-body-secondary">
              还有 {checkpoints.length - maxItems} 个检查点未显示
            </Box>
          </Box>
        )}
      </div>
    </SpaceBetween>
  );
}

export default StreamCheckpointTimeline;
