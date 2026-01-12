/**
 * 流窗口聚合配置组件
 * 配置滚动、滑动、会话窗口及聚合函数
 */

import React from 'react';
import {
  Box,
  Button,
  Container,
  SpaceBetween,
  FormField,
  Input,
  Select,
  Toggle,
  Header,
  ColumnLayout,
  Cards,
} from '@cloudscape-design/components';
import type { SelectProps } from '@cloudscape-design/components';
import type {
  WindowAggregateConfig,
  WindowConfig,
  WindowType,
  AggregateField,
  AggregateFunction,
} from '@/types';
import { WINDOW_TYPES, AGGREGATE_FUNCTIONS } from '@/types/streaming';

export interface StreamWindowConfigProps {
  value: WindowAggregateConfig | undefined;
  onChange: (config: WindowAggregateConfig | undefined) => void;
  readOnly?: boolean;
}

// 窗口类型选项
const WINDOW_TYPE_OPTIONS: SelectProps.Option[] = WINDOW_TYPES.map((w) => ({
  value: w.type,
  label: w.name,
  description: w.description,
}));

// 聚合函数选项
const AGGREGATE_FUNCTION_OPTIONS: SelectProps.Option[] = AGGREGATE_FUNCTIONS.map((f) => ({
  value: f.value,
  label: f.label,
  description: f.description,
}));

// 创建默认窗口配置
function createDefaultWindowConfig(type: WindowType): WindowConfig {
  switch (type) {
    case 'tumbling':
      return {
        type: 'tumbling',
        size: 60,
        timeField: 'timestamp',
        allowedLateness: 0,
      };
    case 'sliding':
      return {
        type: 'sliding',
        size: 60,
        slide: 10,
        timeField: 'timestamp',
        allowedLateness: 0,
      };
    case 'session':
      return {
        type: 'session',
        gap: 30,
        timeField: 'timestamp',
        maxDuration: 3600,
      };
    default:
      throw new Error(`Unknown window type: ${type}`);
  }
}

// 创建默认聚合字段
function createDefaultAggregateField(): AggregateField {
  return {
    field: '',
    function: 'count',
    alias: 'count',
  };
}

export default function StreamWindowConfig({
  value,
  onChange,
  readOnly = false,
}: StreamWindowConfigProps) {
  // 切换启用状态
  const handleToggleEnabled = (enabled: boolean) => {
    if (enabled) {
      onChange({
        enabled: true,
        window: createDefaultWindowConfig('tumbling'),
        aggregates: [createDefaultAggregateField()],
      });
    } else {
      onChange(undefined);
    }
  };

  // 更新窗口配置
  const updateWindow = (updates: Partial<WindowConfig>) => {
    if (!value) return;
    onChange({
      ...value,
      window: { ...value.window, ...updates } as WindowConfig,
    });
  };

  // 更新窗口类型
  const handleWindowTypeChange = (newType: WindowType) => {
    if (!value || newType === value.window.type) return;
    onChange({
      ...value,
      window: createDefaultWindowConfig(newType),
    });
  };

  // 添加聚合字段
  const handleAddAggregate = () => {
    if (!value) return;
    onChange({
      ...value,
      aggregates: [...value.aggregates, createDefaultAggregateField()],
    });
  };

  // 更新聚合字段
  const updateAggregate = (index: number, updates: Partial<AggregateField>) => {
    if (!value) return;
    const newAggregates = [...value.aggregates];
    newAggregates[index] = { ...newAggregates[index], ...updates };
    onChange({
      ...value,
      aggregates: newAggregates,
    });
  };

  // 删除聚合字段
  const handleRemoveAggregate = (index: number) => {
    if (!value || value.aggregates.length <= 1) return;
    const newAggregates = value.aggregates.filter((_, i) => i !== index);
    onChange({
      ...value,
      aggregates: newAggregates,
    });
  };

  // 渲染滚动窗口配置
  const renderTumblingWindowConfig = () => {
    if (!value || value.window.type !== 'tumbling') return null;
    const window = value.window;

    return (
      <ColumnLayout columns={3}>
        <FormField label="窗口大小 (秒)" description="每个窗口的时长">
          <Input
            value={String(window.size)}
            onChange={({ detail }) =>
              updateWindow({ size: parseInt(detail.value) || 60 })
            }
            type="number"
            disabled={readOnly}
          />
        </FormField>
        <FormField label="时间字段" description="用于确定事件时间的字段">
          <Input
            value={window.timeField}
            onChange={({ detail }) => updateWindow({ timeField: detail.value })}
            placeholder="timestamp"
            disabled={readOnly}
          />
        </FormField>
        <FormField label="允许延迟 (秒)" description="延迟数据的容忍时间">
          <Input
            value={String(window.allowedLateness || 0)}
            onChange={({ detail }) =>
              updateWindow({ allowedLateness: parseInt(detail.value) || 0 })
            }
            type="number"
            disabled={readOnly}
          />
        </FormField>
      </ColumnLayout>
    );
  };

  // 渲染滑动窗口配置
  const renderSlidingWindowConfig = () => {
    if (!value || value.window.type !== 'sliding') return null;
    const window = value.window;

    return (
      <SpaceBetween size="m">
        <ColumnLayout columns={2}>
          <FormField label="窗口大小 (秒)" description="每个窗口的时长">
            <Input
              value={String(window.size)}
              onChange={({ detail }) =>
                updateWindow({ size: parseInt(detail.value) || 60 })
              }
              type="number"
              disabled={readOnly}
            />
          </FormField>
          <FormField label="滑动间隔 (秒)" description="窗口滑动的步长">
            <Input
              value={String(window.slide)}
              onChange={({ detail }) =>
                updateWindow({ slide: parseInt(detail.value) || 10 })
              }
              type="number"
              disabled={readOnly}
            />
          </FormField>
        </ColumnLayout>
        <ColumnLayout columns={2}>
          <FormField label="时间字段">
            <Input
              value={window.timeField}
              onChange={({ detail }) => updateWindow({ timeField: detail.value })}
              placeholder="timestamp"
              disabled={readOnly}
            />
          </FormField>
          <FormField label="允许延迟 (秒)">
            <Input
              value={String(window.allowedLateness || 0)}
              onChange={({ detail }) =>
                updateWindow({ allowedLateness: parseInt(detail.value) || 0 })
              }
              type="number"
              disabled={readOnly}
            />
          </FormField>
        </ColumnLayout>
      </SpaceBetween>
    );
  };

  // 渲染会话窗口配置
  const renderSessionWindowConfig = () => {
    if (!value || value.window.type !== 'session') return null;
    const window = value.window;

    return (
      <SpaceBetween size="m">
        <ColumnLayout columns={2}>
          <FormField label="会话间隔 (秒)" description="超过此间隔开始新会话">
            <Input
              value={String(window.gap)}
              onChange={({ detail }) =>
                updateWindow({ gap: parseInt(detail.value) || 30 })
              }
              type="number"
              disabled={readOnly}
            />
          </FormField>
          <FormField label="最大会话时长 (秒)" description="单个会话的最大持续时间">
            <Input
              value={String(window.maxDuration || 3600)}
              onChange={({ detail }) =>
                updateWindow({ maxDuration: parseInt(detail.value) || 3600 })
              }
              type="number"
              disabled={readOnly}
            />
          </FormField>
        </ColumnLayout>
        <ColumnLayout columns={2}>
          <FormField label="时间字段">
            <Input
              value={window.timeField}
              onChange={({ detail }) => updateWindow({ timeField: detail.value })}
              placeholder="timestamp"
              disabled={readOnly}
            />
          </FormField>
          <FormField label="会话键字段" description="用于区分不同会话的字段（可选）">
            <Input
              value={window.sessionKey || ''}
              onChange={({ detail }) =>
                updateWindow({ sessionKey: detail.value || undefined })
              }
              placeholder="user_id"
              disabled={readOnly}
            />
          </FormField>
        </ColumnLayout>
      </SpaceBetween>
    );
  };

  return (
    <Container
      header={
        <Header
          variant="h2"
          description="配置窗口聚合以对流数据进行分组计算"
        >
          窗口聚合
        </Header>
      }
    >
      <SpaceBetween size="l">
        <Toggle
          checked={!!value?.enabled}
          onChange={({ detail }) => handleToggleEnabled(detail.checked)}
          disabled={readOnly}
        >
          启用窗口聚合
        </Toggle>

        {value?.enabled && (
          <>
            {/* 窗口类型选择 */}
            <FormField label="窗口类型" description="选择聚合的时间窗口类型">
              <Select
                selectedOption={
                  WINDOW_TYPE_OPTIONS.find((o) => o.value === value.window.type) || null
                }
                onChange={({ detail }) =>
                  handleWindowTypeChange(detail.selectedOption.value as WindowType)
                }
                options={WINDOW_TYPE_OPTIONS}
                disabled={readOnly}
              />
            </FormField>

            {/* 窗口配置 */}
            <Container header={<Header variant="h3">窗口参数</Header>}>
              {renderTumblingWindowConfig()}
              {renderSlidingWindowConfig()}
              {renderSessionWindowConfig()}
            </Container>

            {/* 分组字段 */}
            <FormField
              label="分组字段"
              description="可选，用于分组聚合的字段，逗号分隔"
            >
              <Input
                value={value.groupBy?.join(', ') || ''}
                onChange={({ detail }) =>
                  onChange({
                    ...value,
                    groupBy: detail.value
                      ? detail.value.split(',').map((s) => s.trim()).filter(Boolean)
                      : undefined,
                  })
                }
                placeholder="region, product_id"
                disabled={readOnly}
              />
            </FormField>

            {/* 聚合字段 */}
            <Container
              header={
                <Header
                  variant="h3"
                  actions={
                    !readOnly && (
                      <Button iconName="add-plus" onClick={handleAddAggregate}>
                        添加聚合
                      </Button>
                    )
                  }
                  counter={`(${value.aggregates.length})`}
                >
                  聚合函数
                </Header>
              }
            >
              <SpaceBetween size="m">
                {value.aggregates.map((aggregate, index) => (
                  <Box key={index} padding="s" variant="div">
                    <ColumnLayout columns={4}>
                      <FormField label="字段">
                        <Input
                          value={aggregate.field}
                          onChange={({ detail }) =>
                            updateAggregate(index, { field: detail.value })
                          }
                          placeholder="amount"
                          disabled={readOnly}
                        />
                      </FormField>
                      <FormField label="聚合函数">
                        <Select
                          selectedOption={
                            AGGREGATE_FUNCTION_OPTIONS.find(
                              (o) => o.value === aggregate.function
                            ) || null
                          }
                          onChange={({ detail }) =>
                            updateAggregate(index, {
                              function: detail.selectedOption.value as AggregateFunction,
                            })
                          }
                          options={AGGREGATE_FUNCTION_OPTIONS}
                          disabled={readOnly}
                        />
                      </FormField>
                      <FormField label="输出字段名">
                        <Input
                          value={aggregate.alias}
                          onChange={({ detail }) =>
                            updateAggregate(index, { alias: detail.value })
                          }
                          placeholder="total_amount"
                          disabled={readOnly}
                        />
                      </FormField>
                      <Box padding={{ top: 'l' }}>
                        {!readOnly && value.aggregates.length > 1 && (
                          <Button
                            iconName="remove"
                            variant="icon"
                            onClick={() => handleRemoveAggregate(index)}
                          />
                        )}
                      </Box>
                    </ColumnLayout>
                  </Box>
                ))}
              </SpaceBetween>
            </Container>

            {/* 输出水印 */}
            <Toggle
              checked={value.outputWatermark || false}
              onChange={({ detail }) =>
                onChange({
                  ...value,
                  outputWatermark: detail.checked,
                })
              }
              disabled={readOnly}
            >
              输出水印时间戳
            </Toggle>
          </>
        )}
      </SpaceBetween>
    </Container>
  );
}
