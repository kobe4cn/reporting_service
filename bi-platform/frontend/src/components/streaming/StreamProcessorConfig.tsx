/**
 * 流处理器配置组件
 * 支持配置过滤器、转换、增强、去重等处理器
 */

import React, { useState, useCallback } from 'react';
import {
  Box,
  Button,
  Container,
  SpaceBetween,
  FormField,
  Input,
  Select,
  Toggle,
  ExpandableSection,
  Header,
  Alert,
  ColumnLayout,
  Cards,
  Modal,
  Textarea,
  AttributeEditor,
  Badge,
  ButtonDropdown,
} from '@cloudscape-design/components';
import type { SelectProps, AttributeEditorProps } from '@cloudscape-design/components';
import type {
  ProcessorConfig,
  ProcessorType,
  FilterProcessor,
  TransformProcessor,
  EnrichProcessor,
  DeduplicateProcessor,
  CustomProcessor,
  FilterCondition,
  FieldTransform,
} from '@/types';

export interface StreamProcessorConfigProps {
  value: ProcessorConfig[];
  onChange: (processors: ProcessorConfig[]) => void;
  readOnly?: boolean;
}

// 处理器类型选项
const PROCESSOR_TYPE_OPTIONS: SelectProps.Option[] = [
  { value: 'filter', label: '过滤器', description: '根据条件过滤数据' },
  { value: 'transform', label: '转换器', description: '转换字段格式或值' },
  { value: 'enrich', label: '增强器', description: '从外部源添加数据' },
  { value: 'deduplicate', label: '去重器', description: '移除重复记录' },
  { value: 'custom', label: '自定义', description: '使用脚本处理数据' },
];

// 过滤操作符选项
const FILTER_OPERATOR_OPTIONS: SelectProps.Option[] = [
  { value: 'eq', label: '等于' },
  { value: 'ne', label: '不等于' },
  { value: 'gt', label: '大于' },
  { value: 'gte', label: '大于等于' },
  { value: 'lt', label: '小于' },
  { value: 'lte', label: '小于等于' },
  { value: 'in', label: '包含于' },
  { value: 'not_in', label: '不包含于' },
  { value: 'contains', label: '包含' },
  { value: 'not_contains', label: '不包含' },
  { value: 'starts_with', label: '开头是' },
  { value: 'ends_with', label: '结尾是' },
  { value: 'regex', label: '正则匹配' },
  { value: 'is_null', label: '为空' },
  { value: 'is_not_null', label: '不为空' },
];

// 转换类型选项
const TRANSFORM_TYPE_OPTIONS: SelectProps.Option[] = [
  { value: 'rename', label: '重命名' },
  { value: 'cast', label: '类型转换' },
  { value: 'format', label: '格式化' },
  { value: 'extract', label: '提取' },
  { value: 'concat', label: '连接' },
  { value: 'split', label: '分割' },
  { value: 'replace', label: '替换' },
  { value: 'expression', label: '表达式' },
];

// 脚本语言选项
const SCRIPT_LANGUAGE_OPTIONS: SelectProps.Option[] = [
  { value: 'sql', label: 'SQL' },
  { value: 'javascript', label: 'JavaScript' },
];

// 保留策略选项
const KEEP_POLICY_OPTIONS: SelectProps.Option[] = [
  { value: 'first', label: '保留第一个' },
  { value: 'last', label: '保留最后一个' },
];

// 增强源类型选项
const ENRICH_SOURCE_OPTIONS: SelectProps.Option[] = [
  { value: 'lookup', label: '查找表' },
  { value: 'api', label: 'API' },
  { value: 'cache', label: '缓存' },
];

// 创建默认处理器
function createDefaultProcessor(type: ProcessorType, order: number): ProcessorConfig {
  const base = {
    type,
    name: `${PROCESSOR_TYPE_OPTIONS.find((o) => o.value === type)?.label || type} ${order + 1}`,
    description: '',
    enabled: true,
    order,
  };

  switch (type) {
    case 'filter':
      return {
        ...base,
        type: 'filter',
        config: {
          logic: 'and',
          conditions: [{ field: '', operator: 'eq', value: '' }],
        },
      } as FilterProcessor;
    case 'transform':
      return {
        ...base,
        type: 'transform',
        config: {
          transforms: [
            {
              sourceField: '',
              targetField: '',
              transformType: 'rename',
            },
          ],
          keepOriginal: true,
        },
      } as TransformProcessor;
    case 'enrich':
      return {
        ...base,
        type: 'enrich',
        config: {
          sourceType: 'lookup',
          source: {
            target: '',
            joinKey: '',
            fields: [],
          },
        },
      } as EnrichProcessor;
    case 'deduplicate':
      return {
        ...base,
        type: 'deduplicate',
        config: {
          keyFields: [],
          windowSize: 300,
          keepPolicy: 'first',
        },
      } as DeduplicateProcessor;
    case 'custom':
      return {
        ...base,
        type: 'custom',
        config: {
          script: '// 输入: record\n// 返回: 处理后的 record 或 null（过滤掉）\nreturn record;',
          language: 'javascript',
        },
      } as CustomProcessor;
    default:
      throw new Error(`Unknown processor type: ${type}`);
  }
}

export default function StreamProcessorConfig({
  value,
  onChange,
  readOnly = false,
}: StreamProcessorConfigProps) {
  const [editingProcessor, setEditingProcessor] = useState<ProcessorConfig | null>(null);
  const [editingIndex, setEditingIndex] = useState<number>(-1);

  // 添加处理器
  const handleAddProcessor = useCallback(
    (type: ProcessorType) => {
      const newProcessor = createDefaultProcessor(type, value.length);
      setEditingProcessor(newProcessor);
      setEditingIndex(value.length);
    },
    [value.length]
  );

  // 编辑处理器
  const handleEditProcessor = useCallback((processor: ProcessorConfig, index: number) => {
    setEditingProcessor({ ...processor });
    setEditingIndex(index);
  }, []);

  // 保存处理器
  const handleSaveProcessor = useCallback(() => {
    if (!editingProcessor) return;

    const newProcessors = [...value];
    if (editingIndex >= value.length) {
      newProcessors.push(editingProcessor);
    } else {
      newProcessors[editingIndex] = editingProcessor;
    }
    onChange(newProcessors);
    setEditingProcessor(null);
    setEditingIndex(-1);
  }, [editingProcessor, editingIndex, value, onChange]);

  // 删除处理器
  const handleDeleteProcessor = useCallback(
    (index: number) => {
      const newProcessors = value.filter((_, i) => i !== index);
      // 更新顺序
      newProcessors.forEach((p, i) => {
        p.order = i;
      });
      onChange(newProcessors);
    },
    [value, onChange]
  );

  // 切换启用状态
  const handleToggleEnabled = useCallback(
    (index: number) => {
      const newProcessors = [...value];
      newProcessors[index] = {
        ...newProcessors[index],
        enabled: !newProcessors[index].enabled,
      };
      onChange(newProcessors);
    },
    [value, onChange]
  );

  // 移动处理器
  const handleMoveProcessor = useCallback(
    (index: number, direction: 'up' | 'down') => {
      const newIndex = direction === 'up' ? index - 1 : index + 1;
      if (newIndex < 0 || newIndex >= value.length) return;

      const newProcessors = [...value];
      [newProcessors[index], newProcessors[newIndex]] = [
        newProcessors[newIndex],
        newProcessors[index],
      ];
      // 更新顺序
      newProcessors.forEach((p, i) => {
        p.order = i;
      });
      onChange(newProcessors);
    },
    [value, onChange]
  );

  // 渲染过滤器配置
  const renderFilterConfig = (processor: FilterProcessor) => {
    const updateCondition = (index: number, updates: Partial<FilterCondition>) => {
      const newConditions = [...processor.config.conditions];
      newConditions[index] = { ...newConditions[index], ...updates };
      setEditingProcessor({
        ...processor,
        config: { ...processor.config, conditions: newConditions },
      });
    };

    const addCondition = () => {
      setEditingProcessor({
        ...processor,
        config: {
          ...processor.config,
          conditions: [
            ...processor.config.conditions,
            { field: '', operator: 'eq', value: '' },
          ],
        },
      });
    };

    const removeCondition = (index: number) => {
      const newConditions = processor.config.conditions.filter((_, i) => i !== index);
      setEditingProcessor({
        ...processor,
        config: { ...processor.config, conditions: newConditions },
      });
    };

    return (
      <SpaceBetween size="m">
        <FormField label="逻辑运算符">
          <Select
            selectedOption={{ value: processor.config.logic, label: processor.config.logic === 'and' ? '且 (AND)' : '或 (OR)' }}
            onChange={({ detail }) =>
              setEditingProcessor({
                ...processor,
                config: { ...processor.config, logic: detail.selectedOption.value as 'and' | 'or' },
              })
            }
            options={[
              { value: 'and', label: '且 (AND)' },
              { value: 'or', label: '或 (OR)' },
            ]}
            disabled={readOnly}
          />
        </FormField>

        <Box>
          <Header
            variant="h3"
            actions={
              !readOnly && (
                <Button iconName="add-plus" onClick={addCondition}>
                  添加条件
                </Button>
              )
            }
          >
            过滤条件
          </Header>
          <SpaceBetween size="s">
            {processor.config.conditions.map((condition, index) => (
              <Box key={index} padding="s" variant="div">
                <ColumnLayout columns={4}>
                  <FormField label="字段">
                    <Input
                      value={condition.field}
                      onChange={({ detail }) =>
                        updateCondition(index, { field: detail.value })
                      }
                      placeholder="field_name"
                      disabled={readOnly}
                    />
                  </FormField>
                  <FormField label="操作符">
                    <Select
                      selectedOption={
                        FILTER_OPERATOR_OPTIONS.find((o) => o.value === condition.operator) || null
                      }
                      onChange={({ detail }) =>
                        updateCondition(index, {
                          operator: detail.selectedOption.value as FilterCondition['operator'],
                        })
                      }
                      options={FILTER_OPERATOR_OPTIONS}
                      disabled={readOnly}
                    />
                  </FormField>
                  <FormField label="值">
                    <Input
                      value={String(condition.value || '')}
                      onChange={({ detail }) =>
                        updateCondition(index, { value: detail.value })
                      }
                      placeholder="value"
                      disabled={readOnly || ['is_null', 'is_not_null'].includes(condition.operator)}
                    />
                  </FormField>
                  <Box padding={{ top: 'l' }}>
                    {!readOnly && processor.config.conditions.length > 1 && (
                      <Button
                        iconName="remove"
                        variant="icon"
                        onClick={() => removeCondition(index)}
                      />
                    )}
                  </Box>
                </ColumnLayout>
              </Box>
            ))}
          </SpaceBetween>
        </Box>
      </SpaceBetween>
    );
  };

  // 渲染转换器配置
  const renderTransformConfig = (processor: TransformProcessor) => {
    const updateTransform = (index: number, updates: Partial<FieldTransform>) => {
      const newTransforms = [...processor.config.transforms];
      newTransforms[index] = { ...newTransforms[index], ...updates };
      setEditingProcessor({
        ...processor,
        config: { ...processor.config, transforms: newTransforms },
      });
    };

    const addTransform = () => {
      setEditingProcessor({
        ...processor,
        config: {
          ...processor.config,
          transforms: [
            ...processor.config.transforms,
            { sourceField: '', targetField: '', transformType: 'rename' },
          ],
        },
      });
    };

    const removeTransform = (index: number) => {
      const newTransforms = processor.config.transforms.filter((_, i) => i !== index);
      setEditingProcessor({
        ...processor,
        config: { ...processor.config, transforms: newTransforms },
      });
    };

    return (
      <SpaceBetween size="m">
        <Toggle
          checked={processor.config.keepOriginal ?? true}
          onChange={({ detail }) =>
            setEditingProcessor({
              ...processor,
              config: { ...processor.config, keepOriginal: detail.checked },
            })
          }
          disabled={readOnly}
        >
          保留原始字段
        </Toggle>

        <Box>
          <Header
            variant="h3"
            actions={
              !readOnly && (
                <Button iconName="add-plus" onClick={addTransform}>
                  添加转换
                </Button>
              )
            }
          >
            字段转换
          </Header>
          <SpaceBetween size="s">
            {processor.config.transforms.map((transform, index) => (
              <Box key={index} padding="s" variant="div">
                <ColumnLayout columns={4}>
                  <FormField label="源字段">
                    <Input
                      value={transform.sourceField}
                      onChange={({ detail }) =>
                        updateTransform(index, { sourceField: detail.value })
                      }
                      placeholder="source_field"
                      disabled={readOnly}
                    />
                  </FormField>
                  <FormField label="转换类型">
                    <Select
                      selectedOption={
                        TRANSFORM_TYPE_OPTIONS.find((o) => o.value === transform.transformType) || null
                      }
                      onChange={({ detail }) =>
                        updateTransform(index, {
                          transformType: detail.selectedOption.value as FieldTransform['transformType'],
                        })
                      }
                      options={TRANSFORM_TYPE_OPTIONS}
                      disabled={readOnly}
                    />
                  </FormField>
                  <FormField label="目标字段">
                    <Input
                      value={transform.targetField}
                      onChange={({ detail }) =>
                        updateTransform(index, { targetField: detail.value })
                      }
                      placeholder="target_field"
                      disabled={readOnly}
                    />
                  </FormField>
                  <Box padding={{ top: 'l' }}>
                    {!readOnly && processor.config.transforms.length > 1 && (
                      <Button
                        iconName="remove"
                        variant="icon"
                        onClick={() => removeTransform(index)}
                      />
                    )}
                  </Box>
                </ColumnLayout>
              </Box>
            ))}
          </SpaceBetween>
        </Box>
      </SpaceBetween>
    );
  };

  // 渲染增强器配置
  const renderEnrichConfig = (processor: EnrichProcessor) => (
    <SpaceBetween size="m">
      <FormField label="数据源类型">
        <Select
          selectedOption={
            ENRICH_SOURCE_OPTIONS.find((o) => o.value === processor.config.sourceType) || null
          }
          onChange={({ detail }) =>
            setEditingProcessor({
              ...processor,
              config: {
                ...processor.config,
                sourceType: detail.selectedOption.value as 'lookup' | 'api' | 'cache',
              },
            })
          }
          options={ENRICH_SOURCE_OPTIONS}
          disabled={readOnly}
        />
      </FormField>

      <ColumnLayout columns={2}>
        <FormField label="目标数据源/URL">
          <Input
            value={processor.config.source.target}
            onChange={({ detail }) =>
              setEditingProcessor({
                ...processor,
                config: {
                  ...processor.config,
                  source: { ...processor.config.source, target: detail.value },
                },
              })
            }
            placeholder={processor.config.sourceType === 'api' ? 'https://api.example.com/lookup' : 'lookup_table_id'}
            disabled={readOnly}
          />
        </FormField>
        <FormField label="关联键">
          <Input
            value={processor.config.source.joinKey}
            onChange={({ detail }) =>
              setEditingProcessor({
                ...processor,
                config: {
                  ...processor.config,
                  source: { ...processor.config.source, joinKey: detail.value },
                },
              })
            }
            placeholder="user_id"
            disabled={readOnly}
          />
        </FormField>
      </ColumnLayout>

      <FormField label="添加的字段" description="逗号分隔">
        <Input
          value={processor.config.source.fields.join(', ')}
          onChange={({ detail }) =>
            setEditingProcessor({
              ...processor,
              config: {
                ...processor.config,
                source: {
                  ...processor.config.source,
                  fields: detail.value.split(',').map((s) => s.trim()).filter(Boolean),
                },
              },
            })
          }
          placeholder="name, email, department"
          disabled={readOnly}
        />
      </FormField>

      <ExpandableSection headerText="缓存配置">
        <ColumnLayout columns={2}>
          <Toggle
            checked={processor.config.cache?.enabled || false}
            onChange={({ detail }) =>
              setEditingProcessor({
                ...processor,
                config: {
                  ...processor.config,
                  cache: {
                    enabled: detail.checked,
                    ttl: processor.config.cache?.ttl || 300,
                  },
                },
              })
            }
            disabled={readOnly}
          >
            启用缓存
          </Toggle>
          {processor.config.cache?.enabled && (
            <FormField label="缓存 TTL (秒)">
              <Input
                value={String(processor.config.cache.ttl || 300)}
                onChange={({ detail }) =>
                  setEditingProcessor({
                    ...processor,
                    config: {
                      ...processor.config,
                      cache: {
                        ...processor.config.cache!,
                        ttl: parseInt(detail.value) || 300,
                      },
                    },
                  })
                }
                type="number"
                disabled={readOnly}
              />
            </FormField>
          )}
        </ColumnLayout>
      </ExpandableSection>
    </SpaceBetween>
  );

  // 渲染去重器配置
  const renderDeduplicateConfig = (processor: DeduplicateProcessor) => (
    <SpaceBetween size="m">
      <FormField label="去重键字段" description="用于判断重复的字段，逗号分隔">
        <Input
          value={processor.config.keyFields.join(', ')}
          onChange={({ detail }) =>
            setEditingProcessor({
              ...processor,
              config: {
                ...processor.config,
                keyFields: detail.value.split(',').map((s) => s.trim()).filter(Boolean),
              },
            })
          }
          placeholder="user_id, event_type"
          disabled={readOnly}
        />
      </FormField>

      <ColumnLayout columns={2}>
        <FormField label="去重窗口 (秒)" description="在此时间窗口内检测重复">
          <Input
            value={String(processor.config.windowSize)}
            onChange={({ detail }) =>
              setEditingProcessor({
                ...processor,
                config: {
                  ...processor.config,
                  windowSize: parseInt(detail.value) || 300,
                },
              })
            }
            type="number"
            disabled={readOnly}
          />
        </FormField>
        <FormField label="保留策略">
          <Select
            selectedOption={
              KEEP_POLICY_OPTIONS.find((o) => o.value === processor.config.keepPolicy) || null
            }
            onChange={({ detail }) =>
              setEditingProcessor({
                ...processor,
                config: {
                  ...processor.config,
                  keepPolicy: detail.selectedOption.value as 'first' | 'last',
                },
              })
            }
            options={KEEP_POLICY_OPTIONS}
            disabled={readOnly}
          />
        </FormField>
      </ColumnLayout>
    </SpaceBetween>
  );

  // 渲染自定义处理器配置
  const renderCustomConfig = (processor: CustomProcessor) => (
    <SpaceBetween size="m">
      <FormField label="脚本语言">
        <Select
          selectedOption={
            SCRIPT_LANGUAGE_OPTIONS.find((o) => o.value === processor.config.language) || null
          }
          onChange={({ detail }) =>
            setEditingProcessor({
              ...processor,
              config: {
                ...processor.config,
                language: detail.selectedOption.value as 'sql' | 'javascript',
              },
            })
          }
          options={SCRIPT_LANGUAGE_OPTIONS}
          disabled={readOnly}
        />
      </FormField>

      <FormField label="处理脚本" description="编写数据处理逻辑">
        <Textarea
          value={processor.config.script}
          onChange={({ detail }) =>
            setEditingProcessor({
              ...processor,
              config: { ...processor.config, script: detail.value },
            })
          }
          rows={10}
          disabled={readOnly}
        />
      </FormField>
    </SpaceBetween>
  );

  // 渲染处理器配置编辑器
  const renderProcessorEditor = () => {
    if (!editingProcessor) return null;

    return (
      <SpaceBetween size="l">
        <ColumnLayout columns={2}>
          <FormField label="处理器名称">
            <Input
              value={editingProcessor.name}
              onChange={({ detail }) =>
                setEditingProcessor({ ...editingProcessor, name: detail.value })
              }
              disabled={readOnly}
            />
          </FormField>
          <FormField label="处理器类型">
            <Select
              selectedOption={
                PROCESSOR_TYPE_OPTIONS.find((o) => o.value === editingProcessor.type) || null
              }
              onChange={({ detail }) => {
                const newType = detail.selectedOption.value as ProcessorType;
                if (newType !== editingProcessor.type) {
                  setEditingProcessor(createDefaultProcessor(newType, editingProcessor.order));
                }
              }}
              options={PROCESSOR_TYPE_OPTIONS}
              disabled={readOnly || editingIndex < value.length}
            />
          </FormField>
        </ColumnLayout>

        <FormField label="描述">
          <Input
            value={editingProcessor.description || ''}
            onChange={({ detail }) =>
              setEditingProcessor({ ...editingProcessor, description: detail.value })
            }
            placeholder="可选的处理器描述"
            disabled={readOnly}
          />
        </FormField>

        <Toggle
          checked={editingProcessor.enabled}
          onChange={({ detail }) =>
            setEditingProcessor({ ...editingProcessor, enabled: detail.checked })
          }
          disabled={readOnly}
        >
          启用此处理器
        </Toggle>

        <Container header={<Header variant="h3">处理器配置</Header>}>
          {editingProcessor.type === 'filter' && renderFilterConfig(editingProcessor as FilterProcessor)}
          {editingProcessor.type === 'transform' && renderTransformConfig(editingProcessor as TransformProcessor)}
          {editingProcessor.type === 'enrich' && renderEnrichConfig(editingProcessor as EnrichProcessor)}
          {editingProcessor.type === 'deduplicate' && renderDeduplicateConfig(editingProcessor as DeduplicateProcessor)}
          {editingProcessor.type === 'custom' && renderCustomConfig(editingProcessor as CustomProcessor)}
        </Container>
      </SpaceBetween>
    );
  };

  // 获取处理器类型标签颜色
  const getProcessorTypeBadgeColor = (type: ProcessorType): 'blue' | 'green' | 'red' | 'grey' => {
    const colors: Record<ProcessorType, 'blue' | 'green' | 'red' | 'grey'> = {
      filter: 'blue',
      transform: 'green',
      enrich: 'blue',
      deduplicate: 'red',
      aggregate: 'green',
      join: 'blue',
      custom: 'grey',
    };
    return colors[type] || 'grey';
  };

  return (
    <Container
      header={
        <Header
          variant="h2"
          description="配置数据处理管道，处理器按顺序执行"
          actions={
            !readOnly && (
              <ButtonDropdown
                items={PROCESSOR_TYPE_OPTIONS.map((o) => ({
                  id: o.value || '',
                  text: o.label || '',
                  description: o.description,
                }))}
                onItemClick={({ detail }) =>
                  handleAddProcessor(detail.id as ProcessorType)
                }
              >
                添加处理器
              </ButtonDropdown>
            )
          }
          counter={`(${value.length})`}
        >
          处理器配置
        </Header>
      }
    >
      <SpaceBetween size="m">
        {value.length === 0 ? (
          <Box textAlign="center" color="text-body-secondary" padding="l">
            暂无处理器，点击"添加处理器"创建第一个处理器
          </Box>
        ) : (
          <Cards
            items={value}
            cardDefinition={{
              header: (processor) => (
                <SpaceBetween direction="horizontal" size="xs">
                  <Box fontWeight="bold">{processor.name}</Box>
                  <Badge color={getProcessorTypeBadgeColor(processor.type)}>
                    {PROCESSOR_TYPE_OPTIONS.find((o) => o.value === processor.type)?.label}
                  </Badge>
                  {!processor.enabled && <Badge color="grey">已禁用</Badge>}
                </SpaceBetween>
              ),
              sections: [
                {
                  id: 'description',
                  content: (processor) => (
                    <Box color="text-body-secondary">
                      {processor.description || '无描述'}
                    </Box>
                  ),
                },
                {
                  id: 'actions',
                  content: (processor) => {
                    const index = value.indexOf(processor);
                    return (
                      <SpaceBetween direction="horizontal" size="xs">
                        <Button
                          iconName="edit"
                          variant="icon"
                          onClick={() => handleEditProcessor(processor, index)}
                          disabled={readOnly}
                        />
                        <Button
                          iconName={processor.enabled ? 'status-negative' : 'status-positive'}
                          variant="icon"
                          onClick={() => handleToggleEnabled(index)}
                          disabled={readOnly}
                        />
                        <Button
                          iconName="angle-up"
                          variant="icon"
                          onClick={() => handleMoveProcessor(index, 'up')}
                          disabled={readOnly || index === 0}
                        />
                        <Button
                          iconName="angle-down"
                          variant="icon"
                          onClick={() => handleMoveProcessor(index, 'down')}
                          disabled={readOnly || index === value.length - 1}
                        />
                        <Button
                          iconName="remove"
                          variant="icon"
                          onClick={() => handleDeleteProcessor(index)}
                          disabled={readOnly}
                        />
                      </SpaceBetween>
                    );
                  },
                },
              ],
            }}
            cardsPerRow={[{ cards: 1 }]}
          />
        )}
      </SpaceBetween>

      {/* 处理器编辑对话框 */}
      <Modal
        visible={!!editingProcessor}
        onDismiss={() => {
          setEditingProcessor(null);
          setEditingIndex(-1);
        }}
        header={editingIndex >= value.length ? '添加处理器' : '编辑处理器'}
        size="large"
        footer={
          <SpaceBetween direction="horizontal" size="xs">
            <Button
              onClick={() => {
                setEditingProcessor(null);
                setEditingIndex(-1);
              }}
            >
              取消
            </Button>
            <Button variant="primary" onClick={handleSaveProcessor} disabled={readOnly}>
              保存
            </Button>
          </SpaceBetween>
        }
      >
        {renderProcessorEditor()}
      </Modal>
    </Container>
  );
}
