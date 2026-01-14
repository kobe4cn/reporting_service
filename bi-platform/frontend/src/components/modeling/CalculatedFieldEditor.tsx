/**
 * 计算字段编辑器组件
 *
 * 用于创建和编辑计算字段的完整编辑器，集成：
 * - 表达式编辑器（Monaco Editor）
 * - 函数选择器面板
 * - 字段配置表单
 * - 表达式验证
 * - 实时预览
 */

import React, { useState, useCallback, useMemo, useRef, useEffect } from 'react';
import {
  Box,
  Button,
  ColumnLayout,
  Container,
  FormField,
  Grid,
  Header,
  Input,
  Modal,
  Multiselect,
  Select,
  SpaceBetween,
  StatusIndicator,
  Tabs,
  Textarea,
  Toggle,
  Spinner,
  Alert,
  Badge,
  Table,
} from '@cloudscape-design/components';
import type {
  CalculatedField,
  FieldConfig,
  FieldType,
  DataType,
  FieldFormat,
  ValidateExpressionResult,
} from '../../types';
import { ExpressionEditor, type ExpressionError } from './ExpressionEditor';
import { FunctionPicker } from './FunctionPicker';

// ============================================================================
// 类型定义
// ============================================================================

export interface CalculatedFieldEditorProps {
  /** 是否显示编辑器 */
  visible: boolean;
  /** 关闭编辑器回调 */
  onDismiss: () => void;
  /** 保存计算字段回调 */
  onSave: (field: CalculatedField) => void;
  /** 正在编辑的计算字段（编辑模式）或 null（创建模式） */
  editingField?: CalculatedField | null;
  /** 可用字段列表（用于表达式中引用） */
  availableFields: FieldConfig[];
  /** 数据集 ID（用于验证表达式） */
  datasetId?: string;
  /** 验证表达式的回调 */
  onValidateExpression?: (
    expression: string,
    datasetId: string
  ) => Promise<ValidateExpressionResult>;
  /** 预览数据的回调 */
  onPreviewData?: (
    expression: string,
    datasetId: string,
    groupBy?: string[],
    orderBy?: Array<{ field: string; direction: 'asc' | 'desc' }>
  ) => Promise<{ columns: string[]; rows: unknown[][] }>;
}

/** 表单数据 */
interface FormData {
  name: string;
  displayName: string;
  expression: string;
  fieldType: FieldType;
  dataType: DataType;
  description: string;
  format?: FieldFormat;
}

// ============================================================================
// 选项配置
// ============================================================================

const fieldTypeOptions = [
  { value: 'dimension', label: '维度', description: '用于分组和筛选' },
  { value: 'measure', label: '度量', description: '用于聚合计算' },
];

const dataTypeOptions = [
  { value: 'string', label: '文本' },
  { value: 'integer', label: '整数' },
  { value: 'float', label: '小数' },
  { value: 'decimal', label: '精确小数' },
  { value: 'boolean', label: '布尔' },
  { value: 'date', label: '日期' },
  { value: 'datetime', label: '日期时间' },
];

// ============================================================================
// 计算字段编辑器组件
// ============================================================================

export const CalculatedFieldEditor: React.FC<CalculatedFieldEditorProps> = ({
  visible,
  onDismiss,
  onSave,
  editingField,
  availableFields,
  datasetId,
  onValidateExpression,
  onPreviewData,
}) => {
  // 表单状态
  const [formData, setFormData] = useState<FormData>(() => getInitialFormData(editingField));
  const [activeTab, setActiveTab] = useState('expression');

  // 验证状态
  const [isValidating, setIsValidating] = useState(false);
  const [validationResult, setValidationResult] = useState<ValidateExpressionResult | null>(null);
  const [expressionErrors, setExpressionErrors] = useState<ExpressionError[]>([]);

  // 预览状态
  const [isLoadingPreview, setIsLoadingPreview] = useState(false);
  const [previewData, setPreviewData] = useState<{ columns: string[]; rows: unknown[][] } | null>(null);
  const [previewError, setPreviewError] = useState<string | null>(null);

  // GROUP BY 状态 - 用于聚合查询时的分组字段
  const [groupByFields, setGroupByFields] = useState<string[]>([]);

  // ORDER BY 状态 - 排序配置
  const [orderByField, setOrderByField] = useState<string>('calculated_result');
  const [orderByDirection, setOrderByDirection] = useState<'asc' | 'desc'>('desc');

  // 编辑器插入函数引用
  const insertTextRef = useRef<((text: string) => void) | null>(null);

  // 监听编辑字段变化
  useEffect(() => {
    setFormData(getInitialFormData(editingField));
    setValidationResult(null);
    setExpressionErrors([]);
    setPreviewData(null);
    setPreviewError(null);
  }, [editingField, visible]);

  // 更新表单字段
  const updateFormField = useCallback(<K extends keyof FormData>(key: K, value: FormData[K]) => {
    setFormData((prev) => ({ ...prev, [key]: value }));

    // 表达式变化时清除验证结果
    if (key === 'expression') {
      setValidationResult(null);
      setExpressionErrors([]);
    }
  }, []);

  // 验证表达式
  const handleValidate = useCallback(async () => {
    if (!onValidateExpression || !datasetId || !formData.expression.trim()) {
      return;
    }

    setIsValidating(true);
    setExpressionErrors([]);

    try {
      const result = await onValidateExpression(formData.expression, datasetId);
      setValidationResult(result);

      if (!result.valid && result.errors) {
        setExpressionErrors(
          result.errors.map((msg) => ({
            message: msg,
            severity: 'error' as const,
          }))
        );
      }

      // 自动更新推断的数据类型
      if (result.valid && result.inferredType) {
        updateFormField('dataType', result.inferredType);
      }
    } catch (error) {
      setExpressionErrors([
        {
          message: error instanceof Error ? error.message : '验证表达式时发生错误',
          severity: 'error',
        },
      ]);
    } finally {
      setIsValidating(false);
    }
  }, [onValidateExpression, datasetId, formData.expression, updateFormField]);

  // 加载预览数据
  const handlePreview = useCallback(async () => {
    if (!onPreviewData || !datasetId || !formData.expression.trim()) {
      return;
    }

    setIsLoadingPreview(true);
    setPreviewError(null);

    try {
      // 构建排序配置
      const orderBy = orderByField
        ? [{ field: orderByField, direction: orderByDirection }]
        : [];

      // 传递 groupByFields 和 orderBy 用于聚合查询
      const data = await onPreviewData(formData.expression, datasetId, groupByFields, orderBy);
      setPreviewData(data);
    } catch (error) {
      setPreviewError(error instanceof Error ? error.message : '加载预览数据失败');
      setPreviewData(null);
    } finally {
      setIsLoadingPreview(false);
    }
  }, [onPreviewData, datasetId, formData.expression, groupByFields, orderByField, orderByDirection]);

  // 插入函数
  const handleInsertFunction = useCallback((text: string) => {
    if (insertTextRef.current) {
      insertTextRef.current(text);
    } else {
      // 如果编辑器未初始化，直接追加到表达式
      setFormData((prev) => ({
        ...prev,
        expression: prev.expression + text,
      }));
    }
  }, []);

  // 插入字段
  const handleInsertField = useCallback((fieldName: string) => {
    const text = `[${fieldName}]`;
    if (insertTextRef.current) {
      insertTextRef.current(text);
    } else {
      setFormData((prev) => ({
        ...prev,
        expression: prev.expression + text,
      }));
    }
  }, []);

  // 保存
  const handleSave = useCallback(() => {
    // 生成字段 ID
    const id = editingField?.id || `calc-${Date.now()}`;

    // 提取依赖字段
    const dependencies = extractFieldDependencies(formData.expression);

    const calculatedField: CalculatedField = {
      id,
      name: formData.name,
      displayName: formData.displayName,
      expression: formData.expression,
      fieldType: formData.fieldType,
      dataType: formData.dataType,
      description: formData.description || undefined,
      format: formData.format,
      dependencies,
    };

    onSave(calculatedField);
    onDismiss();
  }, [editingField, formData, onSave, onDismiss]);

  // 表单是否有效
  const isFormValid = useMemo(() => {
    return (
      formData.name.trim() !== '' &&
      formData.displayName.trim() !== '' &&
      formData.expression.trim() !== '' &&
      expressionErrors.length === 0
    );
  }, [formData, expressionErrors]);

  // 处理拖放
  const handleDrop = useCallback((e: React.DragEvent) => {
    e.preventDefault();
    const text = e.dataTransfer.getData('text/plain');
    if (text && insertTextRef.current) {
      insertTextRef.current(text);
    }
  }, []);

  const handleDragOver = useCallback((e: React.DragEvent) => {
    e.preventDefault();
    e.dataTransfer.dropEffect = 'copy';
  }, []);

  return (
    <Modal
      visible={visible}
      onDismiss={onDismiss}
      header={editingField ? '编辑计算字段' : '创建计算字段'}
      size="max"
      footer={
        <Box float="right">
          <SpaceBetween direction="horizontal" size="xs">
            <Button onClick={onDismiss}>取消</Button>
            <Button
              variant="primary"
              onClick={handleSave}
              disabled={!isFormValid}
            >
              {editingField ? '保存修改' : '创建字段'}
            </Button>
          </SpaceBetween>
        </Box>
      }
    >
      <Grid gridDefinition={[{ colspan: 8 }, { colspan: 4 }]}>
        {/* 左侧：表单和编辑器 */}
        <SpaceBetween size="l">
          {/* 基本信息 */}
          <Container header={<Header variant="h3">基本信息</Header>}>
            <ColumnLayout columns={2}>
              <FormField
                label="字段名称"
                description="用于表达式引用，只能包含字母、数字和下划线"
                errorText={
                  formData.name && !/^[a-zA-Z_][a-zA-Z0-9_]*$/.test(formData.name)
                    ? '名称只能包含字母、数字和下划线，且必须以字母或下划线开头'
                    : undefined
                }
              >
                <Input
                  value={formData.name}
                  onChange={({ detail }) => updateFormField('name', detail.value)}
                  placeholder="例如: profit_margin"
                />
              </FormField>

              <FormField label="显示名称" description="在界面中显示的友好名称">
                <Input
                  value={formData.displayName}
                  onChange={({ detail }) => updateFormField('displayName', detail.value)}
                  placeholder="例如: 利润率"
                />
              </FormField>
            </ColumnLayout>
          </Container>

          {/* 表达式编辑器 */}
          <Container
            header={
              <Header
                variant="h3"
                actions={
                  <SpaceBetween direction="horizontal" size="xs">
                    {onValidateExpression && (
                      <Button
                        onClick={handleValidate}
                        loading={isValidating}
                        disabled={!formData.expression.trim()}
                      >
                        验证表达式
                      </Button>
                    )}
                    {onPreviewData && (
                      <Button
                        onClick={handlePreview}
                        loading={isLoadingPreview}
                        disabled={!formData.expression.trim()}
                      >
                        预览数据
                      </Button>
                    )}
                  </SpaceBetween>
                }
              >
                表达式
              </Header>
            }
          >
            <SpaceBetween size="m">
              <div onDrop={handleDrop} onDragOver={handleDragOver}>
                <ExpressionEditor
                  value={formData.expression}
                  onChange={(v) => updateFormField('expression', v)}
                  fields={availableFields}
                  errors={expressionErrors}
                  height="200px"
                  onInsertText={(insert) => {
                    insertTextRef.current = insert;
                  }}
                />
              </div>

              {/* 验证结果 */}
              {validationResult && (
                <Alert
                  type={validationResult.valid ? 'success' : 'error'}
                  header={validationResult.valid ? '表达式有效' : '表达式无效'}
                >
                  {validationResult.valid ? (
                    <SpaceBetween size="xs">
                      <div>
                        推断的数据类型:{' '}
                        <Badge>{validationResult.inferredType || '未知'}</Badge>
                      </div>
                      {validationResult.referencedFields &&
                        validationResult.referencedFields.length > 0 && (
                          <div>
                            引用的字段:{' '}
                            {validationResult.referencedFields.map((f) => (
                              <Badge key={f} color="grey">
                                {f}
                              </Badge>
                            ))}
                          </div>
                        )}
                    </SpaceBetween>
                  ) : (
                    <ul style={{ margin: 0, paddingLeft: 20 }}>
                      {validationResult.errors?.map((err, i) => (
                        <li key={i}>{err}</li>
                      ))}
                    </ul>
                  )}
                </Alert>
              )}
            </SpaceBetween>
          </Container>

          {/* 配置选项 */}
          <Tabs
            activeTabId={activeTab}
            onChange={({ detail }) => setActiveTab(detail.activeTabId)}
            tabs={[
              {
                id: 'expression',
                label: '字段配置',
                content: (
                  <Box padding="m">
                    <SpaceBetween size="l">
                      <ColumnLayout columns={2}>
                        <FormField
                          label="字段类型"
                          description="决定字段在分析中的角色"
                        >
                          <Select
                            selectedOption={
                              fieldTypeOptions.find(
                                (o) => o.value === formData.fieldType
                              ) || null
                            }
                            onChange={({ detail }) =>
                              updateFormField(
                                'fieldType',
                                detail.selectedOption.value as FieldType
                              )
                            }
                            options={fieldTypeOptions}
                          />
                        </FormField>

                        <FormField
                          label="数据类型"
                          description="表达式返回值的类型"
                        >
                          <Select
                            selectedOption={
                              dataTypeOptions.find(
                                (o) => o.value === formData.dataType
                              ) || null
                            }
                            onChange={({ detail }) =>
                              updateFormField(
                                'dataType',
                                detail.selectedOption.value as DataType
                              )
                            }
                            options={dataTypeOptions}
                          />
                        </FormField>
                      </ColumnLayout>

                      <FormField label="描述" description="字段的详细说明">
                        <Textarea
                          value={formData.description}
                          onChange={({ detail }) =>
                            updateFormField('description', detail.value)
                          }
                          placeholder="描述这个计算字段的用途..."
                          rows={3}
                        />
                      </FormField>
                    </SpaceBetween>
                  </Box>
                ),
              },
              {
                id: 'preview',
                label: '数据预览',
                content: (
                  <Box padding="m">
                    <SpaceBetween size="m">
                      {/* GROUP BY 字段选择器 - 用于聚合查询 */}
                      <FormField
                        label="分组字段 (GROUP BY)"
                        description="选择用于分组的字段，适用于包含聚合函数（SUM、AVG、COUNT 等）的表达式"
                      >
                        <Multiselect
                          selectedOptions={groupByFields.map(f => ({
                            value: f,
                            label: availableFields.find(af => af.name === f)?.displayName || f
                          }))}
                          onChange={({ detail }) => {
                            setGroupByFields(detail.selectedOptions.map(o => o.value || ''));
                          }}
                          options={availableFields.map(f => ({
                            value: f.name,
                            label: f.displayName || f.name,
                            description: f.dataType
                          }))}
                          placeholder="选择分组字段..."
                          filteringType="auto"
                        />
                      </FormField>

                      {/* ORDER BY 排序配置 */}
                      <ColumnLayout columns={2}>
                        <FormField
                          label="排序字段 (ORDER BY)"
                          description="选择用于排序的字段"
                        >
                          <Select
                            selectedOption={
                              orderByField
                                ? {
                                    value: orderByField,
                                    label: orderByField === 'calculated_result'
                                      ? '计算结果'
                                      : availableFields.find(f => f.name === orderByField)?.displayName || orderByField
                                  }
                                : null
                            }
                            onChange={({ detail }) => {
                              setOrderByField(detail.selectedOption?.value || '');
                            }}
                            options={[
                              { value: 'calculated_result', label: '计算结果' },
                              ...availableFields.map(f => ({
                                value: f.name,
                                label: f.displayName || f.name
                              }))
                            ]}
                            placeholder="选择排序字段..."
                          />
                        </FormField>

                        <FormField
                          label="排序方向"
                          description="升序或降序"
                        >
                          <Select
                            selectedOption={{
                              value: orderByDirection,
                              label: orderByDirection === 'desc' ? '降序 (DESC)' : '升序 (ASC)'
                            }}
                            onChange={({ detail }) => {
                              setOrderByDirection(detail.selectedOption?.value as 'asc' | 'desc');
                            }}
                            options={[
                              { value: 'desc', label: '降序 (DESC)' },
                              { value: 'asc', label: '升序 (ASC)' }
                            ]}
                          />
                        </FormField>
                      </ColumnLayout>

                      {/* 预览数据表格 */}
                      {isLoadingPreview ? (
                        <Box textAlign="center" padding="l">
                          <Spinner size="large" />
                          <Box variant="p">正在加载预览数据...</Box>
                        </Box>
                      ) : previewError ? (
                        <Alert type="error">{previewError}</Alert>
                      ) : previewData ? (
                        <Table
                          columnDefinitions={previewData.columns.map((col) => ({
                            id: col,
                            header: col,
                            cell: (item: Record<string, unknown>) => {
                              const value = item[col];
                              if (value === null || value === undefined) {
                                return (
                                  <span
                                    style={{
                                      color: '#888',
                                      fontStyle: 'italic',
                                    }}
                                  >
                                    NULL
                                  </span>
                                );
                              }
                              return String(value);
                            },
                          }))}
                          items={previewData.rows.map((row, i) => {
                            const obj: Record<string, unknown> = { _index: i };
                            previewData.columns.forEach((col, j) => {
                              obj[col] = row[j];
                            });
                            return obj;
                          })}
                          variant="embedded"
                          stripedRows
                          empty={
                            <Box textAlign="center" padding="l" color="text-status-inactive">
                              点击"预览数据"按钮查看计算结果
                            </Box>
                          }
                        />
                      ) : (
                        <Box textAlign="center" padding="l" color="text-status-inactive">
                          点击"预览数据"按钮查看计算结果
                        </Box>
                      )}
                    </SpaceBetween>
                  </Box>
                ),
              },
            ]}
          />
        </SpaceBetween>

        {/* 右侧：函数和字段选择器 */}
        <FunctionPicker
          fields={availableFields}
          onInsertFunction={handleInsertFunction}
          onInsertField={handleInsertField}
          height="calc(100vh - 400px)"
        />
      </Grid>
    </Modal>
  );
};

// ============================================================================
// 辅助函数
// ============================================================================

/**
 * 获取初始表单数据
 */
function getInitialFormData(field?: CalculatedField | null): FormData {
  if (field) {
    return {
      name: field.name,
      displayName: field.displayName,
      expression: field.expression,
      fieldType: field.fieldType,
      dataType: field.dataType,
      description: field.description || '',
      format: field.format,
    };
  }

  return {
    name: '',
    displayName: '',
    expression: '',
    fieldType: 'measure',
    dataType: 'decimal',
    description: '',
  };
}

/**
 * 从表达式中提取字段依赖
 */
function extractFieldDependencies(expression: string): string[] {
  const fieldPattern = /\[([^\]]+)\]/g;
  const dependencies: string[] = [];
  let match: RegExpExecArray | null;

  while ((match = fieldPattern.exec(expression)) !== null) {
    const fieldName = match[1];
    if (!dependencies.includes(fieldName)) {
      dependencies.push(fieldName);
    }
  }

  return dependencies;
}

export default CalculatedFieldEditor;
