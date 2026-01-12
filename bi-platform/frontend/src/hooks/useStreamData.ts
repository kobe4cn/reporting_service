/**
 * 实时流数据 Hook
 * 提供 WebSocket/SSE 数据流订阅和状态管理
 */

import { useState, useEffect, useCallback, useRef } from 'react';
import {
  streamingService,
  StreamDataPoint,
  StreamStatus,
} from '@/services';

export interface UseStreamDataOptions {
  /** 流 ID */
  streamId: string;
  /** 连接类型 */
  type?: 'websocket' | 'sse';
  /** 是否自动连接 */
  autoConnect?: boolean;
  /** 最大缓冲数据点数 */
  maxDataPoints?: number;
  /** 数据变更回调 */
  onData?: (point: StreamDataPoint) => void;
  /** 状态变更回调 */
  onStatusChange?: (status: StreamStatus) => void;
  /** 错误回调 */
  onError?: (error: string) => void;
}

export interface UseStreamDataReturn {
  /** 当前数据点 */
  data: StreamDataPoint[];
  /** 最新数据点 */
  latestPoint: StreamDataPoint | null;
  /** 连接状态 */
  status: 'connected' | 'connecting' | 'disconnected' | 'error';
  /** 错误信息 */
  error: string | null;
  /** 消息计数 */
  messageCount: number;
  /** 连接 */
  connect: () => void;
  /** 断开连接 */
  disconnect: () => void;
  /** 清除数据 */
  clearData: () => void;
}

export function useStreamData(options: UseStreamDataOptions): UseStreamDataReturn {
  const {
    streamId,
    type = 'websocket',
    autoConnect = true,
    maxDataPoints = 100,
    onData,
    onStatusChange,
    onError,
  } = options;

  const [data, setData] = useState<StreamDataPoint[]>([]);
  const [latestPoint, setLatestPoint] = useState<StreamDataPoint | null>(null);
  const [status, setStatus] = useState<'connected' | 'connecting' | 'disconnected' | 'error'>('disconnected');
  const [error, setError] = useState<string | null>(null);
  const [messageCount, setMessageCount] = useState(0);

  const isConnectedRef = useRef(false);
  const onDataRef = useRef(onData);
  const onStatusChangeRef = useRef(onStatusChange);
  const onErrorRef = useRef(onError);

  // 更新回调引用
  useEffect(() => {
    onDataRef.current = onData;
    onStatusChangeRef.current = onStatusChange;
    onErrorRef.current = onError;
  }, [onData, onStatusChange, onError]);

  // 处理数据接收
  const handleData = useCallback((point: StreamDataPoint) => {
    setLatestPoint(point);
    setMessageCount((prev) => prev + 1);

    setData((prev) => {
      const newData = [...prev, point];
      // 限制数据点数量
      if (newData.length > maxDataPoints) {
        return newData.slice(-maxDataPoints);
      }
      return newData;
    });

    onDataRef.current?.(point);
  }, [maxDataPoints]);

  // 处理状态变更
  const handleStatus = useCallback((streamStatus: StreamStatus) => {
    onStatusChangeRef.current?.(streamStatus);
  }, []);

  // 处理错误
  const handleError = useCallback((errorMsg: string) => {
    setError(errorMsg);
    setStatus('error');
    onErrorRef.current?.(errorMsg);
  }, []);

  // 连接函数
  const connect = useCallback(() => {
    if (isConnectedRef.current) return;

    setStatus('connecting');
    setError(null);

    if (type === 'websocket') {
      streamingService.connectWebSocket(streamId, {
        onOpen: () => {
          isConnectedRef.current = true;
          setStatus('connected');
        },
        onData: handleData,
        onStatus: handleStatus,
        onError: handleError,
        onClose: () => {
          isConnectedRef.current = false;
          setStatus('disconnected');
        },
      });
    } else {
      streamingService.connectSSE(streamId, {
        onOpen: () => {
          isConnectedRef.current = true;
          setStatus('connected');
        },
        onData: handleData,
        onError: handleError,
      });
    }
  }, [streamId, type, handleData, handleStatus, handleError]);

  // 断开连接函数
  const disconnect = useCallback(() => {
    if (type === 'websocket') {
      streamingService.disconnectWebSocket(streamId);
    } else {
      streamingService.disconnectSSE(streamId);
    }
    isConnectedRef.current = false;
    setStatus('disconnected');
  }, [streamId, type]);

  // 清除数据函数
  const clearData = useCallback(() => {
    setData([]);
    setLatestPoint(null);
    setMessageCount(0);
    streamingService.clearBufferedData(streamId);
  }, [streamId]);

  // 自动连接
  useEffect(() => {
    if (autoConnect && streamId) {
      connect();
    }

    return () => {
      if (isConnectedRef.current) {
        disconnect();
      }
    };
  }, [autoConnect, streamId, connect, disconnect]);

  return {
    data,
    latestPoint,
    status,
    error,
    messageCount,
    connect,
    disconnect,
    clearData,
  };
}

// ============ 辅助 Hooks ============

/**
 * 聚合流数据 Hook
 * 对流数据进行实时聚合计算
 */
export interface UseAggregatedStreamOptions extends UseStreamDataOptions {
  /** 聚合类型 */
  aggregationType: 'sum' | 'avg' | 'count' | 'min' | 'max';
  /** 聚合窗口大小（数据点数） */
  windowSize?: number;
}

export function useAggregatedStream(options: UseAggregatedStreamOptions) {
  const { aggregationType, windowSize = 10, ...streamOptions } = options;
  const stream = useStreamData(streamOptions);

  const [aggregatedValue, setAggregatedValue] = useState<number>(0);

  useEffect(() => {
    const windowData = stream.data.slice(-windowSize);

    if (windowData.length === 0) {
      setAggregatedValue(0);
      return;
    }

    const values = windowData.map((p) => p.value);

    let result: number;
    switch (aggregationType) {
      case 'sum':
        result = values.reduce((a, b) => a + b, 0);
        break;
      case 'avg':
        result = values.reduce((a, b) => a + b, 0) / values.length;
        break;
      case 'count':
        result = values.length;
        break;
      case 'min':
        result = Math.min(...values);
        break;
      case 'max':
        result = Math.max(...values);
        break;
      default:
        result = 0;
    }

    setAggregatedValue(result);
  }, [stream.data, aggregationType, windowSize]);

  return {
    ...stream,
    aggregatedValue,
  };
}

/**
 * 多流数据 Hook
 * 同时订阅多个数据流
 */
export interface UseMultiStreamOptions {
  /** 流 ID 列表 */
  streamIds: string[];
  /** 连接类型 */
  type?: 'websocket' | 'sse';
  /** 是否自动连接 */
  autoConnect?: boolean;
  /** 最大缓冲数据点数 */
  maxDataPoints?: number;
}

export function useMultiStream(options: UseMultiStreamOptions) {
  const { streamIds, type = 'websocket', autoConnect = true, maxDataPoints = 100 } = options;

  const [streams, setStreams] = useState<Map<string, StreamDataPoint[]>>(new Map());
  const [statuses, setStatuses] = useState<Map<string, string>>(new Map());

  useEffect(() => {
    if (!autoConnect) return;

    streamIds.forEach((streamId) => {
      const connect = type === 'websocket'
        ? streamingService.connectWebSocket
        : streamingService.connectSSE;

      connect(streamId, {
        onOpen: () => {
          setStatuses((prev) => new Map(prev).set(streamId, 'connected'));
        },
        onData: (point: StreamDataPoint) => {
          setStreams((prev) => {
            const newMap = new Map(prev);
            const currentData = newMap.get(streamId) || [];
            const newData = [...currentData, point].slice(-maxDataPoints);
            newMap.set(streamId, newData);
            return newMap;
          });
        },
        onError: () => {
          setStatuses((prev) => new Map(prev).set(streamId, 'error'));
        },
      } as any);
    });

    return () => {
      streamIds.forEach((streamId) => {
        if (type === 'websocket') {
          streamingService.disconnectWebSocket(streamId);
        } else {
          streamingService.disconnectSSE(streamId);
        }
      });
    };
  }, [streamIds, type, autoConnect, maxDataPoints]);

  return {
    streams,
    statuses,
  };
}
