/**
 * 实时流数据服务
 * 对接后端: /api/v1/streaming/* (WebSocket/SSE/Kafka)
 */

import { apiClient } from './api';

// ============ 类型定义 ============

// 流数据点
export interface StreamDataPoint {
  timestamp: string;
  value: number;
  dimensions?: Record<string, string>;
  metadata?: Record<string, unknown>;
}

// 流配置
export interface StreamConfig {
  id: string;
  name: string;
  type: 'websocket' | 'sse' | 'kafka';
  url?: string;
  topic?: string;
  datasetId?: string;
  fields: string[];
  refreshInterval?: number;
  bufferSize?: number;
  enabled: boolean;
}

// 流状态
export interface StreamStatus {
  id: string;
  status: 'connected' | 'disconnected' | 'connecting' | 'error';
  lastDataTime?: string;
  messageCount: number;
  errorMessage?: string;
}

// 订阅选项
export interface SubscribeOptions {
  streamId: string;
  filters?: Record<string, unknown>;
  aggregation?: {
    type: 'sum' | 'avg' | 'count' | 'min' | 'max';
    interval: number;
  };
  bufferSize?: number;
}

// 流消息
export interface StreamMessage {
  type: 'data' | 'status' | 'error' | 'heartbeat';
  streamId: string;
  payload: StreamDataPoint | StreamStatus | string;
  timestamp: string;
}

// WebSocket 连接管理
class WebSocketManager {
  private connections: Map<string, WebSocket> = new Map();
  private reconnectAttempts: Map<string, number> = new Map();
  private maxReconnectAttempts = 5;
  private reconnectDelay = 1000;

  connect(
    streamId: string,
    url: string,
    handlers: {
      onOpen?: () => void;
      onMessage: (data: StreamMessage) => void;
      onError?: (error: Event) => void;
      onClose?: () => void;
    }
  ): void {
    if (this.connections.has(streamId)) {
      this.disconnect(streamId);
    }

    const ws = new WebSocket(url);

    ws.onopen = () => {
      this.reconnectAttempts.set(streamId, 0);
      handlers.onOpen?.();
    };

    ws.onmessage = (event) => {
      try {
        const message = JSON.parse(event.data) as StreamMessage;
        handlers.onMessage(message);
      } catch (err) {
        console.error('解析 WebSocket 消息失败:', err);
      }
    };

    ws.onerror = (error) => {
      handlers.onError?.(error);
    };

    ws.onclose = () => {
      handlers.onClose?.();
      this.handleReconnect(streamId, url, handlers);
    };

    this.connections.set(streamId, ws);
  }

  private handleReconnect(
    streamId: string,
    url: string,
    handlers: {
      onOpen?: () => void;
      onMessage: (data: StreamMessage) => void;
      onError?: (error: Event) => void;
      onClose?: () => void;
    }
  ): void {
    const attempts = this.reconnectAttempts.get(streamId) || 0;

    if (attempts < this.maxReconnectAttempts) {
      setTimeout(() => {
        this.reconnectAttempts.set(streamId, attempts + 1);
        this.connect(streamId, url, handlers);
      }, this.reconnectDelay * Math.pow(2, attempts));
    }
  }

  disconnect(streamId: string): void {
    const ws = this.connections.get(streamId);
    if (ws) {
      ws.close();
      this.connections.delete(streamId);
      this.reconnectAttempts.delete(streamId);
    }
  }

  disconnectAll(): void {
    this.connections.forEach((_, streamId) => {
      this.disconnect(streamId);
    });
  }

  send(streamId: string, data: unknown): boolean {
    const ws = this.connections.get(streamId);
    if (ws && ws.readyState === WebSocket.OPEN) {
      ws.send(JSON.stringify(data));
      return true;
    }
    return false;
  }

  getStatus(streamId: string): 'connected' | 'connecting' | 'disconnected' {
    const ws = this.connections.get(streamId);
    if (!ws) return 'disconnected';

    switch (ws.readyState) {
      case WebSocket.OPEN:
        return 'connected';
      case WebSocket.CONNECTING:
        return 'connecting';
      default:
        return 'disconnected';
    }
  }
}

// SSE 连接管理
class SSEManager {
  private connections: Map<string, EventSource> = new Map();

  connect(
    streamId: string,
    url: string,
    handlers: {
      onOpen?: () => void;
      onMessage: (data: StreamMessage) => void;
      onError?: (error: Event) => void;
    }
  ): void {
    if (this.connections.has(streamId)) {
      this.disconnect(streamId);
    }

    const sse = new EventSource(url);

    sse.onopen = () => {
      handlers.onOpen?.();
    };

    sse.onmessage = (event) => {
      try {
        const message = JSON.parse(event.data) as StreamMessage;
        handlers.onMessage(message);
      } catch (err) {
        console.error('解析 SSE 消息失败:', err);
      }
    };

    sse.onerror = (error) => {
      handlers.onError?.(error);
    };

    this.connections.set(streamId, sse);
  }

  disconnect(streamId: string): void {
    const sse = this.connections.get(streamId);
    if (sse) {
      sse.close();
      this.connections.delete(streamId);
    }
  }

  disconnectAll(): void {
    this.connections.forEach((_, streamId) => {
      this.disconnect(streamId);
    });
  }
}

// 数据缓冲区
class DataBuffer {
  private buffers: Map<string, StreamDataPoint[]> = new Map();
  private maxSize: number;

  constructor(maxSize = 1000) {
    this.maxSize = maxSize;
  }

  push(streamId: string, point: StreamDataPoint): void {
    if (!this.buffers.has(streamId)) {
      this.buffers.set(streamId, []);
    }

    const buffer = this.buffers.get(streamId)!;
    buffer.push(point);

    // 限制缓冲区大小
    if (buffer.length > this.maxSize) {
      buffer.shift();
    }
  }

  get(streamId: string): StreamDataPoint[] {
    return this.buffers.get(streamId) || [];
  }

  getLatest(streamId: string, count: number): StreamDataPoint[] {
    const buffer = this.buffers.get(streamId) || [];
    return buffer.slice(-count);
  }

  clear(streamId: string): void {
    this.buffers.delete(streamId);
  }

  clearAll(): void {
    this.buffers.clear();
  }
}

const BASE_PATH = '/streaming';

// WebSocket 和 SSE 管理器实例
const wsManager = new WebSocketManager();
const sseManager = new SSEManager();
const dataBuffer = new DataBuffer();

export const streamingService = {
  // ============ 流配置管理 ============

  /**
   * 获取流配置列表
   * GET /api/v1/streaming/configs
   */
  getStreamConfigs: (): Promise<StreamConfig[]> =>
    apiClient.get<StreamConfig[]>(`${BASE_PATH}/configs`),

  /**
   * 获取单个流配置
   * GET /api/v1/streaming/configs/:id
   */
  getStreamConfig: (id: string): Promise<StreamConfig> =>
    apiClient.get<StreamConfig>(`${BASE_PATH}/configs/${id}`),

  /**
   * 创建流配置
   * POST /api/v1/streaming/configs
   */
  createStreamConfig: (config: Omit<StreamConfig, 'id'>): Promise<StreamConfig> =>
    apiClient.post<StreamConfig>(`${BASE_PATH}/configs`, config),

  /**
   * 更新流配置
   * PUT /api/v1/streaming/configs/:id
   */
  updateStreamConfig: (id: string, config: Partial<StreamConfig>): Promise<StreamConfig> =>
    apiClient.put<StreamConfig>(`${BASE_PATH}/configs/${id}`, config),

  /**
   * 删除流配置
   * DELETE /api/v1/streaming/configs/:id
   */
  deleteStreamConfig: (id: string): Promise<void> =>
    apiClient.delete(`${BASE_PATH}/configs/${id}`),

  // ============ 流状态 ============

  /**
   * 获取流状态
   * GET /api/v1/streaming/status/:id
   */
  getStreamStatus: (id: string): Promise<StreamStatus> =>
    apiClient.get<StreamStatus>(`${BASE_PATH}/status/${id}`),

  /**
   * 获取所有流状态
   * GET /api/v1/streaming/status
   */
  getAllStreamStatus: (): Promise<StreamStatus[]> =>
    apiClient.get<StreamStatus[]>(`${BASE_PATH}/status`),

  // ============ WebSocket 连接 ============

  /**
   * 获取 WebSocket URL
   */
  getWebSocketUrl: (streamId: string): string => {
    const baseUrl = apiClient.defaults.baseURL || '';
    const wsProtocol = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
    const wsUrl = baseUrl.replace(/^https?:/, wsProtocol);
    return `${wsUrl}${BASE_PATH}/ws/${streamId}`;
  },

  /**
   * 连接 WebSocket 流
   */
  connectWebSocket: (
    streamId: string,
    handlers: {
      onOpen?: () => void;
      onData: (point: StreamDataPoint) => void;
      onStatus?: (status: StreamStatus) => void;
      onError?: (error: string) => void;
      onClose?: () => void;
    }
  ): void => {
    const url = streamingService.getWebSocketUrl(streamId);

    wsManager.connect(streamId, url, {
      onOpen: handlers.onOpen,
      onMessage: (message) => {
        switch (message.type) {
          case 'data':
            const point = message.payload as StreamDataPoint;
            dataBuffer.push(streamId, point);
            handlers.onData(point);
            break;
          case 'status':
            handlers.onStatus?.(message.payload as StreamStatus);
            break;
          case 'error':
            handlers.onError?.(message.payload as string);
            break;
        }
      },
      onError: () => {
        handlers.onError?.('WebSocket 连接错误');
      },
      onClose: handlers.onClose,
    });
  },

  /**
   * 断开 WebSocket 连接
   */
  disconnectWebSocket: (streamId: string): void => {
    wsManager.disconnect(streamId);
    dataBuffer.clear(streamId);
  },

  /**
   * 断开所有 WebSocket 连接
   */
  disconnectAllWebSockets: (): void => {
    wsManager.disconnectAll();
    dataBuffer.clearAll();
  },

  /**
   * 发送 WebSocket 消息
   */
  sendWebSocketMessage: (streamId: string, data: unknown): boolean => {
    return wsManager.send(streamId, data);
  },

  /**
   * 获取 WebSocket 连接状态
   */
  getWebSocketStatus: (streamId: string): 'connected' | 'connecting' | 'disconnected' => {
    return wsManager.getStatus(streamId);
  },

  // ============ SSE 连接 ============

  /**
   * 获取 SSE URL
   */
  getSSEUrl: (streamId: string): string => {
    const baseUrl = apiClient.defaults.baseURL || '';
    return `${baseUrl}${BASE_PATH}/sse/${streamId}`;
  },

  /**
   * 连接 SSE 流
   */
  connectSSE: (
    streamId: string,
    handlers: {
      onOpen?: () => void;
      onData: (point: StreamDataPoint) => void;
      onError?: (error: string) => void;
    }
  ): void => {
    const url = streamingService.getSSEUrl(streamId);

    sseManager.connect(streamId, url, {
      onOpen: handlers.onOpen,
      onMessage: (message) => {
        if (message.type === 'data') {
          const point = message.payload as StreamDataPoint;
          dataBuffer.push(streamId, point);
          handlers.onData(point);
        }
      },
      onError: () => {
        handlers.onError?.('SSE 连接错误');
      },
    });
  },

  /**
   * 断开 SSE 连接
   */
  disconnectSSE: (streamId: string): void => {
    sseManager.disconnect(streamId);
    dataBuffer.clear(streamId);
  },

  /**
   * 断开所有 SSE 连接
   */
  disconnectAllSSE: (): void => {
    sseManager.disconnectAll();
    dataBuffer.clearAll();
  },

  // ============ 数据缓冲 ============

  /**
   * 获取缓冲数据
   */
  getBufferedData: (streamId: string): StreamDataPoint[] => {
    return dataBuffer.get(streamId);
  },

  /**
   * 获取最新 N 条数据
   */
  getLatestData: (streamId: string, count: number): StreamDataPoint[] => {
    return dataBuffer.getLatest(streamId, count);
  },

  /**
   * 清除缓冲数据
   */
  clearBufferedData: (streamId: string): void => {
    dataBuffer.clear(streamId);
  },

  // ============ Kafka 集成 ============

  /**
   * 获取 Kafka 主题列表
   * GET /api/v1/streaming/kafka/topics
   */
  getKafkaTopics: (): Promise<Array<{
    name: string;
    partitions: number;
    replicationFactor: number;
  }>> => apiClient.get(`${BASE_PATH}/kafka/topics`),

  /**
   * 订阅 Kafka 主题
   * POST /api/v1/streaming/kafka/subscribe
   */
  subscribeKafkaTopic: (options: {
    topic: string;
    consumerGroup?: string;
    fromBeginning?: boolean;
  }): Promise<{ subscriptionId: string }> =>
    apiClient.post(`${BASE_PATH}/kafka/subscribe`, options),

  /**
   * 取消 Kafka 订阅
   * DELETE /api/v1/streaming/kafka/subscribe/:subscriptionId
   */
  unsubscribeKafkaTopic: (subscriptionId: string): Promise<void> =>
    apiClient.delete(`${BASE_PATH}/kafka/subscribe/${subscriptionId}`),

  /**
   * 获取 Kafka 消费进度
   * GET /api/v1/streaming/kafka/lag/:subscriptionId
   */
  getKafkaLag: (subscriptionId: string): Promise<{
    topic: string;
    partitions: Array<{
      partition: number;
      currentOffset: number;
      endOffset: number;
      lag: number;
    }>;
    totalLag: number;
  }> => apiClient.get(`${BASE_PATH}/kafka/lag/${subscriptionId}`),

  // ============ 历史数据 ============

  /**
   * 获取历史流数据
   * GET /api/v1/streaming/history/:streamId
   */
  getHistoricalData: (
    streamId: string,
    params: {
      start: string;
      end: string;
      limit?: number;
      aggregation?: 'none' | 'minute' | 'hour' | 'day';
    }
  ): Promise<StreamDataPoint[]> =>
    apiClient.get(`${BASE_PATH}/history/${streamId}`, { params }),

  // ============ 实时聚合 ============

  /**
   * 创建实时聚合
   * POST /api/v1/streaming/aggregations
   */
  createAggregation: (config: {
    streamId: string;
    aggregationType: 'sum' | 'avg' | 'count' | 'min' | 'max';
    windowSize: number;
    groupBy?: string[];
  }): Promise<{ aggregationId: string }> =>
    apiClient.post(`${BASE_PATH}/aggregations`, config),

  /**
   * 获取聚合结果
   * GET /api/v1/streaming/aggregations/:aggregationId
   */
  getAggregationResult: (aggregationId: string): Promise<{
    value: number;
    count: number;
    lastUpdated: string;
  }> => apiClient.get(`${BASE_PATH}/aggregations/${aggregationId}`),

  /**
   * 删除聚合
   * DELETE /api/v1/streaming/aggregations/:aggregationId
   */
  deleteAggregation: (aggregationId: string): Promise<void> =>
    apiClient.delete(`${BASE_PATH}/aggregations/${aggregationId}`),
};
