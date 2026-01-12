/**
 * 质量规则编辑器组件
 * 支持创建和编辑各类数据质量规则，根据规则类型动态展示配置表单
 */

import { useState, useEffect, useMemo, useCallback } from 'react';
import {
  Modal,
  Box,
  SpaceBetween,
  Button,
  FormField,
  Input,
  Textarea,
  Select,
  Multiselect,
  Toggle,
  Tiles,
  Container,
  Header,
  ColumnLayout,
  Alert,
  Tabs,
  AttributeEditor,
  ExpandableSection,
  Grid,
} from '@cloudscape-design/components';
import type { SelectProps } from '@cloudscape-design/components';
import type {
  QualityRule,
  QualityRuleInput,
  QualityRuleType,
  RuleSeverity,
  CompletenessRuleConfig,
  UniquenessRuleConfig,
  ValidityRuleConfig,
  ConsistencyRuleConfig,
  TimelinessRuleConfig,
  AccuracyRuleConfig,
} from '@/types/dataQuality';
import { QUALITY_RULE_TYPE_META, SEVERITY_LABELS } from '@/types/dataQuality';

export interface QualityRuleEditorProps {
  rule?: QualityRule | null;
  visible: boolean;
  onClose: () => void;
  onSave: (rule: QualityRuleInput) => Promise<void>;
  datasets?: Array<{ id: string; name: string; tables?: Array<{ name: string; fields: string[] }> }>;
  loading?: boolean;
}

/**
 * 初始规则配置
 */
const getInitialConfig = (type: QualityRuleType): QualityRuleInput['config'] => {
  const configs: Record<QualityRuleType, QualityRuleInput['config']> = {
    completeness: {
      fields: [],
      allowEmpty: false,
      nullThreshold: 0,
    } as CompletenessRuleConfig,
    uniqueness: {
      fields: [],
      caseSensitive: true,
      duplicateThreshold: 0,
    } as UniquenessRuleConfig,
    validity: {
      field: '',
      validationType: 'format',
      formatType: 'custom',
      formatPattern: '',
    } as ValidityRuleConfig,
    consistency: {
      sourceTable: '',
      sourceField: '',
      targetTable: '',
      targetField: '',
      consistencyType: 'referential',
    } as ConsistencyRuleConfig,
    timeliness: {
      timestampField: '',
      maxAge: 24,
      maxAgeUnit: 'hours',
    } as TimelinessRuleConfig,
    accuracy: {
      field: '',
      validationExpression: '',
    } as AccuracyRuleConfig,
  };
  return configs[type];
};

/**
 * 规则类型选项
 */
const RULE_TYPE_OPTIONS = Object.values(QUALITY_RULE_TYPE_META).map((meta) => ({
  label: meta.label,
  value: meta.type,
  description: meta.description,
}));

/**
 * 严重级别选项
 */
const SEVERITY_OPTIONS: SelectProps.Option[] = [
  { label: '严重', value: 'critical' },
  { label: '高', value: 'high' },
  { label: '中', value: 'medium' },
  { label: '低', value: 'low' },
];

/**
 * 完整性规则配置表单
 */
function CompletenessConfigForm({
  config,
  onChange,
  fields,
}: {
  config: CompletenessRuleConfig;
  onChange: (config: CompletenessRuleConfig) => void;
  fields: string[];
}) {
  return (
    <SpaceBetween size="m">
      <FormField
        label="检查字段"
        description="选择需要检查空值的字段"
      >
        <Multiselect
          selectedOptions={config.fields.map((f) => ({ label: f, value: f }))}
          onChange={({ detail }) =>
            onChange({ ...config, fields: detail.selectedOptions.map((o) => o.value!) })
          }
          options={fields.map((f) => ({ label: f, value: f }))}
          placeholder="选择字段..."
        />
      </FormField>
      <FormField label="允许空字符串">
        <Toggle
          checked={config.allowEmpty}
          onChange={({ detail }) => onChange({ ...config, allowEmpty: detail.checked })}
        >
          空字符串视为有效值
        </Toggle>
      </FormField>
      <FormField
        label="空值阈值 (%)"
        description="允许的最大空值比例"
      >
        <Input
          type="number"
          value={String(config.nullThreshold ?? 0)}
          onChange={({ detail }) =>
            onChange({ ...config, nullThreshold: Number(detail.value) })
          }
        />
      </FormField>
    </SpaceBetween>
  );
}

/**
 * 唯一性规则配置表单
 */
function UniquenessConfigForm({
  config,
  onChange,
  fields,
}: {
  config: UniquenessRuleConfig;
  onChange: (config: UniquenessRuleConfig) => void;
  fields: string[];
}) {
  return (
    <SpaceBetween size="m">
      <FormField
        label="唯一性字段"
        description="选择需要检查唯一性的字段组合"
      >
        <Multiselect
          selectedOptions={config.fields.map((f) => ({ label: f, value: f }))}
          onChange={({ detail }) =>
            onChange({ ...config, fields: detail.selectedOptions.map((o) => o.value!) })
          }
          options={fields.map((f) => ({ label: f, value: f }))}
          placeholder="选择字段..."
        />
      </FormField>
      <FormField label="区分大小写">
        <Toggle
          checked={config.caseSensitive}
          onChange={({ detail }) => onChange({ ...config, caseSensitive: detail.checked })}
        >
          字符串比较区分大小写
        </Toggle>
      </FormField>
      <FormField
        label="重复阈值 (%)"
        description="允许的最大重复比例"
      >
        <Input
          type="number"
          value={String(config.duplicateThreshold ?? 0)}
          onChange={({ detail }) =>
            onChange({ ...config, duplicateThreshold: Number(detail.value) })
          }
        />
      </FormField>
    </SpaceBetween>
  );
}

/**
 * 有效性规则配置表单
 */
function ValidityConfigForm({
  config,
  onChange,
  fields,
}: {
  config: ValidityRuleConfig;
  onChange: (config: ValidityRuleConfig) => void;
  fields: string[];
}) {
  const validationTypeOptions: SelectProps.Option[] = [
    { label: '格式验证', value: 'format' },
    { label: '范围验证', value: 'range' },
    { label: '枚举验证', value: 'enum' },
    { label: '自定义表达式', value: 'custom' },
  ];

  const formatTypeOptions: SelectProps.Option[] = [
    { label: '邮箱', value: 'email' },
    { label: '手机号', value: 'phone' },
    { label: 'URL', value: 'url' },
    { label: '日期', value: 'date' },
    { label: '数字', value: 'number' },
    { label: '自定义正则', value: 'custom' },
  ];

  return (
    <SpaceBetween size="m">
      <FormField label="验证字段">
        <Select
          selectedOption={config.field ? { label: config.field, value: config.field } : null}
          onChange={({ detail }) =>
            onChange({ ...config, field: detail.selectedOption.value! })
          }
          options={fields.map((f) => ({ label: f, value: f }))}
          placeholder="选择字段..."
        />
      </FormField>
      <FormField label="验证类型">
        <Select
          selectedOption={validationTypeOptions.find((o) => o.value === config.validationType) ?? null}
          onChange={({ detail }) =>
            onChange({ ...config, validationType: detail.selectedOption.value as ValidityRuleConfig['validationType'] })
          }
          options={validationTypeOptions}
        />
      </FormField>

      {config.validationType === 'format' && (
        <>
          <FormField label="格式类型">
            <Select
              selectedOption={formatTypeOptions.find((o) => o.value === config.formatType) ?? null}
              onChange={({ detail }) =>
                onChange({ ...config, formatType: detail.selectedOption.value as ValidityRuleConfig['formatType'] })
              }
              options={formatTypeOptions}
            />
          </FormField>
          {config.formatType === 'custom' && (
            <FormField
              label="正则表达式"
              description="输入用于验证的正则表达式"
            >
              <Input
                value={config.formatPattern ?? ''}
                onChange={({ detail }) => onChange({ ...config, formatPattern: detail.value })}
                placeholder="例如: ^[A-Z]{2}\\d{6}$"
              />
            </FormField>
          )}
        </>
      )}

      {config.validationType === 'range' && (
        <ColumnLayout columns={2}>
          <FormField label="最小值">
            <Input
              type="number"
              value={String(config.minValue ?? '')}
              onChange={({ detail }) =>
                onChange({ ...config, minValue: detail.value ? Number(detail.value) : undefined })
              }
            />
          </FormField>
          <FormField label="最大值">
            <Input
              type="number"
              value={String(config.maxValue ?? '')}
              onChange={({ detail }) =>
                onChange({ ...config, maxValue: detail.value ? Number(detail.value) : undefined })
              }
            />
          </FormField>
        </ColumnLayout>
      )}

      {config.validationType === 'enum' && (
        <FormField
          label="允许的值"
          description="每行一个值"
        >
          <Textarea
            value={(config.allowedValues ?? []).join('\n')}
            onChange={({ detail }) =>
              onChange({
                ...config,
                allowedValues: detail.value.split('\n').filter((v) => v.trim()),
              })
            }
            rows={5}
            placeholder="值1&#10;值2&#10;值3"
          />
        </FormField>
      )}

      {config.validationType === 'custom' && (
        <FormField
          label="自定义表达式"
          description="使用 SQL 表达式进行验证"
        >
          <Textarea
            value={config.customExpression ?? ''}
            onChange={({ detail }) => onChange({ ...config, customExpression: detail.value })}
            rows={3}
            placeholder="例如: LENGTH(field) > 0 AND field IS NOT NULL"
          />
        </FormField>
      )}
    </SpaceBetween>
  );
}

/**
 * 一致性规则配置表单
 */
function ConsistencyConfigForm({
  config,
  onChange,
  tables,
}: {
  config: ConsistencyRuleConfig;
  onChange: (config: ConsistencyRuleConfig) => void;
  tables: Array<{ name: string; fields: string[] }>;
}) {
  const consistencyTypeOptions: SelectProps.Option[] = [
    { label: '引用完整性', value: 'referential', description: '检查外键引用是否存在' },
    { label: '跨字段一致性', value: 'cross_field', description: '检查字段间的逻辑一致性' },
    { label: '聚合一致性', value: 'aggregate', description: '检查聚合值是否一致' },
  ];

  const sourceTableFields = tables.find((t) => t.name === config.sourceTable)?.fields ?? [];
  const targetTableFields = tables.find((t) => t.name === config.targetTable)?.fields ?? [];

  return (
    <SpaceBetween size="m">
      <FormField label="一致性类型">
        <Select
          selectedOption={consistencyTypeOptions.find((o) => o.value === config.consistencyType) ?? null}
          onChange={({ detail }) =>
            onChange({ ...config, consistencyType: detail.selectedOption.value as ConsistencyRuleConfig['consistencyType'] })
          }
          options={consistencyTypeOptions}
        />
      </FormField>
      <ColumnLayout columns={2}>
        <FormField label="源表">
          <Select
            selectedOption={config.sourceTable ? { label: config.sourceTable, value: config.sourceTable } : null}
            onChange={({ detail }) =>
              onChange({ ...config, sourceTable: detail.selectedOption.value! })
            }
            options={tables.map((t) => ({ label: t.name, value: t.name }))}
            placeholder="选择源表..."
          />
        </FormField>
        <FormField label="源字段">
          <Select
            selectedOption={config.sourceField ? { label: config.sourceField, value: config.sourceField } : null}
            onChange={({ detail }) =>
              onChange({ ...config, sourceField: detail.selectedOption.value! })
            }
            options={sourceTableFields.map((f) => ({ label: f, value: f }))}
            placeholder="选择字段..."
            disabled={!config.sourceTable}
          />
        </FormField>
        <FormField label="目标表">
          <Select
            selectedOption={config.targetTable ? { label: config.targetTable, value: config.targetTable } : null}
            onChange={({ detail }) =>
              onChange({ ...config, targetTable: detail.selectedOption.value! })
            }
            options={tables.map((t) => ({ label: t.name, value: t.name }))}
            placeholder="选择目标表..."
          />
        </FormField>
        <FormField label="目标字段">
          <Select
            selectedOption={config.targetField ? { label: config.targetField, value: config.targetField } : null}
            onChange={({ detail }) =>
              onChange({ ...config, targetField: detail.selectedOption.value! })
            }
            options={targetTableFields.map((f) => ({ label: f, value: f }))}
            placeholder="选择字段..."
            disabled={!config.targetTable}
          />
        </FormField>
      </ColumnLayout>
      <FormField
        label="关联条件 (可选)"
        description="自定义 JOIN 条件"
      >
        <Input
          value={config.joinCondition ?? ''}
          onChange={({ detail }) => onChange({ ...config, joinCondition: detail.value })}
          placeholder="例如: source.id = target.source_id"
        />
      </FormField>
    </SpaceBetween>
  );
}

/**
 * 时效性规则配置表单
 */
function TimelinessConfigForm({
  config,
  onChange,
  fields,
}: {
  config: TimelinessRuleConfig;
  onChange: (config: TimelinessRuleConfig) => void;
  fields: string[];
}) {
  const unitOptions: SelectProps.Option[] = [
    { label: '分钟', value: 'minutes' },
    { label: '小时', value: 'hours' },
    { label: '天', value: 'days' },
    { label: '周', value: 'weeks' },
  ];

  return (
    <SpaceBetween size="m">
      <FormField
        label="时间戳字段"
        description="用于计算数据年龄的时间字段"
      >
        <Select
          selectedOption={config.timestampField ? { label: config.timestampField, value: config.timestampField } : null}
          onChange={({ detail }) =>
            onChange({ ...config, timestampField: detail.selectedOption.value! })
          }
          options={fields.map((f) => ({ label: f, value: f }))}
          placeholder="选择字段..."
        />
      </FormField>
      <ColumnLayout columns={2}>
        <FormField label="最大数据年龄">
          <Input
            type="number"
            value={String(config.maxAge)}
            onChange={({ detail }) => onChange({ ...config, maxAge: Number(detail.value) })}
          />
        </FormField>
        <FormField label="时间单位">
          <Select
            selectedOption={unitOptions.find((o) => o.value === config.maxAgeUnit) ?? null}
            onChange={({ detail }) =>
              onChange({ ...config, maxAgeUnit: detail.selectedOption.value as TimelinessRuleConfig['maxAgeUnit'] })
            }
            options={unitOptions}
          />
        </FormField>
      </ColumnLayout>
      <FormField
        label="期望更新频率 (可选)"
        description="例如: 每天 08:00"
      >
        <Input
          value={config.expectedUpdateFrequency ?? ''}
          onChange={({ detail }) =>
            onChange({ ...config, expectedUpdateFrequency: detail.value })
          }
          placeholder="例如: 每天 08:00"
        />
      </FormField>
    </SpaceBetween>
  );
}

/**
 * 准确性规则配置表单
 */
function AccuracyConfigForm({
  config,
  onChange,
  fields,
  tables,
}: {
  config: AccuracyRuleConfig;
  onChange: (config: AccuracyRuleConfig) => void;
  fields: string[];
  tables: Array<{ name: string; fields: string[] }>;
}) {
  return (
    <SpaceBetween size="m">
      <FormField label="验证字段">
        <Select
          selectedOption={config.field ? { label: config.field, value: config.field } : null}
          onChange={({ detail }) =>
            onChange({ ...config, field: detail.selectedOption.value! })
          }
          options={fields.map((f) => ({ label: f, value: f }))}
          placeholder="选择字段..."
        />
      </FormField>
      <FormField
        label="验证表达式"
        description="使用 SQL 表达式定义业务规则"
      >
        <Textarea
          value={config.validationExpression}
          onChange={({ detail }) =>
            onChange({ ...config, validationExpression: detail.value })
          }
          rows={3}
          placeholder="例如: price > 0 AND price < 10000"
        />
      </FormField>
      <FormField
        label="业务规则说明"
        description="描述该规则的业务含义"
      >
        <Textarea
          value={config.businessRuleDescription ?? ''}
          onChange={({ detail }) =>
            onChange({ ...config, businessRuleDescription: detail.value })
          }
          rows={2}
        />
      </FormField>
      <ExpandableSection headerText="参考数据查找 (可选)">
        <SpaceBetween size="m">
          <ColumnLayout columns={3}>
            <FormField label="参考表">
              <Select
                selectedOption={
                  config.referenceLookup?.table
                    ? { label: config.referenceLookup.table, value: config.referenceLookup.table }
                    : null
                }
                onChange={({ detail }) =>
                  onChange({
                    ...config,
                    referenceLookup: {
                      ...config.referenceLookup,
                      table: detail.selectedOption.value!,
                      field: config.referenceLookup?.field ?? '',
                      joinKey: config.referenceLookup?.joinKey ?? '',
                    },
                  })
                }
                options={tables.map((t) => ({ label: t.name, value: t.name }))}
                placeholder="选择表..."
              />
            </FormField>
            <FormField label="参考字段">
              <Input
                value={config.referenceLookup?.field ?? ''}
                onChange={({ detail }) =>
                  onChange({
                    ...config,
                    referenceLookup: {
                      ...config.referenceLookup,
                      table: config.referenceLookup?.table ?? '',
                      field: detail.value,
                      joinKey: config.referenceLookup?.joinKey ?? '',
                    },
                  })
                }
              />
            </FormField>
            <FormField label="关联键">
              <Input
                value={config.referenceLookup?.joinKey ?? ''}
                onChange={({ detail }) =>
                  onChange({
                    ...config,
                    referenceLookup: {
                      ...config.referenceLookup,
                      table: config.referenceLookup?.table ?? '',
                      field: config.referenceLookup?.field ?? '',
                      joinKey: detail.value,
                    },
                  })
                }
              />
            </FormField>
          </ColumnLayout>
        </SpaceBetween>
      </ExpandableSection>
    </SpaceBetween>
  );
}

/**
 * 质量规则编辑器主组件
 */
export default function QualityRuleEditor({
  rule,
  visible,
  onClose,
  onSave,
  datasets = [],
  loading = false,
}: QualityRuleEditorProps) {
  const isEditing = !!rule;

  // 表单状态
  const [name, setName] = useState('');
  const [description, setDescription] = useState('');
  const [ruleType, setRuleType] = useState<QualityRuleType>('completeness');
  const [severity, setSeverity] = useState<RuleSeverity>('medium');
  const [selectedDataset, setSelectedDataset] = useState<string>('');
  const [selectedTable, setSelectedTable] = useState<string>('');
  const [threshold, setThreshold] = useState(90);
  const [config, setConfig] = useState<QualityRuleInput['config']>(getInitialConfig('completeness'));
  const [tags, setTags] = useState<string[]>([]);
  const [scheduleEnabled, setScheduleEnabled] = useState(false);
  const [cronExpression, setCronExpression] = useState('0 0 * * *');

  // 错误状态
  const [errors, setErrors] = useState<Record<string, string>>({});
  const [saveLoading, setSaveLoading] = useState(false);

  // 获取当前数据集的表和字段
  const currentDataset = useMemo(
    () => datasets.find((d) => d.id === selectedDataset),
    [datasets, selectedDataset]
  );

  const currentTable = useMemo(
    () => currentDataset?.tables?.find((t) => t.name === selectedTable),
    [currentDataset, selectedTable]
  );

  const availableFields = useMemo(() => currentTable?.fields ?? [], [currentTable]);

  const availableTables = useMemo(
    () => currentDataset?.tables ?? [],
    [currentDataset]
  );

  // 初始化表单
  useEffect(() => {
    if (rule) {
      setName(rule.name);
      setDescription(rule.description ?? '');
      setRuleType(rule.type);
      setSeverity(rule.severity);
      setSelectedDataset(rule.datasetId);
      setSelectedTable(rule.tableName ?? '');
      setThreshold(rule.threshold);
      setConfig(rule.config);
      setTags(rule.tags ?? []);
      setScheduleEnabled(rule.schedule?.enabled ?? false);
      setCronExpression(rule.schedule?.cronExpression ?? '0 0 * * *');
    } else {
      // 重置表单
      setName('');
      setDescription('');
      setRuleType('completeness');
      setSeverity('medium');
      setSelectedDataset('');
      setSelectedTable('');
      setThreshold(90);
      setConfig(getInitialConfig('completeness'));
      setTags([]);
      setScheduleEnabled(false);
      setCronExpression('0 0 * * *');
    }
    setErrors({});
  }, [rule, visible]);

  // 规则类型变化时重置配置
  const handleRuleTypeChange = useCallback((type: QualityRuleType) => {
    setRuleType(type);
    setConfig(getInitialConfig(type));
  }, []);

  // 验证表单
  const validate = useCallback(() => {
    const newErrors: Record<string, string> = {};

    if (!name.trim()) {
      newErrors.name = '请输入规则名称';
    }
    if (!selectedDataset) {
      newErrors.dataset = '请选择数据集';
    }
    if (threshold < 0 || threshold > 100) {
      newErrors.threshold = '阈值必须在 0-100 之间';
    }

    setErrors(newErrors);
    return Object.keys(newErrors).length === 0;
  }, [name, selectedDataset, threshold]);

  // 保存规则
  const handleSave = async () => {
    if (!validate()) return;

    const ruleInput: QualityRuleInput = {
      name: name.trim(),
      description: description.trim() || undefined,
      type: ruleType,
      severity,
      datasetId: selectedDataset,
      tableName: selectedTable || undefined,
      config,
      threshold,
      tags: tags.length > 0 ? tags : undefined,
      schedule: scheduleEnabled
        ? {
            enabled: true,
            cronExpression,
            timezone: 'Asia/Shanghai',
          }
        : undefined,
    };

    setSaveLoading(true);
    try {
      await onSave(ruleInput);
      onClose();
    } catch (err) {
      // 错误处理由父组件负责
    } finally {
      setSaveLoading(false);
    }
  };

  // 渲染配置表单
  const renderConfigForm = () => {
    switch (ruleType) {
      case 'completeness':
        return (
          <CompletenessConfigForm
            config={config as CompletenessRuleConfig}
            onChange={setConfig}
            fields={availableFields}
          />
        );
      case 'uniqueness':
        return (
          <UniquenessConfigForm
            config={config as UniquenessRuleConfig}
            onChange={setConfig}
            fields={availableFields}
          />
        );
      case 'validity':
        return (
          <ValidityConfigForm
            config={config as ValidityRuleConfig}
            onChange={setConfig}
            fields={availableFields}
          />
        );
      case 'consistency':
        return (
          <ConsistencyConfigForm
            config={config as ConsistencyRuleConfig}
            onChange={setConfig}
            tables={availableTables}
          />
        );
      case 'timeliness':
        return (
          <TimelinessConfigForm
            config={config as TimelinessRuleConfig}
            onChange={setConfig}
            fields={availableFields}
          />
        );
      case 'accuracy':
        return (
          <AccuracyConfigForm
            config={config as AccuracyRuleConfig}
            onChange={setConfig}
            fields={availableFields}
            tables={availableTables}
          />
        );
      default:
        return null;
    }
  };

  return (
    <Modal
      visible={visible}
      onDismiss={onClose}
      size="large"
      header={isEditing ? '编辑质量规则' : '创建质量规则'}
      footer={
        <Box float="right">
          <SpaceBetween direction="horizontal" size="xs">
            <Button variant="link" onClick={onClose}>
              取消
            </Button>
            <Button variant="primary" onClick={handleSave} loading={saveLoading || loading}>
              {isEditing ? '保存' : '创建'}
            </Button>
          </SpaceBetween>
        </Box>
      }
    >
      <SpaceBetween size="l">
        {/* 基本信息 */}
        <Container header={<Header variant="h3">基本信息</Header>}>
          <SpaceBetween size="m">
            <FormField
              label="规则名称"
              errorText={errors.name}
              constraintText="用于标识该规则的唯一名称"
            >
              <Input
                value={name}
                onChange={({ detail }) => setName(detail.value)}
                placeholder="例如: 订单表主键唯一性检查"
              />
            </FormField>
            <FormField label="规则描述">
              <Textarea
                value={description}
                onChange={({ detail }) => setDescription(detail.value)}
                placeholder="描述该规则的目的和检查内容..."
                rows={2}
              />
            </FormField>
            <ColumnLayout columns={2}>
              <FormField
                label="数据集"
                errorText={errors.dataset}
              >
                <Select
                  selectedOption={
                    selectedDataset
                      ? { label: datasets.find((d) => d.id === selectedDataset)?.name ?? '', value: selectedDataset }
                      : null
                  }
                  onChange={({ detail }) => {
                    setSelectedDataset(detail.selectedOption.value!);
                    setSelectedTable('');
                  }}
                  options={datasets.map((d) => ({ label: d.name, value: d.id }))}
                  placeholder="选择数据集..."
                />
              </FormField>
              <FormField label="数据表">
                <Select
                  selectedOption={
                    selectedTable ? { label: selectedTable, value: selectedTable } : null
                  }
                  onChange={({ detail }) => setSelectedTable(detail.selectedOption.value!)}
                  options={availableTables.map((t) => ({ label: t.name, value: t.name }))}
                  placeholder="选择数据表..."
                  disabled={!selectedDataset}
                />
              </FormField>
            </ColumnLayout>
          </SpaceBetween>
        </Container>

        {/* 规则类型 */}
        <Container header={<Header variant="h3">规则类型</Header>}>
          <Tiles
            value={ruleType}
            onChange={({ detail }) => handleRuleTypeChange(detail.value as QualityRuleType)}
            columns={3}
            items={RULE_TYPE_OPTIONS.map((opt) => ({
              value: opt.value,
              label: opt.label,
              description: opt.description,
            }))}
          />
        </Container>

        {/* 规则配置 */}
        <Container header={<Header variant="h3">规则配置</Header>}>
          {selectedDataset ? (
            renderConfigForm()
          ) : (
            <Alert type="info">请先选择数据集和数据表</Alert>
          )}
        </Container>

        {/* 阈值和严重级别 */}
        <Container header={<Header variant="h3">阈值设置</Header>}>
          <ColumnLayout columns={2}>
            <FormField
              label="通过阈值 (%)"
              description="质量分数达到该阈值视为通过"
              errorText={errors.threshold}
            >
              <Input
                type="number"
                value={String(threshold)}
                onChange={({ detail }) => setThreshold(Number(detail.value))}
              />
            </FormField>
            <FormField
              label="严重级别"
              description="规则失败时的告警级别"
            >
              <Select
                selectedOption={SEVERITY_OPTIONS.find((o) => o.value === severity) ?? null}
                onChange={({ detail }) => setSeverity(detail.selectedOption.value as RuleSeverity)}
                options={SEVERITY_OPTIONS}
              />
            </FormField>
          </ColumnLayout>
        </Container>

        {/* 调度设置 */}
        <ExpandableSection headerText="调度设置">
          <SpaceBetween size="m">
            <FormField label="启用定时检查">
              <Toggle
                checked={scheduleEnabled}
                onChange={({ detail }) => setScheduleEnabled(detail.checked)}
              >
                按计划自动执行质量检查
              </Toggle>
            </FormField>
            {scheduleEnabled && (
              <FormField
                label="Cron 表达式"
                description="例如: 0 0 * * * (每天凌晨执行)"
              >
                <Input
                  value={cronExpression}
                  onChange={({ detail }) => setCronExpression(detail.value)}
                  placeholder="0 0 * * *"
                />
              </FormField>
            )}
          </SpaceBetween>
        </ExpandableSection>
      </SpaceBetween>
    </Modal>
  );
}
