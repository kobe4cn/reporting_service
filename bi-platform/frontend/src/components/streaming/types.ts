/**
 * 流监控相关类型定义
 * 提供实时流处理监控所需的所有类型
 */

// ============ 流状态枚举 ============

/** 流处理状态 */
export type StreamProcessingStatus =
  | 'running'    // 运行中
  | 'stopped'    // 已停止
  | 'paused'     // 已暂停
  | 'error'      // 错误
  | 'restarting'; // 重启中

/** 背压级别 */
export type BackpressureLevel =
  | 'none'     // 无背压
  | 'low'      // 低背压
  | 'medium'   // 中等背压
  | 'high'     // 高背压
  | 'critical'; // 严重背压

/** 检查点状态 */
export type CheckpointStatus =
  | 'completed'   // 已完成
  | 'in_progress' // 进行中
  | 'failed'      // 失败
  | 'cancelled';  // 已取消

/** 错误级别 */
export type ErrorSeverity =
  | 'info'     // 信息
  | 'warning'  // 警告
  | 'error'    // 错误
  | 'critical'; // 严重

// ============ 核心指标类型 ============

/** 吞吐量数据点 */
export interface ThroughputDataPoint {
  timestamp: string;
  messagesPerSecond: number;
  bytesPerSecond: number;
  recordsProcessed: number;
}

/** 延迟数据点 */
export interface LatencyDataPoint {
  timestamp: string;
  p50: number;  // 50th 百分位延迟
  p90: number;  // 90th 百分位延迟
  p99: number;  // 99th 百分位延迟
  avg: number;  // 平均延迟
  max: number;  // 最大延迟
}

/** 背压数据点 */
export interface BackpressureDataPoint {
  timestamp: string;
  level: BackpressureLevel;
  bufferUsagePercent: number;
  pendingRecords: number;
  blockedTime: number; // 阻塞时间（毫秒）
}

/** 检查点信息 */
export interface CheckpointInfo {
  id: string;
  timestamp: string;
  status: CheckpointStatus;
  duration: number;      // 检查点持续时间（毫秒）
  size: number;          // 检查点大小（字节）
  alignmentDuration: number; // 对齐时间（毫秒）
  triggerType: 'periodic' | 'manual' | 'savepoint';
  errorMessage?: string;
}

/** 消费者延迟信息 */
export interface ConsumerLagInfo {
  partition: number;
  currentOffset: number;
  endOffset: number;
  lag: number;
  timestamp: string;
}

/** 消费者组延迟 */
export interface ConsumerGroupLag {
  groupId: string;
  topic: string;
  totalLag: number;
  partitions: ConsumerLagInfo[];
  timestamp: string;
}

/** 错误日志条目 */
export interface StreamErrorEntry {
  id: string;
  timestamp: string;
  severity: ErrorSeverity;
  source: string;
  message: string;
  stackTrace?: string;
  count: number;
  lastOccurrence: string;
}

// ============ 聚合指标 ============

/** 流处理概览指标 */
export interface StreamMetricsSummary {
  /** 消息吞吐量 (messages/sec) */
  throughput: number;
  throughputTrend: number; // 百分比变化

  /** 平均处理延迟 (ms) */
  avgLatency: number;
  latencyTrend: number;

  /** 背压状态 */
  backpressure: BackpressureLevel;
  bufferUsage: number;

  /** 检查点状态 */
  lastCheckpointTime: string;
  lastCheckpointDuration: number;
  checkpointFailureRate: number;

  /** 消费者 Lag */
  totalLag: number;
  lagTrend: number;

  /** 错误率 */
  errorRate: number;
  errorCount: number;

  /** 运行状态 */
  status: StreamProcessingStatus;
  uptime: number; // 运行时间（毫秒）

  /** 资源使用 */
  cpuUsage: number;
  memoryUsage: number;
}

// ============ 实时更新消息 ============

/** 流监控 WebSocket 消息类型 */
export type StreamMonitorMessageType =
  | 'metrics_update'       // 指标更新
  | 'throughput_update'    // 吞吐量更新
  | 'latency_update'       // 延迟更新
  | 'backpressure_update'  // 背压更新
  | 'checkpoint_event'     // 检查点事件
  | 'consumer_lag_update'  // 消费者延迟更新
  | 'error_event'          // 错误事件
  | 'status_change';       // 状态变更

/** 流监控 WebSocket 消息 */
export interface StreamMonitorMessage {
  type: StreamMonitorMessageType;
  streamId: string;
  timestamp: string;
  payload: unknown;
}

/** 指标更新消息 */
export interface MetricsUpdatePayload {
  summary: StreamMetricsSummary;
}

/** 吞吐量更新消息 */
export interface ThroughputUpdatePayload {
  data: ThroughputDataPoint;
}

/** 延迟更新消息 */
export interface LatencyUpdatePayload {
  data: LatencyDataPoint;
}

/** 背压更新消息 */
export interface BackpressureUpdatePayload {
  data: BackpressureDataPoint;
}

/** 检查点事件消息 */
export interface CheckpointEventPayload {
  checkpoint: CheckpointInfo;
}

/** 消费者延迟更新消息 */
export interface ConsumerLagUpdatePayload {
  groups: ConsumerGroupLag[];
}

/** 错误事件消息 */
export interface ErrorEventPayload {
  error: StreamErrorEntry;
}

// ============ 组件 Props ============

/** 流监控仪表板 Props */
export interface StreamMonitorDashboardProps {
  /** 流 ID */
  streamId: string;
  /** 刷新间隔（毫秒） */
  refreshInterval?: number;
  /** 是否自动连接 */
  autoConnect?: boolean;
  /** 历史数据保留数量 */
  maxDataPoints?: number;
  /** 主题 */
  theme?: 'light' | 'dark';
  /** 是否显示头部 */
  showHeader?: boolean;
  /** 自定义类名 */
  className?: string;
}

/** 指标卡片 Props */
export interface StreamMetricsCardsProps {
  /** 指标摘要数据 */
  metrics: StreamMetricsSummary | null;
  /** 是否加载中 */
  loading?: boolean;
  /** 是否显示趋势 */
  showTrend?: boolean;
  /** 主题 */
  theme?: 'light' | 'dark';
}

/** 吞吐量图表 Props */
export interface StreamThroughputChartProps {
  /** 吞吐量数据 */
  data: ThroughputDataPoint[];
  /** 图表高度 */
  height?: number | string;
  /** 是否显示字节吞吐量 */
  showBytes?: boolean;
  /** 主题 */
  theme?: 'light' | 'dark';
  /** 是否加载中 */
  loading?: boolean;
}

/** 延迟图表 Props */
export interface StreamLatencyChartProps {
  /** 延迟数据 */
  data: LatencyDataPoint[];
  /** 图表高度 */
  height?: number | string;
  /** 显示的百分位 */
  percentiles?: Array<'p50' | 'p90' | 'p99' | 'avg' | 'max'>;
  /** 主题 */
  theme?: 'light' | 'dark';
  /** 是否加载中 */
  loading?: boolean;
}

/** 背压指示器 Props */
export interface StreamBackpressureIndicatorProps {
  /** 背压数据 */
  data: BackpressureDataPoint[];
  /** 当前背压级别 */
  currentLevel: BackpressureLevel;
  /** 缓冲区使用率 */
  bufferUsage: number;
  /** 主题 */
  theme?: 'light' | 'dark';
  /** 是否显示历史图表 */
  showHistory?: boolean;
  /** 图表高度 */
  height?: number | string;
}

/** 检查点时间线 Props */
export interface StreamCheckpointTimelineProps {
  /** 检查点列表 */
  checkpoints: CheckpointInfo[];
  /** 最大显示数量 */
  maxItems?: number;
  /** 是否显示详情 */
  showDetails?: boolean;
  /** 点击检查点回调 */
  onCheckpointClick?: (checkpoint: CheckpointInfo) => void;
  /** 主题 */
  theme?: 'light' | 'dark';
}

/** 错误日志 Props */
export interface StreamErrorLogProps {
  /** 错误列表 */
  errors: StreamErrorEntry[];
  /** 最大显示数量 */
  maxItems?: number;
  /** 过滤的严重级别 */
  severityFilter?: ErrorSeverity[];
  /** 点击错误回调 */
  onErrorClick?: (error: StreamErrorEntry) => void;
  /** 清除错误回调 */
  onClearErrors?: () => void;
  /** 主题 */
  theme?: 'light' | 'dark';
}

/** 消费者延迟图表 Props */
export interface StreamConsumerLagProps {
  /** 消费者组延迟数据 */
  lagData: ConsumerGroupLag[];
  /** 历史延迟数据 */
  historyData?: Array<{ timestamp: string; totalLag: number }>;
  /** 图表高度 */
  height?: number | string;
  /** 选中的消费者组 */
  selectedGroup?: string;
  /** 选择消费者组回调 */
  onGroupSelect?: (groupId: string) => void;
  /** 主题 */
  theme?: 'light' | 'dark';
  /** 是否加载中 */
  loading?: boolean;
}

// ============ 工具函数类型 ============

/** 背压级别阈值配置 */
export interface BackpressureThresholds {
  low: number;      // 低背压阈值 (默认 30%)
  medium: number;   // 中等背压阈值 (默认 60%)
  high: number;     // 高背压阈值 (默认 80%)
  critical: number; // 严重背压阈值 (默认 95%)
}

/** 延迟阈值配置 */
export interface LatencyThresholds {
  good: number;    // 良好延迟阈值 (默认 100ms)
  warning: number; // 警告延迟阈值 (默认 500ms)
  critical: number; // 严重延迟阈值 (默认 1000ms)
}
