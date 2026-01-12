/**
 * ETL 设计器页面
 *
 * 提供可视化的 ETL 流程设计功能，支持：
 * - 从节点调色板拖拽添加节点
 * - 画布上连接节点构建数据流
 * - 配置面板编辑节点属性
 * - 流程的保存、运行和导出
 */

import React, { useState, useCallback, useEffect, useMemo } from 'react';
import { useParams, useNavigate, useSearchParams } from 'react-router-dom';
import {
  ContentLayout,
  Header,
  Grid,
  Button,
  SpaceBetween,
  BreadcrumbGroup,
  Modal,
  FormField,
  Input,
  Alert,
  Box,
  Spinner,
  Container,
  Select,
  Textarea,
  Tabs,
  Toggle,
  ColumnLayout,
  Badge,
  Icon,
} from '@cloudscape-design/components';
import type { SelectProps, BreadcrumbGroupProps } from '@cloudscape-design/components';

import type {
  ETLPipeline,
  ETLNode,
  ETLEdge,
  ETLNodeType,
  SourceNodeConfig,
  DestinationNodeConfig,
  FilterNodeConfig,
  TransformNodeConfig,
  AggregateNodeConfig,
  JoinNodeConfig,
  SortNodeConfig,
  ETLNodeDefinition,
} from '@/types';
import { ETL_NODE_DEFINITIONS } from '@/types';
import { ETLPalette } from '@/components/etl/ETLPalette';
import { ETLCanvas, type NodesChangeEvent, type EdgesChangeEvent } from '@/components/etl/ETLCanvas';
import { apiClient } from '@/services';
import { useUIStore } from '@/stores';

// ============================================================================
// 类型定义
// ============================================================================

/** 页面模式 */
type PageMode = 'new' | 'edit' | 'view';

/** 保存状态 */
type SaveStatus = 'idle' | 'saving' | 'saved' | 'error';

/** 运行状态 */
type RunStatus = 'idle' | 'running' | 'success' | 'failed';

// ============================================================================
// 辅助函数
// ============================================================================

/** 生成唯一 ID */
function generateId(): string {
  return `${Date.now()}-${Math.random().toString(36).substr(2, 9)}`;
}

/** 创建空的 ETL 流程 */
function createEmptyPipeline(name: string = '未命名流程'): Omit<ETLPipeline, 'id' | 'createdAt' | 'updatedAt' | 'createdBy'> {
  return {
    name,
    description: '',
    nodes: [],
    edges: [],
    variables: [],
    status: 'draft',
    tags: [],
  };
}

/** 获取节点类型的中文名称 */
function getNodeTypeName(type: ETLNodeType): string {
  const names: Record<ETLNodeType, string> = {
    source: '数据源',
    transform: '字段转换',
    filter: '数据过滤',
    aggregate: '聚合计算',
    join: '数据联接',
    union: '数据合并',
    split: '条件分支',
    lookup: '维表查找',
    sort: '数据排序',
    deduplicate: '数据去重',
    expression: '表达式计算',
    script: '脚本处理',
    destination: '数据目标',
    custom: '自定义节点',
  };
  return names[type] || type;
}

// ============================================================================
// ETL 配置面板组件
// ============================================================================

interface ETLConfigPanelProps {
  node: ETLNode | null;
  onUpdate: (node: ETLNode) => void;
  onClose: () => void;
}

const ETLConfigPanel: React.FC<ETLConfigPanelProps> = ({ node, onUpdate, onClose }) => {
  const { resolvedTheme } = useUIStore();
  const isDark = resolvedTheme === 'dark';

  const [localNode, setLocalNode] = useState<ETLNode | null>(node);

  // 当外部 node 变化时同步
  useEffect(() => {
    setLocalNode(node);
  }, [node]);

  if (!localNode) {
    return (
      <div
        style={{
          height: '100%',
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'center',
          backgroundColor: isDark ? '#0f1b2a' : '#ffffff',
          padding: 24,
        }}
      >
        <Box textAlign="center" color="text-status-inactive">
          <Icon name="settings" size="big" />
          <Box margin={{ top: 's' }}>选择节点以查看配置</Box>
        </Box>
      </div>
    );
  }

  const handleNameChange = (value: string) => {
    setLocalNode((prev) => (prev ? { ...prev, name: value } : null));
  };

  const handleDescriptionChange = (value: string) => {
    setLocalNode((prev) => (prev ? { ...prev, description: value } : null));
  };

  const handleConfigChange = (key: string, value: unknown) => {
    setLocalNode((prev) =>
      prev
        ? {
            ...prev,
            config: { ...prev.config, [key]: value },
          }
        : null
    );
  };

  const handleApply = () => {
    if (localNode) {
      onUpdate(localNode);
    }
  };

  // 渲染特定类型节点的配置表单
  const renderTypeSpecificConfig = () => {
    switch (localNode.type) {
      case 'source':
        return renderSourceConfig();
      case 'destination':
        return renderDestinationConfig();
      case 'filter':
        return renderFilterConfig();
      case 'transform':
        return renderTransformConfig();
      case 'aggregate':
        return renderAggregateConfig();
      case 'join':
        return renderJoinConfig();
      case 'sort':
        return renderSortConfig();
      default:
        return renderGenericConfig();
    }
  };

  // 数据源节点配置
  const renderSourceConfig = () => {
    const config = localNode.config as SourceNodeConfig;
    return (
      <SpaceBetween size="m">
        <FormField label="数据源类型">
          <Select
            selectedOption={{
              value: config.sourceType || 'database',
              label:
                config.sourceType === 'database'
                  ? '数据库'
                  : config.sourceType === 'file'
                    ? '文件'
                    : config.sourceType === 'api'
                      ? 'API'
                      : config.sourceType === 'stream'
                        ? '流数据'
                        : '数据集',
            }}
            options={[
              { value: 'database', label: '数据库' },
              { value: 'file', label: '文件' },
              { value: 'api', label: 'API' },
              { value: 'stream', label: '流数据' },
              { value: 'dataset', label: '数据集' },
            ]}
            onChange={(e) => handleConfigChange('sourceType', e.detail.selectedOption.value)}
          />
        </FormField>
        {config.sourceType === 'database' && (
          <>
            <FormField label="表名">
              <Input
                value={config.tableName || ''}
                onChange={(e) => handleConfigChange('tableName', e.detail.value)}
                placeholder="输入表名"
              />
            </FormField>
            <FormField label="查询语句（可选）">
              <Textarea
                value={config.query || ''}
                onChange={(e) => handleConfigChange('query', e.detail.value)}
                placeholder="SELECT * FROM table"
                rows={4}
              />
            </FormField>
          </>
        )}
        {config.sourceType === 'file' && (
          <>
            <FormField label="文件路径">
              <Input
                value={config.filePath || ''}
                onChange={(e) => handleConfigChange('filePath', e.detail.value)}
                placeholder="/path/to/file"
              />
            </FormField>
            <FormField label="文件格式">
              <Select
                selectedOption={{
                  value: config.fileFormat || 'csv',
                  label: config.fileFormat?.toUpperCase() || 'CSV',
                }}
                options={[
                  { value: 'csv', label: 'CSV' },
                  { value: 'json', label: 'JSON' },
                  { value: 'parquet', label: 'Parquet' },
                  { value: 'excel', label: 'Excel' },
                ]}
                onChange={(e) => handleConfigChange('fileFormat', e.detail.selectedOption.value)}
              />
            </FormField>
          </>
        )}
      </SpaceBetween>
    );
  };

  // 目标节点配置
  const renderDestinationConfig = () => {
    const config = localNode.config as DestinationNodeConfig;
    return (
      <SpaceBetween size="m">
        <FormField label="目标类型">
          <Select
            selectedOption={{
              value: config.destinationType || 'database',
              label:
                config.destinationType === 'database'
                  ? '数据库'
                  : config.destinationType === 'file'
                    ? '文件'
                    : config.destinationType === 'api'
                      ? 'API'
                      : '数据集',
            }}
            options={[
              { value: 'database', label: '数据库' },
              { value: 'file', label: '文件' },
              { value: 'api', label: 'API' },
              { value: 'dataset', label: '数据集' },
            ]}
            onChange={(e) => handleConfigChange('destinationType', e.detail.selectedOption.value)}
          />
        </FormField>
        <FormField label="写入模式">
          <Select
            selectedOption={{
              value: config.writeMode || 'append',
              label:
                config.writeMode === 'append'
                  ? '追加'
                  : config.writeMode === 'overwrite'
                    ? '覆盖'
                    : config.writeMode === 'upsert'
                      ? '更新插入'
                      : '合并',
            }}
            options={[
              { value: 'append', label: '追加' },
              { value: 'overwrite', label: '覆盖' },
              { value: 'upsert', label: '更新插入' },
              { value: 'merge', label: '合并' },
            ]}
            onChange={(e) => handleConfigChange('writeMode', e.detail.selectedOption.value)}
          />
        </FormField>
        {config.destinationType === 'database' && (
          <FormField label="目标表名">
            <Input
              value={config.tableName || ''}
              onChange={(e) => handleConfigChange('tableName', e.detail.value)}
              placeholder="输入目标表名"
            />
          </FormField>
        )}
        <FormField label="批次大小">
          <Input
            type="number"
            value={String(config.batchSize || 1000)}
            onChange={(e) => handleConfigChange('batchSize', parseInt(e.detail.value) || 1000)}
          />
        </FormField>
      </SpaceBetween>
    );
  };

  // 过滤节点配置
  const renderFilterConfig = () => {
    const config = localNode.config as FilterNodeConfig;
    return (
      <SpaceBetween size="m">
        <FormField label="条件组合方式">
          <Select
            selectedOption={{
              value: config.combineMode || 'and',
              label: config.combineMode === 'or' ? '或（OR）' : '与（AND）',
            }}
            options={[
              { value: 'and', label: '与（AND）' },
              { value: 'or', label: '或（OR）' },
            ]}
            onChange={(e) => handleConfigChange('combineMode', e.detail.selectedOption.value)}
          />
        </FormField>
        <Box>
          <Box variant="awsui-key-label">过滤条件</Box>
          <Box color="text-status-inactive" fontSize="body-s">
            条件配置将在后续版本中支持可视化编辑
          </Box>
        </Box>
      </SpaceBetween>
    );
  };

  // 转换节点配置
  const renderTransformConfig = () => {
    const config = localNode.config as TransformNodeConfig;
    return (
      <SpaceBetween size="m">
        <FormField label="转换类型">
          <Select
            selectedOption={{
              value: config.transformType || 'rename',
              label:
                config.transformType === 'rename'
                  ? '重命名'
                  : config.transformType === 'cast'
                    ? '类型转换'
                    : config.transformType === 'derive'
                      ? '派生字段'
                      : config.transformType === 'drop'
                        ? '删除字段'
                        : '字段重排',
            }}
            options={[
              { value: 'rename', label: '重命名' },
              { value: 'cast', label: '类型转换' },
              { value: 'derive', label: '派生字段' },
              { value: 'drop', label: '删除字段' },
              { value: 'reorder', label: '字段重排' },
            ]}
            onChange={(e) => handleConfigChange('transformType', e.detail.selectedOption.value)}
          />
        </FormField>
        <Box>
          <Box variant="awsui-key-label">字段映射</Box>
          <Box color="text-status-inactive" fontSize="body-s">
            字段映射配置将在后续版本中支持可视化编辑
          </Box>
        </Box>
      </SpaceBetween>
    );
  };

  // 聚合节点配置
  const renderAggregateConfig = () => {
    const config = localNode.config as AggregateNodeConfig;
    return (
      <SpaceBetween size="m">
        <FormField label="分组字段" description="用逗号分隔多个字段">
          <Input
            value={(config.groupByFields || []).join(', ')}
            onChange={(e) =>
              handleConfigChange(
                'groupByFields',
                e.detail.value.split(',').map((s) => s.trim()).filter(Boolean)
              )
            }
            placeholder="field1, field2"
          />
        </FormField>
        <Box>
          <Box variant="awsui-key-label">聚合配置</Box>
          <Box color="text-status-inactive" fontSize="body-s">
            聚合函数配置将在后续版本中支持可视化编辑
          </Box>
        </Box>
      </SpaceBetween>
    );
  };

  // 联接节点配置
  const renderJoinConfig = () => {
    const config = localNode.config as JoinNodeConfig;
    return (
      <SpaceBetween size="m">
        <FormField label="联接类型">
          <Select
            selectedOption={{
              value: config.joinType || 'inner',
              label:
                config.joinType === 'inner'
                  ? '内联接'
                  : config.joinType === 'left'
                    ? '左联接'
                    : config.joinType === 'right'
                      ? '右联接'
                      : config.joinType === 'full'
                        ? '全联接'
                        : '交叉联接',
            }}
            options={[
              { value: 'inner', label: '内联接' },
              { value: 'left', label: '左联接' },
              { value: 'right', label: '右联接' },
              { value: 'full', label: '全联接' },
              { value: 'cross', label: '交叉联接' },
            ]}
            onChange={(e) => handleConfigChange('joinType', e.detail.selectedOption.value)}
          />
        </FormField>
        <FormField label="左表键" description="用逗号分隔多个字段">
          <Input
            value={(config.leftKey || []).join(', ')}
            onChange={(e) =>
              handleConfigChange(
                'leftKey',
                e.detail.value.split(',').map((s) => s.trim()).filter(Boolean)
              )
            }
            placeholder="key1, key2"
          />
        </FormField>
        <FormField label="右表键" description="用逗号分隔多个字段">
          <Input
            value={(config.rightKey || []).join(', ')}
            onChange={(e) =>
              handleConfigChange(
                'rightKey',
                e.detail.value.split(',').map((s) => s.trim()).filter(Boolean)
              )
            }
            placeholder="key1, key2"
          />
        </FormField>
      </SpaceBetween>
    );
  };

  // 排序节点配置
  const renderSortConfig = () => {
    const config = localNode.config as SortNodeConfig;
    return (
      <SpaceBetween size="m">
        <Box>
          <Box variant="awsui-key-label">排序字段</Box>
          <Box color="text-status-inactive" fontSize="body-s">
            排序字段配置将在后续版本中支持可视化编辑
          </Box>
        </Box>
      </SpaceBetween>
    );
  };

  // 通用配置
  const renderGenericConfig = () => {
    return (
      <Box color="text-status-inactive">
        <SpaceBetween size="s" alignItems="center">
          <Icon name="status-info" />
          <span>此节点类型的详细配置将在后续版本中支持</span>
        </SpaceBetween>
      </Box>
    );
  };

  return (
    <div
      style={{
        height: '100%',
        display: 'flex',
        flexDirection: 'column',
        backgroundColor: isDark ? '#0f1b2a' : '#ffffff',
      }}
    >
      {/* 标题栏 */}
      <div
        style={{
          padding: '16px',
          borderBottom: `1px solid ${isDark ? '#354150' : '#e9ebed'}`,
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'space-between',
        }}
      >
        <SpaceBetween direction="horizontal" size="xs" alignItems="center">
          <Badge color="blue">{getNodeTypeName(localNode.type)}</Badge>
          <Box fontSize="heading-s" fontWeight="bold">
            节点配置
          </Box>
        </SpaceBetween>
        <Button iconName="close" variant="icon" onClick={onClose} ariaLabel="关闭" />
      </div>

      {/* 配置内容 */}
      <div style={{ flex: 1, overflow: 'auto', padding: 16 }}>
        <SpaceBetween size="l">
          {/* 基本信息 */}
          <Container header={<Header variant="h3">基本信息</Header>}>
            <SpaceBetween size="m">
              <FormField label="节点名称">
                <Input value={localNode.name} onChange={(e) => handleNameChange(e.detail.value)} />
              </FormField>
              <FormField label="描述">
                <Textarea
                  value={localNode.description || ''}
                  onChange={(e) => handleDescriptionChange(e.detail.value)}
                  placeholder="添加节点描述..."
                  rows={2}
                />
              </FormField>
            </SpaceBetween>
          </Container>

          {/* 类型特定配置 */}
          <Container header={<Header variant="h3">节点配置</Header>}>
            {renderTypeSpecificConfig()}
          </Container>
        </SpaceBetween>
      </div>

      {/* 底部操作栏 */}
      <div
        style={{
          padding: '12px 16px',
          borderTop: `1px solid ${isDark ? '#354150' : '#e9ebed'}`,
          display: 'flex',
          justifyContent: 'flex-end',
          gap: 8,
        }}
      >
        <Button onClick={onClose}>取消</Button>
        <Button variant="primary" onClick={handleApply}>
          应用
        </Button>
      </div>
    </div>
  );
};

// ============================================================================
// 主组件：ETL 设计器页面
// ============================================================================

export default function ETLDesignerPage() {
  const { id } = useParams<{ id: string }>();
  const [searchParams] = useSearchParams();
  const navigate = useNavigate();
  const { resolvedTheme } = useUIStore();
  const isDark = resolvedTheme === 'dark';

  // 确定页面模式
  const mode: PageMode = useMemo(() => {
    if (!id || id === 'new') return 'new';
    if (searchParams.get('view') === 'true') return 'view';
    return 'edit';
  }, [id, searchParams]);

  // 流程数据状态
  const [pipeline, setPipeline] = useState<ETLPipeline | null>(null);
  const [nodes, setNodes] = useState<ETLNode[]>([]);
  const [edges, setEdges] = useState<ETLEdge[]>([]);

  // 选中状态
  const [selectedNodeId, setSelectedNodeId] = useState<string | null>(null);

  // 操作状态
  const [saveStatus, setSaveStatus] = useState<SaveStatus>('idle');
  const [runStatus, setRunStatus] = useState<RunStatus>('idle');
  const [isLoading, setIsLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  // 对话框状态
  const [showNewDialog, setShowNewDialog] = useState(false);
  const [showExportDialog, setShowExportDialog] = useState(false);
  const [newPipelineName, setNewPipelineName] = useState('');

  // 获取选中的节点
  const selectedNode = useMemo(() => {
    return nodes.find((n) => n.id === selectedNodeId) || null;
  }, [nodes, selectedNodeId]);

  // 加载现有流程
  useEffect(() => {
    if (mode === 'new') {
      // 新建模式：显示命名对话框
      setShowNewDialog(true);
      return;
    }

    if (id && id !== 'new') {
      loadPipeline(id);
    }
  }, [id, mode]);

  // 加载流程数据
  const loadPipeline = async (pipelineId: string) => {
    setIsLoading(true);
    setError(null);

    try {
      const data = await apiClient.get<ETLPipeline>(`/etl/pipelines/${pipelineId}`);
      setPipeline(data);
      setNodes(data.nodes || []);
      setEdges(data.edges || []);
    } catch (err: any) {
      console.error('加载 ETL 流程失败:', err);
      setError(err.message || '加载流程失败');
    } finally {
      setIsLoading(false);
    }
  };

  // 创建新流程
  const handleCreatePipeline = useCallback(async () => {
    if (!newPipelineName.trim()) return;

    setIsLoading(true);
    setError(null);

    try {
      const newPipeline = createEmptyPipeline(newPipelineName);
      const created = await apiClient.post<ETLPipeline>('/etl/pipelines', newPipeline);
      setPipeline(created);
      setNodes([]);
      setEdges([]);
      setShowNewDialog(false);
      // 更新 URL 为新创建的流程 ID
      navigate(`/etl/designer/${created.id}`, { replace: true });
    } catch (err: any) {
      console.error('创建 ETL 流程失败:', err);
      // 在开发环境中，允许在本地创建
      const localPipeline: ETLPipeline = {
        id: generateId(),
        name: newPipelineName,
        description: '',
        nodes: [],
        edges: [],
        variables: [],
        createdAt: new Date().toISOString(),
        updatedAt: new Date().toISOString(),
        createdBy: 'local',
        status: 'draft',
        tags: [],
      };
      setPipeline(localPipeline);
      setNodes([]);
      setEdges([]);
      setShowNewDialog(false);
    } finally {
      setIsLoading(false);
    }
  }, [newPipelineName, navigate]);

  // 保存流程
  const handleSave = useCallback(async () => {
    if (!pipeline) return;

    setSaveStatus('saving');

    try {
      const updatedPipeline: ETLPipeline = {
        ...pipeline,
        nodes,
        edges,
        updatedAt: new Date().toISOString(),
      };

      if (pipeline.id) {
        await apiClient.put(`/etl/pipelines/${pipeline.id}`, updatedPipeline);
      } else {
        const created = await apiClient.post<ETLPipeline>('/etl/pipelines', updatedPipeline);
        setPipeline(created);
      }

      setSaveStatus('saved');
      // 3秒后重置状态
      setTimeout(() => setSaveStatus('idle'), 3000);
    } catch (err: any) {
      console.error('保存 ETL 流程失败:', err);
      setSaveStatus('error');
      // 5秒后重置状态
      setTimeout(() => setSaveStatus('idle'), 5000);
    }
  }, [pipeline, nodes, edges]);

  // 运行流程
  const handleRun = useCallback(async () => {
    if (!pipeline?.id) {
      setError('请先保存流程');
      return;
    }

    setRunStatus('running');

    try {
      await apiClient.post(`/etl/pipelines/${pipeline.id}/execute`);
      setRunStatus('success');
      // 5秒后重置状态
      setTimeout(() => setRunStatus('idle'), 5000);
    } catch (err: any) {
      console.error('运行 ETL 流程失败:', err);
      setRunStatus('failed');
      // 5秒后重置状态
      setTimeout(() => setRunStatus('idle'), 5000);
    }
  }, [pipeline]);

  // 导出流程配置
  const handleExport = useCallback(() => {
    if (!pipeline) return;

    const exportData: ETLPipeline = {
      ...pipeline,
      nodes,
      edges,
    };

    const blob = new Blob([JSON.stringify(exportData, null, 2)], {
      type: 'application/json',
    });
    const url = URL.createObjectURL(blob);
    const link = document.createElement('a');
    link.href = url;
    link.download = `${pipeline.name || 'etl-pipeline'}.json`;
    document.body.appendChild(link);
    link.click();
    document.body.removeChild(link);
    URL.revokeObjectURL(url);

    setShowExportDialog(false);
  }, [pipeline, nodes, edges]);

  // 处理节点变更
  const handleNodesChange = useCallback((event: NodesChangeEvent) => {
    switch (event.type) {
      case 'add':
        if (event.node) {
          setNodes((prev) => [...prev, event.node!]);
        }
        break;
      case 'remove':
        if (event.nodeId) {
          setNodes((prev) => prev.filter((n) => n.id !== event.nodeId));
          // 同时移除相关的连接线
          setEdges((prev) =>
            prev.filter((e) => e.sourceNodeId !== event.nodeId && e.targetNodeId !== event.nodeId)
          );
        }
        break;
      case 'update':
        if (event.node) {
          setNodes((prev) => prev.map((n) => (n.id === event.node!.id ? event.node! : n)));
        }
        break;
      case 'move':
        if (event.nodeId && event.position) {
          setNodes((prev) =>
            prev.map((n) => (n.id === event.nodeId ? { ...n, position: event.position! } : n))
          );
        }
        break;
    }
  }, []);

  // 处理连接线变更
  const handleEdgesChange = useCallback((event: EdgesChangeEvent) => {
    switch (event.type) {
      case 'add':
        if (event.edge) {
          setEdges((prev) => [...prev, event.edge!]);
        }
        break;
      case 'remove':
        if (event.edgeId) {
          setEdges((prev) => prev.filter((e) => e.id !== event.edgeId));
        }
        break;
    }
  }, []);

  // 处理节点选择
  const handleNodeSelect = useCallback((nodeId: string | null) => {
    setSelectedNodeId(nodeId);
  }, []);

  // 更新节点配置
  const handleUpdateNode = useCallback((updatedNode: ETLNode) => {
    setNodes((prev) => prev.map((n) => (n.id === updatedNode.id ? updatedNode : n)));
  }, []);

  // 关闭配置面板
  const handleCloseConfigPanel = useCallback(() => {
    setSelectedNodeId(null);
  }, []);

  // 处理从调色板拖拽节点
  const handlePaletteDragStart = useCallback(
    (event: React.DragEvent, definition: ETLNodeDefinition) => {
      // ETLCanvas 组件会处理拖放逻辑
    },
    []
  );

  // 处理调色板节点点击（直接添加到画布）
  const handlePaletteNodeClick = useCallback((definition: ETLNodeDefinition) => {
    // 在画布中心位置添加节点
    const newNode: ETLNode = {
      id: `node-${Date.now()}`,
      type: definition.type,
      name: definition.name,
      description: definition.description,
      position: {
        x: 200 + Math.random() * 200,
        y: 100 + Math.random() * 200,
      },
      config: { ...definition.defaultConfig },
      inputPorts: definition.inputPorts.map((p, i) => ({
        ...p,
        id: `${definition.type}-input-${i}`,
      })),
      outputPorts: definition.outputPorts.map((p, i) => ({
        ...p,
        id: `${definition.type}-output-${i}`,
      })),
    };

    setNodes((prev) => [...prev, newNode]);
    setSelectedNodeId(newNode.id);
  }, []);

  // 面包屑导航
  const breadcrumbs: BreadcrumbGroupProps.Item[] = [
    { text: '首页', href: '/' },
    { text: 'ETL 管理', href: '/etl' },
    {
      text: mode === 'new' ? '新建流程' : pipeline?.name || '编辑流程',
      href: '#',
    },
  ];

  // 加载状态
  if (isLoading && mode !== 'new') {
    return (
      <ContentLayout
        header={<Header>ETL 设计器</Header>}
      >
        <Box textAlign="center" padding="xxl">
          <Spinner size="large" />
          <Box margin={{ top: 's' }}>加载中...</Box>
        </Box>
      </ContentLayout>
    );
  }

  // 错误状态
  if (error && mode !== 'new') {
    return (
      <ContentLayout
        header={<Header>ETL 设计器</Header>}
      >
        <Alert type="error" header="加载失败">
          {error}
          <Box margin={{ top: 's' }}>
            <Button onClick={() => navigate('/etl')}>返回列表</Button>
          </Box>
        </Alert>
      </ContentLayout>
    );
  }

  return (
    <>
      <ContentLayout
        header={
          <SpaceBetween size="m">
            <BreadcrumbGroup items={breadcrumbs} />
            <Header
              variant="h1"
              actions={
                <SpaceBetween direction="horizontal" size="xs">
                  {/* 保存按钮 */}
                  <Button
                    iconName={
                      saveStatus === 'saving'
                        ? 'status-in-progress'
                        : saveStatus === 'saved'
                          ? 'status-positive'
                          : saveStatus === 'error'
                            ? 'status-negative'
                            : 'upload'
                    }
                    onClick={handleSave}
                    loading={saveStatus === 'saving'}
                    disabled={mode === 'view'}
                  >
                    {saveStatus === 'saving'
                      ? '保存中...'
                      : saveStatus === 'saved'
                        ? '已保存'
                        : saveStatus === 'error'
                          ? '保存失败'
                          : '保存'}
                  </Button>

                  {/* 运行按钮 */}
                  <Button
                    iconName={
                      runStatus === 'running'
                        ? 'status-in-progress'
                        : runStatus === 'success'
                          ? 'status-positive'
                          : runStatus === 'failed'
                            ? 'status-negative'
                            : 'caret-right-filled'
                    }
                    variant="primary"
                    onClick={handleRun}
                    loading={runStatus === 'running'}
                    disabled={mode === 'view' || !pipeline?.id}
                  >
                    {runStatus === 'running'
                      ? '运行中...'
                      : runStatus === 'success'
                        ? '运行成功'
                        : runStatus === 'failed'
                          ? '运行失败'
                          : '运行'}
                  </Button>

                  {/* 导出按钮 */}
                  <Button iconName="download" onClick={() => setShowExportDialog(true)}>
                    导出
                  </Button>
                </SpaceBetween>
              }
            >
              {pipeline?.name || '新建 ETL 流程'}
            </Header>
          </SpaceBetween>
        }
      >
        {/* 主布局：三栏结构 */}
        <div
          style={{
            display: 'grid',
            gridTemplateColumns: '280px 1fr 320px',
            gap: 16,
            height: 'calc(100vh - 200px)',
            minHeight: 600,
          }}
        >
          {/* 左侧：节点调色板 */}
          <div
            style={{
              borderRadius: 8,
              overflow: 'hidden',
              border: `1px solid ${isDark ? '#354150' : '#e9ebed'}`,
            }}
          >
            <ETLPalette
              onDragStart={handlePaletteDragStart}
              onNodeClick={handlePaletteNodeClick}
            />
          </div>

          {/* 中间：画布 */}
          <div
            style={{
              borderRadius: 8,
              overflow: 'hidden',
              border: `1px solid ${isDark ? '#354150' : '#e9ebed'}`,
            }}
          >
            <ETLCanvas
              nodes={nodes}
              edges={edges}
              onNodesChange={handleNodesChange}
              onEdgesChange={handleEdgesChange}
              onNodeSelect={handleNodeSelect}
              selectedNodeId={selectedNodeId}
              readOnly={mode === 'view'}
            />
          </div>

          {/* 右侧：配置面板 */}
          <div
            style={{
              borderRadius: 8,
              overflow: 'hidden',
              border: `1px solid ${isDark ? '#354150' : '#e9ebed'}`,
            }}
          >
            <ETLConfigPanel
              node={selectedNode}
              onUpdate={handleUpdateNode}
              onClose={handleCloseConfigPanel}
            />
          </div>
        </div>
      </ContentLayout>

      {/* 新建流程对话框 */}
      <Modal
        visible={showNewDialog}
        onDismiss={() => navigate('/etl')}
        header="创建 ETL 流程"
        footer={
          <SpaceBetween direction="horizontal" size="xs">
            <Button onClick={() => navigate('/etl')}>取消</Button>
            <Button
              variant="primary"
              onClick={handleCreatePipeline}
              loading={isLoading}
              disabled={!newPipelineName.trim()}
            >
              创建
            </Button>
          </SpaceBetween>
        }
      >
        <FormField label="流程名称" description="为 ETL 流程输入一个描述性的名称">
          <Input
            value={newPipelineName}
            onChange={(e) => setNewPipelineName(e.detail.value)}
            placeholder="例如：销售数据同步"
            autoFocus
          />
        </FormField>
      </Modal>

      {/* 导出确认对话框 */}
      <Modal
        visible={showExportDialog}
        onDismiss={() => setShowExportDialog(false)}
        header="导出流程配置"
        footer={
          <SpaceBetween direction="horizontal" size="xs">
            <Button onClick={() => setShowExportDialog(false)}>取消</Button>
            <Button variant="primary" onClick={handleExport}>
              导出 JSON
            </Button>
          </SpaceBetween>
        }
      >
        <SpaceBetween size="m">
          <Box>
            将导出当前流程的完整配置，包括所有节点和连接关系。
            导出的 JSON 文件可用于备份或在其他环境中导入。
          </Box>
          <Alert type="info">
            导出文件名: <strong>{pipeline?.name || 'etl-pipeline'}.json</strong>
          </Alert>
        </SpaceBetween>
      </Modal>
    </>
  );
}
