/**
 * 告警规则编辑器组件
 * 用于创建和编辑告警规则
 */

import { useState, useCallback } from 'react';
import {
  SpaceBetween,
  Box,
  Button,
  Input,
  FormField,
  Select,
  SelectProps,
  Textarea,
  Toggle,
  Container,
  Header,
  ColumnLayout,
  Alert,
  RadioGroup,
  Badge,
} from '@cloudscape-design/components';
import type {
  AlertRule,
  AlertCondition,
  AlertConditionOperator,
  AlertChannel,
  AlertChannelType,
  ShareableResourceType,
  CreateAlertRuleRequest,
} from '@/services/collaboration.service';

// 条件操作符选项
const OPERATOR_OPTIONS: Array<{
  value: AlertConditionOperator;
  label: string;
  description: string;
  requiresValue2: boolean;
}> = [
  { value: 'equals', label: '等于', description: '值等于指定值', requiresValue2: false },
  { value: 'not_equals', label: '不等于', description: '值不等于指定值', requiresValue2: false },
  { value: 'greater_than', label: '大于', description: '值大于指定值', requiresValue2: false },
  { value: 'greater_than_or_equals', label: '大于等于', description: '值大于或等于指定值', requiresValue2: false },
  { value: 'less_than', label: '小于', description: '值小于指定值', requiresValue2: false },
  { value: 'less_than_or_equals', label: '小于等于', description: '值小于或等于指定值', requiresValue2: false },
  { value: 'between', label: '介于', description: '值在两个数之间', requiresValue2: true },
  { value: 'not_between', label: '不介于', description: '值不在两个数之间', requiresValue2: true },
  { value: 'contains', label: '包含', description: '文本包含指定字符', requiresValue2: false },
  { value: 'not_contains', label: '不包含', description: '文本不包含指定字符', requiresValue2: false },
  { value: 'is_null', label: '为空', description: '值为空', requiresValue2: false },
  { value: 'is_not_null', label: '不为空', description: '值不为空', requiresValue2: false },
  { value: 'change_percent', label: '变化百分比', description: '值变化超过指定百分比', requiresValue2: false },
  { value: 'anomaly', label: '异常检测', description: '基于历史数据检测异常', requiresValue2: false },
];

// 聚合类型选项
const AGGREGATION_OPTIONS: SelectProps.Option[] = [
  { value: 'sum', label: '求和' },
  { value: 'avg', label: '平均值' },
  { value: 'min', label: '最小值' },
  { value: 'max', label: '最大值' },
  { value: 'count', label: '计数' },
];

// 严重程度选项
const SEVERITY_OPTIONS: SelectProps.Option[] = [
  { value: 'info', label: '信息' },
  { value: 'warning', label: '警告' },
  { value: 'error', label: '错误' },
  { value: 'critical', label: '严重' },
];

// 通知渠道类型选项
const CHANNEL_TYPE_OPTIONS: SelectProps.Option[] = [
  { value: 'email', label: '邮件' },
  { value: 'slack', label: 'Slack' },
  { value: 'webhook', label: 'Webhook' },
  { value: 'sms', label: '短信' },
  { value: 'in_app', label: '应用内通知' },
];

// 调度频率选项
const SCHEDULE_OPTIONS: SelectProps.Option[] = [
  { value: 'realtime', label: '实时' },
  { value: 'hourly', label: '每小时' },
  { value: 'daily', label: '每天' },
  { value: 'weekly', label: '每周' },
];

export interface AlertRuleEditorProps {
  /** 编辑的规则（新建时为 undefined） */
  rule?: AlertRule;
  /** 资源类型 */
  resourceType: ShareableResourceType;
  /** 资源 ID */
  resourceId: string;
  /** 资源名称 */
  resourceName: string;
  /** 可选字段列表 */
  availableFields: Array<{ id: string; label: string; type: 'number' | 'string' | 'boolean' }>;
  /** 保存回调 */
  onSave: (data: CreateAlertRuleRequest) => Promise<AlertRule>;
  /** 取消回调 */
  onCancel: () => void;
  /** 测试规则回调 */
  onTest?: (ruleId: string) => Promise<{ triggered: boolean; message: string }>;
}

/**
 * 告警规则编辑器
 */
export default function AlertRuleEditor({
  rule,
  resourceType,
  resourceId,
  resourceName,
  availableFields,
  onSave,
  onCancel,
  onTest,
}: AlertRuleEditorProps) {
  const isEditing = !!rule;

  // 基本信息
  const [name, setName] = useState(rule?.name || '');
  const [description, setDescription] = useState(rule?.description || '');
  const [severity, setSeverity] = useState<AlertRule['severity']>(rule?.severity || 'warning');
  const [enabled, setEnabled] = useState(rule?.enabled ?? true);

  // 触发条件
  const [conditions, setConditions] = useState<AlertCondition[]>(
    rule?.trigger.conditions || [createEmptyCondition()]
  );
  const [conditionLogic, setConditionLogic] = useState<'and' | 'or'>(
    rule?.trigger.logic || 'and'
  );
  const [consecutiveCount, setConsecutiveCount] = useState(
    rule?.trigger.consecutiveCount || 1
  );
  const [cooldownMinutes, setCooldownMinutes] = useState(
    rule?.trigger.cooldownMinutes || 60
  );

  // 通知渠道
  const [channels, setChannels] = useState<AlertChannel[]>(
    rule?.channels || [createEmptyChannel()]
  );

  // 调度
  const [scheduleFrequency, setScheduleFrequency] = useState<string>(
    rule?.schedule?.frequency || 'realtime'
  );
  const [scheduleTime, setScheduleTime] = useState(rule?.schedule?.time || '09:00');

  // 状态
  const [isSaving, setIsSaving] = useState(false);
  const [isTesting, setIsTesting] = useState(false);
  const [testResult, setTestResult] = useState<{ triggered: boolean; message: string } | null>(null);
  const [error, setError] = useState<string | null>(null);

  // 创建空条件
  function createEmptyCondition(): AlertCondition {
    return {
      id: `cond-${Date.now()}`,
      field: availableFields[0]?.id || '',
      fieldLabel: availableFields[0]?.label || '',
      operator: 'greater_than',
      value: 0,
    };
  }

  // 创建空通知渠道
  function createEmptyChannel(): AlertChannel {
    return {
      id: `chan-${Date.now()}`,
      type: 'email',
      name: '邮件通知',
      config: {},
      enabled: true,
    };
  }

  // 添加条件
  const handleAddCondition = useCallback(() => {
    setConditions((prev) => [...prev, createEmptyCondition()]);
  }, [availableFields]);

  // 更新条件
  const handleUpdateCondition = useCallback(
    (index: number, updates: Partial<AlertCondition>) => {
      setConditions((prev) =>
        prev.map((cond, i) => (i === index ? { ...cond, ...updates } : cond))
      );
    },
    []
  );

  // 删除条件
  const handleRemoveCondition = useCallback((index: number) => {
    setConditions((prev) => prev.filter((_, i) => i !== index));
  }, []);

  // 添加通知渠道
  const handleAddChannel = useCallback(() => {
    setChannels((prev) => [...prev, createEmptyChannel()]);
  }, []);

  // 更新通知渠道
  const handleUpdateChannel = useCallback(
    (index: number, updates: Partial<AlertChannel>) => {
      setChannels((prev) =>
        prev.map((chan, i) => (i === index ? { ...chan, ...updates } : chan))
      );
    },
    []
  );

  // 删除通知渠道
  const handleRemoveChannel = useCallback((index: number) => {
    setChannels((prev) => prev.filter((_, i) => i !== index));
  }, []);

  // 保存规则
  const handleSave = useCallback(async () => {
    // 验证
    if (!name.trim()) {
      setError('请输入规则名称');
      return;
    }

    if (conditions.length === 0) {
      setError('请至少添加一个触发条件');
      return;
    }

    if (channels.length === 0) {
      setError('请至少添加一个通知渠道');
      return;
    }

    setIsSaving(true);
    setError(null);

    try {
      const data: CreateAlertRuleRequest = {
        name: name.trim(),
        description: description.trim() || undefined,
        resourceType,
        resourceId,
        trigger: {
          conditions,
          logic: conditionLogic,
          consecutiveCount: consecutiveCount > 1 ? consecutiveCount : undefined,
          cooldownMinutes,
        },
        channels: channels.map(({ id, ...rest }) => rest),
        severity,
        enabled,
        schedule:
          scheduleFrequency !== 'realtime'
            ? {
                frequency: scheduleFrequency as any,
                time: scheduleTime,
                timezone: Intl.DateTimeFormat().resolvedOptions().timeZone,
              }
            : undefined,
      };

      await onSave(data);
    } catch (err) {
      setError(err instanceof Error ? err.message : '保存失败');
    } finally {
      setIsSaving(false);
    }
  }, [
    name,
    description,
    resourceType,
    resourceId,
    conditions,
    conditionLogic,
    consecutiveCount,
    cooldownMinutes,
    channels,
    severity,
    enabled,
    scheduleFrequency,
    scheduleTime,
    onSave,
  ]);

  // 测试规则
  const handleTest = useCallback(async () => {
    if (!rule?.id || !onTest) return;

    setIsTesting(true);
    setTestResult(null);

    try {
      const result = await onTest(rule.id);
      setTestResult(result);
    } catch (err) {
      setTestResult({
        triggered: false,
        message: err instanceof Error ? err.message : '测试失败',
      });
    } finally {
      setIsTesting(false);
    }
  }, [rule, onTest]);

  return (
    <SpaceBetween size="l">
      {error && (
        <Alert type="error" dismissible onDismiss={() => setError(null)}>
          {error}
        </Alert>
      )}

      {/* 基本信息 */}
      <Container header={<Header variant="h2">基本信息</Header>}>
        <SpaceBetween size="m">
          <FormField label="规则名称" constraintText="必填">
            <Input
              value={name}
              onChange={({ detail }) => setName(detail.value)}
              placeholder="例如：销售额异常下降告警"
            />
          </FormField>

          <FormField label="描述" constraintText="可选">
            <Textarea
              value={description}
              onChange={({ detail }) => setDescription(detail.value)}
              placeholder="描述此告警规则的用途"
              rows={2}
            />
          </FormField>

          <ColumnLayout columns={2}>
            <FormField label="严重程度">
              <Select
                selectedOption={
                  SEVERITY_OPTIONS.find((opt) => opt.value === severity) || null
                }
                onChange={({ detail }) =>
                  setSeverity(detail.selectedOption.value as AlertRule['severity'])
                }
                options={SEVERITY_OPTIONS}
              />
            </FormField>

            <FormField label="启用状态">
              <Toggle checked={enabled} onChange={({ detail }) => setEnabled(detail.checked)}>
                {enabled ? '已启用' : '已禁用'}
              </Toggle>
            </FormField>
          </ColumnLayout>

          <Box variant="small" color="text-body-secondary">
            监控资源: {resourceName} ({resourceType})
          </Box>
        </SpaceBetween>
      </Container>

      {/* 触发条件 */}
      <Container header={<Header variant="h2">触发条件</Header>}>
        <SpaceBetween size="m">
          {conditions.map((condition, index) => (
            <ConditionEditor
              key={condition.id}
              condition={condition}
              index={index}
              availableFields={availableFields}
              onUpdate={(updates) => handleUpdateCondition(index, updates)}
              onRemove={() => handleRemoveCondition(index)}
              canRemove={conditions.length > 1}
            />
          ))}

          <Button iconName="add-plus" onClick={handleAddCondition}>
            添加条件
          </Button>

          {conditions.length > 1 && (
            <FormField label="条件逻辑">
              <RadioGroup
                value={conditionLogic}
                onChange={({ detail }) => setConditionLogic(detail.value as 'and' | 'or')}
                items={[
                  { value: 'and', label: '全部满足 (AND)' },
                  { value: 'or', label: '任一满足 (OR)' },
                ]}
              />
            </FormField>
          )}

          <ColumnLayout columns={2}>
            <FormField
              label="连续触发次数"
              description="需要连续满足条件的次数才触发告警"
            >
              <Input
                type="number"
                value={String(consecutiveCount)}
                onChange={({ detail }) =>
                  setConsecutiveCount(Math.max(1, parseInt(detail.value) || 1))
                }
              />
            </FormField>

            <FormField
              label="冷却时间（分钟）"
              description="告警触发后多长时间内不再重复触发"
            >
              <Input
                type="number"
                value={String(cooldownMinutes)}
                onChange={({ detail }) =>
                  setCooldownMinutes(Math.max(1, parseInt(detail.value) || 60))
                }
              />
            </FormField>
          </ColumnLayout>
        </SpaceBetween>
      </Container>

      {/* 通知渠道 */}
      <Container header={<Header variant="h2">通知渠道</Header>}>
        <SpaceBetween size="m">
          {channels.map((channel, index) => (
            <ChannelEditor
              key={channel.id}
              channel={channel}
              index={index}
              onUpdate={(updates) => handleUpdateChannel(index, updates)}
              onRemove={() => handleRemoveChannel(index)}
              canRemove={channels.length > 1}
            />
          ))}

          <Button iconName="add-plus" onClick={handleAddChannel}>
            添加通知渠道
          </Button>
        </SpaceBetween>
      </Container>

      {/* 调度设置 */}
      <Container header={<Header variant="h2">检查调度</Header>}>
        <SpaceBetween size="m">
          <FormField label="检查频率">
            <Select
              selectedOption={
                SCHEDULE_OPTIONS.find((opt) => opt.value === scheduleFrequency) || null
              }
              onChange={({ detail }) =>
                setScheduleFrequency(detail.selectedOption.value || 'realtime')
              }
              options={SCHEDULE_OPTIONS}
            />
          </FormField>

          {scheduleFrequency !== 'realtime' && (
            <FormField label="检查时间" description="格式: HH:mm">
              <Input
                value={scheduleTime}
                onChange={({ detail }) => setScheduleTime(detail.value)}
                placeholder="09:00"
              />
            </FormField>
          )}
        </SpaceBetween>
      </Container>

      {/* 测试结果 */}
      {testResult && (
        <Alert type={testResult.triggered ? 'warning' : 'success'}>
          <Box fontWeight="bold">
            {testResult.triggered ? '规则会被触发' : '规则不会被触发'}
          </Box>
          <Box>{testResult.message}</Box>
        </Alert>
      )}

      {/* 操作按钮 */}
      <Box float="right">
        <SpaceBetween direction="horizontal" size="xs">
          <Button onClick={onCancel}>取消</Button>
          {isEditing && onTest && (
            <Button onClick={handleTest} loading={isTesting}>
              测试规则
            </Button>
          )}
          <Button variant="primary" onClick={handleSave} loading={isSaving}>
            {isEditing ? '保存' : '创建'}
          </Button>
        </SpaceBetween>
      </Box>
    </SpaceBetween>
  );
}

// 条件编辑器子组件
interface ConditionEditorProps {
  condition: AlertCondition;
  index: number;
  availableFields: Array<{ id: string; label: string; type: 'number' | 'string' | 'boolean' }>;
  onUpdate: (updates: Partial<AlertCondition>) => void;
  onRemove: () => void;
  canRemove: boolean;
}

function ConditionEditor({
  condition,
  index,
  availableFields,
  onUpdate,
  onRemove,
  canRemove,
}: ConditionEditorProps) {
  const selectedOperator = OPERATOR_OPTIONS.find((op) => op.value === condition.operator);

  const fieldOptions: SelectProps.Option[] = availableFields.map((f) => ({
    value: f.id,
    label: f.label,
  }));

  const operatorOptions: SelectProps.Option[] = OPERATOR_OPTIONS.map((op) => ({
    value: op.value,
    label: op.label,
    description: op.description,
  }));

  return (
    <div
      style={{
        padding: '16px',
        backgroundColor: 'var(--color-background-container-content)',
        borderRadius: '8px',
        border: '1px solid var(--color-border-divider-default)',
      }}
    >
      <SpaceBetween size="s">
        <SpaceBetween direction="horizontal" size="xs">
          <Badge>条件 {index + 1}</Badge>
          {canRemove && (
            <Button variant="icon" iconName="remove" onClick={onRemove} ariaLabel="删除条件" />
          )}
        </SpaceBetween>

        <ColumnLayout columns={4}>
          <FormField label="字段">
            <Select
              selectedOption={fieldOptions.find((f) => f.value === condition.field) || null}
              onChange={({ detail }) => {
                const field = availableFields.find((f) => f.id === detail.selectedOption.value);
                onUpdate({
                  field: detail.selectedOption.value || '',
                  fieldLabel: field?.label || '',
                });
              }}
              options={fieldOptions}
              placeholder="选择字段"
            />
          </FormField>

          <FormField label="聚合">
            <Select
              selectedOption={
                AGGREGATION_OPTIONS.find((a) => a.value === condition.aggregation) || null
              }
              onChange={({ detail }) =>
                onUpdate({ aggregation: detail.selectedOption?.value as any })
              }
              options={AGGREGATION_OPTIONS}
              placeholder="无聚合"
            />
          </FormField>

          <FormField label="操作符">
            <Select
              selectedOption={operatorOptions.find((o) => o.value === condition.operator) || null}
              onChange={({ detail }) =>
                onUpdate({ operator: detail.selectedOption.value as AlertConditionOperator })
              }
              options={operatorOptions}
            />
          </FormField>

          <FormField label="值">
            <SpaceBetween direction="horizontal" size="xs">
              <Input
                value={String(condition.value ?? '')}
                onChange={({ detail }) => onUpdate({ value: detail.value })}
                placeholder="值"
              />
              {selectedOperator?.requiresValue2 && (
                <>
                  <Box>至</Box>
                  <Input
                    value={String(condition.value2 ?? '')}
                    onChange={({ detail }) => onUpdate({ value2: detail.value })}
                    placeholder="值2"
                  />
                </>
              )}
            </SpaceBetween>
          </FormField>
        </ColumnLayout>

        {condition.aggregation && (
          <ColumnLayout columns={2}>
            <FormField label="时间窗口">
              <Input
                type="number"
                value={String(condition.timeWindow ?? 5)}
                onChange={({ detail }) =>
                  onUpdate({ timeWindow: parseInt(detail.value) || 5 })
                }
              />
            </FormField>
            <FormField label="时间单位">
              <Select
                selectedOption={{
                  value: condition.timeWindowUnit || 'minutes',
                  label:
                    condition.timeWindowUnit === 'hours'
                      ? '小时'
                      : condition.timeWindowUnit === 'days'
                      ? '天'
                      : '分钟',
                }}
                onChange={({ detail }) =>
                  onUpdate({ timeWindowUnit: detail.selectedOption.value as any })
                }
                options={[
                  { value: 'minutes', label: '分钟' },
                  { value: 'hours', label: '小时' },
                  { value: 'days', label: '天' },
                ]}
              />
            </FormField>
          </ColumnLayout>
        )}
      </SpaceBetween>
    </div>
  );
}

// 通知渠道编辑器子组件
interface ChannelEditorProps {
  channel: AlertChannel;
  index: number;
  onUpdate: (updates: Partial<AlertChannel>) => void;
  onRemove: () => void;
  canRemove: boolean;
}

function ChannelEditor({
  channel,
  index,
  onUpdate,
  onRemove,
  canRemove,
}: ChannelEditorProps) {
  return (
    <div
      style={{
        padding: '16px',
        backgroundColor: 'var(--color-background-container-content)',
        borderRadius: '8px',
        border: '1px solid var(--color-border-divider-default)',
      }}
    >
      <SpaceBetween size="s">
        <SpaceBetween direction="horizontal" size="xs">
          <Badge color={channel.enabled ? 'green' : 'grey'}>
            渠道 {index + 1}
          </Badge>
          <Toggle
            checked={channel.enabled}
            onChange={({ detail }) => onUpdate({ enabled: detail.checked })}
          >
            {channel.enabled ? '已启用' : '已禁用'}
          </Toggle>
          {canRemove && (
            <Button variant="icon" iconName="remove" onClick={onRemove} ariaLabel="删除渠道" />
          )}
        </SpaceBetween>

        <ColumnLayout columns={2}>
          <FormField label="渠道类型">
            <Select
              selectedOption={
                CHANNEL_TYPE_OPTIONS.find((t) => t.value === channel.type) || null
              }
              onChange={({ detail }) =>
                onUpdate({
                  type: detail.selectedOption.value as AlertChannelType,
                  name: detail.selectedOption.label || channel.name,
                })
              }
              options={CHANNEL_TYPE_OPTIONS}
            />
          </FormField>

          <FormField label="渠道名称">
            <Input
              value={channel.name}
              onChange={({ detail }) => onUpdate({ name: detail.value })}
              placeholder="渠道名称"
            />
          </FormField>
        </ColumnLayout>

        {/* 渠道特定配置 */}
        <ChannelConfig
          type={channel.type}
          config={channel.config}
          onUpdate={(config) => onUpdate({ config })}
        />
      </SpaceBetween>
    </div>
  );
}

// 渠道配置子组件
interface ChannelConfigProps {
  type: AlertChannelType;
  config: Record<string, unknown>;
  onUpdate: (config: Record<string, unknown>) => void;
}

function ChannelConfig({ type, config, onUpdate }: ChannelConfigProps) {
  switch (type) {
    case 'email':
      return (
        <FormField label="收件人" description="多个邮箱用逗号分隔">
          <Input
            value={(config.recipients as string) || ''}
            onChange={({ detail }) => onUpdate({ ...config, recipients: detail.value })}
            placeholder="email@example.com, another@example.com"
          />
        </FormField>
      );

    case 'slack':
      return (
        <SpaceBetween size="s">
          <FormField label="Webhook URL">
            <Input
              value={(config.webhookUrl as string) || ''}
              onChange={({ detail }) => onUpdate({ ...config, webhookUrl: detail.value })}
              placeholder="https://hooks.slack.com/services/..."
            />
          </FormField>
          <FormField label="频道">
            <Input
              value={(config.channel as string) || ''}
              onChange={({ detail }) => onUpdate({ ...config, channel: detail.value })}
              placeholder="#alerts"
            />
          </FormField>
        </SpaceBetween>
      );

    case 'webhook':
      return (
        <SpaceBetween size="s">
          <FormField label="Webhook URL">
            <Input
              value={(config.url as string) || ''}
              onChange={({ detail }) => onUpdate({ ...config, url: detail.value })}
              placeholder="https://your-webhook-endpoint.com/alerts"
            />
          </FormField>
          <FormField label="请求头 (JSON)">
            <Textarea
              value={(config.headers as string) || '{}'}
              onChange={({ detail }) => onUpdate({ ...config, headers: detail.value })}
              rows={2}
            />
          </FormField>
        </SpaceBetween>
      );

    case 'sms':
      return (
        <FormField label="手机号" description="多个号码用逗号分隔">
          <Input
            value={(config.phoneNumbers as string) || ''}
            onChange={({ detail }) => onUpdate({ ...config, phoneNumbers: detail.value })}
            placeholder="+86 138xxxx1234"
          />
        </FormField>
      );

    case 'in_app':
      return (
        <Box variant="small" color="text-body-secondary">
          应用内通知将发送给有权限查看此资源的用户
        </Box>
      );

    default:
      return null;
  }
}
