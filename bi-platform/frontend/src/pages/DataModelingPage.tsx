/**
 * 数据建模页面
 *
 * 可视化数据建模工具，支持 ER 图编辑、字段配置和关系管理。
 */

import React, { useState, useCallback, useMemo } from 'react';
import {
  AppLayout,
  Box,
  BreadcrumbGroup,
  Button,
  Container,
  ContentLayout,
  Drawer,
  Flashbar,
  FormField,
  Grid,
  Header,
  Input,
  Modal,
  Select,
  SideNavigation,
  SpaceBetween,
  SplitPanel,
  Tabs,
  TextContent,
  Toggle,
} from '@cloudscape-design/components';
import { ERDiagramEditor } from '../components/modeling/ERDiagramEditor';
import { FieldConfigPanel } from '../components/modeling/FieldConfigPanel';
import type {
  Dataset,
  DatasetSchemaConfig,
  DatasetTableConfig as TableConfig,
  FieldConfig,
  RelationshipConfig,
  CalculatedField,
} from '../types';

// ============================================================================
// 模拟数据
// ============================================================================

const mockDataset: Dataset = {
  id: 'dataset-1',
  tenantId: 'tenant-1',
  workspaceId: 'ws-1',
  name: '销售分析数据集',
  description: '包含订单、客户和产品数据的综合分析数据集',
  datasourceId: 'ds-1',
  status: 'draft',
  createdBy: 'user-1',
  createdAt: new Date().toISOString(),
  updatedAt: new Date().toISOString(),
  schemaConfig: {
    tables: [
      {
        id: 'table-orders',
        name: 'orders',
        sourceTable: 'public.orders',
        alias: '订单',
        description: '订单主表',
        fields: [
          {
            id: 'field-order-id',
            name: 'id',
            sourceColumn: 'id',
            displayName: '订单ID',
            dataType: 'integer',
            fieldType: 'dimension',
            hidden: false,
          },
          {
            id: 'field-order-customer',
            name: 'customer_id',
            sourceColumn: 'customer_id',
            displayName: '客户ID',
            dataType: 'integer',
            fieldType: 'dimension',
            hidden: false,
          },
          {
            id: 'field-order-amount',
            name: 'total_amount',
            sourceColumn: 'total_amount',
            displayName: '订单金额',
            dataType: 'decimal',
            fieldType: 'measure',
            aggregation: 'sum',
            hidden: false,
            format: {
              formatType: 'currency',
              currencyCode: 'CNY',
              decimalPlaces: 2,
            },
          },
          {
            id: 'field-order-date',
            name: 'order_date',
            sourceColumn: 'order_date',
            displayName: '订单日期',
            dataType: 'date',
            fieldType: 'dimension',
            hidden: false,
          },
          {
            id: 'field-order-status',
            name: 'status',
            sourceColumn: 'status',
            displayName: '订单状态',
            dataType: 'string',
            fieldType: 'dimension',
            hidden: false,
          },
        ],
      },
      {
        id: 'table-customers',
        name: 'customers',
        sourceTable: 'public.customers',
        alias: '客户',
        description: '客户信息表',
        fields: [
          {
            id: 'field-customer-id',
            name: 'id',
            sourceColumn: 'id',
            displayName: '客户ID',
            dataType: 'integer',
            fieldType: 'dimension',
            hidden: false,
          },
          {
            id: 'field-customer-name',
            name: 'name',
            sourceColumn: 'name',
            displayName: '客户名称',
            dataType: 'string',
            fieldType: 'dimension',
            hidden: false,
          },
          {
            id: 'field-customer-email',
            name: 'email',
            sourceColumn: 'email',
            displayName: '电子邮件',
            dataType: 'string',
            fieldType: 'attribute',
            semanticType: 'email',
            hidden: false,
          },
          {
            id: 'field-customer-region',
            name: 'region',
            sourceColumn: 'region',
            displayName: '区域',
            dataType: 'string',
            fieldType: 'dimension',
            semanticType: 'region',
            hidden: false,
          },
        ],
      },
      {
        id: 'table-products',
        name: 'products',
        sourceTable: 'public.products',
        alias: '产品',
        description: '产品信息表',
        fields: [
          {
            id: 'field-product-id',
            name: 'id',
            sourceColumn: 'id',
            displayName: '产品ID',
            dataType: 'integer',
            fieldType: 'dimension',
            hidden: false,
          },
          {
            id: 'field-product-name',
            name: 'name',
            sourceColumn: 'name',
            displayName: '产品名称',
            dataType: 'string',
            fieldType: 'dimension',
            hidden: false,
          },
          {
            id: 'field-product-price',
            name: 'price',
            sourceColumn: 'price',
            displayName: '单价',
            dataType: 'decimal',
            fieldType: 'measure',
            aggregation: 'avg',
            hidden: false,
            format: {
              formatType: 'currency',
              currencyCode: 'CNY',
              decimalPlaces: 2,
            },
          },
          {
            id: 'field-product-category',
            name: 'category',
            sourceColumn: 'category',
            displayName: '产品类别',
            dataType: 'string',
            fieldType: 'dimension',
            hidden: false,
          },
        ],
      },
      {
        id: 'table-order-items',
        name: 'order_items',
        sourceTable: 'public.order_items',
        alias: '订单明细',
        description: '订单明细表',
        fields: [
          {
            id: 'field-item-id',
            name: 'id',
            sourceColumn: 'id',
            displayName: '明细ID',
            dataType: 'integer',
            fieldType: 'dimension',
            hidden: false,
          },
          {
            id: 'field-item-order',
            name: 'order_id',
            sourceColumn: 'order_id',
            displayName: '订单ID',
            dataType: 'integer',
            fieldType: 'dimension',
            hidden: false,
          },
          {
            id: 'field-item-product',
            name: 'product_id',
            sourceColumn: 'product_id',
            displayName: '产品ID',
            dataType: 'integer',
            fieldType: 'dimension',
            hidden: false,
          },
          {
            id: 'field-item-quantity',
            name: 'quantity',
            sourceColumn: 'quantity',
            displayName: '数量',
            dataType: 'integer',
            fieldType: 'measure',
            aggregation: 'sum',
            hidden: false,
          },
          {
            id: 'field-item-price',
            name: 'line_price',
            sourceColumn: 'line_price',
            displayName: '行金额',
            dataType: 'decimal',
            fieldType: 'measure',
            aggregation: 'sum',
            hidden: false,
            format: {
              formatType: 'currency',
              currencyCode: 'CNY',
              decimalPlaces: 2,
            },
          },
        ],
      },
    ],
    relationships: [
      {
        id: 'rel-order-customer',
        name: '订单-客户',
        fromTable: 'table-orders',
        fromField: 'field-order-customer',
        toTable: 'table-customers',
        toField: 'field-customer-id',
        relationshipType: 'many_to_one',
        active: true,
      },
      {
        id: 'rel-orderitem-order',
        name: '明细-订单',
        fromTable: 'table-order-items',
        fromField: 'field-item-order',
        toTable: 'table-orders',
        toField: 'field-order-id',
        relationshipType: 'many_to_one',
        active: true,
      },
      {
        id: 'rel-orderitem-product',
        name: '明细-产品',
        fromTable: 'table-order-items',
        fromField: 'field-item-product',
        toTable: 'table-products',
        toField: 'field-product-id',
        relationshipType: 'many_to_one',
        active: true,
      },
    ],
    calculatedFields: [],
    hierarchies: [],
  },
};

// ============================================================================
// 页面组件
// ============================================================================

export const DataModelingPage: React.FC = () => {
  // 状态
  const [dataset, setDataset] = useState<Dataset>(mockDataset);
  const [schemaConfig, setSchemaConfig] = useState<DatasetSchemaConfig>(
    mockDataset.schemaConfig
  );
  const [selectedTableId, setSelectedTableId] = useState<string | null>(null);
  const [selectedFieldId, setSelectedFieldId] = useState<string | null>(null);
  const [notifications, setNotifications] = useState<any[]>([]);
  const [showFieldPanel, setShowFieldPanel] = useState(false);
  const [showAddTableModal, setShowAddTableModal] = useState(false);
  const [showAddRelationshipModal, setShowAddRelationshipModal] = useState(false);
  const [isDirty, setIsDirty] = useState(false);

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

  // 保存数据集
  const handleSave = useCallback(async () => {
    // 模拟保存
    await new Promise((resolve) => setTimeout(resolve, 500));
    setIsDirty(false);
    setNotifications([
      {
        type: 'success',
        content: '数据集已保存',
        dismissible: true,
        id: 'dataset-saved',
      },
    ]);
  }, []);

  // 发布数据集
  const handlePublish = useCallback(async () => {
    // 模拟发布
    await new Promise((resolve) => setTimeout(resolve, 800));
    setIsDirty(false);
    setNotifications([
      {
        type: 'success',
        content: '数据集已发布',
        dismissible: true,
        id: 'dataset-published',
      },
    ]);
  }, []);

  return (
    <AppLayout
      contentType="default"
      breadcrumbs={
        <BreadcrumbGroup
          items={[
            { text: '首页', href: '/' },
            { text: '数据', href: '/data' },
            { text: '数据集', href: '/datasets' },
            { text: dataset.name, href: `/datasets/${dataset.id}` },
            { text: '编辑模型', href: '#' },
          ]}
        />
      }
      notifications={<Flashbar items={notifications} />}
      splitPanel={
        showFieldPanel && selectedField ? (
          <SplitPanel
            header="字段配置"
            closeBehavior="collapse"
          >
            <FieldConfigPanel
              field={selectedField}
              onSave={handleFieldSave}
              onCancel={() => setShowFieldPanel(false)}
            />
          </SplitPanel>
        ) : undefined
      }
      splitPanelOpen={showFieldPanel}
      onSplitPanelToggle={({ detail }) => setShowFieldPanel(detail.open)}
      splitPanelPreferences={{ position: 'side' }}
      content={
        <ContentLayout
          header={
            <Header
              variant="h1"
              description={dataset.description}
              actions={
                <SpaceBetween direction="horizontal" size="xs">
                  {isDirty && (
                    <Box color="text-status-warning">有未保存的更改</Box>
                  )}
                  <Button onClick={handleSave} disabled={!isDirty}>
                    保存
                  </Button>
                  <Button variant="primary" onClick={handlePublish}>
                    发布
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
                    <div style={{ height: 'calc(100vh - 280px)' }}>
                      <ERDiagramEditor
                        schemaConfig={schemaConfig}
                        onChange={handleSchemaChange}
                        onTableSelect={handleTableSelect}
                        onFieldSelect={handleFieldSelect}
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
                          actions={<Button>添加计算字段</Button>}
                        >
                          计算字段 ({schemaConfig.calculatedFields?.length || 0})
                        </Header>
                        {!schemaConfig.calculatedFields?.length && (
                          <Box textAlign="center" color="text-status-inactive" padding="xl">
                            暂无计算字段。点击"添加计算字段"创建新的计算字段。
                          </Box>
                        )}
                      </SpaceBetween>
                    </Box>
                  ),
                },
              ]}
            />
          </Container>
        </ContentLayout>
      }
      navigationHide={false}
      toolsHide
    />
  );
};

export default DataModelingPage;
