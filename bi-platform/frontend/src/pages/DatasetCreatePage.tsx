/**
 * 数据集创建页面
 *
 * 完整的数据集创建流程：
 * 1. 选择数据源
 * 2. 选择表
 * 3. 配置字段（维度/度量）
 * 4. 保存数据集
 */

import { useState, useEffect, useCallback, useMemo } from 'react';
import { useNavigate } from 'react-router-dom';
import {
  Box,
  Button,
  Header,
  SpaceBetween,
  Container,
  FormField,
  Input,
  Textarea,
  Select,
  Table,
  Checkbox,
  Alert,
  Wizard,
  StatusIndicator,
  ColumnLayout,
  Badge,
  Spinner,
  Toggle,
  SelectProps,
  Tiles,
} from '@cloudscape-design/components';
import { dataSourceService } from '@/services/datasource.service';
import { datasetService } from '@/services/dataset.service';
import type {
  DataSource,
  TableSchema,
  ColumnSchema,
  FieldType,
  DataType,
  CreateDatasetRequest,
  CreateTableConfig,
  CreateFieldConfig,
} from '@/types';

// 步骤定义
const STEPS = [
  { title: '选择数据源', description: '选择要连接的数据源' },
  { title: '选择表', description: '选择要包含的表' },
  { title: '配置字段', description: '设置字段的维度/度量类型' },
  { title: '完成', description: '确认并创建数据集' },
];

// 字段类型推断
function inferFieldType(column: ColumnSchema): FieldType {
  const numericTypes = ['int', 'integer', 'bigint', 'smallint', 'decimal', 'numeric', 'float', 'double', 'real', 'money'];
  const dataType = column.dataType.toLowerCase();

  for (const numType of numericTypes) {
    if (dataType.includes(numType)) {
      return 'measure';
    }
  }

  return 'dimension';
}

// 数据类型映射
function mapDataType(sqlType: string): DataType {
  const type = sqlType.toLowerCase();

  if (type.includes('int') || type.includes('serial')) return 'integer';
  if (type.includes('float') || type.includes('double') || type.includes('real')) return 'float';
  if (type.includes('decimal') || type.includes('numeric') || type.includes('money')) return 'decimal';
  if (type.includes('bool')) return 'boolean';
  if (type.includes('date') && !type.includes('time')) return 'date';
  if (type.includes('timestamp') || type.includes('datetime')) return 'datetime';
  if (type.includes('time') && !type.includes('stamp')) return 'time';
  if (type.includes('json')) return 'json';
  if (type.includes('array') || type.includes('[]')) return 'array';

  return 'string';
}

export default function DatasetCreatePage() {
  const navigate = useNavigate();

  // 向导状态
  const [activeStepIndex, setActiveStepIndex] = useState(0);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  // 步骤1: 数据源选择
  const [dataSources, setDataSources] = useState<DataSource[]>([]);
  const [loadingDataSources, setLoadingDataSources] = useState(true);
  const [selectedDataSource, setSelectedDataSource] = useState<DataSource | null>(null);

  // 步骤2: 表选择
  const [tables, setTables] = useState<TableSchema[]>([]);
  const [loadingTables, setLoadingTables] = useState(false);
  const [selectedTables, setSelectedTables] = useState<Set<string>>(new Set());

  // 步骤3: 字段配置
  const [fieldConfigs, setFieldConfigs] = useState<Map<string, Map<string, {
    selected: boolean;
    displayName: string;
    fieldType: FieldType;
    hidden: boolean;
  }>>>(new Map());

  // 步骤4: 数据集信息
  const [datasetName, setDatasetName] = useState('');
  const [datasetDescription, setDatasetDescription] = useState('');

  // 加载数据源列表
  useEffect(() => {
    const loadDataSources = async () => {
      try {
        setLoadingDataSources(true);
        const response = await dataSourceService.list({ pageSize: 100 });
        // 只显示已连接的数据源
        const connectedSources = response.items.filter(
          (ds) => ds.status === 'connected'
        );
        setDataSources(connectedSources);
      } catch (err: any) {
        setError(err.message || '加载数据源失败');
      } finally {
        setLoadingDataSources(false);
      }
    };
    loadDataSources();
  }, []);

  // 加载选中数据源的表结构
  useEffect(() => {
    if (!selectedDataSource) {
      setTables([]);
      return;
    }

    const loadTables = async () => {
      try {
        setLoadingTables(true);
        setError(null);
        const schema = await dataSourceService.getSchema(selectedDataSource.id);
        setTables(schema.tables || []);
      } catch (err: any) {
        setError(err.message || '加载表结构失败');
        setTables([]);
      } finally {
        setLoadingTables(false);
      }
    };
    loadTables();
  }, [selectedDataSource]);

  // 当选中的表变化时，初始化字段配置
  useEffect(() => {
    const newFieldConfigs = new Map<string, Map<string, {
      selected: boolean;
      displayName: string;
      fieldType: FieldType;
      hidden: boolean;
    }>>();

    for (const tableName of selectedTables) {
      const table = tables.find((t) => t.name === tableName);
      if (table) {
        const columnConfigs = new Map<string, {
          selected: boolean;
          displayName: string;
          fieldType: FieldType;
          hidden: boolean;
        }>();

        for (const column of table.columns) {
          // 保留已有配置或创建新配置
          const existingConfig = fieldConfigs.get(tableName)?.get(column.name);
          columnConfigs.set(column.name, existingConfig || {
            selected: true,
            displayName: column.name,
            fieldType: inferFieldType(column),
            hidden: false,
          });
        }

        newFieldConfigs.set(tableName, columnConfigs);
      }
    }

    setFieldConfigs(newFieldConfigs);
  }, [selectedTables, tables]);

  // 切换表选中状态
  const toggleTableSelection = useCallback((tableName: string) => {
    setSelectedTables((prev) => {
      const newSet = new Set(prev);
      if (newSet.has(tableName)) {
        newSet.delete(tableName);
      } else {
        newSet.add(tableName);
      }
      return newSet;
    });
  }, []);

  // 更新字段配置
  const updateFieldConfig = useCallback((
    tableName: string,
    columnName: string,
    updates: Partial<{
      selected: boolean;
      displayName: string;
      fieldType: FieldType;
      hidden: boolean;
    }>
  ) => {
    setFieldConfigs((prev) => {
      const newConfigs = new Map(prev);
      const tableConfigs = new Map(newConfigs.get(tableName) || new Map());
      const existing = tableConfigs.get(columnName);
      if (existing) {
        tableConfigs.set(columnName, { ...existing, ...updates });
        newConfigs.set(tableName, tableConfigs);
      }
      return newConfigs;
    });
  }, []);

  // 创建数据集
  const handleCreate = useCallback(async () => {
    if (!selectedDataSource || !datasetName.trim() || selectedTables.size === 0) {
      setError('请填写完整信息');
      return;
    }

    try {
      setLoading(true);
      setError(null);

      // 构建创建请求
      const tablesConfig: CreateTableConfig[] = [];

      for (const tableName of selectedTables) {
        const tableConfigs = fieldConfigs.get(tableName);
        const table = tables.find((t) => t.name === tableName);

        if (tableConfigs && table) {
          const fields: CreateFieldConfig[] = [];

          for (const [columnName, config] of tableConfigs) {
            if (config.selected) {
              fields.push({
                sourceColumn: columnName,
                displayName: config.displayName,
                fieldType: config.fieldType,
                hidden: config.hidden,
              });
            }
          }

          tablesConfig.push({
            sourceTable: tableName,
            alias: tableName,
            fields,
          });
        }
      }

      const request: CreateDatasetRequest = {
        name: datasetName.trim(),
        description: datasetDescription.trim() || undefined,
        datasourceId: selectedDataSource.id,
        tables: tablesConfig,
      };

      const created = await datasetService.create(request);
      navigate(`/datasets/${created.id}`);
    } catch (err: any) {
      setError(err.message || '创建数据集失败');
    } finally {
      setLoading(false);
    }
  }, [selectedDataSource, datasetName, datasetDescription, selectedTables, fieldConfigs, tables, navigate]);

  // 数据源选项
  const dataSourceOptions: SelectProps.Option[] = useMemo(() => {
    return dataSources.map((ds) => ({
      label: ds.name,
      value: ds.id,
      description: ds.sourceType,
    }));
  }, [dataSources]);

  // 统计信息
  const stats = useMemo(() => {
    let totalFields = 0;
    let dimensions = 0;
    let measures = 0;

    for (const [, tableConfigs] of fieldConfigs) {
      for (const [, config] of tableConfigs) {
        if (config.selected) {
          totalFields++;
          if (config.fieldType === 'dimension') dimensions++;
          else if (config.fieldType === 'measure') measures++;
        }
      }
    }

    return { totalFields, dimensions, measures, tables: selectedTables.size };
  }, [fieldConfigs, selectedTables]);

  // 渲染步骤1: 选择数据源
  const renderStep1 = () => (
    <Container header={<Header variant="h2">选择数据源</Header>}>
      <SpaceBetween size="l">
        {loadingDataSources ? (
          <Box textAlign="center" padding="l">
            <Spinner size="large" />
            <Box padding="s">加载数据源...</Box>
          </Box>
        ) : dataSources.length === 0 ? (
          <Alert type="warning">
            没有可用的数据源。请先<Button variant="link" href="/datasources">添加数据源</Button>并确保连接成功。
          </Alert>
        ) : (
          <Tiles
            items={dataSources.map((ds) => ({
              label: ds.name,
              value: ds.id,
              description: `${ds.sourceType} - ${ds.status === 'connected' ? '已连接' : ds.status}`,
            }))}
            value={selectedDataSource?.id || null}
            onChange={({ detail }) => {
              const ds = dataSources.find((d) => d.id === detail.value);
              setSelectedDataSource(ds || null);
              setSelectedTables(new Set());
            }}
          />
        )}

        {selectedDataSource && (
          <Alert type="info">
            已选择数据源: <strong>{selectedDataSource.name}</strong> ({selectedDataSource.sourceType})
          </Alert>
        )}
      </SpaceBetween>
    </Container>
  );

  // 渲染步骤2: 选择表
  const renderStep2 = () => (
    <Container header={<Header variant="h2">选择要包含的表</Header>}>
      <SpaceBetween size="l">
        {loadingTables ? (
          <Box textAlign="center" padding="l">
            <Spinner size="large" />
            <Box padding="s">加载表结构...</Box>
          </Box>
        ) : tables.length === 0 ? (
          <Alert type="warning">未找到可用的表。请检查数据源连接是否正常。</Alert>
        ) : (
          <Table
            columnDefinitions={[
              {
                id: 'select',
                header: '选择',
                cell: (item) => (
                  <Checkbox
                    checked={selectedTables.has(item.name)}
                    onChange={() => toggleTableSelection(item.name)}
                  />
                ),
                width: 80,
              },
              {
                id: 'name',
                header: '表名',
                cell: (item) => item.name,
                sortingField: 'name',
              },
              {
                id: 'schema',
                header: 'Schema',
                cell: (item) => item.schema || 'public',
              },
              {
                id: 'type',
                header: '类型',
                cell: (item) => (
                  <Badge color={item.type === 'view' ? 'blue' : 'grey'}>
                    {item.type === 'view' ? '视图' : '表'}
                  </Badge>
                ),
              },
              {
                id: 'columns',
                header: '列数',
                cell: (item) => item.columns.length,
              },
              {
                id: 'rows',
                header: '行数',
                cell: (item) => item.rowCount?.toLocaleString() || '-',
              },
            ]}
            items={tables}
            selectionType="multi"
            selectedItems={tables.filter((t) => selectedTables.has(t.name))}
            onSelectionChange={({ detail }) => {
              setSelectedTables(new Set(detail.selectedItems.map((t) => t.name)));
            }}
            empty={
              <Box textAlign="center" color="inherit">
                <b>没有可用的表</b>
              </Box>
            }
          />
        )}

        {selectedTables.size > 0 && (
          <Alert type="success">
            已选择 {selectedTables.size} 个表
          </Alert>
        )}
      </SpaceBetween>
    </Container>
  );

  // 渲染步骤3: 配置字段
  const renderStep3 = () => (
    <SpaceBetween size="l">
      {Array.from(selectedTables).map((tableName) => {
        const table = tables.find((t) => t.name === tableName);
        const tableConfigs = fieldConfigs.get(tableName);

        if (!table || !tableConfigs) return null;

        return (
          <Container
            key={tableName}
            header={
              <Header variant="h3">
                表: {tableName}
                <Badge>{table.columns.length} 列</Badge>
              </Header>
            }
          >
            <Table
              columnDefinitions={[
                {
                  id: 'select',
                  header: '包含',
                  cell: (item) => {
                    const config = tableConfigs.get(item.name);
                    return (
                      <Checkbox
                        checked={config?.selected ?? true}
                        onChange={({ detail }) =>
                          updateFieldConfig(tableName, item.name, { selected: detail.checked })
                        }
                      />
                    );
                  },
                  width: 80,
                },
                {
                  id: 'name',
                  header: '列名',
                  cell: (item) => item.name,
                },
                {
                  id: 'displayName',
                  header: '显示名称',
                  cell: (item) => {
                    const config = tableConfigs.get(item.name);
                    return (
                      <Input
                        value={config?.displayName || item.name}
                        onChange={({ detail }) =>
                          updateFieldConfig(tableName, item.name, { displayName: detail.value })
                        }
                        disabled={!config?.selected}
                      />
                    );
                  },
                },
                {
                  id: 'dataType',
                  header: '数据类型',
                  cell: (item) => (
                    <Badge>{item.dataType}</Badge>
                  ),
                },
                {
                  id: 'fieldType',
                  header: '字段类型',
                  cell: (item) => {
                    const config = tableConfigs.get(item.name);
                    return (
                      <Select
                        expandToViewport
                        selectedOption={{
                          label: config?.fieldType === 'dimension' ? '维度' : '度量',
                          value: config?.fieldType || 'dimension',
                        }}
                        options={[
                          { label: '维度', value: 'dimension', description: '用于分组、筛选的字段' },
                          { label: '度量', value: 'measure', description: '用于聚合计算的数值字段' },
                        ]}
                        onChange={({ detail }) =>
                          updateFieldConfig(tableName, item.name, {
                            fieldType: detail.selectedOption.value as FieldType,
                          })
                        }
                        disabled={!config?.selected}
                      />
                    );
                  },
                },
                {
                  id: 'hidden',
                  header: '隐藏',
                  cell: (item) => {
                    const config = tableConfigs.get(item.name);
                    return (
                      <Toggle
                        checked={config?.hidden ?? false}
                        onChange={({ detail }) =>
                          updateFieldConfig(tableName, item.name, { hidden: detail.checked })
                        }
                        disabled={!config?.selected}
                      />
                    );
                  },
                },
              ]}
              items={table.columns}
              empty={<Box textAlign="center">没有列</Box>}
            />
          </Container>
        );
      })}
    </SpaceBetween>
  );

  // 渲染步骤4: 完成
  const renderStep4 = () => (
    <Container header={<Header variant="h2">确认创建数据集</Header>}>
      <SpaceBetween size="l">
        <ColumnLayout columns={2}>
          <FormField label="数据集名称" description="为数据集设置一个易于识别的名称">
            <Input
              value={datasetName}
              onChange={({ detail }) => setDatasetName(detail.value)}
              placeholder="例如：销售数据模型"
            />
          </FormField>

          <FormField label="数据源">
            <Input value={selectedDataSource?.name || ''} disabled />
          </FormField>
        </ColumnLayout>

        <FormField label="描述" description="可选，添加数据集的用途说明">
          <Textarea
            value={datasetDescription}
            onChange={({ detail }) => setDatasetDescription(detail.value)}
            placeholder="描述这个数据集的用途..."
            rows={3}
          />
        </FormField>

        <Container header={<Header variant="h3">数据集摘要</Header>}>
          <ColumnLayout columns={4}>
            <Box>
              <Box variant="awsui-key-label">包含表数</Box>
              <Box variant="h1">{stats.tables}</Box>
            </Box>
            <Box>
              <Box variant="awsui-key-label">总字段数</Box>
              <Box variant="h1">{stats.totalFields}</Box>
            </Box>
            <Box>
              <Box variant="awsui-key-label">维度</Box>
              <Box variant="h1" color="text-status-info">{stats.dimensions}</Box>
            </Box>
            <Box>
              <Box variant="awsui-key-label">度量</Box>
              <Box variant="h1" color="text-status-success">{stats.measures}</Box>
            </Box>
          </ColumnLayout>
        </Container>

        {/* 显示选中的表和字段 */}
        <Container header={<Header variant="h3">字段预览</Header>}>
          <SpaceBetween size="m">
            {Array.from(selectedTables).map((tableName) => {
              const tableConfigs = fieldConfigs.get(tableName);
              if (!tableConfigs) return null;

              const selectedFields = Array.from(tableConfigs.entries())
                .filter(([, config]) => config.selected)
                .map(([columnName, config]) => ({
                  name: columnName,
                  displayName: config.displayName,
                  fieldType: config.fieldType,
                }));

              return (
                <Box key={tableName}>
                  <Box variant="awsui-key-label">{tableName}</Box>
                  <SpaceBetween direction="horizontal" size="xs">
                    {selectedFields.map((field) => (
                      <Badge
                        key={field.name}
                        color={field.fieldType === 'dimension' ? 'blue' : 'green'}
                      >
                        {field.displayName}
                      </Badge>
                    ))}
                  </SpaceBetween>
                </Box>
              );
            })}
          </SpaceBetween>
        </Container>
      </SpaceBetween>
    </Container>
  );

  return (
    <SpaceBetween size="l">
      <Header
        variant="h1"
        description="创建数据集以开始数据分析"
        actions={
          <Button variant="link" href="/datasets">
            返回列表
          </Button>
        }
      >
        创建数据集
      </Header>

      {error && (
        <Alert type="error" dismissible onDismiss={() => setError(null)}>
          {error}
        </Alert>
      )}

      <Wizard
        i18nStrings={{
          stepNumberLabel: (stepNumber) => `步骤 ${stepNumber}`,
          collapsedStepsLabel: (stepNumber, stepsCount) => `步骤 ${stepNumber}/${stepsCount}`,
          skipToButtonLabel: (step) => `跳转到 ${step.title}`,
          navigationAriaLabel: '步骤',
          cancelButton: '取消',
          previousButton: '上一步',
          nextButton: '下一步',
          submitButton: '创建数据集',
          optional: '可选',
        }}
        onCancel={() => navigate('/datasets')}
        onSubmit={handleCreate}
        onNavigate={({ detail }) => setActiveStepIndex(detail.requestedStepIndex)}
        activeStepIndex={activeStepIndex}
        isLoadingNextStep={loading}
        steps={[
          {
            title: STEPS[0].title,
            description: STEPS[0].description,
            content: renderStep1(),
            isOptional: false,
          },
          {
            title: STEPS[1].title,
            description: STEPS[1].description,
            content: renderStep2(),
            isOptional: false,
          },
          {
            title: STEPS[2].title,
            description: STEPS[2].description,
            content: renderStep3(),
            isOptional: false,
          },
          {
            title: STEPS[3].title,
            description: STEPS[3].description,
            content: renderStep4(),
            isOptional: false,
          },
        ]}
      />
    </SpaceBetween>
  );
}
