/**
 * 数据建模页面
 *
 * 可视化数据建模工具，支持 ER 图编辑、字段配置和关系管理。
 * 注意：此页面不使用 AppLayout，因为 App.tsx 已有全局 AppLayout。
 */

import React, { useState, useCallback, useMemo, useEffect } from 'react';
import { useParams, useNavigate } from 'react-router-dom';
import {
  Alert,
  Badge,
  Box,
  BreadcrumbGroup,
  Button,
  ButtonDropdown,
  Container,
  ContentLayout,
  Flashbar,
  FormField,
  Grid,
  Header,
  Input,
  Modal,
  SpaceBetween,
  Spinner,
  StatusIndicator,
  Table,
  Tabs,
  TextContent,
  Toggle,
} from '@cloudscape-design/components';
import { ERDiagramEditor, LayoutPosition } from '../components/modeling/ERDiagramEditor';
import { FieldConfigPanel } from '../components/modeling/FieldConfigPanel';
import { CalculatedFieldEditor } from '../components/modeling/CalculatedFieldEditor';
import { datasetService } from '../services/dataset.service';
import type {
  Dataset,
  DatasetSchemaConfig,
  DatasetTableConfig as TableConfig,
  FieldConfig,
  RelationshipConfig,
  CalculatedField,
  ValidateExpressionResult,
} from '../types';

// 初始空配置
const emptySchemaConfig: DatasetSchemaConfig = {
  tables: [],
  relationships: [],
  calculatedFields: [],
  hierarchies: [],
};

// ============================================================================
// 页面组件
// ============================================================================

export const DataModelingPage: React.FC = () => {
  const { id: datasetId } = useParams<{ id: string }>();
  const navigate = useNavigate();

  // 数据加载状态
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  // 状态
  const [dataset, setDataset] = useState<Dataset | null>(null);
  const [schemaConfig, setSchemaConfig] = useState<DatasetSchemaConfig>(emptySchemaConfig);

  // 加载数据集
  useEffect(() => {
    const loadDataset = async () => {
      if (!datasetId) {
        setError('缺少数据集 ID');
        setLoading(false);
        return;
      }

      try {
        setLoading(true);
        const data = await datasetService.getById(datasetId);
        setDataset(data);
        setSchemaConfig(data.schemaConfig || emptySchemaConfig);
      } catch (err: any) {
        console.error('Failed to load dataset:', err);
        setError(err.message || '加载数据集失败');
      } finally {
        setLoading(false);
      }
    };
    loadDataset();
  }, [datasetId]);
  const [selectedTableId, setSelectedTableId] = useState<string | null>(null);
  const [selectedFieldId, setSelectedFieldId] = useState<string | null>(null);
  const [notifications, setNotifications] = useState<Array<{
    type: 'success' | 'error' | 'warning' | 'info';
    content: string;
    dismissible: boolean;
    id: string;
  }>>([]);

  // 处理通知关闭
  const handleDismissNotification = useCallback((id: string) => {
    setNotifications((prev) => prev.filter((n) => n.id !== id));
  }, []);
  const [showFieldPanel, setShowFieldPanel] = useState(false);
  const [showAddTableModal, setShowAddTableModal] = useState(false);
  const [showAddRelationshipModal, setShowAddRelationshipModal] = useState(false);
  const [isDirty, setIsDirty] = useState(false);

  // 计算字段编辑器状态
  const [showCalculatedFieldEditor, setShowCalculatedFieldEditor] = useState(false);
  const [editingCalculatedField, setEditingCalculatedField] = useState<CalculatedField | null>(null);

  // 发布功能状态
  const [showPublishModal, setShowPublishModal] = useState(false);
  const [publishChangeSummary, setPublishChangeSummary] = useState('');
  const [publishValidation, setPublishValidation] = useState<{
    valid: boolean;
    errors: { field: string; message: string }[];
  } | null>(null);
  const [isValidating, setIsValidating] = useState(false);
  const [isPublishing, setIsPublishing] = useState(false);

  // 版本历史状态
  const [showVersionsModal, setShowVersionsModal] = useState(false);
  const [versions, setVersions] = useState<{
    id: string;
    datasetId: string;
    version: number;
    schemaSnapshot: Record<string, unknown>;
    changeSummary: string | null;
    createdBy: string | null;
    createdAt: string;
  }[]>([]);
  const [loadingVersions, setLoadingVersions] = useState(false);

  // 表位置状态（在父组件维护，实现 tab 切换后位置保持）
  const [tablePositions, setTablePositions] = useState<Map<string, LayoutPosition>>(new Map());

  // 获取选中的字段
  const selectedField = useMemo(() => {
    if (!selectedFieldId) return null;
    for (const table of schemaConfig.tables) {
      const field = table.fields.find((f) => f.id === selectedFieldId);
      if (field) return field;
    }
    return null;
  }, [schemaConfig.tables, selectedFieldId]);

  // 处理 schema 配置变更
  const handleSchemaChange = useCallback((newConfig: DatasetSchemaConfig) => {
    setSchemaConfig(newConfig);
    setIsDirty(true);
  }, []);

  // 处理表选中
  const handleTableSelect = useCallback((tableId: string | null) => {
    setSelectedTableId(tableId);
    setSelectedFieldId(null);
  }, []);

  // 处理字段选中
  const handleFieldSelect = useCallback((tableId: string, fieldId: string) => {
    setSelectedTableId(tableId);
    setSelectedFieldId(fieldId);
    setShowFieldPanel(true);
  }, []);

  // 处理字段保存
  const handleFieldSave = useCallback(
    (updatedField: FieldConfig) => {
      const newTables = schemaConfig.tables.map((table) => ({
        ...table,
        fields: table.fields.map((field) =>
          field.id === updatedField.id ? updatedField : field
        ),
      }));

      setSchemaConfig({
        ...schemaConfig,
        tables: newTables,
      });
      setIsDirty(true);
      setShowFieldPanel(false);
      setNotifications([
        {
          type: 'success',
          content: '字段配置已更新',
          dismissible: true,
          id: 'field-saved',
        },
      ]);
    },
    [schemaConfig]
  );

  // 获取所有可用字段（用于计算字段表达式引用）
  const allAvailableFields = useMemo(() => {
    const fields: FieldConfig[] = [];
    schemaConfig.tables.forEach((table) => {
      table.fields.forEach((field) => {
        fields.push(field);
      });
    });
    return fields;
  }, [schemaConfig.tables]);

  // 打开计算字段编辑器（新建）
  const handleAddCalculatedField = useCallback(() => {
    setEditingCalculatedField(null);
    setShowCalculatedFieldEditor(true);
  }, []);

  // 打开计算字段编辑器（编辑）
  const handleEditCalculatedField = useCallback((field: CalculatedField) => {
    setEditingCalculatedField(field);
    setShowCalculatedFieldEditor(true);
  }, []);

  // 保存计算字段（创建或更新后自动保存到数据库）
  const handleSaveCalculatedField = useCallback(
    async (field: CalculatedField) => {
      const existingIndex = schemaConfig.calculatedFields?.findIndex((f) => f.id === field.id) ?? -1;
      let newCalculatedFields: CalculatedField[];

      if (existingIndex >= 0) {
        // 更新现有字段
        newCalculatedFields = [...(schemaConfig.calculatedFields || [])];
        newCalculatedFields[existingIndex] = field;
      } else {
        // 添加新字段
        newCalculatedFields = [...(schemaConfig.calculatedFields || []), field];
      }

      const newSchemaConfig = {
        ...schemaConfig,
        calculatedFields: newCalculatedFields,
      };

      setSchemaConfig(newSchemaConfig);
      setShowCalculatedFieldEditor(false);
      setEditingCalculatedField(null);

      // 自动保存到数据库
      if (datasetId && dataset) {
        try {
          await datasetService.update(datasetId, {
            name: dataset.name,
            description: dataset.description,
            schemaConfig: newSchemaConfig,
          });
          setIsDirty(false);
          setNotifications([
            {
              type: 'success',
              content: existingIndex >= 0 ? '计算字段已更新并保存' : '计算字段已创建并保存',
              dismissible: true,
              id: 'calculated-field-saved',
            },
          ]);
        } catch (err: any) {
          console.error('Failed to save calculated field:', err);
          setIsDirty(true);
          setNotifications([
            {
              type: 'error',
              content: `计算字段已创建，但保存失败: ${err.message || '未知错误'}`,
              dismissible: true,
              id: 'calculated-field-save-error',
            },
          ]);
        }
      } else {
        setIsDirty(true);
      }
    },
    [schemaConfig, datasetId, dataset]
  );

  // 删除计算字段（删除后自动保存到数据库）
  const handleDeleteCalculatedField = useCallback(
    async (fieldId: string) => {
      const newCalculatedFields = (schemaConfig.calculatedFields || []).filter(
        (f) => f.id !== fieldId
      );

      const newSchemaConfig = {
        ...schemaConfig,
        calculatedFields: newCalculatedFields,
      };

      setSchemaConfig(newSchemaConfig);

      // 自动保存到数据库
      if (datasetId && dataset) {
        try {
          await datasetService.update(datasetId, {
            name: dataset.name,
            description: dataset.description,
            schemaConfig: newSchemaConfig,
          });
          setIsDirty(false);
          setNotifications([
            {
              type: 'success',
              content: '计算字段已删除并保存',
              dismissible: true,
              id: 'calculated-field-deleted',
            },
          ]);
        } catch (err: any) {
          console.error('Failed to delete calculated field:', err);
          setIsDirty(true);
          setNotifications([
            {
              type: 'error',
              content: `计算字段已删除，但保存失败: ${err.message || '未知错误'}`,
              dismissible: true,
              id: 'calculated-field-delete-error',
            },
          ]);
        }
      } else {
        setIsDirty(true);
      }
    },
    [schemaConfig, datasetId, dataset]
  );

  // 验证计算字段表达式
  const handleValidateExpression = useCallback(
    async (expression: string, dsId: string): Promise<ValidateExpressionResult> => {
      return datasetService.validateExpression({
        datasetId: dsId,
        expression,
      });
    },
    []
  );

  // 预览计算字段数据
  const handlePreviewCalculatedField = useCallback(
    async (
      expression: string,
      dsId: string,
      groupBy?: string[],
      orderBy?: Array<{ field: string; direction: 'asc' | 'desc' }>
    ): Promise<{ columns: string[]; rows: unknown[][] }> => {
      return datasetService.previewCalculatedField(dsId, expression, 100, groupBy, orderBy);
    },
    []
  );

  // 保存数据集
  const handleSave = useCallback(async () => {
    if (!datasetId || !dataset) return;

    try {
      await datasetService.update(datasetId, {
        name: dataset.name,
        description: dataset.description,
        schemaConfig,
      });
      setIsDirty(false);
      setNotifications([
        {
          type: 'success',
          content: '数据集已保存',
          dismissible: true,
          id: 'dataset-saved',
        },
      ]);
    } catch (err: any) {
      console.error('Failed to save dataset:', err);
      setNotifications([
        {
          type: 'error',
          content: err.message || '保存失败',
          dismissible: true,
          id: 'dataset-save-error',
        },
      ]);
    }
  }, [datasetId, dataset, schemaConfig]);

  // 打开发布对话框并执行验证
  const handleOpenPublishModal = useCallback(async () => {
    if (!datasetId) return;

    setShowPublishModal(true);
    setPublishChangeSummary('');
    setPublishValidation(null);
    setIsValidating(true);

    try {
      // 先保存未保存的更改
      if (isDirty && dataset) {
        await datasetService.update(datasetId, {
          name: dataset.name,
          description: dataset.description,
          schemaConfig,
        });
        setIsDirty(false);
      }
      // 执行发布前验证
      const result = await datasetService.validatePublish(datasetId);
      setPublishValidation(result);
    } catch (err: any) {
      console.error('Validation failed:', err);
      setPublishValidation({
        valid: false,
        errors: [{ field: 'general', message: err.message || '验证失败' }],
      });
    } finally {
      setIsValidating(false);
    }
  }, [datasetId, dataset, schemaConfig, isDirty]);

  // 确认发布数据集
  const handleConfirmPublish = useCallback(async () => {
    if (!datasetId || !publishValidation?.valid) return;

    setIsPublishing(true);
    try {
      const updatedDataset = await datasetService.publish(datasetId, publishChangeSummary || undefined);
      setDataset(updatedDataset);
      setShowPublishModal(false);
      setNotifications([
        {
          type: 'success',
          content: `数据集已发布 (版本 ${updatedDataset.currentVersion})`,
          dismissible: true,
          id: 'dataset-published',
        },
      ]);
    } catch (err: any) {
      console.error('Failed to publish dataset:', err);
      setNotifications([
        {
          type: 'error',
          content: err.message || '发布失败',
          dismissible: true,
          id: 'dataset-publish-error',
        },
      ]);
    } finally {
      setIsPublishing(false);
    }
  }, [datasetId, publishValidation, publishChangeSummary]);

  // 取消发布
  const handleUnpublish = useCallback(async () => {
    if (!datasetId) return;

    try {
      const updatedDataset = await datasetService.unpublish(datasetId);
      setDataset(updatedDataset);
      setNotifications([
        {
          type: 'success',
          content: '已取消发布',
          dismissible: true,
          id: 'dataset-unpublished',
        },
      ]);
    } catch (err: any) {
      console.error('Failed to unpublish dataset:', err);
      setNotifications([
        {
          type: 'error',
          content: err.message || '取消发布失败',
          dismissible: true,
          id: 'dataset-unpublish-error',
        },
      ]);
    }
  }, [datasetId]);

  // 加载版本历史
  const handleOpenVersionsModal = useCallback(async () => {
    if (!datasetId) return;

    setShowVersionsModal(true);
    setLoadingVersions(true);

    try {
      const result = await datasetService.getVersions(datasetId);
      // 后端返回 items，转换为 versions 状态
      setVersions(result.items || []);
    } catch (err: any) {
      console.error('Failed to load versions:', err);
      setVersions([]); // 出错时重置为空数组
      setNotifications([
        {
          type: 'error',
          content: err.message || '加载版本历史失败',
          dismissible: true,
          id: 'versions-load-error',
        },
      ]);
    } finally {
      setLoadingVersions(false);
    }
  }, [datasetId]);

  // 恢复到指定版本
  const handleRestoreVersion = useCallback(async (version: number) => {
    if (!datasetId) return;

    try {
      const restoredDataset = await datasetService.restoreVersion(datasetId, version);
      setDataset(restoredDataset);
      setSchemaConfig(restoredDataset.schemaConfig || emptySchemaConfig);
      setShowVersionsModal(false);
      setNotifications([
        {
          type: 'success',
          content: `已恢复到版本 ${version}`,
          dismissible: true,
          id: 'version-restored',
        },
      ]);
    } catch (err: any) {
      console.error('Failed to restore version:', err);
      setNotifications([
        {
          type: 'error',
          content: err.message || '恢复版本失败',
          dismissible: true,
          id: 'version-restore-error',
        },
      ]);
    }
  }, [datasetId]);

  // Loading 状态
  if (loading) {
    return (
      <Box textAlign="center" padding="xxl">
        <Spinner size="large" />
        <Box margin={{ top: 's' }}>加载数据集中...</Box>
      </Box>
    );
  }

  // 错误状态
  if (error || !dataset) {
    return (
      <Box textAlign="center" padding="xxl">
        <TextContent>
          <h2>加载失败</h2>
          <p>{error || '数据集不存在'}</p>
        </TextContent>
        <Button onClick={() => navigate('/datasets')}>返回数据集列表</Button>
      </Box>
    );
  }

  return (
    <SpaceBetween size="l">
      {/* 面包屑导航 */}
      <BreadcrumbGroup
        items={[
          { text: '首页', href: '/' },
          { text: '数据集', href: '/datasets' },
          { text: dataset.name, href: `/datasets/${dataset.id}` },
          { text: '编辑模型', href: '#' },
        ]}
      />

      {/* 通知消息 */}
      <Flashbar
        items={notifications.map((n) => ({
          ...n,
          onDismiss: () => handleDismissNotification(n.id),
        }))}
      />

      {/* 主要内容 */}
      <ContentLayout
        header={
          <Header
            variant="h1"
            description={dataset.description}
            info={
              dataset.isPublished ? (
                <StatusIndicator type="success">
                  已发布 (v{dataset.currentVersion})
                </StatusIndicator>
              ) : (
                <StatusIndicator type="stopped">未发布</StatusIndicator>
              )
            }
            actions={
              <SpaceBetween direction="horizontal" size="xs">
                {isDirty && (
                  <Box color="text-status-warning">有未保存的更改</Box>
                )}
                <Button onClick={handleSave} disabled={!isDirty}>
                  保存
                </Button>
                <ButtonDropdown
                  items={[
                    {
                      id: 'versions',
                      text: '版本历史',
                      disabled: !dataset.isPublished,
                    },
                    ...(dataset.isPublished
                      ? [{ id: 'unpublish', text: '取消发布' }]
                      : []),
                  ]}
                  onItemClick={({ detail }) => {
                    if (detail.id === 'versions') {
                      handleOpenVersionsModal();
                    } else if (detail.id === 'unpublish') {
                      handleUnpublish();
                    }
                  }}
                >
                  更多
                </ButtonDropdown>
                <Button variant="primary" onClick={handleOpenPublishModal}>
                  {dataset.isPublished ? '发布新版本' : '发布'}
                </Button>
              </SpaceBetween>
            }
          >
            {dataset.name}
          </Header>
        }
      >
        <Container disableContentPaddings>
          <Tabs
            tabs={[
              {
                id: 'diagram',
                label: 'ER 图',
                content: (
                  <div style={{ height: 'calc(100vh - 320px)' }}>
                    <ERDiagramEditor
                      schemaConfig={schemaConfig}
                      onChange={handleSchemaChange}
                      onTableSelect={handleTableSelect}
                      onFieldSelect={handleFieldSelect}
                      tablePositions={tablePositions}
                      onPositionsChange={setTablePositions}
                    />
                  </div>
                ),
              },
              {
                id: 'tables',
                label: '表',
                content: (
                  <Box padding="l">
                    <SpaceBetween size="l">
                      <Header
                        variant="h3"
                        actions={
                          <Button onClick={() => setShowAddTableModal(true)}>
                            添加表
                          </Button>
                        }
                      >
                        数据表 ({schemaConfig.tables.length})
                      </Header>
                      <Grid
                        gridDefinition={schemaConfig.tables.map(() => ({
                          colspan: { default: 12, s: 6, m: 4 },
                        }))}
                      >
                        {schemaConfig.tables.map((table) => (
                          <Container
                            key={table.id}
                            header={
                              <Header variant="h3" description={table.sourceTable}>
                                {table.alias || table.name}
                              </Header>
                            }
                          >
                            <SpaceBetween size="xs">
                              <div>
                                <strong>{table.fields.length}</strong> 字段
                              </div>
                              <div>
                                维度:{' '}
                                {table.fields.filter((f) => f.fieldType === 'dimension').length}
                              </div>
                              <div>
                                度量:{' '}
                                {table.fields.filter((f) => f.fieldType === 'measure').length}
                              </div>
                            </SpaceBetween>
                          </Container>
                        ))}
                      </Grid>
                    </SpaceBetween>
                  </Box>
                ),
              },
              {
                id: 'relationships',
                label: '关系',
                content: (
                  <Box padding="l">
                    <SpaceBetween size="l">
                      <Header
                        variant="h3"
                        actions={
                          <Button onClick={() => setShowAddRelationshipModal(true)}>
                            添加关系
                          </Button>
                        }
                      >
                        关系 ({schemaConfig.relationships.length})
                      </Header>
                      {schemaConfig.relationships.map((rel) => (
                        <Container
                          key={rel.id}
                          header={
                            <Header variant="h3">
                              {rel.name}
                            </Header>
                          }
                        >
                          <SpaceBetween size="xs">
                            <div>
                              {rel.fromTable} → {rel.toTable}
                            </div>
                            <div>类型: {rel.relationshipType}</div>
                            <div>
                              状态:{' '}
                              <Toggle checked={rel.active} disabled>
                                {rel.active ? '启用' : '禁用'}
                              </Toggle>
                            </div>
                          </SpaceBetween>
                        </Container>
                      ))}
                    </SpaceBetween>
                  </Box>
                ),
              },
              {
                id: 'calculated',
                label: '计算字段',
                content: (
                  <Box padding="l">
                    <SpaceBetween size="l">
                      <Header
                        variant="h3"
                        actions={
                          <Button onClick={handleAddCalculatedField}>
                            添加计算字段
                          </Button>
                        }
                      >
                        计算字段 ({schemaConfig.calculatedFields?.length || 0})
                      </Header>
                      {!schemaConfig.calculatedFields?.length ? (
                        <Box textAlign="center" color="text-status-inactive" padding="xl">
                          暂无计算字段。点击"添加计算字段"创建新的计算字段。
                        </Box>
                      ) : (
                        <Table
                          columnDefinitions={[
                            {
                              id: 'name',
                              header: '名称',
                              cell: (item: CalculatedField) => item.name,
                              width: 180,
                            },
                            {
                              id: 'expression',
                              header: '表达式',
                              cell: (item: CalculatedField) => (
                                <code style={{ fontSize: 12 }}>{item.expression}</code>
                              ),
                            },
                            {
                              id: 'dataType',
                              header: '数据类型',
                              cell: (item: CalculatedField) => (
                                <Badge color="blue">{item.dataType}</Badge>
                              ),
                              width: 120,
                            },
                            {
                              id: 'description',
                              header: '描述',
                              cell: (item: CalculatedField) => item.description || '-',
                              width: 200,
                            },
                            {
                              id: 'actions',
                              header: '操作',
                              cell: (item: CalculatedField) => (
                                <SpaceBetween direction="horizontal" size="xs">
                                  <Button
                                    variant="link"
                                    onClick={() => handleEditCalculatedField(item)}
                                  >
                                    编辑
                                  </Button>
                                  <Button
                                    variant="link"
                                    onClick={() => handleDeleteCalculatedField(item.id)}
                                  >
                                    删除
                                  </Button>
                                </SpaceBetween>
                              ),
                              width: 150,
                            },
                          ]}
                          items={schemaConfig.calculatedFields || []}
                          variant="embedded"
                          stripedRows
                        />
                      )}
                    </SpaceBetween>
                  </Box>
                ),
              },
            ]}
          />
        </Container>
      </ContentLayout>

      {/* 字段配置 Modal（替代 SplitPanel） */}
      <Modal
        visible={showFieldPanel && !!selectedField}
        onDismiss={() => setShowFieldPanel(false)}
        header="字段配置"
        size="medium"
      >
        {selectedField && (
          <FieldConfigPanel
            field={selectedField}
            onSave={handleFieldSave}
            onCancel={() => setShowFieldPanel(false)}
          />
        )}
      </Modal>

      {/* 计算字段编辑器 */}
      <CalculatedFieldEditor
        visible={showCalculatedFieldEditor}
        onDismiss={() => {
          setShowCalculatedFieldEditor(false);
          setEditingCalculatedField(null);
        }}
        onSave={handleSaveCalculatedField}
        editingField={editingCalculatedField}
        availableFields={allAvailableFields}
        datasetId={datasetId || ''}
        onValidateExpression={handleValidateExpression}
        onPreviewData={handlePreviewCalculatedField}
      />

      {/* 发布确认对话框 */}
      <Modal
        visible={showPublishModal}
        onDismiss={() => setShowPublishModal(false)}
        header={dataset.isPublished ? '发布新版本' : '发布数据集'}
        footer={
          <Box float="right">
            <SpaceBetween direction="horizontal" size="xs">
              <Button onClick={() => setShowPublishModal(false)}>取消</Button>
              <Button
                variant="primary"
                onClick={handleConfirmPublish}
                disabled={isValidating || isPublishing || !publishValidation?.valid}
                loading={isPublishing}
              >
                确认发布
              </Button>
            </SpaceBetween>
          </Box>
        }
      >
        <SpaceBetween size="l">
          {/* 验证状态 */}
          {isValidating ? (
            <Box textAlign="center" padding="l">
              <Spinner />
              <Box margin={{ top: 's' }}>正在验证数据集配置...</Box>
            </Box>
          ) : publishValidation ? (
            publishValidation.valid ? (
              <Alert type="success">数据集配置验证通过，可以发布。</Alert>
            ) : (
              <Alert type="error" header="验证失败">
                <SpaceBetween size="xs">
                  {publishValidation.errors.map((err, idx) => (
                    <div key={idx}>
                      <strong>{err.field}:</strong> {err.message}
                    </div>
                  ))}
                </SpaceBetween>
              </Alert>
            )
          ) : null}

          {/* 版本变更说明 */}
          {publishValidation?.valid && (
            <FormField
              label="版本说明"
              description="描述此版本的主要变更（可选）"
            >
              <Input
                value={publishChangeSummary}
                onChange={({ detail }) => setPublishChangeSummary(detail.value)}
                placeholder="例如：添加了销售额计算字段"
              />
            </FormField>
          )}

          {/* 发布信息 */}
          {publishValidation?.valid && (
            <Box>
              <TextContent>
                <small>
                  发布后，此数据集将可用于创建报表和仪表板。
                  {dataset.isPublished && `当前版本: v${dataset.currentVersion}`}
                </small>
              </TextContent>
            </Box>
          )}
        </SpaceBetween>
      </Modal>

      {/* 版本历史对话框 */}
      <Modal
        visible={showVersionsModal}
        onDismiss={() => setShowVersionsModal(false)}
        header="版本历史"
        size="large"
      >
        {loadingVersions ? (
          <Box textAlign="center" padding="l">
            <Spinner />
            <Box margin={{ top: 's' }}>加载版本历史...</Box>
          </Box>
        ) : !versions || versions.length === 0 ? (
          <Box textAlign="center" padding="l" color="text-status-inactive">
            暂无版本历史
          </Box>
        ) : (
          <Table
            columnDefinitions={[
              {
                id: 'version',
                header: '版本',
                cell: (item) => `v${item.version}`,
                width: 80,
              },
              {
                id: 'changeSummary',
                header: '变更说明',
                cell: (item) => item.changeSummary || '-',
              },
              {
                id: 'createdAt',
                header: '发布时间',
                cell: (item) => new Date(item.createdAt).toLocaleString('zh-CN'),
                width: 180,
              },
              {
                id: 'actions',
                header: '操作',
                cell: (item) =>
                  item.version !== dataset.currentVersion ? (
                    <Button
                      variant="link"
                      onClick={() => handleRestoreVersion(item.version)}
                    >
                      恢复此版本
                    </Button>
                  ) : (
                    <Badge color="green">当前版本</Badge>
                  ),
                width: 120,
              },
            ]}
            items={versions}
            variant="embedded"
            stripedRows
          />
        )}
      </Modal>
    </SpaceBetween>
  );
};

export default DataModelingPage;
