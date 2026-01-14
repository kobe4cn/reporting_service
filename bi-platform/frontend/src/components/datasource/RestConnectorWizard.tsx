/**
 * REST API 连接器配置向导
 *
 * 提供分步骤的 REST API 数据源配置流程：
 * 1. 基础配置（URL、认证方式）
 * 2. 认证参数配置
 * 3. 端点配置
 * 4. 响应解析配置
 * 5. 分页配置
 * 6. 测试连接
 */

import React, { useState, useCallback } from 'react';
import {
  Wizard,
  Container,
  Header,
  SpaceBetween,
  FormField,
  Input,
  Select,
  Toggle,
  Box,
  Button,
  AttributeEditor,
  Textarea,
  Alert,
  StatusIndicator,
  ColumnLayout,
  Tiles,
  RadioGroup,
  ExpandableSection,
  Table,
  Modal,
  Grid,
} from '@cloudscape-design/components';
import type { SelectProps, WizardProps } from '@cloudscape-design/components';

// ============================================================================
// 类型定义
// ============================================================================

/** 认证类型 */
export type RestAuthType = 'none' | 'basic' | 'bearer' | 'api_key' | 'oauth2';

/** 分页类型 */
export type PaginationType = 'none' | 'offset' | 'page' | 'cursor' | 'link_header';

/** 认证配置 */
export interface RestAuthConfig {
  type: RestAuthType;
  // Basic Auth
  username?: string;
  password?: string;
  // Bearer Token
  token?: string;
  // API Key
  apiKey?: string;
  apiKeyHeader?: string;
  apiKeyPrefix?: string;
  apiKeyInQuery?: boolean;
  apiKeyQueryParam?: string;
  // OAuth2
  clientId?: string;
  clientSecret?: string;
  tokenUrl?: string;
  scope?: string;
}

/** 字段映射 */
export interface FieldMapping {
  sourcePath: string;
  targetName: string;
  targetType?: string;
}

/** 分页配置 */
export interface PaginationConfig {
  type: PaginationType;
  // Offset 分页
  offsetParam?: string;
  limitParam?: string;
  pageSize?: number;
  totalPath?: string;
  // Page 分页
  pageParam?: string;
  perPageParam?: string;
  totalPagesPath?: string;
  // Cursor 分页
  cursorParam?: string;
  nextCursorPath?: string;
}

/** 端点配置 */
export interface EndpointConfig {
  name: string;
  path: string;
  method: string;
  headers: Record<string, string>;
  queryParams: Record<string, string>;
  body?: string;
  dataPath?: string;
  fieldMappings: FieldMapping[];
  pagination?: PaginationConfig;
}

/** REST 连接器配置 */
export interface RestConnectorConfig {
  baseUrl: string;
  auth: RestAuthConfig;
  timeoutSeconds: number;
  verifySsl: boolean;
  defaultHeaders: Record<string, string>;
  endpoints: EndpointConfig[];
}

/** 向导 Props */
export interface RestConnectorWizardProps {
  /** 初始配置 */
  initialConfig?: Partial<RestConnectorConfig>;
  /** 完成回调 */
  onComplete: (config: RestConnectorConfig) => void;
  /** 取消回调 */
  onCancel: () => void;
  /** 测试连接回调 */
  onTestConnection?: (config: RestConnectorConfig) => Promise<{ success: boolean; message: string }>;
}

// ============================================================================
// 常量
// ============================================================================

const AUTH_TYPE_OPTIONS: SelectProps.Option[] = [
  { label: '无认证', value: 'none', description: '不需要认证' },
  { label: 'Basic 认证', value: 'basic', description: '用户名密码认证' },
  { label: 'Bearer Token', value: 'bearer', description: 'JWT 或 OAuth Token' },
  { label: 'API Key', value: 'api_key', description: '通过 Header 或 Query 传递 API Key' },
  { label: 'OAuth2 Client Credentials', value: 'oauth2', description: '自动获取和刷新 Token' },
];

const HTTP_METHOD_OPTIONS: SelectProps.Option[] = [
  { label: 'GET', value: 'GET' },
  { label: 'POST', value: 'POST' },
  { label: 'PUT', value: 'PUT' },
  { label: 'PATCH', value: 'PATCH' },
  { label: 'DELETE', value: 'DELETE' },
];

const PAGINATION_TYPE_OPTIONS: SelectProps.Option[] = [
  { label: '无分页', value: 'none', description: '一次性获取所有数据' },
  { label: 'Offset 分页', value: 'offset', description: '使用 offset/limit 参数' },
  { label: 'Page 分页', value: 'page', description: '使用 page/per_page 参数' },
  { label: 'Cursor 分页', value: 'cursor', description: '使用游标/令牌分页' },
  { label: 'Link Header', value: 'link_header', description: 'RFC 5988 Link Header' },
];

const DATA_TYPE_OPTIONS: SelectProps.Option[] = [
  { label: '字符串', value: 'string' },
  { label: '整数', value: 'integer' },
  { label: '浮点数', value: 'number' },
  { label: '布尔值', value: 'boolean' },
  { label: '日期', value: 'date' },
  { label: '日期时间', value: 'datetime' },
  { label: '数组', value: 'array' },
  { label: '对象', value: 'object' },
];

// ============================================================================
// 工具函数
// ============================================================================

function createDefaultConfig(): RestConnectorConfig {
  return {
    baseUrl: '',
    auth: { type: 'none' },
    timeoutSeconds: 30,
    verifySsl: true,
    defaultHeaders: {},
    endpoints: [],
  };
}

function createDefaultEndpoint(): EndpointConfig {
  return {
    name: '',
    path: '/',
    method: 'GET',
    headers: {},
    queryParams: {},
    dataPath: '',
    fieldMappings: [],
    pagination: { type: 'none' },
  };
}

// ============================================================================
// 组件
// ============================================================================

export default function RestConnectorWizard({
  initialConfig,
  onComplete,
  onCancel,
  onTestConnection,
}: RestConnectorWizardProps) {
  // 状态
  const [activeStepIndex, setActiveStepIndex] = useState(0);
  const [config, setConfig] = useState<RestConnectorConfig>(() => ({
    ...createDefaultConfig(),
    ...initialConfig,
  }));
  const [testResult, setTestResult] = useState<{ success: boolean; message: string } | null>(null);
  const [isTesting, setIsTesting] = useState(false);

  // 端点编辑对话框状态
  const [editingEndpoint, setEditingEndpoint] = useState<EndpointConfig | null>(null);
  const [editingEndpointIndex, setEditingEndpointIndex] = useState<number | null>(null);

  // Header 编辑状态
  const [headerItems, setHeaderItems] = useState<Array<{ key: string; value: string }>>(
    Object.entries(config.defaultHeaders).map(([key, value]) => ({ key, value }))
  );

  // 更新配置
  const updateConfig = useCallback((updates: Partial<RestConnectorConfig>) => {
    setConfig((prev) => ({ ...prev, ...updates }));
  }, []);

  // 更新认证配置
  const updateAuth = useCallback((updates: Partial<RestAuthConfig>) => {
    setConfig((prev) => ({
      ...prev,
      auth: { ...prev.auth, ...updates },
    }));
  }, []);

  // 同步 Headers
  const syncHeaders = useCallback((items: Array<{ key: string; value: string }>) => {
    setHeaderItems(items);
    const headers: Record<string, string> = {};
    items.forEach(({ key, value }) => {
      if (key) headers[key] = value;
    });
    updateConfig({ defaultHeaders: headers });
  }, [updateConfig]);

  // 添加端点
  const addEndpoint = useCallback((endpoint: EndpointConfig) => {
    setConfig((prev) => ({
      ...prev,
      endpoints: [...prev.endpoints, endpoint],
    }));
  }, []);

  // 更新端点
  const updateEndpoint = useCallback((index: number, endpoint: EndpointConfig) => {
    setConfig((prev) => ({
      ...prev,
      endpoints: prev.endpoints.map((e, i) => (i === index ? endpoint : e)),
    }));
  }, []);

  // 删除端点
  const removeEndpoint = useCallback((index: number) => {
    setConfig((prev) => ({
      ...prev,
      endpoints: prev.endpoints.filter((_, i) => i !== index),
    }));
  }, []);

  // 测试连接
  const handleTestConnection = useCallback(async () => {
    if (!onTestConnection) return;

    setIsTesting(true);
    setTestResult(null);

    try {
      const result = await onTestConnection(config);
      setTestResult(result);
    } catch (error) {
      setTestResult({
        success: false,
        message: error instanceof Error ? error.message : '测试失败',
      });
    } finally {
      setIsTesting(false);
    }
  }, [config, onTestConnection]);

  // 验证步骤
  const validateStep = useCallback((stepIndex: number): boolean => {
    switch (stepIndex) {
      case 0: // 基础配置
        return config.baseUrl.trim().length > 0;
      case 1: // 认证配置
        if (config.auth.type === 'basic') {
          return !!(config.auth.username && config.auth.password);
        }
        if (config.auth.type === 'bearer') {
          return !!config.auth.token;
        }
        if (config.auth.type === 'api_key') {
          return !!config.auth.apiKey;
        }
        if (config.auth.type === 'oauth2') {
          return !!(config.auth.clientId && config.auth.clientSecret && config.auth.tokenUrl);
        }
        return true;
      case 2: // 端点配置
        return config.endpoints.length > 0;
      case 3: // 测试
        return true;
      default:
        return true;
    }
  }, [config]);

  // 向导步骤
  const steps: WizardProps.Step[] = [
    {
      title: '基础配置',
      description: '配置 API 基础 URL 和全局设置',
      content: (
        <Container header={<Header variant="h2">基础配置</Header>}>
          <SpaceBetween size="l">
            <FormField
              label="基础 URL"
              description="REST API 的基础地址，所有端点路径将相对于此 URL"
              constraintText="必须以 http:// 或 https:// 开头"
            >
              <Input
                value={config.baseUrl}
                onChange={({ detail }) => updateConfig({ baseUrl: detail.value })}
                placeholder="https://api.example.com/v1"
              />
            </FormField>

            <ColumnLayout columns={2}>
              <FormField label="请求超时（秒）">
                <Input
                  type="number"
                  value={String(config.timeoutSeconds)}
                  onChange={({ detail }) =>
                    updateConfig({ timeoutSeconds: parseInt(detail.value) || 30 })
                  }
                />
              </FormField>
              <FormField label="SSL 验证">
                <Toggle
                  checked={config.verifySsl}
                  onChange={({ detail }) => updateConfig({ verifySsl: detail.checked })}
                >
                  验证 SSL 证书
                </Toggle>
              </FormField>
            </ColumnLayout>

            <FormField label="认证方式">
              <Select
                selectedOption={AUTH_TYPE_OPTIONS.find((o) => o.value === config.auth.type) || null}
                onChange={({ detail }) =>
                  updateAuth({ type: detail.selectedOption.value as RestAuthType })
                }
                options={AUTH_TYPE_OPTIONS}
              />
            </FormField>
          </SpaceBetween>
        </Container>
      ),
    },
    {
      title: '认证配置',
      description: '配置 API 认证参数',
      content: (
        <Container header={<Header variant="h2">认证配置</Header>}>
          <SpaceBetween size="l">
            {config.auth.type === 'none' && (
              <Alert type="info">此 API 不需要认证</Alert>
            )}

            {config.auth.type === 'basic' && (
              <ColumnLayout columns={2}>
                <FormField label="用户名">
                  <Input
                    value={config.auth.username || ''}
                    onChange={({ detail }) => updateAuth({ username: detail.value })}
                  />
                </FormField>
                <FormField label="密码">
                  <Input
                    type="password"
                    value={config.auth.password || ''}
                    onChange={({ detail }) => updateAuth({ password: detail.value })}
                  />
                </FormField>
              </ColumnLayout>
            )}

            {config.auth.type === 'bearer' && (
              <FormField
                label="Bearer Token"
                description="JWT 或其他类型的 Bearer Token"
              >
                <Input
                  type="password"
                  value={config.auth.token || ''}
                  onChange={({ detail }) => updateAuth({ token: detail.value })}
                  placeholder="eyJhbGciOiJIUzI1NiIs..."
                />
              </FormField>
            )}

            {config.auth.type === 'api_key' && (
              <SpaceBetween size="m">
                <FormField label="API Key">
                  <Input
                    type="password"
                    value={config.auth.apiKey || ''}
                    onChange={({ detail }) => updateAuth({ apiKey: detail.value })}
                  />
                </FormField>
                <ColumnLayout columns={2}>
                  <FormField label="Header 名称">
                    <Input
                      value={config.auth.apiKeyHeader || 'X-API-Key'}
                      onChange={({ detail }) => updateAuth({ apiKeyHeader: detail.value })}
                    />
                  </FormField>
                  <FormField label="前缀（可选）">
                    <Input
                      value={config.auth.apiKeyPrefix || ''}
                      onChange={({ detail }) => updateAuth({ apiKeyPrefix: detail.value })}
                      placeholder="例如：Bearer "
                    />
                  </FormField>
                </ColumnLayout>
                <Toggle
                  checked={config.auth.apiKeyInQuery || false}
                  onChange={({ detail }) => updateAuth({ apiKeyInQuery: detail.checked })}
                >
                  将 API Key 放在查询参数中
                </Toggle>
                {config.auth.apiKeyInQuery && (
                  <FormField label="查询参数名">
                    <Input
                      value={config.auth.apiKeyQueryParam || 'api_key'}
                      onChange={({ detail }) => updateAuth({ apiKeyQueryParam: detail.value })}
                    />
                  </FormField>
                )}
              </SpaceBetween>
            )}

            {config.auth.type === 'oauth2' && (
              <SpaceBetween size="m">
                <ColumnLayout columns={2}>
                  <FormField label="Client ID">
                    <Input
                      value={config.auth.clientId || ''}
                      onChange={({ detail }) => updateAuth({ clientId: detail.value })}
                    />
                  </FormField>
                  <FormField label="Client Secret">
                    <Input
                      type="password"
                      value={config.auth.clientSecret || ''}
                      onChange={({ detail }) => updateAuth({ clientSecret: detail.value })}
                    />
                  </FormField>
                </ColumnLayout>
                <FormField label="Token URL" description="用于获取 Access Token 的端点">
                  <Input
                    value={config.auth.tokenUrl || ''}
                    onChange={({ detail }) => updateAuth({ tokenUrl: detail.value })}
                    placeholder="https://auth.example.com/oauth/token"
                  />
                </FormField>
                <FormField label="Scope（可选）">
                  <Input
                    value={config.auth.scope || ''}
                    onChange={({ detail }) => updateAuth({ scope: detail.value })}
                    placeholder="read write"
                  />
                </FormField>
              </SpaceBetween>
            )}

            <ExpandableSection headerText="默认请求头" variant="footer">
              <AttributeEditor
                items={headerItems}
                onAddButtonClick={() => syncHeaders([...headerItems, { key: '', value: '' }])}
                onRemoveButtonClick={({ detail }) =>
                  syncHeaders(headerItems.filter((_, i) => i !== detail.itemIndex))
                }
                addButtonText="添加请求头"
                removeButtonText="移除"
                definition={[
                  {
                    label: 'Header 名称',
                    control: (item, index) => (
                      <Input
                        value={item.key}
                        onChange={({ detail }) => {
                          const newItems = [...headerItems];
                          newItems[index] = { ...newItems[index], key: detail.value };
                          syncHeaders(newItems);
                        }}
                        placeholder="Content-Type"
                      />
                    ),
                  },
                  {
                    label: 'Header 值',
                    control: (item, index) => (
                      <Input
                        value={item.value}
                        onChange={({ detail }) => {
                          const newItems = [...headerItems];
                          newItems[index] = { ...newItems[index], value: detail.value };
                          syncHeaders(newItems);
                        }}
                        placeholder="application/json"
                      />
                    ),
                  },
                ]}
                empty="暂无默认请求头"
              />
            </ExpandableSection>
          </SpaceBetween>
        </Container>
      ),
    },
    {
      title: '端点配置',
      description: '配置 API 端点（作为虚拟表）',
      content: (
        <Container
          header={
            <Header
              variant="h2"
              actions={
                <Button
                  iconName="add-plus"
                  onClick={() => {
                    setEditingEndpoint(createDefaultEndpoint());
                    setEditingEndpointIndex(null);
                  }}
                >
                  添加端点
                </Button>
              }
            >
              端点配置
            </Header>
          }
        >
          <SpaceBetween size="l">
            <Alert type="info">
              每个端点将作为一个虚拟表，您可以在数据集中查询这些端点。
            </Alert>

            {config.endpoints.length === 0 ? (
              <Box textAlign="center" padding="xl" color="text-body-secondary">
                暂无端点配置，请点击"添加端点"按钮创建
              </Box>
            ) : (
              <Table
                items={config.endpoints}
                columnDefinitions={[
                  {
                    id: 'name',
                    header: '端点名称',
                    cell: (item) => item.name,
                  },
                  {
                    id: 'method',
                    header: '方法',
                    cell: (item) => item.method,
                    width: 80,
                  },
                  {
                    id: 'path',
                    header: '路径',
                    cell: (item) => item.path,
                  },
                  {
                    id: 'dataPath',
                    header: '数据路径',
                    cell: (item) => item.dataPath || '-',
                  },
                  {
                    id: 'actions',
                    header: '操作',
                    cell: (item) => {
                      const idx = config.endpoints.indexOf(item);
                      return (
                        <SpaceBetween direction="horizontal" size="xs">
                          <Button
                            variant="icon"
                            iconName="edit"
                            onClick={() => {
                              setEditingEndpoint({ ...item });
                              setEditingEndpointIndex(idx);
                            }}
                          />
                          <Button
                            variant="icon"
                            iconName="remove"
                            onClick={() => removeEndpoint(idx)}
                          />
                        </SpaceBetween>
                      );
                    },
                    width: 100,
                  },
                ]}
                variant="embedded"
                empty="暂无端点"
              />
            )}
          </SpaceBetween>
        </Container>
      ),
    },
    {
      title: '测试连接',
      description: '验证配置并测试连接',
      content: (
        <Container header={<Header variant="h2">测试连接</Header>}>
          <SpaceBetween size="l">
            <Alert type="info">
              点击"测试连接"按钮验证您的配置是否正确。
            </Alert>

            <Box>
              <Header variant="h3">配置摘要</Header>
              <ColumnLayout columns={2} variant="text-grid">
                <div>
                  <Box variant="awsui-key-label">基础 URL</Box>
                  <div>{config.baseUrl}</div>
                </div>
                <div>
                  <Box variant="awsui-key-label">认证方式</Box>
                  <div>{AUTH_TYPE_OPTIONS.find((o) => o.value === config.auth.type)?.label}</div>
                </div>
                <div>
                  <Box variant="awsui-key-label">端点数量</Box>
                  <div>{config.endpoints.length} 个</div>
                </div>
                <div>
                  <Box variant="awsui-key-label">超时时间</Box>
                  <div>{config.timeoutSeconds} 秒</div>
                </div>
              </ColumnLayout>
            </Box>

            {config.endpoints.length > 0 && (
              <Box>
                <Header variant="h3">端点列表</Header>
                <ul>
                  {config.endpoints.map((endpoint, index) => (
                    <li key={index}>
                      <strong>{endpoint.name}</strong>: {endpoint.method} {endpoint.path}
                    </li>
                  ))}
                </ul>
              </Box>
            )}

            <SpaceBetween direction="horizontal" size="s">
              <Button
                onClick={handleTestConnection}
                loading={isTesting}
                disabled={!onTestConnection}
              >
                测试连接
              </Button>
              {testResult && (
                <StatusIndicator type={testResult.success ? 'success' : 'error'}>
                  {testResult.message}
                </StatusIndicator>
              )}
            </SpaceBetween>
          </SpaceBetween>
        </Container>
      ),
    },
  ];

  return (
    <>
      <Wizard
        i18nStrings={{
          stepNumberLabel: (stepNumber) => `步骤 ${stepNumber}`,
          collapsedStepsLabel: (stepNumber, stepsCount) => `步骤 ${stepNumber}/${stepsCount}`,
          skipToButtonLabel: (step) => `跳转到 ${step.title}`,
          navigationAriaLabel: '步骤',
          cancelButton: '取消',
          previousButton: '上一步',
          nextButton: '下一步',
          submitButton: '完成',
          optional: '可选',
        }}
        onNavigate={({ detail }) => setActiveStepIndex(detail.requestedStepIndex)}
        onCancel={onCancel}
        onSubmit={() => onComplete(config)}
        activeStepIndex={activeStepIndex}
        steps={steps}
        isLoadingNextStep={isTesting}
      />

      {/* 端点编辑对话框 */}
      {editingEndpoint && (
        <EndpointEditModal
          endpoint={editingEndpoint}
          onSave={(endpoint) => {
            if (editingEndpointIndex !== null) {
              updateEndpoint(editingEndpointIndex, endpoint);
            } else {
              addEndpoint(endpoint);
            }
            setEditingEndpoint(null);
            setEditingEndpointIndex(null);
          }}
          onCancel={() => {
            setEditingEndpoint(null);
            setEditingEndpointIndex(null);
          }}
        />
      )}
    </>
  );
}

// ============================================================================
// 端点编辑对话框
// ============================================================================

interface EndpointEditModalProps {
  endpoint: EndpointConfig;
  onSave: (endpoint: EndpointConfig) => void;
  onCancel: () => void;
}

function EndpointEditModal({ endpoint, onSave, onCancel }: EndpointEditModalProps) {
  const [localEndpoint, setLocalEndpoint] = useState<EndpointConfig>(endpoint);
  const [activeTab, setActiveTab] = useState('basic');

  const updateEndpoint = useCallback((updates: Partial<EndpointConfig>) => {
    setLocalEndpoint((prev) => ({ ...prev, ...updates }));
  }, []);

  const updatePagination = useCallback((updates: Partial<PaginationConfig>) => {
    setLocalEndpoint((prev) => ({
      ...prev,
      pagination: { ...(prev.pagination || { type: 'none' }), ...updates },
    }));
  }, []);

  // 字段映射状态
  const [fieldMappings, setFieldMappings] = useState<FieldMapping[]>(
    localEndpoint.fieldMappings || []
  );

  return (
    <Modal
      visible
      onDismiss={onCancel}
      size="large"
      header="配置端点"
      footer={
        <Box float="right">
          <SpaceBetween direction="horizontal" size="xs">
            <Button onClick={onCancel}>取消</Button>
            <Button
              variant="primary"
              onClick={() => onSave({ ...localEndpoint, fieldMappings })}
              disabled={!localEndpoint.name || !localEndpoint.path}
            >
              保存
            </Button>
          </SpaceBetween>
        </Box>
      }
    >
      <SpaceBetween size="l">
        {/* 基础信息 */}
        <ColumnLayout columns={2}>
          <FormField label="端点名称" description="作为虚拟表名使用">
            <Input
              value={localEndpoint.name}
              onChange={({ detail }) => updateEndpoint({ name: detail.value })}
              placeholder="users"
            />
          </FormField>
          <FormField label="HTTP 方法">
            <Select
              selectedOption={HTTP_METHOD_OPTIONS.find((o) => o.value === localEndpoint.method) || null}
              onChange={({ detail }) => updateEndpoint({ method: detail.selectedOption.value || 'GET' })}
              options={HTTP_METHOD_OPTIONS}
            />
          </FormField>
        </ColumnLayout>

        <FormField label="路径" description="相对于基础 URL 的路径">
          <Input
            value={localEndpoint.path}
            onChange={({ detail }) => updateEndpoint({ path: detail.value })}
            placeholder="/users"
          />
        </FormField>

        <FormField
          label="数据路径"
          description="响应 JSON 中数据数组的路径（如 data.items），留空则自动检测"
        >
          <Input
            value={localEndpoint.dataPath || ''}
            onChange={({ detail }) => updateEndpoint({ dataPath: detail.value })}
            placeholder="data.items"
          />
        </FormField>

        {/* 分页配置 */}
        <ExpandableSection headerText="分页配置" variant="footer">
          <SpaceBetween size="m">
            <FormField label="分页类型">
              <Select
                selectedOption={
                  PAGINATION_TYPE_OPTIONS.find(
                    (o) => o.value === (localEndpoint.pagination?.type || 'none')
                  ) || null
                }
                onChange={({ detail }) =>
                  updatePagination({ type: detail.selectedOption.value as PaginationType })
                }
                options={PAGINATION_TYPE_OPTIONS}
              />
            </FormField>

            {localEndpoint.pagination?.type === 'offset' && (
              <ColumnLayout columns={2}>
                <FormField label="Offset 参数名">
                  <Input
                    value={localEndpoint.pagination.offsetParam || 'offset'}
                    onChange={({ detail }) => updatePagination({ offsetParam: detail.value })}
                  />
                </FormField>
                <FormField label="Limit 参数名">
                  <Input
                    value={localEndpoint.pagination.limitParam || 'limit'}
                    onChange={({ detail }) => updatePagination({ limitParam: detail.value })}
                  />
                </FormField>
                <FormField label="每页大小">
                  <Input
                    type="number"
                    value={String(localEndpoint.pagination.pageSize || 100)}
                    onChange={({ detail }) =>
                      updatePagination({ pageSize: parseInt(detail.value) || 100 })
                    }
                  />
                </FormField>
                <FormField label="总数路径（可选）">
                  <Input
                    value={localEndpoint.pagination.totalPath || ''}
                    onChange={({ detail }) => updatePagination({ totalPath: detail.value })}
                    placeholder="meta.total"
                  />
                </FormField>
              </ColumnLayout>
            )}

            {localEndpoint.pagination?.type === 'cursor' && (
              <ColumnLayout columns={2}>
                <FormField label="Cursor 参数名">
                  <Input
                    value={localEndpoint.pagination.cursorParam || 'cursor'}
                    onChange={({ detail }) => updatePagination({ cursorParam: detail.value })}
                  />
                </FormField>
                <FormField label="下一页 Cursor 路径">
                  <Input
                    value={localEndpoint.pagination.nextCursorPath || ''}
                    onChange={({ detail }) => updatePagination({ nextCursorPath: detail.value })}
                    placeholder="meta.next_cursor"
                  />
                </FormField>
              </ColumnLayout>
            )}
          </SpaceBetween>
        </ExpandableSection>

        {/* 字段映射 */}
        <ExpandableSection headerText="字段映射（可选）" variant="footer">
          <SpaceBetween size="s">
            <Alert type="info">
              如果不配置字段映射，系统将自动从响应数据中推断字段。
            </Alert>
            <AttributeEditor
              items={fieldMappings}
              onAddButtonClick={() =>
                setFieldMappings([...fieldMappings, { sourcePath: '', targetName: '' }])
              }
              onRemoveButtonClick={({ detail }) =>
                setFieldMappings(fieldMappings.filter((_, i) => i !== detail.itemIndex))
              }
              addButtonText="添加映射"
              removeButtonText="移除"
              definition={[
                {
                  label: '源路径',
                  control: (item, index) => (
                    <Input
                      value={item.sourcePath}
                      onChange={({ detail }) => {
                        const newMappings = [...fieldMappings];
                        newMappings[index] = { ...newMappings[index], sourcePath: detail.value };
                        setFieldMappings(newMappings);
                      }}
                      placeholder="user.name"
                    />
                  ),
                },
                {
                  label: '目标名称',
                  control: (item, index) => (
                    <Input
                      value={item.targetName}
                      onChange={({ detail }) => {
                        const newMappings = [...fieldMappings];
                        newMappings[index] = { ...newMappings[index], targetName: detail.value };
                        setFieldMappings(newMappings);
                      }}
                      placeholder="user_name"
                    />
                  ),
                },
                {
                  label: '类型',
                  control: (item, index) => (
                    <Select
                      selectedOption={DATA_TYPE_OPTIONS.find((o) => o.value === item.targetType) || null}
                      onChange={({ detail }) => {
                        const newMappings = [...fieldMappings];
                        newMappings[index] = {
                          ...newMappings[index],
                          targetType: detail.selectedOption?.value,
                        };
                        setFieldMappings(newMappings);
                      }}
                      options={DATA_TYPE_OPTIONS}
                      placeholder="自动"
                    />
                  ),
                },
              ]}
              empty="暂无字段映射，将自动推断"
            />
          </SpaceBetween>
        </ExpandableSection>
      </SpaceBetween>
    </Modal>
  );
}

