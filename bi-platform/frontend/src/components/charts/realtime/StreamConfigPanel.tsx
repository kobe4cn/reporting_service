/**
 * 流配置面板组件
 * 配置实时数据流的连接参数、过滤器和聚合选项
 */

import React, { useState, useCallback, useMemo } from 'react';
import {
  Container,
  Header,
  SpaceBetween,
  FormField,
  Input,
  Select,
  Toggle,
  Button,
  ColumnLayout,
  Box,
  Alert,
  Tiles,
  Badge,
  ExpandableSection,
  Slider,
} from '@cloudscape-design/components';
import { StreamConfig, StreamStatus } from '@/services';

export interface StreamConfigPanelProps {
  /** 当前配置 */
  config?: Partial<StreamConfig>;
  /** 流状态 */
  status?: StreamStatus;
  /** 配置变更回调 */
  onChange?: (config: Partial<StreamConfig>) => void;
  /** 保存回调 */
  onSave?: (config: Partial<StreamConfig>) => void;
  /** 连接回调 */
  onConnect?: () => void;
  /** 断开回调 */
  onDisconnect?: () => void;
  /** 测试连接回调 */
  onTestConnection?: () => Promise<boolean>;
  /** 可用数据集列表 */
  datasets?: Array<{ id: string; name: string }>;
  /** 是否只读 */
  readOnly?: boolean;
  /** 是否加载中 */
  loading?: boolean;
}

export function StreamConfigPanel({
  config = {},
  status,
  onChange,
  onSave,
  onConnect,
  onDisconnect,
  onTestConnection,
  datasets = [],
  readOnly = false,
  loading = false,
}: StreamConfigPanelProps) {
  const [localConfig, setLocalConfig] = useState<Partial<StreamConfig>>({
    type: 'websocket',
    enabled: true,
    refreshInterval: 1000,
    bufferSize: 100,
    ...config,
  });
  const [testResult, setTestResult] = useState<'success' | 'error' | null>(null);
  const [testing, setTesting] = useState(false);

  // 更新配置
  const updateConfig = useCallback((updates: Partial<StreamConfig>) => {
    const newConfig = { ...localConfig, ...updates };
    setLocalConfig(newConfig);
    onChange?.(newConfig);
  }, [localConfig, onChange]);

  // 测试连接
  const handleTestConnection = async () => {
    if (!onTestConnection) return;

    setTesting(true);
    setTestResult(null);

    try {
      const result = await onTestConnection();
      setTestResult(result ? 'success' : 'error');
    } catch {
      setTestResult('error');
    } finally {
      setTesting(false);
    }
  };

  // 连接类型选项
  const connectionTypeOptions = useMemo(() => [
    { value: 'websocket', label: 'WebSocket', description: '双向实时通信，支持推送' },
    { value: 'sse', label: 'Server-Sent Events', description: '服务端推送，轻量级' },
    { value: 'kafka', label: 'Kafka', description: '高吞吐量消息队列' },
  ], []);

  // 聚合类型选项
  const aggregationOptions = [
    { value: 'none', label: '无聚合' },
    { value: 'sum', label: '求和' },
    { value: 'avg', label: '平均值' },
    { value: 'count', label: '计数' },
    { value: 'min', label: '最小值' },
    { value: 'max', label: '最大值' },
  ];

  // 状态显示
  const statusBadge = useMemo(() => {
    if (!status) return null;

    switch (status.status) {
      case 'connected':
        return <Badge color="green">已连接</Badge>;
      case 'connecting':
        return <Badge color="blue">连接中</Badge>;
      case 'disconnected':
        return <Badge color="grey">未连接</Badge>;
      case 'error':
        return <Badge color="red">错误</Badge>;
      default:
        return null;
    }
  }, [status]);

  return (
    <Container
      header={
        <Header
          variant="h2"
          actions={
            <SpaceBetween direction="horizontal" size="xs">
              {statusBadge}
              {status?.status === 'connected' ? (
                <Button onClick={onDisconnect} disabled={readOnly}>
                  断开连接
                </Button>
              ) : (
                <Button
                  variant="primary"
                  onClick={onConnect}
                  disabled={readOnly || !localConfig.name}
                >
                  连接
                </Button>
              )}
            </SpaceBetween>
          }
        >
          流配置
        </Header>
      }
    >
      <SpaceBetween size="l">
        {/* 基本信息 */}
        <ColumnLayout columns={2}>
          <FormField label="流名称" description="唯一标识此数据流">
            <Input
              value={localConfig.name || ''}
              onChange={({ detail }) => updateConfig({ name: detail.value })}
              disabled={readOnly}
              placeholder="例如: sales-realtime"
            />
          </FormField>

          <FormField label="启用状态">
            <Toggle
              checked={localConfig.enabled ?? true}
              onChange={({ detail }) => updateConfig({ enabled: detail.checked })}
              disabled={readOnly}
            >
              {localConfig.enabled ? '已启用' : '已禁用'}
            </Toggle>
          </FormField>
        </ColumnLayout>

        {/* 连接类型 */}
        <FormField label="连接类型" description="选择实时数据传输方式">
          <Tiles
            value={localConfig.type || 'websocket'}
            onChange={({ detail }) => updateConfig({ type: detail.value as StreamConfig['type'] })}
            items={connectionTypeOptions.map(opt => ({
              value: opt.value,
              label: opt.label,
              description: opt.description,
            }))}
          />
        </FormField>

        {/* 连接参数 */}
        <ExpandableSection headerText="连接参数" defaultExpanded>
          <SpaceBetween size="m">
            {localConfig.type === 'kafka' ? (
              <FormField label="Kafka Topic">
                <Input
                  value={localConfig.topic || ''}
                  onChange={({ detail }) => updateConfig({ topic: detail.value })}
                  disabled={readOnly}
                  placeholder="例如: events.sales"
                />
              </FormField>
            ) : (
              <FormField label="连接 URL" description="WebSocket 或 SSE 端点地址">
                <Input
                  value={localConfig.url || ''}
                  onChange={({ detail }) => updateConfig({ url: detail.value })}
                  disabled={readOnly}
                  placeholder={
                    localConfig.type === 'websocket'
                      ? 'wss://api.example.com/ws/stream'
                      : 'https://api.example.com/sse/stream'
                  }
                />
              </FormField>
            )}

            <FormField label="关联数据集" description="可选：关联语义层数据集">
              <Select
                selectedOption={
                  localConfig.datasetId
                    ? datasets.find(d => d.id === localConfig.datasetId)
                      ? { value: localConfig.datasetId, label: datasets.find(d => d.id === localConfig.datasetId)?.name }
                      : null
                    : null
                }
                onChange={({ detail }) =>
                  updateConfig({ datasetId: detail.selectedOption?.value })
                }
                options={datasets.map(d => ({ value: d.id, label: d.name }))}
                placeholder="选择数据集（可选）"
                disabled={readOnly}
              />
            </FormField>

            {/* 测试连接 */}
            {onTestConnection && (
              <SpaceBetween direction="horizontal" size="s">
                <Button
                  onClick={handleTestConnection}
                  loading={testing}
                  disabled={readOnly || !localConfig.url && !localConfig.topic}
                >
                  测试连接
                </Button>
                {testResult === 'success' && (
                  <Box color="text-status-success">连接成功</Box>
                )}
                {testResult === 'error' && (
                  <Box color="text-status-error">连接失败</Box>
                )}
              </SpaceBetween>
            )}
          </SpaceBetween>
        </ExpandableSection>

        {/* 性能配置 */}
        <ExpandableSection headerText="性能配置">
          <SpaceBetween size="m">
            <FormField
              label="刷新间隔"
              description={`当前: ${localConfig.refreshInterval || 1000}ms`}
            >
              <Slider
                value={localConfig.refreshInterval || 1000}
                onChange={({ detail }) => updateConfig({ refreshInterval: detail.value })}
                min={100}
                max={10000}
                step={100}
                disabled={readOnly}
              />
            </FormField>

            <FormField
              label="缓冲区大小"
              description={`保留最近 ${localConfig.bufferSize || 100} 条数据`}
            >
              <Slider
                value={localConfig.bufferSize || 100}
                onChange={({ detail }) => updateConfig({ bufferSize: detail.value })}
                min={10}
                max={1000}
                step={10}
                disabled={readOnly}
              />
            </FormField>
          </SpaceBetween>
        </ExpandableSection>

        {/* 数据字段 */}
        <ExpandableSection headerText="数据字段">
          <FormField
            label="订阅字段"
            description="指定要接收的数据字段，用逗号分隔"
          >
            <Input
              value={localConfig.fields?.join(', ') || ''}
              onChange={({ detail }) =>
                updateConfig({
                  fields: detail.value.split(',').map(f => f.trim()).filter(Boolean)
                })
              }
              disabled={readOnly}
              placeholder="例如: timestamp, value, category"
            />
          </FormField>
        </ExpandableSection>

        {/* 状态信息 */}
        {status && (
          <ExpandableSection headerText="运行状态">
            <ColumnLayout columns={2}>
              <div>
                <Box variant="awsui-key-label">状态</Box>
                <Box>{status.status}</Box>
              </div>
              <div>
                <Box variant="awsui-key-label">消息数</Box>
                <Box>{status.messageCount.toLocaleString()}</Box>
              </div>
              {status.lastDataTime && (
                <div>
                  <Box variant="awsui-key-label">最后数据时间</Box>
                  <Box>{new Date(status.lastDataTime).toLocaleString()}</Box>
                </div>
              )}
              {status.errorMessage && (
                <div>
                  <Box variant="awsui-key-label" color="text-status-error">
                    错误信息
                  </Box>
                  <Box color="text-status-error">{status.errorMessage}</Box>
                </div>
              )}
            </ColumnLayout>
          </ExpandableSection>
        )}

        {/* 错误提示 */}
        {status?.status === 'error' && status.errorMessage && (
          <Alert type="error" header="连接错误">
            {status.errorMessage}
          </Alert>
        )}

        {/* 保存按钮 */}
        {onSave && (
          <Box float="right">
            <SpaceBetween direction="horizontal" size="xs">
              <Button
                variant="primary"
                onClick={() => onSave(localConfig)}
                disabled={readOnly || loading || !localConfig.name}
                loading={loading}
              >
                保存配置
              </Button>
            </SpaceBetween>
          </Box>
        )}
      </SpaceBetween>
    </Container>
  );
}

/**
 * 流配置列表面板 - 显示多个流的配置和状态
 */
export interface StreamListPanelProps {
  streams: Array<StreamConfig & { status?: StreamStatus }>;
  onSelect?: (stream: StreamConfig) => void;
  onCreate?: () => void;
  onDelete?: (id: string) => void;
  selectedId?: string;
}

export function StreamListPanel({
  streams,
  onSelect,
  onCreate,
  onDelete,
  selectedId,
}: StreamListPanelProps) {
  return (
    <Container
      header={
        <Header
          variant="h2"
          actions={
            onCreate && (
              <Button variant="primary" onClick={onCreate}>
                新建流
              </Button>
            )
          }
        >
          数据流列表
        </Header>
      }
    >
      {streams.length === 0 ? (
        <Box textAlign="center" color="text-body-secondary" padding="l">
          暂无数据流配置
        </Box>
      ) : (
        <SpaceBetween size="s">
          {streams.map((stream) => (
            <div
              key={stream.id}
              onClick={() => onSelect?.(stream)}
              style={{
                padding: '12px',
                border: `1px solid ${selectedId === stream.id ? '#0073bb' : '#eaeded'}`,
                borderRadius: '8px',
                cursor: 'pointer',
                backgroundColor: selectedId === stream.id ? '#f2f8fd' : 'transparent',
              }}
            >
              <SpaceBetween direction="horizontal" size="xs">
                <Box fontWeight="bold">{stream.name}</Box>
                <Badge color={stream.type === 'websocket' ? 'blue' : 'grey'}>
                  {stream.type}
                </Badge>
                {stream.status && (
                  <Badge
                    color={
                      stream.status.status === 'connected'
                        ? 'green'
                        : stream.status.status === 'error'
                        ? 'red'
                        : 'grey'
                    }
                  >
                    {stream.status.status}
                  </Badge>
                )}
                {!stream.enabled && (
                  <Badge color="grey">已禁用</Badge>
                )}
              </SpaceBetween>
              {stream.status && (
                <Box color="text-body-secondary" fontSize="body-s">
                  消息数: {stream.status.messageCount.toLocaleString()}
                </Box>
              )}
            </div>
          ))}
        </SpaceBetween>
      )}
    </Container>
  );
}
