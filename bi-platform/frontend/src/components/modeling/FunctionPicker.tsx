/**
 * 函数选择器面板组件
 *
 * 提供可视化的函数浏览和选择界面，支持：
 * - 按分类浏览函数
 * - 搜索函数
 * - 查看函数详情和示例
 * - 快速插入函数到表达式
 */

import React, { useState, useCallback, useMemo } from 'react';
import {
  Box,
  Button,
  Container,
  ExpandableSection,
  Header,
  Icon,
  Input,
  SpaceBetween,
  Tabs,
  Badge,
  Popover,
  ColumnLayout,
} from '@cloudscape-design/components';
import type { FieldConfig } from '../../types';
import {
  EXPRESSION_FUNCTIONS,
  FUNCTION_CATEGORIES,
  getFunctionsByCategory,
  searchFunctions,
  type FunctionDefinition,
  type FunctionCategory,
  type CategoryInfo,
} from './functions';

// ============================================================================
// 类型定义
// ============================================================================

export interface FunctionPickerProps {
  /** 可用字段列表 */
  fields: FieldConfig[];
  /** 插入函数回调 */
  onInsertFunction: (text: string) => void;
  /** 插入字段回调 */
  onInsertField: (fieldName: string) => void;
  /** 高度 */
  height?: string;
}

// ============================================================================
// 函数卡片组件
// ============================================================================

interface FunctionCardProps {
  func: FunctionDefinition;
  onInsert: (text: string) => void;
}

const FunctionCard: React.FC<FunctionCardProps> = ({ func, onInsert }) => {
  const [showDetails, setShowDetails] = useState(false);

  // 生成插入文本
  const insertText = useMemo(() => {
    if (func.parameters.length === 0) {
      return func.syntax.includes('()') ? `${func.name}()` : func.name;
    }
    return `${func.name}()`;
  }, [func]);

  return (
    <div
      style={{
        padding: '8px 12px',
        borderBottom: '1px solid #e9ebed',
        cursor: 'pointer',
        transition: 'background-color 0.15s',
      }}
      className="function-card"
      onMouseEnter={(e) => {
        e.currentTarget.style.backgroundColor = '#f2f8fd';
      }}
      onMouseLeave={(e) => {
        e.currentTarget.style.backgroundColor = 'transparent';
      }}
    >
      <div
        style={{
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'space-between',
        }}
      >
        <div style={{ flex: 1 }}>
          <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
            <span
              style={{
                fontFamily: 'monospace',
                fontWeight: 600,
                color: '#0972d3',
                fontSize: 14,
              }}
            >
              {func.name}
            </span>
            {func.isAggregate && (
              <Badge color="blue">聚合</Badge>
            )}
            {func.isWindow && (
              <Badge color="green">窗口</Badge>
            )}
          </div>
          <div
            style={{
              fontSize: 12,
              color: '#5f6b7a',
              marginTop: 2,
            }}
          >
            {func.description}
          </div>
        </div>

        <SpaceBetween direction="horizontal" size="xs">
          <Popover
            dismissButton={false}
            position="left"
            size="large"
            triggerType="custom"
            content={
              <Box padding="s">
                <SpaceBetween size="s">
                  <div>
                    <Box variant="h4">{func.name}</Box>
                    <Box color="text-body-secondary">{func.description}</Box>
                  </div>

                  <div>
                    <Box variant="awsui-key-label">语法</Box>
                    <code
                      style={{
                        backgroundColor: '#f2f3f3',
                        padding: '4px 8px',
                        borderRadius: 4,
                        display: 'block',
                        marginTop: 4,
                      }}
                    >
                      {func.syntax}
                    </code>
                  </div>

                  {func.parameters.length > 0 && (
                    <div>
                      <Box variant="awsui-key-label">参数</Box>
                      <div style={{ marginTop: 4 }}>
                        {func.parameters.map((param, idx) => (
                          <div
                            key={idx}
                            style={{
                              display: 'flex',
                              gap: 8,
                              padding: '4px 0',
                              borderBottom: idx < func.parameters.length - 1 ? '1px solid #e9ebed' : 'none',
                            }}
                          >
                            <code style={{ color: '#0972d3' }}>{param.name}</code>
                            <span style={{ color: '#5f6b7a' }}>
                              ({Array.isArray(param.type) ? param.type.join(' | ') : param.type})
                            </span>
                            {!param.required && (
                              <Badge color="grey">可选</Badge>
                            )}
                            <span style={{ flex: 1 }}>{param.description}</span>
                          </div>
                        ))}
                      </div>
                    </div>
                  )}

                  <div>
                    <Box variant="awsui-key-label">示例</Box>
                    <div style={{ marginTop: 4 }}>
                      {func.examples.map((example, idx) => (
                        <code
                          key={idx}
                          style={{
                            display: 'block',
                            backgroundColor: '#f2f3f3',
                            padding: '4px 8px',
                            borderRadius: 4,
                            marginTop: idx > 0 ? 4 : 0,
                            fontSize: 12,
                          }}
                        >
                          {example}
                        </code>
                      ))}
                    </div>
                  </div>
                </SpaceBetween>
              </Box>
            }
          >
            <Button
              variant="inline-icon"
              iconName="status-info"
              ariaLabel="查看详情"
            />
          </Popover>

          <Button
            variant="inline-icon"
            iconName="add-plus"
            ariaLabel="插入函数"
            onClick={() => onInsert(insertText)}
          />
        </SpaceBetween>
      </div>
    </div>
  );
};

// ============================================================================
// 字段卡片组件
// ============================================================================

interface FieldCardProps {
  field: FieldConfig;
  onInsert: (fieldName: string) => void;
}

const FieldCard: React.FC<FieldCardProps> = ({ field, onInsert }) => {
  return (
    <div
      style={{
        padding: '8px 12px',
        borderBottom: '1px solid #e9ebed',
        cursor: 'pointer',
        transition: 'background-color 0.15s',
      }}
      onMouseEnter={(e) => {
        e.currentTarget.style.backgroundColor = '#f2f8fd';
      }}
      onMouseLeave={(e) => {
        e.currentTarget.style.backgroundColor = 'transparent';
      }}
      onClick={() => onInsert(field.name)}
      draggable
      onDragStart={(e) => {
        e.dataTransfer.setData('text/plain', `[${field.name}]`);
        e.dataTransfer.setData('application/x-field', JSON.stringify(field));
        e.dataTransfer.effectAllowed = 'copy';
      }}
    >
      <div
        style={{
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'space-between',
        }}
      >
        <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
          <Icon
            name={field.fieldType === 'measure' ? 'status-positive' : 'file'}
            size="small"
            variant={field.fieldType === 'measure' ? 'success' : 'subtle'}
          />
          <span style={{ fontWeight: 500 }}>
            {field.displayName || field.name}
          </span>
          <Badge color={field.fieldType === 'measure' ? 'blue' : 'green'}>
            {field.fieldType === 'measure' ? '度量' : '维度'}
          </Badge>
        </div>

        <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
          <span style={{ fontSize: 12, color: '#5f6b7a' }}>
            {field.dataType}
          </span>
          <Button
            variant="inline-icon"
            iconName="add-plus"
            ariaLabel="插入字段"
            onClick={(e) => {
              e.stopPropagation();
              onInsert(field.name);
            }}
          />
        </div>
      </div>

      {field.description && (
        <div
          style={{
            fontSize: 12,
            color: '#5f6b7a',
            marginTop: 4,
            marginLeft: 24,
          }}
        >
          {field.description}
        </div>
      )}
    </div>
  );
};

// ============================================================================
// 分类面板组件
// ============================================================================

interface CategoryPanelProps {
  category: CategoryInfo;
  onInsert: (text: string) => void;
}

const CategoryPanel: React.FC<CategoryPanelProps> = ({ category, onInsert }) => {
  const functions = useMemo(
    () => getFunctionsByCategory(category.id),
    [category.id]
  );

  return (
    <ExpandableSection
      headerText={
        <span style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
          <Icon name={category.icon as any} size="small" />
          {category.name}
          <Badge color="grey">{functions.length}</Badge>
        </span>
      }
      defaultExpanded={category.id === 'aggregate'}
    >
      {functions.map((func) => (
        <FunctionCard key={func.name} func={func} onInsert={onInsert} />
      ))}
    </ExpandableSection>
  );
};

// ============================================================================
// 函数选择器主组件
// ============================================================================

export const FunctionPicker: React.FC<FunctionPickerProps> = ({
  fields,
  onInsertFunction,
  onInsertField,
  height = '400px',
}) => {
  const [activeTab, setActiveTab] = useState('functions');
  const [searchQuery, setSearchQuery] = useState('');
  const [selectedCategory, setSelectedCategory] = useState<FunctionCategory | 'all'>('all');

  // 搜索结果
  const filteredFunctions = useMemo(() => {
    if (searchQuery) {
      return searchFunctions(searchQuery);
    }
    if (selectedCategory !== 'all') {
      return getFunctionsByCategory(selectedCategory);
    }
    return EXPRESSION_FUNCTIONS;
  }, [searchQuery, selectedCategory]);

  // 按分类分组的函数
  const functionsByCategory = useMemo(() => {
    if (searchQuery) {
      return null; // 搜索时不分组
    }
    return FUNCTION_CATEGORIES.map((cat) => ({
      ...cat,
      functions: getFunctionsByCategory(cat.id),
    }));
  }, [searchQuery]);

  // 过滤字段
  const filteredFields = useMemo(() => {
    if (!searchQuery) return fields;
    const query = searchQuery.toLowerCase();
    return fields.filter(
      (f) =>
        f.name.toLowerCase().includes(query) ||
        f.displayName?.toLowerCase().includes(query) ||
        f.description?.toLowerCase().includes(query)
    );
  }, [fields, searchQuery]);

  // 分组字段
  const groupedFields = useMemo(() => {
    const dimensions = filteredFields.filter((f) => f.fieldType === 'dimension');
    const measures = filteredFields.filter((f) => f.fieldType === 'measure');
    const attributes = filteredFields.filter((f) => f.fieldType === 'attribute');
    return { dimensions, measures, attributes };
  }, [filteredFields]);

  return (
    <Container
      header={
        <Header variant="h3" description="选择函数或字段插入到表达式中">
          函数和字段
        </Header>
      }
    >
      <SpaceBetween size="m">
        {/* 搜索框 */}
        <Input
          type="search"
          placeholder="搜索函数或字段..."
          value={searchQuery}
          onChange={({ detail }) => setSearchQuery(detail.value)}
        />

        {/* 标签页 */}
        <Tabs
          activeTabId={activeTab}
          onChange={({ detail }) => setActiveTab(detail.activeTabId)}
          tabs={[
            {
              id: 'functions',
              label: (
                <span>
                  函数 <Badge color="blue">{filteredFunctions.length}</Badge>
                </span>
              ),
              content: (
                <div
                  style={{
                    height,
                    overflowY: 'auto',
                    border: '1px solid #e9ebed',
                    borderRadius: 4,
                  }}
                >
                  {searchQuery ? (
                    // 搜索结果
                    filteredFunctions.length > 0 ? (
                      filteredFunctions.map((func) => (
                        <FunctionCard
                          key={func.name}
                          func={func}
                          onInsert={onInsertFunction}
                        />
                      ))
                    ) : (
                      <Box textAlign="center" padding="l" color="text-status-inactive">
                        未找到匹配的函数
                      </Box>
                    )
                  ) : (
                    // 分类展示
                    FUNCTION_CATEGORIES.map((category) => (
                      <CategoryPanel
                        key={category.id}
                        category={category}
                        onInsert={onInsertFunction}
                      />
                    ))
                  )}
                </div>
              ),
            },
            {
              id: 'fields',
              label: (
                <span>
                  字段 <Badge color="green">{filteredFields.length}</Badge>
                </span>
              ),
              content: (
                <div
                  style={{
                    height,
                    overflowY: 'auto',
                    border: '1px solid #e9ebed',
                    borderRadius: 4,
                  }}
                >
                  {filteredFields.length > 0 ? (
                    <>
                      {/* 度量字段 */}
                      {groupedFields.measures.length > 0 && (
                        <ExpandableSection
                          headerText={
                            <span style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                              <Icon name="status-positive" size="small" variant="success" />
                              度量
                              <Badge color="blue">{groupedFields.measures.length}</Badge>
                            </span>
                          }
                          defaultExpanded
                        >
                          {groupedFields.measures.map((field) => (
                            <FieldCard
                              key={field.id}
                              field={field}
                              onInsert={onInsertField}
                            />
                          ))}
                        </ExpandableSection>
                      )}

                      {/* 维度字段 */}
                      {groupedFields.dimensions.length > 0 && (
                        <ExpandableSection
                          headerText={
                            <span style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                              <Icon name="file" size="small" />
                              维度
                              <Badge color="green">{groupedFields.dimensions.length}</Badge>
                            </span>
                          }
                          defaultExpanded
                        >
                          {groupedFields.dimensions.map((field) => (
                            <FieldCard
                              key={field.id}
                              field={field}
                              onInsert={onInsertField}
                            />
                          ))}
                        </ExpandableSection>
                      )}

                      {/* 属性字段 */}
                      {groupedFields.attributes.length > 0 && (
                        <ExpandableSection
                          headerText={
                            <span style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                              <Icon name="settings" size="small" />
                              属性
                              <Badge color="grey">{groupedFields.attributes.length}</Badge>
                            </span>
                          }
                        >
                          {groupedFields.attributes.map((field) => (
                            <FieldCard
                              key={field.id}
                              field={field}
                              onInsert={onInsertField}
                            />
                          ))}
                        </ExpandableSection>
                      )}
                    </>
                  ) : (
                    <Box textAlign="center" padding="l" color="text-status-inactive">
                      {searchQuery ? '未找到匹配的字段' : '暂无可用字段'}
                    </Box>
                  )}
                </div>
              ),
            },
          ]}
        />

        {/* 使用提示 */}
        <Box variant="small" color="text-body-secondary">
          <Icon name="status-info" size="small" /> 提示：点击 + 按钮插入，或拖拽字段到编辑器
        </Box>
      </SpaceBetween>
    </Container>
  );
};

export default FunctionPicker;
