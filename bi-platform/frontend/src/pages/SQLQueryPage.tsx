/**
 * SQL 查询页面
 *
 * 集成 SQL 编辑器和 Schema 浏览器，提供完整的 SQL 查询工作台功能。
 */

import React, { useState, useCallback, useEffect } from 'react';
import {
  AppLayout,
  Box,
  BreadcrumbGroup,
  Button,
  Container,
  ContentLayout,
  Flashbar,
  FormField,
  Grid,
  Header,
  Modal,
  Select,
  SplitPanel,
  SpaceBetween,
  Tabs,
  TextContent,
} from '@cloudscape-design/components';
import { SQLEditor } from '../components/sql-editor/SQLEditor';
import { SchemaBrowser } from '../components/sql-editor/SchemaBrowser';
import type {
  DataSource,
  DatabaseConnectionConfig,
} from '../types/datasource';
import type {
  SchemaMetadata,
  TableMetadata,
  ColumnMetadata,
  QueryResult,
  ColumnMeta,
} from '../types/query';

// ============================================================================
// 模拟数据（实际应用中应从 API 获取）
// ============================================================================

const mockDataSources: DataSource[] = [
  {
    id: 'ds-1',
    tenantId: 'tenant-1',
    workspaceId: 'ws-1',
    name: '生产数据库',
    sourceType: 'postgresql',
    connectionConfig: {
      type: 'database',
      host: 'localhost',
      port: 5432,
      database: 'production',
      username: 'admin',
    } as DatabaseConnectionConfig,
    status: 'connected',
    createdBy: 'user-1',
    createdAt: new Date().toISOString(),
    updatedAt: new Date().toISOString(),
  },
  {
    id: 'ds-2',
    tenantId: 'tenant-1',
    workspaceId: 'ws-1',
    name: '数据仓库',
    sourceType: 'snowflake',
    connectionConfig: {
      type: 'warehouse',
      database: 'analytics',
      credentials: {
        type: 'service_account',
        value: 'mock-credential',
      },
    },
    status: 'connected',
    createdBy: 'user-1',
    createdAt: new Date().toISOString(),
    updatedAt: new Date().toISOString(),
  },
];

const mockSchemas: SchemaMetadata[] = [
  { name: 'public', owner: 'postgres', tables: [] },
  { name: 'analytics', owner: 'postgres', tables: [] },
];

const mockTables: Map<string, TableMetadata[]> = new Map([
  [
    'public',
    [
      { name: 'users', schema: 'public', type: 'table', columns: [], rowCount: 15000 },
      { name: 'orders', schema: 'public', type: 'table', columns: [], rowCount: 125000 },
      { name: 'products', schema: 'public', type: 'table', columns: [], rowCount: 5000 },
      { name: 'order_items', schema: 'public', type: 'table', columns: [], rowCount: 350000 },
    ],
  ],
  [
    'analytics',
    [
      { name: 'daily_revenue', schema: 'analytics', type: 'view', columns: [], rowCount: 365 },
      { name: 'monthly_summary', schema: 'analytics', type: 'view', columns: [], rowCount: 24 },
    ],
  ],
]);

const mockColumns: Map<string, ColumnMetadata[]> = new Map([
  [
    'public.users',
    [
      { name: 'id', dataType: 'integer', nullable: false, isPrimaryKey: true, isForeignKey: false },
      { name: 'email', dataType: 'varchar', nullable: false, isPrimaryKey: false, isForeignKey: false },
      { name: 'name', dataType: 'varchar', nullable: true, isPrimaryKey: false, isForeignKey: false },
      { name: 'created_at', dataType: 'timestamp', nullable: false, isPrimaryKey: false, isForeignKey: false },
    ],
  ],
  [
    'public.orders',
    [
      { name: 'id', dataType: 'integer', nullable: false, isPrimaryKey: true, isForeignKey: false },
      { name: 'user_id', dataType: 'integer', nullable: false, isPrimaryKey: false, isForeignKey: true },
      { name: 'total_amount', dataType: 'decimal', nullable: false, isPrimaryKey: false, isForeignKey: false },
      { name: 'status', dataType: 'varchar', nullable: false, isPrimaryKey: false, isForeignKey: false },
      { name: 'created_at', dataType: 'timestamp', nullable: false, isPrimaryKey: false, isForeignKey: false },
    ],
  ],
  [
    'public.products',
    [
      { name: 'id', dataType: 'integer', nullable: false, isPrimaryKey: true, isForeignKey: false },
      { name: 'name', dataType: 'varchar', nullable: false, isPrimaryKey: false, isForeignKey: false },
      { name: 'price', dataType: 'decimal', nullable: false, isPrimaryKey: false, isForeignKey: false },
      { name: 'category', dataType: 'varchar', nullable: true, isPrimaryKey: false, isForeignKey: false },
    ],
  ],
  [
    'public.order_items',
    [
      { name: 'id', dataType: 'integer', nullable: false, isPrimaryKey: true, isForeignKey: false },
      { name: 'order_id', dataType: 'integer', nullable: false, isPrimaryKey: false, isForeignKey: true },
      { name: 'product_id', dataType: 'integer', nullable: false, isPrimaryKey: false, isForeignKey: true },
      { name: 'quantity', dataType: 'integer', nullable: false, isPrimaryKey: false, isForeignKey: false },
      { name: 'price', dataType: 'decimal', nullable: false, isPrimaryKey: false, isForeignKey: false },
    ],
  ],
  [
    'analytics.daily_revenue',
    [
      { name: 'date', dataType: 'date', nullable: false, isPrimaryKey: false, isForeignKey: false },
      { name: 'revenue', dataType: 'decimal', nullable: false, isPrimaryKey: false, isForeignKey: false },
      { name: 'order_count', dataType: 'integer', nullable: false, isPrimaryKey: false, isForeignKey: false },
    ],
  ],
  [
    'analytics.monthly_summary',
    [
      { name: 'month', dataType: 'date', nullable: false, isPrimaryKey: false, isForeignKey: false },
      { name: 'total_revenue', dataType: 'decimal', nullable: false, isPrimaryKey: false, isForeignKey: false },
      { name: 'total_orders', dataType: 'integer', nullable: false, isPrimaryKey: false, isForeignKey: false },
      { name: 'avg_order_value', dataType: 'decimal', nullable: false, isPrimaryKey: false, isForeignKey: false },
    ],
  ],
]);

// ============================================================================
// 页面组件
// ============================================================================

export const SQLQueryPage: React.FC = () => {
  // 状态
  const [selectedDataSource, setSelectedDataSource] = useState<DataSource | null>(
    mockDataSources[0]
  );
  const [schemas, setSchemas] = useState<SchemaMetadata[]>(mockSchemas);
  const [tables, setTables] = useState<Map<string, TableMetadata[]>>(mockTables);
  const [columns, setColumns] = useState<Map<string, ColumnMetadata[]>>(mockColumns);
  const [schemaLoading, setSchemaLoading] = useState(false);
  const [editorRef, setEditorRef] = useState<any>(null);
  const [notifications, setNotifications] = useState<any[]>([]);
  const [splitPanelOpen, setSplitPanelOpen] = useState(false);
  const [splitPanelContent, setSplitPanelContent] = useState<React.ReactNode>(null);

  // 数据源选择项
  const dataSourceOptions = mockDataSources.map((ds) => ({
    value: ds.id,
    label: ds.name,
    description: ds.sourceType,
  }));

  // 处理数据源切换
  const handleDataSourceChange = useCallback(
    (dataSourceId: string) => {
      const ds = mockDataSources.find((d) => d.id === dataSourceId);
      if (ds) {
        setSelectedDataSource(ds);
        setSchemaLoading(true);
        // 模拟加载 schema
        setTimeout(() => {
          setSchemas(mockSchemas);
          setTables(mockTables);
          setColumns(mockColumns);
          setSchemaLoading(false);
        }, 500);
      }
    },
    []
  );

  // 处理表点击
  const handleTableClick = useCallback((schema: string, table: string) => {
    // 可以在这里展示表详情
    console.log('Table clicked:', schema, table);
  }, []);

  // 处理列点击
  const handleColumnClick = useCallback((schema: string, table: string, column: string) => {
    // 可以在这里展示列详情
    console.log('Column clicked:', schema, table, column);
  }, []);

  // 处理插入文本到编辑器
  const handleInsert = useCallback(
    (text: string) => {
      if (editorRef) {
        editorRef.insertText(text);
      }
    },
    [editorRef]
  );

  // 处理刷新 schema
  const handleRefreshSchema = useCallback(() => {
    setSchemaLoading(true);
    setTimeout(() => {
      setSchemaLoading(false);
      setNotifications([
        {
          type: 'success',
          content: 'Schema 刷新成功',
          dismissible: true,
          id: 'refresh-success',
        },
      ]);
    }, 1000);
  }, []);

  // 处理查询执行
  const handleExecuteQuery = useCallback(
    async (sql: string, dataSourceId: string): Promise<QueryResult> => {
      // 模拟查询执行
      return new Promise((resolve) => {
        setTimeout(() => {
          // 生成模拟结果
          const resultColumns: ColumnMeta[] = [
            { id: 'id', name: 'id', dataType: 'integer', isNullable: false, isDimension: true, isMeasure: false },
            { id: 'name', name: 'name', dataType: 'string', isNullable: false, isDimension: true, isMeasure: false },
            { id: 'total', name: 'total', dataType: 'decimal', isNullable: false, isDimension: false, isMeasure: true },
          ];
          const mockResult: QueryResult = {
            columns: resultColumns,
            rows: [
              [1, '产品 A', 1250.0],
              [2, '产品 B', 890.5],
              [3, '产品 C', 2100.0],
              [4, '产品 D', 560.25],
              [5, '产品 E', 3200.0],
            ],
            rowCount: 5,
            executionTimeMs: 125,
            truncated: false,
            cached: false,
          };
          resolve(mockResult);
        }, 800);
      });
    },
    []
  );

  // 处理保存查询
  const handleSaveQuery = useCallback(
    async (sql: string, name: string): Promise<void> => {
      // 模拟保存
      return new Promise((resolve) => {
        setTimeout(() => {
          setNotifications([
            {
              type: 'success',
              content: `查询 "${name}" 已保存`,
              dismissible: true,
              id: 'save-success',
            },
          ]);
          resolve();
        }, 300);
      });
    },
    []
  );

  // 初始化时获取编辑器引用
  const handleEditorMount = useCallback((ref: any) => {
    setEditorRef(ref);
  }, []);

  return (
    <AppLayout
      contentType="default"
      breadcrumbs={
        <BreadcrumbGroup
          items={[
            { text: '首页', href: '/' },
            { text: '数据', href: '/data' },
            { text: 'SQL 查询', href: '/sql' },
          ]}
        />
      }
      notifications={<Flashbar items={notifications} />}
      splitPanel={
        splitPanelOpen && (
          <SplitPanel header="详情" closeBehavior="collapse">
            {splitPanelContent}
          </SplitPanel>
        )
      }
      splitPanelOpen={splitPanelOpen}
      onSplitPanelToggle={({ detail }) => setSplitPanelOpen(detail.open)}
      content={
        <ContentLayout
          header={
            <Header
              variant="h1"
              description="使用 SQL 查询数据并分析结果"
              actions={
                <SpaceBetween direction="horizontal" size="xs">
                  <FormField label="数据源">
                    <Select
                      selectedOption={
                        selectedDataSource
                          ? {
                              value: selectedDataSource.id,
                              label: selectedDataSource.name,
                            }
                          : null
                      }
                      onChange={({ detail }) =>
                        handleDataSourceChange(detail.selectedOption.value!)
                      }
                      options={dataSourceOptions}
                      placeholder="选择数据源"
                    />
                  </FormField>
                </SpaceBetween>
              }
            >
              SQL 查询工作台
            </Header>
          }
        >
          <Grid
            gridDefinition={[
              { colspan: { default: 12, m: 3 } },
              { colspan: { default: 12, m: 9 } },
            ]}
          >
            {/* 左侧: Schema 浏览器 */}
            <Container
              header={<Header variant="h2">Schema 浏览器</Header>}
            >
              <div style={{ height: 'calc(100vh - 300px)' }}>
                <SchemaBrowser
                  dataSourceId={selectedDataSource?.id}
                  schemas={schemas}
                  tables={tables}
                  columns={columns}
                  loading={schemaLoading}
                  onTableClick={handleTableClick}
                  onColumnClick={handleColumnClick}
                  onInsert={handleInsert}
                  onRefresh={handleRefreshSchema}
                />
              </div>
            </Container>

            {/* 右侧: SQL 编辑器 */}
            <Container
              header={<Header variant="h2">SQL 编辑器</Header>}
              disableContentPaddings
            >
              <div style={{ height: 'calc(100vh - 300px)' }}>
                <SQLEditor
                  dataSources={mockDataSources}
                  selectedDataSourceId={selectedDataSource?.id}
                  onDataSourceChange={handleDataSourceChange}
                  initialSql="-- 在此输入 SQL 查询\nSELECT * FROM public.orders\nLIMIT 10;"
                  onExecute={handleExecuteQuery}
                  onSave={handleSaveQuery}
                />
              </div>
            </Container>
          </Grid>
        </ContentLayout>
      }
      navigationHide={false}
      toolsHide
    />
  );
};

export default SQLQueryPage;
