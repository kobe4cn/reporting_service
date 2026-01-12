/**
 * ETL 节点配置面板
 *
 * 根据选中的 ETL 节点类型动态显示对应的配置表单。
 * 支持数据源、转换、过滤、聚合、联接、目标等多种节点类型的配置。
 */

import React, { useState, useCallback, useMemo, useEffect } from 'react';
import {
  Container,
  Header,
  FormField,
  Input,
  Select,
  Button,
  Textarea,
  SpaceBetween,
  Tabs,
  Box,
  Table,
  Icon,
  Alert,
  Toggle,
  ColumnLayout,
  TokenGroup,
} from '@cloudscape-design/components';
import type { SelectProps, TableProps } from '@cloudscape-design/components';
import type {
  ETLNode,
  ETLNodeType,
  SourceNodeConfig,
  TransformNodeConfig,
  FilterNodeConfig,
  AggregateNodeConfig,
  JoinNodeConfig,
  DestinationNodeConfig,
  FieldMapping,
  SourceType,
  DestinationType,
  JoinType,
} from '@/types';
// 直接从 etl.ts 导入以避免与 streaming 模块的冲突
import type { FilterCondition, AggregateFunction } from '@/types/etl';

// ============================================================================
// 类型定义
// ============================================================================

export interface ETLConfigPanelProps {
  /** 当前选中的节点 */
  node: ETLNode | null;
  /** 配置变更回调 */
  onConfigChange: (nodeId: string, config: Record<string, unknown>) => void;
  /** 节点名称变更回调 */
  onNameChange?: (nodeId: string, name: string) => void;
  /** 关闭面板回调 */
  onClose?: () => void;
  /** 可用的数据源列表 */
  dataSources?: { id: string; name: string; type: string }[];
  /** 可用的数据集列表 */
  datasets?: { id: string; name: string }[];
  /** 可用字段列表（来自上游节点） */
  availableFields?: string[];
  /** 是否只读 */
  readOnly?: boolean;
}

/** 验证结果 */
interface ValidationResult {
  isValid: boolean;
  errors: string[];
}

// ============================================================================
// 常量定义
// ============================================================================

/** 数据源类型选项 */
const SOURCE_TYPE_OPTIONS: SelectProps.Option[] = [
  { label: '数据库', value: 'database' },
  { label: '文件', value: 'file' },
  { label: 'API', value: 'api' },
  { label: '流数据', value: 'stream' },
  { label: '数据集', value: 'dataset' },
];

/** 目标类型选项 */
const DESTINATION_TYPE_OPTIONS: SelectProps.Option[] = [
  { label: '数据库', value: 'database' },
  { label: '文件', value: 'file' },
  { label: 'API', value: 'api' },
  { label: '数据集', value: 'dataset' },
];

/** 文件格式选项 */
const FILE_FORMAT_OPTIONS: SelectProps.Option[] = [
  { label: 'CSV', value: 'csv' },
  { label: 'JSON', value: 'json' },
  { label: 'Parquet', value: 'parquet' },
  { label: 'Excel', value: 'excel' },
];

/** 联接类型选项 */
const JOIN_TYPE_OPTIONS: SelectProps.Option[] = [
  { label: '内联接 (INNER)', value: 'inner' },
  { label: '左联接 (LEFT)', value: 'left' },
  { label: '右联接 (RIGHT)', value: 'right' },
  { label: '全联接 (FULL)', value: 'full' },
  { label: '交叉联接 (CROSS)', value: 'cross' },
];

/** 聚合函数选项 */
const AGGREGATE_FUNCTION_OPTIONS: SelectProps.Option[] = [
  { label: '求和 (SUM)', value: 'sum' },
  { label: '平均 (AVG)', value: 'avg' },
  { label: '计数 (COUNT)', value: 'count' },
  { label: '最小值 (MIN)', value: 'min' },
  { label: '最大值 (MAX)', value: 'max' },
  { label: '首值 (FIRST)', value: 'first' },
  { label: '末值 (LAST)', value: 'last' },
  { label: '标准差 (STDDEV)', value: 'stddev' },
  { label: '方差 (VARIANCE)', value: 'variance' },
  { label: '中位数 (MEDIAN)', value: 'median' },
];

/** 过滤操作符选项 */
const FILTER_OPERATOR_OPTIONS: SelectProps.Option[] = [
  { label: '等于', value: 'eq' },
  { label: '不等于', value: 'ne' },
  { label: '大于', value: 'gt' },
  { label: '大于等于', value: 'gte' },
  { label: '小于', value: 'lt' },
  { label: '小于等于', value: 'lte' },
  { label: '包含于', value: 'in' },
  { label: '不包含于', value: 'not_in' },
  { label: '匹配 (LIKE)', value: 'like' },
  { label: '为空', value: 'is_null' },
  { label: '不为空', value: 'is_not_null' },
];

/** 写入模式选项 */
const WRITE_MODE_OPTIONS: SelectProps.Option[] = [
  { label: '追加 (Append)', value: 'append' },
  { label: '覆盖 (Overwrite)', value: 'overwrite' },
  { label: '更新插入 (Upsert)', value: 'upsert' },
  { label: '合并 (Merge)', value: 'merge' },
];

/** 转换类型选项 */
const TRANSFORM_TYPE_OPTIONS: SelectProps.Option[] = [
  { label: '重命名字段', value: 'rename' },
  { label: '类型转换', value: 'cast' },
  { label: '派生字段', value: 'derive' },
  { label: '删除字段', value: 'drop' },
  { label: '重排字段', value: 'reorder' },
];

/** 数据类型选项 */
const DATA_TYPE_OPTIONS: SelectProps.Option[] = [
  { label: '字符串', value: 'string' },
  { label: '数字', value: 'number' },
  { label: '布尔', value: 'boolean' },
  { label: '日期', value: 'date' },
  { label: '日期时间', value: 'datetime' },
  { label: '时间戳', value: 'timestamp' },
];

// ============================================================================
// 辅助函数
// ============================================================================

/**
 * 获取节点类型的显示名称
 */
function getNodeTypeLabel(type: ETLNodeType): string {
  const labels: Record<ETLNodeType, string> = {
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
  return labels[type] || type;
}

/**
 * 验证数据源节点配置
 */
function validateSourceConfig(config: SourceNodeConfig): ValidationResult {
  const errors: string[] = [];

  if (!config.sourceType) {
    errors.push('请选择数据源类型');
  }

  if (config.sourceType === 'database') {
    if (!config.dataSourceId) {
      errors.push('请选择数据源');
    }
    if (!config.tableName && !config.query) {
      errors.push('请输入表名或 SQL 查询');
    }
  }

  if (config.sourceType === 'file') {
    if (!config.filePath) {
      errors.push('请输入文件路径');
    }
    if (!config.fileFormat) {
      errors.push('请选择文件格式');
    }
  }

  if (config.sourceType === 'api') {
    if (!config.apiEndpoint) {
      errors.push('请输入 API 端点');
    }
  }

  if (config.sourceType === 'dataset') {
    if (!config.datasetId) {
      errors.push('请选择数据集');
    }
  }

  return { isValid: errors.length === 0, errors };
}

/**
 * 验证转换节点配置
 */
function validateTransformConfig(config: TransformNodeConfig): ValidationResult {
  const errors: string[] = [];

  if (!config.transformType) {
    errors.push('请选择转换类型');
  }

  if (config.transformType === 'rename' || config.transformType === 'cast') {
    if (!config.fieldMappings || config.fieldMappings.length === 0) {
      errors.push('请添加至少一个字段映射');
    }
  }

  if (config.transformType === 'drop') {
    if (!config.dropFields || config.dropFields.length === 0) {
      errors.push('请选择要删除的字段');
    }
  }

  return { isValid: errors.length === 0, errors };
}

/**
 * 验证过滤节点配置
 */
function validateFilterConfig(config: FilterNodeConfig): ValidationResult {
  const errors: string[] = [];

  if (!config.conditions || config.conditions.length === 0) {
    errors.push('请添加至少一个过滤条件');
  } else {
    config.conditions.forEach((condition, index) => {
      if (!condition.field) {
        errors.push(`条件 ${index + 1}: 请选择字段`);
      }
      if (!condition.operator) {
        errors.push(`条件 ${index + 1}: 请选择操作符`);
      }
      // 某些操作符需要值
      if (
        condition.operator &&
        !['is_null', 'is_not_null'].includes(condition.operator) &&
        condition.value === undefined
      ) {
        errors.push(`条件 ${index + 1}: 请输入比较值`);
      }
    });
  }

  return { isValid: errors.length === 0, errors };
}

/**
 * 验证聚合节点配置
 */
function validateAggregateConfig(config: AggregateNodeConfig): ValidationResult {
  const errors: string[] = [];

  if (!config.aggregations || config.aggregations.length === 0) {
    errors.push('请添加至少一个聚合配置');
  } else {
    config.aggregations.forEach((agg, index) => {
      if (!agg.field) {
        errors.push(`聚合 ${index + 1}: 请选择字段`);
      }
      if (!agg.function) {
        errors.push(`聚合 ${index + 1}: 请选择聚合函数`);
      }
      if (!agg.alias) {
        errors.push(`聚合 ${index + 1}: 请输入输出别名`);
      }
    });
  }

  return { isValid: errors.length === 0, errors };
}

/**
 * 验证联接节点配置
 */
function validateJoinConfig(config: JoinNodeConfig): ValidationResult {
  const errors: string[] = [];

  if (!config.joinType) {
    errors.push('请选择联接类型');
  }

  if (!config.leftKey || config.leftKey.length === 0) {
    errors.push('请选择左表联接键');
  }

  if (!config.rightKey || config.rightKey.length === 0) {
    errors.push('请选择右表联接键');
  }

  if (config.leftKey && config.rightKey && config.leftKey.length !== config.rightKey.length) {
    errors.push('左右联接键数量必须相等');
  }

  return { isValid: errors.length === 0, errors };
}

/**
 * 验证目标节点配置
 */
function validateDestinationConfig(config: DestinationNodeConfig): ValidationResult {
  const errors: string[] = [];

  if (!config.destinationType) {
    errors.push('请选择目标类型');
  }

  if (!config.writeMode) {
    errors.push('请选择写入模式');
  }

  if (config.destinationType === 'database') {
    if (!config.dataSourceId) {
      errors.push('请选择目标数据源');
    }
    if (!config.tableName) {
      errors.push('请输入目标表名');
    }
  }

  if (config.destinationType === 'file') {
    if (!config.filePath) {
      errors.push('请输入文件路径');
    }
    if (!config.fileFormat) {
      errors.push('请选择文件格式');
    }
  }

  if (config.writeMode === 'upsert' || config.writeMode === 'merge') {
    if (!config.upsertKeys || config.upsertKeys.length === 0) {
      errors.push('更新插入/合并模式需要指定主键');
    }
  }

  return { isValid: errors.length === 0, errors };
}

// ============================================================================
// 子组件：数据源配置
// ============================================================================

interface SourceConfigFormProps {
  config: SourceNodeConfig;
  onChange: (config: SourceNodeConfig) => void;
  dataSources?: { id: string; name: string; type: string }[];
  datasets?: { id: string; name: string }[];
  readOnly?: boolean;
}

const SourceConfigForm: React.FC<SourceConfigFormProps> = ({
  config,
  onChange,
  dataSources = [],
  datasets = [],
  readOnly = false,
}) => {
  const updateConfig = useCallback(
    (updates: Partial<SourceNodeConfig>) => {
      onChange({ ...config, ...updates });
    },
    [config, onChange]
  );

  const dataSourceOptions: SelectProps.Option[] = dataSources.map((ds) => ({
    label: `${ds.name} (${ds.type})`,
    value: ds.id,
  }));

  const datasetOptions: SelectProps.Option[] = datasets.map((ds) => ({
    label: ds.name,
    value: ds.id,
  }));

  return (
    <SpaceBetween size="m">
      <FormField label="数据源类型" description="选择数据的来源类型">
        <Select
          selectedOption={SOURCE_TYPE_OPTIONS.find((o) => o.value === config.sourceType) || null}
          onChange={(e) => updateConfig({ sourceType: e.detail.selectedOption?.value as SourceType })}
          options={SOURCE_TYPE_OPTIONS}
          placeholder="选择数据源类型"
          disabled={readOnly}
        />
      </FormField>

      {config.sourceType === 'database' && (
        <>
          <FormField label="数据源" description="选择已配置的数据源连接">
            <Select
              selectedOption={dataSourceOptions.find((o) => o.value === config.dataSourceId) || null}
              onChange={(e) => updateConfig({ dataSourceId: e.detail.selectedOption?.value })}
              options={dataSourceOptions}
              placeholder="选择数据源"
              filteringType="auto"
              disabled={readOnly}
            />
          </FormField>

          <FormField label="表名" description="输入要读取的数据表名称">
            <Input
              value={config.tableName || ''}
              onChange={(e) => updateConfig({ tableName: e.detail.value })}
              placeholder="schema.table_name"
              disabled={readOnly}
            />
          </FormField>

          <FormField
            label="SQL 查询 (可选)"
            description="使用自定义 SQL 替代表名，支持复杂查询"
          >
            <Textarea
              value={config.query || ''}
              onChange={(e) => updateConfig({ query: e.detail.value })}
              placeholder="SELECT * FROM table WHERE ..."
              rows={4}
              disabled={readOnly}
            />
          </FormField>
        </>
      )}

      {config.sourceType === 'file' && (
        <>
          <FormField label="文件路径" description="输入文件的路径或 URL">
            <Input
              value={config.filePath || ''}
              onChange={(e) => updateConfig({ filePath: e.detail.value })}
              placeholder="/path/to/file.csv 或 https://..."
              disabled={readOnly}
            />
          </FormField>

          <FormField label="文件格式">
            <Select
              selectedOption={FILE_FORMAT_OPTIONS.find((o) => o.value === config.fileFormat) || null}
              onChange={(e) =>
                updateConfig({
                  fileFormat: e.detail.selectedOption?.value as 'csv' | 'json' | 'parquet' | 'excel',
                })
              }
              options={FILE_FORMAT_OPTIONS}
              placeholder="选择文件格式"
              disabled={readOnly}
            />
          </FormField>
        </>
      )}

      {config.sourceType === 'api' && (
        <>
          <FormField label="API 端点" description="输入 API 的完整 URL">
            <Input
              value={config.apiEndpoint || ''}
              onChange={(e) => updateConfig({ apiEndpoint: e.detail.value })}
              placeholder="https://api.example.com/data"
              disabled={readOnly}
            />
          </FormField>

          <FormField label="请求方法">
            <Select
              selectedOption={
                config.apiMethod
                  ? { label: config.apiMethod, value: config.apiMethod }
                  : { label: 'GET', value: 'GET' }
              }
              onChange={(e) =>
                updateConfig({ apiMethod: e.detail.selectedOption?.value as 'GET' | 'POST' })
              }
              options={[
                { label: 'GET', value: 'GET' },
                { label: 'POST', value: 'POST' },
              ]}
              disabled={readOnly}
            />
          </FormField>
        </>
      )}

      {config.sourceType === 'stream' && (
        <>
          <FormField label="Kafka Topic" description="输入 Kafka 主题名称">
            <Input
              value={config.streamConfig?.topic || ''}
              onChange={(e) =>
                updateConfig({
                  streamConfig: { ...config.streamConfig, topic: e.detail.value },
                })
              }
              placeholder="topic-name"
              disabled={readOnly}
            />
          </FormField>

          <FormField label="Broker 地址">
            <Input
              value={config.streamConfig?.broker || ''}
              onChange={(e) =>
                updateConfig({
                  streamConfig: { ...config.streamConfig, broker: e.detail.value },
                })
              }
              placeholder="localhost:9092"
              disabled={readOnly}
            />
          </FormField>
        </>
      )}

      {config.sourceType === 'dataset' && (
        <FormField label="数据集" description="选择已有的数据集">
          <Select
            selectedOption={datasetOptions.find((o) => o.value === config.datasetId) || null}
            onChange={(e) => updateConfig({ datasetId: e.detail.selectedOption?.value })}
            options={datasetOptions}
            placeholder="选择数据集"
            filteringType="auto"
            disabled={readOnly}
          />
        </FormField>
      )}
    </SpaceBetween>
  );
};

// ============================================================================
// 子组件：转换配置
// ============================================================================

interface TransformConfigFormProps {
  config: TransformNodeConfig;
  onChange: (config: TransformNodeConfig) => void;
  availableFields?: string[];
  readOnly?: boolean;
}

const TransformConfigForm: React.FC<TransformConfigFormProps> = ({
  config,
  onChange,
  availableFields = [],
  readOnly = false,
}) => {
  const updateConfig = useCallback(
    (updates: Partial<TransformNodeConfig>) => {
      onChange({ ...config, ...updates });
    },
    [config, onChange]
  );

  const fieldOptions: SelectProps.Option[] = availableFields.map((f) => ({
    label: f,
    value: f,
  }));

  // 添加字段映射
  const addFieldMapping = useCallback(() => {
    const newMapping: FieldMapping = {
      sourceField: '',
      targetField: '',
      dataType: 'string',
    };
    updateConfig({
      fieldMappings: [...(config.fieldMappings || []), newMapping],
    });
  }, [config.fieldMappings, updateConfig]);

  // 更新字段映射
  const updateFieldMapping = useCallback(
    (index: number, updates: Partial<FieldMapping>) => {
      const mappings = [...(config.fieldMappings || [])];
      mappings[index] = { ...mappings[index], ...updates };
      updateConfig({ fieldMappings: mappings });
    },
    [config.fieldMappings, updateConfig]
  );

  // 删除字段映射
  const removeFieldMapping = useCallback(
    (index: number) => {
      const mappings = [...(config.fieldMappings || [])];
      mappings.splice(index, 1);
      updateConfig({ fieldMappings: mappings });
    },
    [config.fieldMappings, updateConfig]
  );

  // 字段映射表格列定义
  const mappingColumnDefinitions: TableProps.ColumnDefinition<FieldMapping & { index: number }>[] = [
    {
      id: 'sourceField',
      header: '源字段',
      cell: (item) => (
        <Select
          selectedOption={fieldOptions.find((o) => o.value === item.sourceField) || null}
          onChange={(e) => updateFieldMapping(item.index, { sourceField: e.detail.selectedOption?.value || '' })}
          options={fieldOptions}
          placeholder="选择字段"
          disabled={readOnly}
        />
      ),
      width: 180,
    },
    {
      id: 'targetField',
      header: '目标字段',
      cell: (item) => (
        <Input
          value={item.targetField}
          onChange={(e) => updateFieldMapping(item.index, { targetField: e.detail.value })}
          placeholder="新字段名"
          disabled={readOnly}
        />
      ),
      width: 180,
    },
    {
      id: 'dataType',
      header: '数据类型',
      cell: (item) =>
        config.transformType === 'cast' ? (
          <Select
            selectedOption={DATA_TYPE_OPTIONS.find((o) => o.value === item.dataType) || null}
            onChange={(e) => updateFieldMapping(item.index, { dataType: e.detail.selectedOption?.value })}
            options={DATA_TYPE_OPTIONS}
            disabled={readOnly}
          />
        ) : (
          <Box color="text-body-secondary">-</Box>
        ),
      width: 120,
    },
    {
      id: 'expression',
      header: '表达式',
      cell: (item) =>
        config.transformType === 'derive' ? (
          <Input
            value={item.expression || ''}
            onChange={(e) => updateFieldMapping(item.index, { expression: e.detail.value })}
            placeholder="例如: field1 + field2"
            disabled={readOnly}
          />
        ) : (
          <Box color="text-body-secondary">-</Box>
        ),
      width: 200,
    },
    {
      id: 'actions',
      header: '操作',
      cell: (item) => (
        <Button
          iconName="remove"
          variant="icon"
          onClick={() => removeFieldMapping(item.index)}
          disabled={readOnly}
          ariaLabel="删除"
        />
      ),
      width: 60,
    },
  ];

  const mappingItems = (config.fieldMappings || []).map((m, index) => ({ ...m, index }));

  return (
    <SpaceBetween size="m">
      <FormField label="转换类型" description="选择字段转换的方式">
        <Select
          selectedOption={TRANSFORM_TYPE_OPTIONS.find((o) => o.value === config.transformType) || null}
          onChange={(e) =>
            updateConfig({
              transformType: e.detail.selectedOption?.value as TransformNodeConfig['transformType'],
            })
          }
          options={TRANSFORM_TYPE_OPTIONS}
          placeholder="选择转换类型"
          disabled={readOnly}
        />
      </FormField>

      {(config.transformType === 'rename' ||
        config.transformType === 'cast' ||
        config.transformType === 'derive') && (
        <FormField label="字段映射" description="配置源字段到目标字段的映射关系">
          <SpaceBetween size="s">
            <Table
              columnDefinitions={mappingColumnDefinitions}
              items={mappingItems}
              variant="embedded"
              empty={
                <Box textAlign="center" color="text-body-secondary" padding="s">
                  暂无字段映射
                </Box>
              }
            />
            {!readOnly && (
              <Button iconName="add-plus" onClick={addFieldMapping}>
                添加映射
              </Button>
            )}
          </SpaceBetween>
        </FormField>
      )}

      {config.transformType === 'drop' && (
        <FormField label="删除字段" description="选择要从数据流中删除的字段">
          <Select
            selectedOption={null}
            onChange={(e) => {
              const field = e.detail.selectedOption?.value;
              if (field && !config.dropFields?.includes(field)) {
                updateConfig({ dropFields: [...(config.dropFields || []), field] });
              }
            }}
            options={fieldOptions.filter((f) => !config.dropFields?.includes(f.value as string))}
            placeholder="选择要删除的字段"
            disabled={readOnly}
          />
          {config.dropFields && config.dropFields.length > 0 && (
            <Box margin={{ top: 's' }}>
              <TokenGroup
                items={config.dropFields.map((f) => ({ label: f, value: f }))}
                onDismiss={({ detail: { itemIndex } }) => {
                  const newFields = [...config.dropFields!];
                  newFields.splice(itemIndex, 1);
                  updateConfig({ dropFields: newFields });
                }}
                readOnly={readOnly}
              />
            </Box>
          )}
        </FormField>
      )}
    </SpaceBetween>
  );
};

// ============================================================================
// 子组件：过滤配置
// ============================================================================

interface FilterConfigFormProps {
  config: FilterNodeConfig;
  onChange: (config: FilterNodeConfig) => void;
  availableFields?: string[];
  readOnly?: boolean;
}

const FilterConfigForm: React.FC<FilterConfigFormProps> = ({
  config,
  onChange,
  availableFields = [],
  readOnly = false,
}) => {
  const updateConfig = useCallback(
    (updates: Partial<FilterNodeConfig>) => {
      onChange({ ...config, ...updates });
    },
    [config, onChange]
  );

  const fieldOptions: SelectProps.Option[] = availableFields.map((f) => ({
    label: f,
    value: f,
  }));

  // 添加过滤条件
  const addCondition = useCallback(() => {
    const newCondition: FilterCondition = {
      field: '',
      operator: 'eq',
      value: '',
      logicalOperator: 'and',
    };
    updateConfig({
      conditions: [...(config.conditions || []), newCondition],
    });
  }, [config.conditions, updateConfig]);

  // 更新过滤条件
  const updateCondition = useCallback(
    (index: number, updates: Partial<FilterCondition>) => {
      const conditions = [...(config.conditions || [])];
      conditions[index] = { ...conditions[index], ...updates };
      updateConfig({ conditions });
    },
    [config.conditions, updateConfig]
  );

  // 删除过滤条件
  const removeCondition = useCallback(
    (index: number) => {
      const conditions = [...(config.conditions || [])];
      conditions.splice(index, 1);
      updateConfig({ conditions });
    },
    [config.conditions, updateConfig]
  );

  // 判断操作符是否需要值
  const needsValue = (operator: string): boolean => {
    return !['is_null', 'is_not_null'].includes(operator);
  };

  return (
    <SpaceBetween size="m">
      <FormField label="条件组合模式" description="多个条件之间的逻辑关系">
        <Select
          selectedOption={
            config.combineMode === 'or'
              ? { label: '或 (OR) - 满足任一条件', value: 'or' }
              : { label: '且 (AND) - 满足所有条件', value: 'and' }
          }
          onChange={(e) =>
            updateConfig({ combineMode: e.detail.selectedOption?.value as 'and' | 'or' })
          }
          options={[
            { label: '且 (AND) - 满足所有条件', value: 'and' },
            { label: '或 (OR) - 满足任一条件', value: 'or' },
          ]}
          disabled={readOnly}
        />
      </FormField>

      <FormField label="过滤条件" description="定义数据过滤规则">
        <SpaceBetween size="m">
          {(config.conditions || []).map((condition, index) => (
            <div
              key={index}
              style={{
                padding: '12px',
                borderRadius: '8px',
                backgroundColor: '#f5f5f5',
                border: '1px solid #e0e0e0',
              }}
            >
              <SpaceBetween size="s">
                <ColumnLayout columns={4} variant="text-grid">
                  <FormField label="字段">
                    <Select
                      selectedOption={fieldOptions.find((o) => o.value === condition.field) || null}
                      onChange={(e) =>
                        updateCondition(index, { field: e.detail.selectedOption?.value as string })
                      }
                      options={fieldOptions}
                      placeholder="选择字段"
                      disabled={readOnly}
                    />
                  </FormField>

                  <FormField label="操作符">
                    <Select
                      selectedOption={
                        FILTER_OPERATOR_OPTIONS.find((o) => o.value === condition.operator) || null
                      }
                      onChange={(e) =>
                        updateCondition(index, {
                          operator: e.detail.selectedOption?.value as FilterCondition['operator'],
                        })
                      }
                      options={FILTER_OPERATOR_OPTIONS}
                      placeholder="选择操作符"
                      disabled={readOnly}
                    />
                  </FormField>

                  <FormField label="值">
                    {needsValue(condition.operator) ? (
                      <Input
                        value={String(condition.value || '')}
                        onChange={(e) => updateCondition(index, { value: e.detail.value })}
                        placeholder="输入值"
                        disabled={readOnly}
                      />
                    ) : (
                      <Box color="text-body-secondary">不需要</Box>
                    )}
                  </FormField>

                  <Box padding={{ top: 'l' }}>
                    <Button
                      iconName="remove"
                      variant="icon"
                      onClick={() => removeCondition(index)}
                      disabled={readOnly}
                      ariaLabel="删除条件"
                    />
                  </Box>
                </ColumnLayout>
              </SpaceBetween>
            </div>
          ))}

          {!readOnly && (
            <Button iconName="add-plus" onClick={addCondition}>
              添加条件
            </Button>
          )}

          {(!config.conditions || config.conditions.length === 0) && (
            <Box textAlign="center" color="text-body-secondary" padding="m">
              暂无过滤条件，点击上方按钮添加
            </Box>
          )}
        </SpaceBetween>
      </FormField>
    </SpaceBetween>
  );
};

// ============================================================================
// 子组件：聚合配置
// ============================================================================

interface AggregateConfigFormProps {
  config: AggregateNodeConfig;
  onChange: (config: AggregateNodeConfig) => void;
  availableFields?: string[];
  readOnly?: boolean;
}

const AggregateConfigForm: React.FC<AggregateConfigFormProps> = ({
  config,
  onChange,
  availableFields = [],
  readOnly = false,
}) => {
  const updateConfig = useCallback(
    (updates: Partial<AggregateNodeConfig>) => {
      onChange({ ...config, ...updates });
    },
    [config, onChange]
  );

  const fieldOptions: SelectProps.Option[] = availableFields.map((f) => ({
    label: f,
    value: f,
  }));

  // 添加聚合配置
  const addAggregation = useCallback(() => {
    const newAgg = {
      field: '',
      function: 'sum' as AggregateFunction,
      alias: '',
    };
    updateConfig({
      aggregations: [...(config.aggregations || []), newAgg],
    });
  }, [config.aggregations, updateConfig]);

  // 更新聚合配置
  const updateAggregation = useCallback(
    (index: number, updates: Partial<AggregateNodeConfig['aggregations'][0]>) => {
      const aggregations = [...(config.aggregations || [])];
      aggregations[index] = { ...aggregations[index], ...updates };
      updateConfig({ aggregations });
    },
    [config.aggregations, updateConfig]
  );

  // 删除聚合配置
  const removeAggregation = useCallback(
    (index: number) => {
      const aggregations = [...(config.aggregations || [])];
      aggregations.splice(index, 1);
      updateConfig({ aggregations });
    },
    [config.aggregations, updateConfig]
  );

  return (
    <SpaceBetween size="m">
      <FormField label="分组字段" description="选择用于分组的字段（可多选）">
        <Select
          selectedOption={null}
          onChange={(e) => {
            const field = e.detail.selectedOption?.value as string;
            if (field && !config.groupByFields?.includes(field)) {
              updateConfig({ groupByFields: [...(config.groupByFields || []), field] });
            }
          }}
          options={fieldOptions.filter((f) => !config.groupByFields?.includes(f.value as string))}
          placeholder="选择分组字段"
          disabled={readOnly}
        />
        {config.groupByFields && config.groupByFields.length > 0 && (
          <Box margin={{ top: 's' }}>
            <TokenGroup
              items={config.groupByFields.map((f) => ({ label: f, value: f }))}
              onDismiss={({ detail: { itemIndex } }) => {
                const newFields = [...config.groupByFields!];
                newFields.splice(itemIndex, 1);
                updateConfig({ groupByFields: newFields });
              }}
              readOnly={readOnly}
            />
          </Box>
        )}
      </FormField>

      <FormField label="聚合函数" description="配置聚合计算">
        <SpaceBetween size="m">
          {(config.aggregations || []).map((agg, index) => (
            <div
              key={index}
              style={{
                padding: '12px',
                borderRadius: '8px',
                backgroundColor: '#f5f5f5',
                border: '1px solid #e0e0e0',
              }}
            >
              <ColumnLayout columns={4} variant="text-grid">
                <FormField label="字段">
                  <Select
                    selectedOption={fieldOptions.find((o) => o.value === agg.field) || null}
                    onChange={(e) =>
                      updateAggregation(index, { field: e.detail.selectedOption?.value as string })
                    }
                    options={fieldOptions}
                    placeholder="选择字段"
                    disabled={readOnly}
                  />
                </FormField>

                <FormField label="函数">
                  <Select
                    selectedOption={
                      AGGREGATE_FUNCTION_OPTIONS.find((o) => o.value === agg.function) || null
                    }
                    onChange={(e) =>
                      updateAggregation(index, {
                        function: e.detail.selectedOption?.value as AggregateFunction,
                      })
                    }
                    options={AGGREGATE_FUNCTION_OPTIONS}
                    placeholder="选择函数"
                    disabled={readOnly}
                  />
                </FormField>

                <FormField label="输出别名">
                  <Input
                    value={agg.alias}
                    onChange={(e) => updateAggregation(index, { alias: e.detail.value })}
                    placeholder="例如: total_amount"
                    disabled={readOnly}
                  />
                </FormField>

                <Box padding={{ top: 'l' }}>
                  <Button
                    iconName="remove"
                    variant="icon"
                    onClick={() => removeAggregation(index)}
                    disabled={readOnly}
                    ariaLabel="删除"
                  />
                </Box>
              </ColumnLayout>
            </div>
          ))}

          {!readOnly && (
            <Button iconName="add-plus" onClick={addAggregation}>
              添加聚合
            </Button>
          )}

          {(!config.aggregations || config.aggregations.length === 0) && (
            <Box textAlign="center" color="text-body-secondary" padding="m">
              暂无聚合配置，点击上方按钮添加
            </Box>
          )}
        </SpaceBetween>
      </FormField>
    </SpaceBetween>
  );
};

// ============================================================================
// 子组件：联接配置
// ============================================================================

interface JoinConfigFormProps {
  config: JoinNodeConfig;
  onChange: (config: JoinNodeConfig) => void;
  leftFields?: string[];
  rightFields?: string[];
  readOnly?: boolean;
}

const JoinConfigForm: React.FC<JoinConfigFormProps> = ({
  config,
  onChange,
  leftFields = [],
  rightFields = [],
  readOnly = false,
}) => {
  const updateConfig = useCallback(
    (updates: Partial<JoinNodeConfig>) => {
      onChange({ ...config, ...updates });
    },
    [config, onChange]
  );

  const leftFieldOptions: SelectProps.Option[] = leftFields.map((f) => ({
    label: f,
    value: f,
  }));

  const rightFieldOptions: SelectProps.Option[] = rightFields.map((f) => ({
    label: f,
    value: f,
  }));

  return (
    <SpaceBetween size="m">
      <FormField label="联接类型" description="选择两个数据流的联接方式">
        <Select
          selectedOption={JOIN_TYPE_OPTIONS.find((o) => o.value === config.joinType) || null}
          onChange={(e) => updateConfig({ joinType: e.detail.selectedOption?.value as JoinType })}
          options={JOIN_TYPE_OPTIONS}
          placeholder="选择联接类型"
          disabled={readOnly}
        />
      </FormField>

      <ColumnLayout columns={2}>
        <FormField label="左表联接键" description="选择左侧输入的联接字段">
          <Select
            selectedOption={null}
            onChange={(e) => {
              const field = e.detail.selectedOption?.value as string;
              if (field && !config.leftKey?.includes(field)) {
                updateConfig({ leftKey: [...(config.leftKey || []), field] });
              }
            }}
            options={leftFieldOptions.filter((f) => !config.leftKey?.includes(f.value as string))}
            placeholder="选择字段"
            disabled={readOnly}
          />
          {config.leftKey && config.leftKey.length > 0 && (
            <Box margin={{ top: 's' }}>
              <TokenGroup
                items={config.leftKey.map((f) => ({ label: f, value: f }))}
                onDismiss={({ detail: { itemIndex } }) => {
                  const newFields = [...config.leftKey!];
                  newFields.splice(itemIndex, 1);
                  updateConfig({ leftKey: newFields });
                }}
                readOnly={readOnly}
              />
            </Box>
          )}
        </FormField>

        <FormField label="右表联接键" description="选择右侧输入的联接字段">
          <Select
            selectedOption={null}
            onChange={(e) => {
              const field = e.detail.selectedOption?.value as string;
              if (field && !config.rightKey?.includes(field)) {
                updateConfig({ rightKey: [...(config.rightKey || []), field] });
              }
            }}
            options={rightFieldOptions.filter((f) => !config.rightKey?.includes(f.value as string))}
            placeholder="选择字段"
            disabled={readOnly}
          />
          {config.rightKey && config.rightKey.length > 0 && (
            <Box margin={{ top: 's' }}>
              <TokenGroup
                items={config.rightKey.map((f) => ({ label: f, value: f }))}
                onDismiss={({ detail: { itemIndex } }) => {
                  const newFields = [...config.rightKey!];
                  newFields.splice(itemIndex, 1);
                  updateConfig({ rightKey: newFields });
                }}
                readOnly={readOnly}
              />
            </Box>
          )}
        </FormField>
      </ColumnLayout>

      <Alert type="info">
        联接键的数量和顺序必须一一对应。例如，左表键 [a, b] 与右表键 [c, d] 表示 a=c AND b=d。
      </Alert>
    </SpaceBetween>
  );
};

// ============================================================================
// 子组件：目标配置
// ============================================================================

interface DestinationConfigFormProps {
  config: DestinationNodeConfig;
  onChange: (config: DestinationNodeConfig) => void;
  dataSources?: { id: string; name: string; type: string }[];
  availableFields?: string[];
  readOnly?: boolean;
}

const DestinationConfigForm: React.FC<DestinationConfigFormProps> = ({
  config,
  onChange,
  dataSources = [],
  availableFields = [],
  readOnly = false,
}) => {
  const updateConfig = useCallback(
    (updates: Partial<DestinationNodeConfig>) => {
      onChange({ ...config, ...updates });
    },
    [config, onChange]
  );

  const dataSourceOptions: SelectProps.Option[] = dataSources.map((ds) => ({
    label: `${ds.name} (${ds.type})`,
    value: ds.id,
  }));

  const fieldOptions: SelectProps.Option[] = availableFields.map((f) => ({
    label: f,
    value: f,
  }));

  return (
    <SpaceBetween size="m">
      <FormField label="目标类型" description="选择数据写入的目标类型">
        <Select
          selectedOption={
            DESTINATION_TYPE_OPTIONS.find((o) => o.value === config.destinationType) || null
          }
          onChange={(e) =>
            updateConfig({ destinationType: e.detail.selectedOption?.value as DestinationType })
          }
          options={DESTINATION_TYPE_OPTIONS}
          placeholder="选择目标类型"
          disabled={readOnly}
        />
      </FormField>

      <FormField label="写入模式" description="选择数据写入的方式">
        <Select
          selectedOption={WRITE_MODE_OPTIONS.find((o) => o.value === config.writeMode) || null}
          onChange={(e) =>
            updateConfig({
              writeMode: e.detail.selectedOption?.value as DestinationNodeConfig['writeMode'],
            })
          }
          options={WRITE_MODE_OPTIONS}
          placeholder="选择写入模式"
          disabled={readOnly}
        />
      </FormField>

      {config.destinationType === 'database' && (
        <>
          <FormField label="目标数据源" description="选择要写入的数据源">
            <Select
              selectedOption={dataSourceOptions.find((o) => o.value === config.dataSourceId) || null}
              onChange={(e) => updateConfig({ dataSourceId: e.detail.selectedOption?.value })}
              options={dataSourceOptions}
              placeholder="选择数据源"
              filteringType="auto"
              disabled={readOnly}
            />
          </FormField>

          <FormField label="目标表名" description="输入要写入的表名称">
            <Input
              value={config.tableName || ''}
              onChange={(e) => updateConfig({ tableName: e.detail.value })}
              placeholder="schema.table_name"
              disabled={readOnly}
            />
          </FormField>

          <FormField label="批量大小" description="每批次写入的记录数">
            <Input
              type="number"
              value={String(config.batchSize || 1000)}
              onChange={(e) => updateConfig({ batchSize: parseInt(e.detail.value) || 1000 })}
              disabled={readOnly}
            />
          </FormField>
        </>
      )}

      {config.destinationType === 'file' && (
        <>
          <FormField label="文件路径" description="输入输出文件的路径">
            <Input
              value={config.filePath || ''}
              onChange={(e) => updateConfig({ filePath: e.detail.value })}
              placeholder="/path/to/output.csv"
              disabled={readOnly}
            />
          </FormField>

          <FormField label="文件格式">
            <Select
              selectedOption={
                FILE_FORMAT_OPTIONS.filter((o) => o.value !== 'excel').find(
                  (o) => o.value === config.fileFormat
                ) || null
              }
              onChange={(e) =>
                updateConfig({
                  fileFormat: e.detail.selectedOption?.value as 'csv' | 'json' | 'parquet',
                })
              }
              options={FILE_FORMAT_OPTIONS.filter((o) => o.value !== 'excel')}
              placeholder="选择文件格式"
              disabled={readOnly}
            />
          </FormField>
        </>
      )}

      {config.destinationType === 'api' && (
        <>
          <FormField label="API 端点" description="输入数据推送的 API URL">
            <Input
              value={config.apiEndpoint || ''}
              onChange={(e) => updateConfig({ apiEndpoint: e.detail.value })}
              placeholder="https://api.example.com/data"
              disabled={readOnly}
            />
          </FormField>

          <FormField label="请求方法">
            <Select
              selectedOption={
                config.apiMethod
                  ? { label: config.apiMethod, value: config.apiMethod }
                  : { label: 'POST', value: 'POST' }
              }
              onChange={(e) =>
                updateConfig({ apiMethod: e.detail.selectedOption?.value as 'POST' | 'PUT' })
              }
              options={[
                { label: 'POST', value: 'POST' },
                { label: 'PUT', value: 'PUT' },
              ]}
              disabled={readOnly}
            />
          </FormField>
        </>
      )}

      {(config.writeMode === 'upsert' || config.writeMode === 'merge') && (
        <FormField label="主键字段" description="用于更新插入或合并的主键字段">
          <Select
            selectedOption={null}
            onChange={(e) => {
              const field = e.detail.selectedOption?.value as string;
              if (field && !config.upsertKeys?.includes(field)) {
                updateConfig({ upsertKeys: [...(config.upsertKeys || []), field] });
              }
            }}
            options={fieldOptions.filter((f) => !config.upsertKeys?.includes(f.value as string))}
            placeholder="选择主键字段"
            disabled={readOnly}
          />
          {config.upsertKeys && config.upsertKeys.length > 0 && (
            <Box margin={{ top: 's' }}>
              <TokenGroup
                items={config.upsertKeys.map((f) => ({ label: f, value: f }))}
                onDismiss={({ detail: { itemIndex } }) => {
                  const newFields = [...config.upsertKeys!];
                  newFields.splice(itemIndex, 1);
                  updateConfig({ upsertKeys: newFields });
                }}
                readOnly={readOnly}
              />
            </Box>
          )}
        </FormField>
      )}

      {config.destinationType === 'database' && (
        <>
          <FormField label="前置 SQL (可选)" description="写入前执行的 SQL 语句">
            <Textarea
              value={config.preSql || ''}
              onChange={(e) => updateConfig({ preSql: e.detail.value })}
              placeholder="例如: TRUNCATE TABLE target_table"
              rows={2}
              disabled={readOnly}
            />
          </FormField>

          <FormField label="后置 SQL (可选)" description="写入后执行的 SQL 语句">
            <Textarea
              value={config.postSql || ''}
              onChange={(e) => updateConfig({ postSql: e.detail.value })}
              placeholder="例如: ANALYZE TABLE target_table"
              rows={2}
              disabled={readOnly}
            />
          </FormField>
        </>
      )}
    </SpaceBetween>
  );
};

// ============================================================================
// 主组件：ETL 配置面板
// ============================================================================

export const ETLConfigPanel: React.FC<ETLConfigPanelProps> = ({
  node,
  onConfigChange,
  onNameChange,
  onClose,
  dataSources = [],
  datasets = [],
  availableFields = [],
  readOnly = false,
}) => {
  // 本地配置状态
  const [localConfig, setLocalConfig] = useState<Record<string, unknown>>({});
  const [localName, setLocalName] = useState('');
  const [validationErrors, setValidationErrors] = useState<string[]>([]);

  // 当节点变化时，同步本地状态
  useEffect(() => {
    if (node) {
      setLocalConfig(node.config as Record<string, unknown>);
      setLocalName(node.name);
      setValidationErrors([]);
    }
  }, [node?.id]);

  // 更新本地配置
  const handleConfigChange = useCallback((newConfig: Record<string, unknown>) => {
    setLocalConfig(newConfig);
    setValidationErrors([]);
  }, []);

  // 验证配置
  const validateConfig = useCallback((): ValidationResult => {
    if (!node) return { isValid: false, errors: ['未选择节点'] };

    switch (node.type) {
      case 'source':
        return validateSourceConfig(localConfig as unknown as SourceNodeConfig);
      case 'transform':
        return validateTransformConfig(localConfig as unknown as TransformNodeConfig);
      case 'filter':
        return validateFilterConfig(localConfig as unknown as FilterNodeConfig);
      case 'aggregate':
        return validateAggregateConfig(localConfig as unknown as AggregateNodeConfig);
      case 'join':
        return validateJoinConfig(localConfig as unknown as JoinNodeConfig);
      case 'destination':
        return validateDestinationConfig(localConfig as unknown as DestinationNodeConfig);
      default:
        return { isValid: true, errors: [] };
    }
  }, [node, localConfig]);

  // 保存配置
  const handleSave = useCallback(() => {
    if (!node) return;

    const validation = validateConfig();
    if (!validation.isValid) {
      setValidationErrors(validation.errors);
      return;
    }

    onConfigChange(node.id, localConfig);
    if (onNameChange && localName !== node.name) {
      onNameChange(node.id, localName);
    }
  }, [node, localConfig, localName, validateConfig, onConfigChange, onNameChange]);

  // 渲染配置表单
  const renderConfigForm = useMemo(() => {
    if (!node) return null;

    switch (node.type) {
      case 'source':
        return (
          <SourceConfigForm
            config={localConfig as unknown as SourceNodeConfig}
            onChange={(config) => handleConfigChange(config as unknown as Record<string, unknown>)}
            dataSources={dataSources}
            datasets={datasets}
            readOnly={readOnly}
          />
        );

      case 'transform':
        return (
          <TransformConfigForm
            config={localConfig as unknown as TransformNodeConfig}
            onChange={(config) => handleConfigChange(config as unknown as Record<string, unknown>)}
            availableFields={availableFields}
            readOnly={readOnly}
          />
        );

      case 'filter':
        return (
          <FilterConfigForm
            config={localConfig as unknown as FilterNodeConfig}
            onChange={(config) => handleConfigChange(config as unknown as Record<string, unknown>)}
            availableFields={availableFields}
            readOnly={readOnly}
          />
        );

      case 'aggregate':
        return (
          <AggregateConfigForm
            config={localConfig as unknown as AggregateNodeConfig}
            onChange={(config) => handleConfigChange(config as unknown as Record<string, unknown>)}
            availableFields={availableFields}
            readOnly={readOnly}
          />
        );

      case 'join':
        return (
          <JoinConfigForm
            config={localConfig as unknown as JoinNodeConfig}
            onChange={(config) => handleConfigChange(config as unknown as Record<string, unknown>)}
            leftFields={availableFields}
            rightFields={availableFields}
            readOnly={readOnly}
          />
        );

      case 'destination':
        return (
          <DestinationConfigForm
            config={localConfig as unknown as DestinationNodeConfig}
            onChange={(config) => handleConfigChange(config as unknown as Record<string, unknown>)}
            dataSources={dataSources}
            availableFields={availableFields}
            readOnly={readOnly}
          />
        );

      default:
        return (
          <Box textAlign="center" color="text-body-secondary" padding="l">
            <Icon name="status-info" size="big" />
            <Box margin={{ top: 's' }}>
              该节点类型 ({getNodeTypeLabel(node.type)}) 的配置表单正在开发中
            </Box>
          </Box>
        );
    }
  }, [node, localConfig, dataSources, datasets, availableFields, readOnly, handleConfigChange]);

  // 空状态
  if (!node) {
    return (
      <Container>
        <Box textAlign="center" color="text-body-secondary" padding="xl">
          <Icon name="status-info" size="big" />
          <Box margin={{ top: 'm' }} fontSize="heading-s">
            未选择节点
          </Box>
          <Box margin={{ top: 'xs' }}>
            点击画布中的节点以查看和编辑其配置
          </Box>
        </Box>
      </Container>
    );
  }

  return (
    <Container
      header={
        <Header
          variant="h2"
          actions={
            <SpaceBetween direction="horizontal" size="xs">
              {onClose && (
                <Button variant="icon" iconName="close" onClick={onClose} ariaLabel="关闭" />
              )}
            </SpaceBetween>
          }
        >
          {getNodeTypeLabel(node.type)} 配置
        </Header>
      }
    >
      <Tabs
        tabs={[
          {
            id: 'basic',
            label: '基础设置',
            content: (
              <SpaceBetween size="m">
                <FormField label="节点名称" description="为节点设置一个有意义的名称">
                  <Input
                    value={localName}
                    onChange={(e) => setLocalName(e.detail.value)}
                    placeholder="输入节点名称"
                    disabled={readOnly}
                  />
                </FormField>

                <FormField label="节点类型">
                  <Input value={getNodeTypeLabel(node.type)} disabled />
                </FormField>

                <FormField label="节点 ID">
                  <Input value={node.id} disabled />
                </FormField>
              </SpaceBetween>
            ),
          },
          {
            id: 'config',
            label: '详细配置',
            content: renderConfigForm,
          },
        ]}
      />

      {/* 验证错误提示 */}
      {validationErrors.length > 0 && (
        <Box margin={{ top: 'm' }}>
          <Alert type="error" header="配置验证失败">
            <ul style={{ margin: 0, paddingLeft: 20 }}>
              {validationErrors.map((error, index) => (
                <li key={index}>{error}</li>
              ))}
            </ul>
          </Alert>
        </Box>
      )}

      {/* 操作按钮 */}
      {!readOnly && (
        <Box margin={{ top: 'l' }}>
          <SpaceBetween direction="horizontal" size="xs">
            <Button onClick={() => {
              if (node) {
                setLocalConfig(node.config as Record<string, unknown>);
                setLocalName(node.name);
                setValidationErrors([]);
              }
            }}>
              重置
            </Button>
            <Button variant="primary" onClick={handleSave}>
              保存配置
            </Button>
          </SpaceBetween>
        </Box>
      )}
    </Container>
  );
};

export default ETLConfigPanel;
