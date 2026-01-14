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
  Spinner,
  Tabs,
  TextContent,
} from '@cloudscape-design/components';
import { SQLEditor } from '../components/sql-editor/SQLEditor';
import { SchemaBrowser } from '../components/sql-editor/SchemaBrowser';
import { dataSourceService } from '../services/datasource.service';
import { queryService } from '../services/query.service';
import type {
  DataSource,
} from '../types/datasource';
import type {
  SchemaMetadata,
  TableMetadata,
  ColumnMetadata,
  QueryResult,
} from '../types/query';

// ============================================================================
// 页面组件
// ============================================================================

export const SQLQueryPage: React.FC = () => {
  // 数据源状态
  const [dataSources, setDataSources] = useState<DataSource[]>([]);
  const [dataSourcesLoading, setDataSourcesLoading] = useState(true);
  const [selectedDataSource, setSelectedDataSource] = useState<DataSource | null>(null);

  // Schema 状态
  const [schemas, setSchemas] = useState<SchemaMetadata[]>([]);
  const [tables, setTables] = useState<Map<string, TableMetadata[]>>(new Map());
  const [columns, setColumns] = useState<Map<string, ColumnMetadata[]>>(new Map());
  const [schemaLoading, setSchemaLoading] = useState(false);

  // 编辑器状态
  const [editorRef, setEditorRef] = useState<any>(null);
  const [notifications, setNotifications] = useState<any[]>([]);
  const [splitPanelOpen, setSplitPanelOpen] = useState(false);
  const [splitPanelContent, setSplitPanelContent] = useState<React.ReactNode>(null);

  // 加载数据源列表
  useEffect(() => {
    const loadDataSources = async () => {
      try {
        setDataSourcesLoading(true);
        const response = await dataSourceService.list({ status: 'connected' });
        setDataSources(response.items);
        // 默认选择第一个数据源
        if (response.items.length > 0) {
          setSelectedDataSource(response.items[0]);
        }
      } catch (error) {
        console.error('Failed to load data sources:', error);
        setNotifications([
          {
            type: 'error',
            content: '加载数据源失败',
            dismissible: true,
            id: 'load-ds-error',
          },
        ]);
      } finally {
        setDataSourcesLoading(false);
      }
    };
    loadDataSources();
  }, []);

  // 当选中数据源变化时加载 Schema
  useEffect(() => {
    if (selectedDataSource) {
      loadSchema(selectedDataSource.id);
    }
  }, [selectedDataSource]);

  // 加载 Schema 信息
  const loadSchema = async (dataSourceId: string) => {
    try {
      setSchemaLoading(true);
      const schemaData = await dataSourceService.getSchema(dataSourceId);

      // 解析 schema 数据 - DataSourceSchema 包含 tables 和 views
      // 将表按 schema 分组
      const schemaSet = new Set<string>();
      for (const table of schemaData.tables || []) {
        schemaSet.add(table.schema || 'public');
      }
      const schemaList: SchemaMetadata[] = Array.from(schemaSet).map(schemaName => ({
        name: schemaName,
        tables: (schemaData.tables || [])
          .filter(t => (t.schema || 'public') === schemaName)
          .map(t => ({ name: t.name, type: t.type, columns: t.columns })),
      }));
      const tableMap = new Map<string, TableMetadata[]>();
      const columnMap = new Map<string, ColumnMetadata[]>();

      // 处理表和列信息
      for (const schema of schemaList) {
        const tablesInSchema: TableMetadata[] = (schema.tables || []).map((t: any) => ({
          name: t.name,
          schema: schema.name,
          type: t.type || 'table',
          columns: [],
          rowCount: t.rowCount,
        }));
        tableMap.set(schema.name, tablesInSchema);

        // 处理列信息
        for (const table of schema.tables || []) {
          const key = `${schema.name}.${table.name}`;
          const cols: ColumnMetadata[] = (table.columns || []).map((c: any) => ({
            name: c.name,
            dataType: c.dataType || c.data_type,
            nullable: c.nullable ?? true,
            isPrimaryKey: c.isPrimaryKey || c.is_primary_key || false,
            isForeignKey: c.isForeignKey || c.is_foreign_key || false,
          }));
          columnMap.set(key, cols);
        }
      }

      setSchemas(schemaList);
      setTables(tableMap);
      setColumns(columnMap);
    } catch (error) {
      console.error('Failed to load schema:', error);
      setNotifications([
        {
          type: 'error',
          content: '加载 Schema 失败',
          dismissible: true,
          id: 'load-schema-error',
        },
      ]);
      // 加载失败时清空数据
      setSchemas([]);
      setTables(new Map());
      setColumns(new Map());
    } finally {
      setSchemaLoading(false);
    }
  };

  // 数据源选择项
  const dataSourceOptions = dataSources.map((ds) => ({
    value: ds.id,
    label: ds.name,
    description: ds.sourceType,
  }));

  // 处理数据源切换
  const handleDataSourceChange = useCallback(
    (dataSourceId: string) => {
      const ds = dataSources.find((d) => d.id === dataSourceId);
      if (ds) {
        setSelectedDataSource(ds);
      }
    },
    [dataSources]
  );

  // 处理表点击
  const handleTableClick = useCallback((schema: string, table: string) => {
    console.log('Table clicked:', schema, table);
  }, []);

  // 处理列点击
  const handleColumnClick = useCallback((schema: string, table: string, column: string) => {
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
    if (selectedDataSource) {
      loadSchema(selectedDataSource.id).then(() => {
        setNotifications([
          {
            type: 'success',
            content: 'Schema 刷新成功',
            dismissible: true,
            id: 'refresh-success',
          },
        ]);
      });
    }
  }, [selectedDataSource]);

  // 处理查询执行
  const handleExecuteQuery = useCallback(
    async (sql: string, dataSourceId: string): Promise<QueryResult> => {
      try {
        // 使用真实的查询服务执行 SQL
        const result = await queryService.executeSQL(dataSourceId, sql);
        return result;
      } catch (error: any) {
        console.error('Query execution failed:', error);
        // 返回一个错误结果
        throw new Error(error.message || '查询执行失败');
      }
    },
    []
  );

  // 处理保存查询
  const handleSaveQuery = useCallback(
    async (sql: string, name: string): Promise<void> => {
      try {
        await queryService.saveQuery({
          name,
          query: {
            sql,
            dataSourceId: selectedDataSource?.id,
          } as any,
        });
        setNotifications([
          {
            type: 'success',
            content: `查询 "${name}" 已保存`,
            dismissible: true,
            id: 'save-success',
          },
        ]);
      } catch (error: any) {
        console.error('Failed to save query:', error);
        setNotifications([
          {
            type: 'error',
            content: `保存查询失败: ${error.message}`,
            dismissible: true,
            id: 'save-error',
          },
        ]);
        throw error;
      }
    },
    [selectedDataSource]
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
                {dataSourcesLoading ? (
                  <Box textAlign="center" padding="xxl">
                    <Spinner size="large" />
                    <Box margin={{ top: 's' }}>加载数据源中...</Box>
                  </Box>
                ) : (
                  <SQLEditor
                    dataSources={dataSources}
                    selectedDataSourceId={selectedDataSource?.id}
                    onDataSourceChange={handleDataSourceChange}
                    initialSql="-- 在此输入 SQL 查询\nSELECT * FROM public.orders\nLIMIT 10;"
                    onExecute={handleExecuteQuery}
                    onSave={handleSaveQuery}
                  />
                )}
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
