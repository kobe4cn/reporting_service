/**
 * 字段配置面板组件
 *
 * 用于配置数据集字段的详细属性，包括：
 * - 显示名称和描述
 * - 字段类型（维度/度量）
 * - 数据类型
 * - 格式化选项
 * - 聚合方式
 * - 语义类型
 */

import React, { useState, useCallback, useEffect } from 'react';
import {
  Box,
  Button,
  Container,
  FormField,
  Header,
  Input,
  Select,
  SpaceBetween,
  Textarea,
  Toggle,
  Tabs,
  ColumnLayout,
  Badge,
  Icon,
} from '@cloudscape-design/components';
import type {
  FieldConfig,
  FieldType,
  DataType,
  FieldFormat,
  FormatType,
  SemanticType,
  AggregationType,
} from '../../types';

// ============================================================================
// 类型定义
// ============================================================================

interface FieldConfigPanelProps {
  /** 字段配置 */
  field: FieldConfig;
  /** 是否只读 */
  readonly?: boolean;
  /** 保存回调 */
  onSave?: (field: FieldConfig) => void;
  /** 取消回调 */
  onCancel?: () => void;
}

// ============================================================================
// 选项配置
// ============================================================================

const fieldTypeOptions = [
  { value: 'dimension', label: '维度', description: '用于分组和筛选' },
  { value: 'measure', label: '度量', description: '用于聚合计算' },
  { value: 'attribute', label: '属性', description: '附加信息字段' },
];

const dataTypeOptions = [
  { value: 'string', label: '文本' },
  { value: 'integer', label: '整数' },
  { value: 'float', label: '小数' },
  { value: 'decimal', label: '精确小数' },
  { value: 'boolean', label: '布尔' },
  { value: 'date', label: '日期' },
  { value: 'datetime', label: '日期时间' },
  { value: 'time', label: '时间' },
  { value: 'json', label: 'JSON' },
  { value: 'array', label: '数组' },
];

const aggregationOptions = [
  { value: 'sum', label: '求和' },
  { value: 'avg', label: '平均值' },
  { value: 'count', label: '计数' },
  { value: 'countd', label: '去重计数' },
  { value: 'min', label: '最小值' },
  { value: 'max', label: '最大值' },
  { value: 'median', label: '中位数' },
  { value: 'stddev', label: '标准差' },
  { value: 'variance', label: '方差' },
];

const formatTypeOptions = [
  { value: 'number', label: '数字' },
  { value: 'currency', label: '货币' },
  { value: 'percentage', label: '百分比' },
  { value: 'date', label: '日期' },
  { value: 'datetime', label: '日期时间' },
  { value: 'duration', label: '时长' },
  { value: 'custom', label: '自定义' },
];

const semanticTypeOptions = [
  { value: 'city', label: '城市' },
  { value: 'country', label: '国家' },
  { value: 'region', label: '地区' },
  { value: 'postal_code', label: '邮编' },
  { value: 'latitude', label: '纬度' },
  { value: 'longitude', label: '经度' },
  { value: 'currency', label: '货币值' },
  { value: 'email', label: '电子邮件' },
  { value: 'url', label: 'URL' },
  { value: 'phone', label: '电话' },
  { value: 'name', label: '姓名' },
  { value: 'address', label: '地址' },
  { value: 'image_url', label: '图片 URL' },
  { value: 'custom', label: '自定义' },
];

const currencyOptions = [
  { value: 'CNY', label: '人民币 (CNY)' },
  { value: 'USD', label: '美元 (USD)' },
  { value: 'EUR', label: '欧元 (EUR)' },
  { value: 'GBP', label: '英镑 (GBP)' },
  { value: 'JPY', label: '日元 (JPY)' },
];

const dateFormatOptions = [
  { value: 'YYYY-MM-DD', label: 'YYYY-MM-DD' },
  { value: 'YYYY/MM/DD', label: 'YYYY/MM/DD' },
  { value: 'DD/MM/YYYY', label: 'DD/MM/YYYY' },
  { value: 'MM/DD/YYYY', label: 'MM/DD/YYYY' },
  { value: 'YYYY年MM月DD日', label: 'YYYY年MM月DD日' },
];

// ============================================================================
// 字段配置面板组件
// ============================================================================

export const FieldConfigPanel: React.FC<FieldConfigPanelProps> = ({
  field,
  readonly = false,
  onSave,
  onCancel,
}) => {
  // 表单状态
  const [formData, setFormData] = useState<FieldConfig>(field);
  const [activeTab, setActiveTab] = useState('basic');

  // 同步外部字段变化
  useEffect(() => {
    setFormData(field);
  }, [field]);

  // 更新表单字段
  const updateField = useCallback(<K extends keyof FieldConfig>(key: K, value: FieldConfig[K]) => {
    setFormData((prev) => ({ ...prev, [key]: value }));
  }, []);

  // 更新格式化配置
  const updateFormat = useCallback(<K extends keyof FieldFormat>(key: K, value: FieldFormat[K]) => {
    setFormData((prev) => ({
      ...prev,
      format: { ...prev.format, [key]: value } as FieldFormat,
    }));
  }, []);

  // 保存
  const handleSave = useCallback(() => {
    onSave?.(formData);
  }, [formData, onSave]);

  return (
    <Container
      header={
        <Header
          variant="h3"
          description={`源列: ${field.sourceColumn}`}
          actions={
            !readonly && (
              <SpaceBetween direction="horizontal" size="xs">
                <Button onClick={onCancel}>取消</Button>
                <Button variant="primary" onClick={handleSave}>
                  保存
                </Button>
              </SpaceBetween>
            )
          }
        >
          <SpaceBetween direction="horizontal" size="xs">
            <Icon name="settings" />
            {field.displayName || field.name}
          </SpaceBetween>
        </Header>
      }
    >
      <Tabs
        activeTabId={activeTab}
        onChange={({ detail }) => setActiveTab(detail.activeTabId)}
        tabs={[
          {
            id: 'basic',
            label: '基本信息',
            content: (
              <Box padding="m">
                <SpaceBetween size="l">
                  <ColumnLayout columns={2}>
                    <FormField label="字段名称">
                      <Input
                        value={formData.name}
                        onChange={({ detail }) => updateField('name', detail.value)}
                        disabled={readonly}
                      />
                    </FormField>

                    <FormField label="显示名称">
                      <Input
                        value={formData.displayName}
                        onChange={({ detail }) => updateField('displayName', detail.value)}
                        disabled={readonly}
                      />
                    </FormField>
                  </ColumnLayout>

                  <FormField label="描述">
                    <Textarea
                      value={formData.description || ''}
                      onChange={({ detail }) => updateField('description', detail.value)}
                      disabled={readonly}
                      rows={3}
                    />
                  </FormField>

                  <ColumnLayout columns={2}>
                    <FormField label="字段类型" description="决定字段在分析中的作用">
                      <Select
                        selectedOption={
                          fieldTypeOptions.find((o) => o.value === formData.fieldType) || null
                        }
                        onChange={({ detail }) =>
                          updateField('fieldType', detail.selectedOption.value as FieldType)
                        }
                        options={fieldTypeOptions}
                        disabled={readonly}
                      />
                    </FormField>

                    <FormField label="数据类型">
                      <Select
                        selectedOption={
                          dataTypeOptions.find((o) => o.value === formData.dataType) || null
                        }
                        onChange={({ detail }) =>
                          updateField('dataType', detail.selectedOption.value as DataType)
                        }
                        options={dataTypeOptions}
                        disabled={readonly}
                      />
                    </FormField>
                  </ColumnLayout>

                  {formData.fieldType === 'measure' && (
                    <FormField label="默认聚合方式">
                      <Select
                        selectedOption={
                          aggregationOptions.find((o) => o.value === formData.aggregation) || null
                        }
                        onChange={({ detail }) =>
                          updateField('aggregation', detail.selectedOption.value as AggregationType)
                        }
                        options={aggregationOptions}
                        disabled={readonly}
                      />
                    </FormField>
                  )}

                  <FormField label="语义类型" description="用于智能分析和地图可视化">
                    <Select
                      selectedOption={
                        semanticTypeOptions.find((o) => o.value === formData.semanticType) || null
                      }
                      onChange={({ detail }) =>
                        updateField('semanticType', detail.selectedOption?.value as SemanticType)
                      }
                      options={semanticTypeOptions}
                      disabled={readonly}
                      placeholder="选择语义类型..."
                    />
                  </FormField>

                  <FormField label="隐藏字段">
                    <Toggle
                      checked={formData.hidden}
                      onChange={({ detail }) => updateField('hidden', detail.checked)}
                      disabled={readonly}
                    >
                      {formData.hidden ? '已隐藏' : '显示'}
                    </Toggle>
                  </FormField>
                </SpaceBetween>
              </Box>
            ),
          },
          {
            id: 'format',
            label: '格式化',
            content: (
              <Box padding="m">
                <SpaceBetween size="l">
                  <FormField label="格式类型">
                    <Select
                      selectedOption={
                        formatTypeOptions.find((o) => o.value === formData.format?.formatType) ||
                        null
                      }
                      onChange={({ detail }) =>
                        updateFormat('formatType', detail.selectedOption.value as FormatType)
                      }
                      options={formatTypeOptions}
                      disabled={readonly}
                      placeholder="选择格式类型..."
                    />
                  </FormField>

                  {formData.format?.formatType === 'number' && (
                    <ColumnLayout columns={2}>
                      <FormField label="小数位数">
                        <Input
                          type="number"
                          value={String(formData.format?.decimalPlaces ?? 2)}
                          onChange={({ detail }) =>
                            updateFormat('decimalPlaces', parseInt(detail.value, 10))
                          }
                          disabled={readonly}
                        />
                      </FormField>

                      <FormField label="使用千分位">
                        <Toggle
                          checked={formData.format?.useGrouping ?? true}
                          onChange={({ detail }) => updateFormat('useGrouping', detail.checked)}
                          disabled={readonly}
                        >
                          {formData.format?.useGrouping ? '启用' : '禁用'}
                        </Toggle>
                      </FormField>
                    </ColumnLayout>
                  )}

                  {formData.format?.formatType === 'currency' && (
                    <ColumnLayout columns={2}>
                      <FormField label="货币代码">
                        <Select
                          selectedOption={
                            currencyOptions.find(
                              (o) => o.value === formData.format?.currencyCode
                            ) || null
                          }
                          onChange={({ detail }) =>
                            updateFormat('currencyCode', detail.selectedOption.value)
                          }
                          options={currencyOptions}
                          disabled={readonly}
                        />
                      </FormField>

                      <FormField label="小数位数">
                        <Input
                          type="number"
                          value={String(formData.format?.decimalPlaces ?? 2)}
                          onChange={({ detail }) =>
                            updateFormat('decimalPlaces', parseInt(detail.value, 10))
                          }
                          disabled={readonly}
                        />
                      </FormField>
                    </ColumnLayout>
                  )}

                  {(formData.format?.formatType === 'date' ||
                    formData.format?.formatType === 'datetime') && (
                    <FormField label="日期格式">
                      <Select
                        selectedOption={
                          dateFormatOptions.find(
                            (o) => o.value === formData.format?.dateFormat
                          ) || null
                        }
                        onChange={({ detail }) =>
                          updateFormat('dateFormat', detail.selectedOption.value)
                        }
                        options={dateFormatOptions}
                        disabled={readonly}
                      />
                    </FormField>
                  )}

                  {formData.format?.formatType === 'custom' && (
                    <FormField label="自定义格式" description="使用格式化模式字符串">
                      <Input
                        value={formData.format?.pattern || ''}
                        onChange={({ detail }) => updateFormat('pattern', detail.value)}
                        disabled={readonly}
                        placeholder="例如: #,##0.00"
                      />
                    </FormField>
                  )}

                  <ColumnLayout columns={2}>
                    <FormField label="前缀">
                      <Input
                        value={formData.format?.prefix || ''}
                        onChange={({ detail }) => updateFormat('prefix', detail.value)}
                        disabled={readonly}
                        placeholder="例如: ¥"
                      />
                    </FormField>

                    <FormField label="后缀">
                      <Input
                        value={formData.format?.suffix || ''}
                        onChange={({ detail }) => updateFormat('suffix', detail.value)}
                        disabled={readonly}
                        placeholder="例如: 元"
                      />
                    </FormField>
                  </ColumnLayout>

                  <FormField label="空值显示" description="当值为空时显示的文本">
                    <Input
                      value={formData.format?.nullDisplay || ''}
                      onChange={({ detail }) => updateFormat('nullDisplay', detail.value)}
                      disabled={readonly}
                      placeholder="例如: -"
                    />
                  </FormField>
                </SpaceBetween>
              </Box>
            ),
          },
          {
            id: 'preview',
            label: '预览',
            content: (
              <Box padding="m">
                <SpaceBetween size="m">
                  <Container
                    header={<Header variant="h3">字段信息</Header>}
                  >
                    <ColumnLayout columns={2} variant="text-grid">
                      <div>
                        <Box variant="awsui-key-label">字段名称</Box>
                        <div>{formData.displayName || formData.name}</div>
                      </div>
                      <div>
                        <Box variant="awsui-key-label">源列</Box>
                        <div>{formData.sourceColumn}</div>
                      </div>
                      <div>
                        <Box variant="awsui-key-label">字段类型</Box>
                        <div>
                          <Badge
                            color={
                              formData.fieldType === 'measure'
                                ? 'blue'
                                : formData.fieldType === 'dimension'
                                ? 'green'
                                : 'grey'
                            }
                          >
                            {fieldTypeOptions.find((o) => o.value === formData.fieldType)?.label}
                          </Badge>
                        </div>
                      </div>
                      <div>
                        <Box variant="awsui-key-label">数据类型</Box>
                        <div>{dataTypeOptions.find((o) => o.value === formData.dataType)?.label}</div>
                      </div>
                      {formData.aggregation && (
                        <div>
                          <Box variant="awsui-key-label">聚合方式</Box>
                          <div>
                            {aggregationOptions.find((o) => o.value === formData.aggregation)?.label}
                          </div>
                        </div>
                      )}
                      {formData.semanticType && (
                        <div>
                          <Box variant="awsui-key-label">语义类型</Box>
                          <div>
                            {semanticTypeOptions.find((o) => o.value === formData.semanticType)?.label}
                          </div>
                        </div>
                      )}
                    </ColumnLayout>
                  </Container>

                  <Container
                    header={<Header variant="h3">格式化预览</Header>}
                  >
                    <SpaceBetween size="s">
                      <div>
                        <Box variant="awsui-key-label">示例值</Box>
                        <div style={{ fontSize: 24, fontWeight: 600 }}>
                          {formatPreviewValue(formData)}
                        </div>
                      </div>
                    </SpaceBetween>
                  </Container>
                </SpaceBetween>
              </Box>
            ),
          },
        ]}
      />
    </Container>
  );
};

// ============================================================================
// 格式化预览辅助函数
// ============================================================================

function formatPreviewValue(field: FieldConfig): string {
  const format = field.format;
  if (!format) return '1234.56';

  let value = 1234.56;
  let result = '';

  switch (format.formatType) {
    case 'number':
      result = value.toLocaleString('zh-CN', {
        minimumFractionDigits: format.decimalPlaces ?? 2,
        maximumFractionDigits: format.decimalPlaces ?? 2,
        useGrouping: format.useGrouping ?? true,
      });
      break;
    case 'currency':
      result = value.toLocaleString('zh-CN', {
        style: 'currency',
        currency: format.currencyCode || 'CNY',
        minimumFractionDigits: format.decimalPlaces ?? 2,
      });
      break;
    case 'percentage':
      result = (value / 100).toLocaleString('zh-CN', {
        style: 'percent',
        minimumFractionDigits: format.decimalPlaces ?? 2,
      });
      break;
    case 'date':
      result = new Date().toLocaleDateString('zh-CN');
      break;
    case 'datetime':
      result = new Date().toLocaleString('zh-CN');
      break;
    default:
      result = String(value);
  }

  return `${format.prefix || ''}${result}${format.suffix || ''}`;
}

export default FieldConfigPanel;
