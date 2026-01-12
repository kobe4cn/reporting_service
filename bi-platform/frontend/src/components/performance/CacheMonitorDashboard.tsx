/**
 * 缓存监控仪表板组件
 * 展示缓存命中率、容量使用和性能指标
 */

import React, { useMemo } from 'react';
import {
  Container,
  Header,
  SpaceBetween,
  ColumnLayout,
  Box,
  ProgressBar,
  StatusIndicator,
  Table,
  Button,
  Badge,
  PieChart,
  LineChart,
  BarChart,
} from '@cloudscape-design/components';

// 缓存层级类型
export interface CacheLayer {
  name: string;
  type: 'memory' | 'redis' | 'disk';
  maxSize: number;
  usedSize: number;
  hitCount: number;
  missCount: number;
  evictionCount: number;
  avgLatencyMs: number;
  status: 'healthy' | 'degraded' | 'unavailable';
}

// 缓存条目
export interface CacheEntry {
  key: string;
  size: number;
  hits: number;
  lastAccess: string;
  ttl?: number;
  tags?: string[];
}

// 时间序列数据点
export interface TimeSeriesPoint {
  timestamp: string;
  value: number;
}

export interface CacheMonitorDashboardProps {
  /** 缓存层级数据 */
  layers: CacheLayer[];
  /** 命中率历史数据 */
  hitRateHistory?: TimeSeriesPoint[];
  /** 延迟历史数据 */
  latencyHistory?: TimeSeriesPoint[];
  /** 热门缓存条目 */
  topEntries?: CacheEntry[];
  /** 是否加载中 */
  loading?: boolean;
  /** 刷新回调 */
  onRefresh?: () => void;
  /** 清除缓存回调 */
  onClearCache?: (layerName: string) => void;
  /** 预热缓存回调 */
  onWarmupCache?: () => void;
}

export function CacheMonitorDashboard({
  layers,
  hitRateHistory = [],
  latencyHistory = [],
  topEntries = [],
  loading = false,
  onRefresh,
  onClearCache,
  onWarmupCache,
}: CacheMonitorDashboardProps) {
  // 计算总体统计
  const totalStats = useMemo(() => {
    const totalHits = layers.reduce((sum, l) => sum + l.hitCount, 0);
    const totalMisses = layers.reduce((sum, l) => sum + l.missCount, 0);
    const totalRequests = totalHits + totalMisses;
    const hitRate = totalRequests > 0 ? (totalHits / totalRequests) * 100 : 0;
    const totalUsed = layers.reduce((sum, l) => sum + l.usedSize, 0);
    const totalMax = layers.reduce((sum, l) => sum + l.maxSize, 0);
    const avgLatency = layers.length > 0
      ? layers.reduce((sum, l) => sum + l.avgLatencyMs, 0) / layers.length
      : 0;

    return {
      hitRate,
      totalHits,
      totalMisses,
      totalUsed,
      totalMax,
      avgLatency,
      utilization: totalMax > 0 ? (totalUsed / totalMax) * 100 : 0,
    };
  }, [layers]);

  // 格式化大小
  const formatSize = (bytes: number) => {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
    return `${(bytes / (1024 * 1024 * 1024)).toFixed(1)} GB`;
  };

  // 缓存层级状态指示器
  const renderLayerStatus = (status: CacheLayer['status']) => {
    switch (status) {
      case 'healthy':
        return <StatusIndicator type="success">健康</StatusIndicator>;
      case 'degraded':
        return <StatusIndicator type="warning">降级</StatusIndicator>;
      case 'unavailable':
        return <StatusIndicator type="error">不可用</StatusIndicator>;
      default:
        return null;
    }
  };

  // 缓存层级类型徽章
  const renderLayerType = (type: CacheLayer['type']) => {
    const colors: Record<CacheLayer['type'], 'blue' | 'green' | 'grey'> = {
      memory: 'blue',
      redis: 'green',
      disk: 'grey',
    };
    const labels: Record<CacheLayer['type'], string> = {
      memory: '内存',
      redis: 'Redis',
      disk: '磁盘',
    };
    return <Badge color={colors[type]}>{labels[type]}</Badge>;
  };

  // 命中率颜色
  const getHitRateColor = (rate: number) => {
    if (rate >= 90) return 'text-status-success';
    if (rate >= 70) return 'text-status-warning';
    return 'text-status-error';
  };

  return (
    <SpaceBetween size="l">
      {/* 总体概览 */}
      <Container
        header={
          <Header
            variant="h2"
            actions={
              <SpaceBetween direction="horizontal" size="xs">
                <Button onClick={onWarmupCache}>预热缓存</Button>
                <Button iconName="refresh" onClick={onRefresh}>
                  刷新
                </Button>
              </SpaceBetween>
            }
          >
            缓存监控
          </Header>
        }
      >
        <ColumnLayout columns={4} variant="text-grid">
          <div>
            <Box variant="awsui-key-label">总体命中率</Box>
            <Box fontSize="display-l" color={getHitRateColor(totalStats.hitRate)}>
              {totalStats.hitRate.toFixed(1)}%
            </Box>
          </div>
          <div>
            <Box variant="awsui-key-label">总命中/未命中</Box>
            <Box>
              <span style={{ color: '#1d8102' }}>{totalStats.totalHits.toLocaleString()}</span>
              {' / '}
              <span style={{ color: '#d13212' }}>{totalStats.totalMisses.toLocaleString()}</span>
            </Box>
          </div>
          <div>
            <Box variant="awsui-key-label">平均延迟</Box>
            <Box fontSize="heading-l">{totalStats.avgLatency.toFixed(1)} ms</Box>
          </div>
          <div>
            <Box variant="awsui-key-label">容量使用</Box>
            <ProgressBar
              value={totalStats.utilization}
              label={`${formatSize(totalStats.totalUsed)} / ${formatSize(totalStats.totalMax)}`}
              status={totalStats.utilization > 90 ? 'error' : totalStats.utilization > 70 ? 'in-progress' : 'success'}
            />
          </div>
        </ColumnLayout>
      </Container>

      {/* 缓存层级详情 */}
      <Container header={<Header variant="h2">缓存层级</Header>}>
        <Table
          items={layers}
          loading={loading}
          columnDefinitions={[
            {
              id: 'name',
              header: '层级名称',
              cell: (item) => <Box fontWeight="bold">{item.name}</Box>,
            },
            {
              id: 'type',
              header: '类型',
              cell: (item) => renderLayerType(item.type),
            },
            {
              id: 'status',
              header: '状态',
              cell: (item) => renderLayerStatus(item.status),
            },
            {
              id: 'hitRate',
              header: '命中率',
              cell: (item) => {
                const total = item.hitCount + item.missCount;
                const rate = total > 0 ? (item.hitCount / total) * 100 : 0;
                return (
                  <Box color={getHitRateColor(rate)}>
                    {rate.toFixed(1)}%
                  </Box>
                );
              },
            },
            {
              id: 'usage',
              header: '使用率',
              cell: (item) => (
                <ProgressBar
                  value={(item.usedSize / item.maxSize) * 100}
                  variant="standalone"
                />
              ),
            },
            {
              id: 'latency',
              header: '延迟',
              cell: (item) => `${item.avgLatencyMs.toFixed(1)} ms`,
            },
            {
              id: 'evictions',
              header: '淘汰数',
              cell: (item) => item.evictionCount.toLocaleString(),
            },
            {
              id: 'actions',
              header: '操作',
              cell: (item) => (
                <Button
                  variant="link"
                  onClick={() => onClearCache?.(item.name)}
                >
                  清除
                </Button>
              ),
            },
          ]}
        />
      </Container>

      {/* 图表区域 */}
      <ColumnLayout columns={2}>
        {/* 命中率趋势 */}
        <Container header={<Header variant="h3">命中率趋势</Header>}>
          {hitRateHistory.length > 0 ? (
            <LineChart
              series={[
                {
                  title: '命中率',
                  type: 'line',
                  data: hitRateHistory.map(p => ({
                    x: new Date(p.timestamp),
                    y: p.value,
                  })),
                },
              ]}
              xDomain={[
                hitRateHistory.length > 0
                  ? new Date(hitRateHistory[0].timestamp)
                  : new Date(),
                hitRateHistory.length > 0
                  ? new Date(hitRateHistory[hitRateHistory.length - 1].timestamp)
                  : new Date(),
              ]}
              yDomain={[0, 100]}
              height={200}
              xScaleType="time"
              xTitle="时间"
              yTitle="命中率 (%)"
              hideFilter
              hideLegend
            />
          ) : (
            <Box textAlign="center" color="text-body-secondary" padding="l">
              暂无数据
            </Box>
          )}
        </Container>

        {/* 延迟趋势 */}
        <Container header={<Header variant="h3">延迟趋势</Header>}>
          {latencyHistory.length > 0 ? (
            <LineChart
              series={[
                {
                  title: '延迟',
                  type: 'line',
                  data: latencyHistory.map(p => ({
                    x: new Date(p.timestamp),
                    y: p.value,
                  })),
                },
              ]}
              xDomain={[
                latencyHistory.length > 0
                  ? new Date(latencyHistory[0].timestamp)
                  : new Date(),
                latencyHistory.length > 0
                  ? new Date(latencyHistory[latencyHistory.length - 1].timestamp)
                  : new Date(),
              ]}
              height={200}
              xScaleType="time"
              xTitle="时间"
              yTitle="延迟 (ms)"
              hideFilter
              hideLegend
            />
          ) : (
            <Box textAlign="center" color="text-body-secondary" padding="l">
              暂无数据
            </Box>
          )}
        </Container>
      </ColumnLayout>

      {/* 热门缓存条目 */}
      {topEntries.length > 0 && (
        <Container header={<Header variant="h2">热门缓存条目</Header>}>
          <Table
            items={topEntries.slice(0, 10)}
            columnDefinitions={[
              {
                id: 'key',
                header: '缓存键',
                cell: (item) => (
                  <code style={{ fontSize: '12px' }}>
                    {item.key.length > 50 ? item.key.slice(0, 50) + '...' : item.key}
                  </code>
                ),
              },
              {
                id: 'hits',
                header: '命中次数',
                cell: (item) => item.hits.toLocaleString(),
              },
              {
                id: 'size',
                header: '大小',
                cell: (item) => formatSize(item.size),
              },
              {
                id: 'lastAccess',
                header: '最后访问',
                cell: (item) => new Date(item.lastAccess).toLocaleString(),
              },
              {
                id: 'ttl',
                header: 'TTL',
                cell: (item) => item.ttl ? `${item.ttl}s` : '永久',
              },
              {
                id: 'tags',
                header: '标签',
                cell: (item) => (
                  <SpaceBetween direction="horizontal" size="xxs">
                    {item.tags?.map((tag, i) => (
                      <Badge key={i} color="grey">{tag}</Badge>
                    ))}
                  </SpaceBetween>
                ),
              },
            ]}
          />
        </Container>
      )}
    </SpaceBetween>
  );
}

/**
 * 缓存统计卡片组件
 */
export interface CacheStatsCardProps {
  title: string;
  hitRate: number;
  totalRequests: number;
  avgLatency: number;
  utilization: number;
}

export function CacheStatsCard({
  title,
  hitRate,
  totalRequests,
  avgLatency,
  utilization,
}: CacheStatsCardProps) {
  return (
    <Container header={<Header variant="h3">{title}</Header>}>
      <ColumnLayout columns={2} variant="text-grid">
        <div>
          <Box variant="awsui-key-label">命中率</Box>
          <Box fontSize="heading-l" color={hitRate >= 80 ? 'text-status-success' : 'text-status-warning'}>
            {hitRate.toFixed(1)}%
          </Box>
        </div>
        <div>
          <Box variant="awsui-key-label">请求数</Box>
          <Box fontSize="heading-l">{totalRequests.toLocaleString()}</Box>
        </div>
        <div>
          <Box variant="awsui-key-label">平均延迟</Box>
          <Box fontSize="heading-l">{avgLatency.toFixed(1)} ms</Box>
        </div>
        <div>
          <Box variant="awsui-key-label">使用率</Box>
          <ProgressBar value={utilization} />
        </div>
      </ColumnLayout>
    </Container>
  );
}
