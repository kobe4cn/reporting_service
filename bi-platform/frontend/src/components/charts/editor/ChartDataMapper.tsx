/**
 * 图表数据映射器组件
 * 用于配置图表的数据映射，包括数据集选择、维度/度量字段配置、聚合函数等
 *
 * 支持两种使用模式：
 * 1. 独立模式：传入 datasetId，组件自动加载字段
 * 2. 受控模式：传入 availableFields，使用外部提供的字段列表
 */

import React, { useState, useCallback, useMemo, useEffect } from 'react';
import {
  DndContext,
  DragOverlay,
  closestCenter,
  KeyboardSensor,
  PointerSensor,
  useSensor,
  useSensors,
  type DragStartEvent,
  type DragEndEvent,
} from '@dnd-kit/core';
import {
  SortableContext,
  sortableKeyboardCoordinates,
  verticalListSortingStrategy,
  useSortable,
  arrayMove,
} from '@dnd-kit/sortable';
import { CSS } from '@dnd-kit/utilities';
import {
  Box,
  SpaceBetween,
  FormField,
  Select,
  Button,
  Icon,
  Badge,
  Spinner,
  StatusIndicator,
  type SelectProps,
} from '@cloudscape-design/components';
import { useDatasets, useDatasetFields } from '@/hooks';
import type {
  ChartType,
  DimensionMapping,
  MeasureMapping,
  AggregationType,
  DateGranularity,
  FieldConfig,
} from '@/types';

// 聚合函数选项
const AGGREGATION_OPTIONS: Array<{ value: AggregationType; label: string }> = [
  { value: 'sum', label: 'SUM (求和)' },
  { value: 'avg', label: 'AVG (平均值)' },
  { value: 'count', label: 'COUNT (计数)' },
  { value: 'count_distinct', label: 'COUNT DISTINCT (去重计数)' },
  { value: 'min', label: 'MIN (最小值)' },
  { value: 'max', label: 'MAX (最大值)' },
  { value: 'first', label: 'FIRST (首个)' },
  { value: 'last', label: 'LAST (末个)' },
  { value: 'median', label: 'MEDIAN (中位数)' },
  { value: 'stddev', label: 'STDDEV (标准差)' },
];

// 日期粒度选项
const DATE_GRANULARITY_OPTIONS: Array<{ value: DateGranularity; label: string }> = [
  { value: 'year', label: '年' },
  { value: 'quarter', label: '季度' },
  { value: 'month', label: '月' },
  { value: 'week', label: '周' },
  { value: 'day', label: '日' },
  { value: 'hour', label: '时' },
  { value: 'minute', label: '分' },
];

// 排序方向选项
const SORT_OPTIONS = [
  { value: 'none', label: '不排序' },
  { value: 'asc', label: '升序' },
  { value: 'desc', label: '降序' },
];

// 根据图表类型定义数据槽位配置
interface DataSlotConfig {
  id: string;
  label: string;
  type: 'dimension' | 'measure';
  required: boolean;
  multiple: boolean;
  description?: string;
}

// 获取图表类型对应的数据槽位
function getDataSlots(chartType: ChartType): DataSlotConfig[] {
  switch (chartType) {
    case 'bar':
    case 'bar_stacked':
    case 'bar_horizontal':
    case 'stacked_bar':
    case 'grouped_bar':
    case 'line':
    case 'line_smooth':
    case 'area':
    case 'area_stacked':
    case 'stacked_area':
      return [
        { id: 'dimension', label: '维度 (X轴)', type: 'dimension', required: true, multiple: false, description: '分类或时间字段' },
        { id: 'series', label: '系列 (分组)', type: 'dimension', required: false, multiple: false, description: '可选的分组字段' },
        { id: 'measures', label: '度量 (Y轴)', type: 'measure', required: true, multiple: true, description: '数值字段' },
      ];

    case 'pie':
    case 'donut':
      return [
        { id: 'category', label: '分类', type: 'dimension', required: true, multiple: false, description: '分类字段' },
        { id: 'value', label: '数值', type: 'measure', required: true, multiple: false, description: '数值字段' },
      ];

    case 'scatter':
    case 'bubble':
      return [
        { id: 'category', label: '分类 (可选)', type: 'dimension', required: false, multiple: false, description: '分组字段' },
        { id: 'xAxis', label: 'X轴', type: 'measure', required: true, multiple: false, description: 'X轴数值' },
        { id: 'yAxis', label: 'Y轴', type: 'measure', required: true, multiple: false, description: 'Y轴数值' },
        { id: 'size', label: '大小 (可选)', type: 'measure', required: false, multiple: false, description: '气泡大小' },
      ];

    case 'heatmap':
      return [
        { id: 'xAxis', label: 'X轴', type: 'dimension', required: true, multiple: false, description: 'X轴分类' },
        { id: 'yAxis', label: 'Y轴', type: 'dimension', required: true, multiple: false, description: 'Y轴分类' },
        { id: 'value', label: '值', type: 'measure', required: true, multiple: false, description: '热力值' },
      ];

    case 'radar':
      return [
        { id: 'dimension', label: '维度', type: 'dimension', required: true, multiple: false, description: '分类字段' },
        { id: 'measures', label: '指标', type: 'measure', required: true, multiple: true, description: '多个指标字段' },
      ];

    case 'funnel':
      return [
        { id: 'stage', label: '阶段', type: 'dimension', required: true, multiple: false, description: '漏斗阶段' },
        { id: 'value', label: '数值', type: 'measure', required: true, multiple: false, description: '阶段数值' },
      ];

    case 'treemap':
    case 'sunburst':
      return [
        { id: 'hierarchy', label: '层级', type: 'dimension', required: true, multiple: true, description: '层级字段' },
        { id: 'size', label: '大小', type: 'measure', required: true, multiple: false, description: '面积大小' },
      ];

    case 'sankey':
      return [
        { id: 'source', label: '源', type: 'dimension', required: true, multiple: false, description: '流出节点' },
        { id: 'target', label: '目标', type: 'dimension', required: true, multiple: false, description: '流入节点' },
        { id: 'value', label: '流量', type: 'measure', required: true, multiple: false, description: '流量大小' },
      ];

    case 'gauge':
    case 'kpi':
    case 'sparkline':
      return [
        { id: 'value', label: '数值', type: 'measure', required: true, multiple: false, description: '显示数值' },
      ];

    case 'combo':
    case 'dual_axis':
      return [
        { id: 'dimension', label: '维度 (X轴)', type: 'dimension', required: true, multiple: false, description: '分类或时间字段' },
        { id: 'leftAxis', label: '左轴度量', type: 'measure', required: true, multiple: true, description: '左Y轴数值' },
        { id: 'rightAxis', label: '右轴度量', type: 'measure', required: false, multiple: true, description: '右Y轴数值' },
      ];

    case 'table':
    case 'pivot_table':
      return [
        { id: 'dimensions', label: '维度', type: 'dimension', required: false, multiple: true, description: '分组字段' },
        { id: 'measures', label: '度量', type: 'measure', required: false, multiple: true, description: '数值字段' },
      ];

    default:
      // 默认配置：维度 + 度量
      return [
        { id: 'dimension', label: '维度', type: 'dimension', required: true, multiple: false },
        { id: 'measures', label: '度量', type: 'measure', required: true, multiple: true },
      ];
  }
}

// 字段项数据结构
interface FieldItemData {
  id: string;
  fieldId: string;
  fieldName: string;
  alias?: string;
  aggregation?: AggregationType;
  dateGranularity?: DateGranularity;
  sortOrder?: 'asc' | 'desc' | 'none';
  format?: string;
}

// 外部字段定义（兼容 ChartEditor 的 DataField 类型）
interface ExternalDataField {
  id: string;
  name: string;
  type: 'dimension' | 'measure';
  dataType: 'string' | 'number' | 'date' | 'boolean';
  description?: string;
}

// Props 接口 - 支持两种回调模式
export interface ChartDataMapperProps {
  /** 图表类型 */
  chartType: ChartType;
  /** 数据集 ID（独立模式使用） */
  datasetId?: string;
  /** 维度映射配置 */
  dimensions?: DimensionMapping[];
  /** 度量映射配置 */
  measures?: MeasureMapping[];
  /**
   * 变更回调 - 支持两种签名:
   * 1. 新接口：(config: { datasetId, dimensions, measures }) => void
   * 2. 兼容接口：(dimensions, measures) => void
   */
  onChange?:
    | ((config: { datasetId: string; dimensions: DimensionMapping[]; measures: MeasureMapping[] }) => void)
    | ((dimensions: DimensionMapping[], measures: MeasureMapping[]) => void);
  /** 外部提供的字段列表（受控模式使用） */
  availableFields?: ExternalDataField[];
  /** 是否禁用 */
  disabled?: boolean;
  /** 是否只读（等同于 disabled，用于兼容） */
  readOnly?: boolean;
}

// 可排序字段项组件
interface SortableFieldItemProps {
  item: FieldItemData;
  slotType: 'dimension' | 'measure';
  onRemove: () => void;
  onUpdate: (updates: Partial<FieldItemData>) => void;
  disabled?: boolean;
  showDateGranularity?: boolean;
}

const SortableFieldItem: React.FC<SortableFieldItemProps> = ({
  item,
  slotType,
  onRemove,
  onUpdate,
  disabled = false,
  showDateGranularity = false,
}) => {
  const {
    attributes,
    listeners,
    setNodeRef,
    transform,
    transition,
    isDragging,
  } = useSortable({ id: item.id, disabled });

  const style: React.CSSProperties = {
    transform: CSS.Transform.toString(transform),
    transition,
    opacity: isDragging ? 0.5 : 1,
  };

  return (
    <div
      ref={setNodeRef}
      style={style}
      {...attributes}
    >
      <Box
        padding="xs"
        margin={{ bottom: 'xs' }}
      >
        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            gap: 8,
            padding: '8px 12px',
            backgroundColor: '#f4f4f4',
            borderRadius: 4,
            border: '1px solid #d5dbdb',
          }}
        >
          {/* 拖拽手柄 */}
          {!disabled && (
            <div
              {...listeners}
              style={{ cursor: 'grab', color: '#687078' }}
            >
              <Icon name="drag-indicator" />
            </div>
          )}

          {/* 字段名称 */}
          <div style={{ flex: 1 }}>
            <Box fontWeight="bold">{item.fieldName}</Box>
            {item.alias && item.alias !== item.fieldName && (
              <Box fontSize="body-s" color="text-status-inactive">
                {item.alias}
              </Box>
            )}
          </div>

          {/* 度量字段的聚合函数选择 */}
          {slotType === 'measure' && (
            <Select
              selectedOption={
                AGGREGATION_OPTIONS.find((o) => o.value === item.aggregation) || null
              }
              onChange={(e) => onUpdate({ aggregation: e.detail.selectedOption.value as AggregationType })}
              options={AGGREGATION_OPTIONS.map((o) => ({ value: o.value, label: o.label }))}
              disabled={disabled}
              expandToViewport
            />
          )}

          {/* 日期字段的粒度选择 */}
          {slotType === 'dimension' && showDateGranularity && (
            <Select
              selectedOption={
                DATE_GRANULARITY_OPTIONS.find((o) => o.value === item.dateGranularity) || null
              }
              onChange={(e) => onUpdate({ dateGranularity: e.detail.selectedOption.value as DateGranularity })}
              options={DATE_GRANULARITY_OPTIONS.map((o) => ({ value: o.value, label: o.label }))}
              disabled={disabled}
              placeholder="粒度"
              expandToViewport
            />
          )}

          {/* 排序选择 */}
          <Select
            selectedOption={
              SORT_OPTIONS.find((o) => o.value === (item.sortOrder || 'none')) || null
            }
            onChange={(e) => onUpdate({ sortOrder: e.detail.selectedOption.value as 'asc' | 'desc' | 'none' })}
            options={SORT_OPTIONS.map((o) => ({ value: o.value, label: o.label }))}
            disabled={disabled}
            expandToViewport
          />

          {/* 删除按钮 */}
          {!disabled && (
            <Button
              variant="icon"
              iconName="close"
              onClick={onRemove}
              ariaLabel="移除字段"
            />
          )}
        </div>
      </Box>
    </div>
  );
};

// 内部字段格式
interface InternalField {
  id: string;
  name: string;
  displayName: string;
  fieldType: 'dimension' | 'measure' | 'attribute';
  dataType: string;
  aggregation?: AggregationType;
}

// 数据槽位组件
interface DataSlotProps {
  slot: DataSlotConfig;
  items: FieldItemData[];
  availableFields: InternalField[];
  onAddField: (fieldId: string) => void;
  onRemoveField: (itemId: string) => void;
  onUpdateField: (itemId: string, updates: Partial<FieldItemData>) => void;
  onReorderFields: (fromIndex: number, toIndex: number) => void;
  disabled?: boolean;
}

const DataSlot: React.FC<DataSlotProps> = ({
  slot,
  items,
  availableFields,
  onAddField,
  onRemoveField,
  onUpdateField,
  onReorderFields,
  disabled = false,
}) => {
  const [activeId, setActiveId] = useState<string | null>(null);

  const sensors = useSensors(
    useSensor(PointerSensor, {
      activationConstraint: { distance: 5 },
    }),
    useSensor(KeyboardSensor, {
      coordinateGetter: sortableKeyboardCoordinates,
    })
  );

  // 过滤可用字段：显示匹配类型且未被使用的字段
  const filteredFields = useMemo(() => {
    const usedFieldIds = items.map((item) => item.fieldId);
    return availableFields.filter((field) => {
      // 检查字段类型是否匹配
      const isTypeMatch = slot.type === 'dimension'
        ? field.fieldType === 'dimension' || field.fieldType === 'attribute'
        : field.fieldType === 'measure';
      // 检查是否已被使用
      const isUsed = usedFieldIds.includes(field.id);
      return isTypeMatch && !isUsed;
    });
  }, [availableFields, items, slot.type]);

  const handleDragStart = (event: DragStartEvent) => {
    setActiveId(String(event.active.id));
  };

  const handleDragEnd = (event: DragEndEvent) => {
    setActiveId(null);
    const { active, over } = event;
    if (over && active.id !== over.id) {
      const oldIndex = items.findIndex((item) => item.id === active.id);
      const newIndex = items.findIndex((item) => item.id === over.id);
      if (oldIndex !== -1 && newIndex !== -1) {
        onReorderFields(oldIndex, newIndex);
      }
    }
  };

  const activeItem = activeId ? items.find((item) => item.id === activeId) : null;

  // 检查是否可以添加更多字段
  const canAddMore = slot.multiple || items.length === 0;

  return (
    <FormField
      label={
        <SpaceBetween direction="horizontal" size="xs">
          <span>{slot.label}</span>
          {slot.required && <Badge color="red">必填</Badge>}
        </SpaceBetween>
      }
      description={slot.description}
    >
      <DndContext
        sensors={sensors}
        collisionDetection={closestCenter}
        onDragStart={handleDragStart}
        onDragEnd={handleDragEnd}
      >
        <SortableContext
          items={items.map((item) => item.id)}
          strategy={verticalListSortingStrategy}
        >
          <div style={{ minHeight: 60 }}>
            {items.length === 0 ? (
              <Box
                padding="s"
                textAlign="center"
                color="text-status-inactive"
              >
                <div
                  style={{
                    border: '2px dashed #d5dbdb',
                    borderRadius: 4,
                    padding: '16px 12px',
                  }}
                >
                  拖拽字段到此处或从下方选择
                </div>
              </Box>
            ) : (
              items.map((item) => (
                <SortableFieldItem
                  key={item.id}
                  item={item}
                  slotType={slot.type}
                  onRemove={() => onRemoveField(item.id)}
                  onUpdate={(updates) => onUpdateField(item.id, updates)}
                  disabled={disabled}
                  showDateGranularity={slot.type === 'dimension'}
                />
              ))
            )}
          </div>
        </SortableContext>

        <DragOverlay>
          {activeItem && (
            <div
              style={{
                padding: '8px 12px',
                backgroundColor: '#ffffff',
                border: '2px solid #0972d3',
                borderRadius: 4,
                boxShadow: '0 4px 8px rgba(0,0,0,0.1)',
              }}
            >
              <Box fontWeight="bold">{activeItem.fieldName}</Box>
            </div>
          )}
        </DragOverlay>
      </DndContext>

      {/* 添加字段按钮 */}
      {canAddMore && filteredFields.length > 0 && (
        <Box margin={{ top: 'xs' }}>
          <Select
            selectedOption={null}
            onChange={(e) => {
              if (e.detail.selectedOption.value) {
                onAddField(e.detail.selectedOption.value);
              }
            }}
            options={filteredFields.map((field) => ({
              value: field.id,
              label: field.displayName || field.name,
              description: `${field.dataType} - ${field.fieldType}`,
            }))}
            placeholder="添加字段..."
            disabled={disabled}
            expandToViewport
          />
        </Box>
      )}
    </FormField>
  );
};

/**
 * 图表数据映射器组件
 */
export const ChartDataMapper: React.FC<ChartDataMapperProps> = ({
  chartType,
  datasetId: initialDatasetId,
  dimensions: initialDimensions = [],
  measures: initialMeasures = [],
  onChange,
  availableFields: externalFields,
  disabled = false,
  readOnly = false,
}) => {
  // 合并 disabled 和 readOnly
  const isDisabled = disabled || readOnly;

  // 判断是否使用外部字段（受控模式）
  const isControlledMode = !!externalFields && externalFields.length > 0;

  // 状态管理
  const [selectedDatasetId, setSelectedDatasetId] = useState<string>(initialDatasetId || '');
  const [slotData, setSlotData] = useState<Record<string, FieldItemData[]>>({});

  // 获取数据集列表（仅独立模式使用）
  const { data: datasetsResponse, isLoading: isDatasetsLoading } = useDatasets(
    undefined,
    // 受控模式下不加载数据集
  );

  // 获取选中数据集的字段（仅独立模式使用）
  const { data: fieldsData, isLoading: isFieldsLoading } = useDatasetFields(
    selectedDatasetId,
    !!selectedDatasetId && !isControlledMode
  );

  // 数据集选项（仅独立模式使用）
  const datasetOptions: SelectProps.Options = useMemo(() => {
    if (isControlledMode || !datasetsResponse?.items) return [];
    return datasetsResponse.items.map((ds) => ({
      value: ds.id,
      label: ds.name,
      description: ds.description,
    }));
  }, [datasetsResponse, isControlledMode]);

  // 获取数据槽位配置
  const dataSlots = useMemo(() => getDataSlots(chartType), [chartType]);

  // 统一字段列表格式
  const internalFields: InternalField[] = useMemo(() => {
    if (isControlledMode && externalFields) {
      // 将外部字段转换为内部格式
      return externalFields.map((field) => ({
        id: field.id,
        name: field.name,
        displayName: field.name,
        fieldType: field.type,
        dataType: field.dataType,
        aggregation: field.type === 'measure' ? 'sum' as AggregationType : undefined,
      }));
    }
    // 使用 API 获取的字段
    if (fieldsData) {
      return fieldsData.map((field: FieldConfig) => ({
        id: field.id,
        name: field.name,
        displayName: field.displayName || field.name,
        fieldType: field.fieldType,
        dataType: field.dataType,
        aggregation: field.aggregation,
      }));
    }
    return [];
  }, [externalFields, fieldsData, isControlledMode]);

  // 初始化槽位数据
  useEffect(() => {
    if (internalFields.length > 0 && Object.keys(slotData).length === 0) {
      const initialSlotData: Record<string, FieldItemData[]> = {};

      // 初始化所有槽位
      dataSlots.forEach((slot) => {
        initialSlotData[slot.id] = [];
      });

      // 填充初始维度
      if (initialDimensions.length > 0) {
        const dimensionSlots = dataSlots.filter((s) => s.type === 'dimension');
        initialDimensions.forEach((dim, index) => {
          const field = internalFields.find((f) => f.id === dim.fieldId);
          if (field) {
            const targetSlot = dimensionSlots[Math.min(index, dimensionSlots.length - 1)];
            if (targetSlot) {
              initialSlotData[targetSlot.id].push({
                id: `dim-${dim.fieldId}-${Date.now()}-${index}`,
                fieldId: dim.fieldId,
                fieldName: field.displayName || field.name,
                alias: dim.alias,
                dateGranularity: dim.dateGranularity,
              });
            }
          }
        });
      }

      // 填充初始度量
      if (initialMeasures.length > 0) {
        const measureSlots = dataSlots.filter((s) => s.type === 'measure');
        initialMeasures.forEach((measure, index) => {
          const field = internalFields.find((f) => f.id === measure.fieldId);
          if (field) {
            const targetSlot = measureSlots[Math.min(index, measureSlots.length - 1)];
            if (targetSlot) {
              initialSlotData[targetSlot.id].push({
                id: `msr-${measure.fieldId}-${Date.now()}-${index}`,
                fieldId: measure.fieldId,
                fieldName: field.displayName || field.name,
                alias: measure.alias,
                aggregation: measure.aggregation,
              });
            }
          }
        });
      }

      setSlotData(initialSlotData);
    }
  }, [internalFields, dataSlots, initialDimensions, initialMeasures, slotData]);

  // 检测 onChange 回调类型（通过参数数量判断）
  const isNewCallbackStyle = useCallback((fn: ChartDataMapperProps['onChange']): fn is (config: { datasetId: string; dimensions: DimensionMapping[]; measures: MeasureMapping[] }) => void => {
    // 如果使用受控模式（外部字段），则使用旧回调格式
    if (isControlledMode) return false;
    // 否则使用新回调格式
    return true;
  }, [isControlledMode]);

  // 通知外部变化
  const notifyChange = useCallback(() => {
    if (!onChange) return;

    const dimensions: DimensionMapping[] = [];
    const measures: MeasureMapping[] = [];

    dataSlots.forEach((slot) => {
      const items = slotData[slot.id] || [];
      items.forEach((item) => {
        if (slot.type === 'dimension') {
          dimensions.push({
            fieldId: item.fieldId,
            alias: item.alias,
            dateGranularity: item.dateGranularity,
          });
        } else {
          measures.push({
            fieldId: item.fieldId,
            alias: item.alias,
            aggregation: item.aggregation || 'sum',
          });
        }
      });
    });

    // 根据回调类型调用
    if (isNewCallbackStyle(onChange)) {
      onChange({
        datasetId: selectedDatasetId,
        dimensions,
        measures,
      });
    } else {
      // 旧格式回调：(dimensions, measures) => void
      (onChange as (dimensions: DimensionMapping[], measures: MeasureMapping[]) => void)(dimensions, measures);
    }
  }, [dataSlots, slotData, selectedDatasetId, onChange, isNewCallbackStyle]);

  // 槽位数据变化时通知
  useEffect(() => {
    notifyChange();
  }, [slotData, selectedDatasetId, notifyChange]);

  // 处理数据集选择（仅独立模式）
  const handleDatasetChange = useCallback((event: { detail: SelectProps.ChangeDetail }) => {
    const newDatasetId = event.detail.selectedOption.value || '';
    setSelectedDatasetId(newDatasetId);
    // 清空所有槽位数据
    setSlotData({});
  }, []);

  // 添加字段到槽位
  const handleAddField = useCallback((slotId: string, fieldId: string) => {
    const field = internalFields.find((f) => f.id === fieldId);
    if (!field) return;

    const slot = dataSlots.find((s) => s.id === slotId);
    if (!slot) return;

    const newItem: FieldItemData = {
      id: `${slot.type}-${fieldId}-${Date.now()}`,
      fieldId,
      fieldName: field.displayName || field.name,
      aggregation: slot.type === 'measure' ? (field.aggregation || 'sum') : undefined,
      sortOrder: 'none',
    };

    setSlotData((prev) => ({
      ...prev,
      [slotId]: [...(prev[slotId] || []), newItem],
    }));
  }, [internalFields, dataSlots]);

  // 从槽位移除字段
  const handleRemoveField = useCallback((slotId: string, itemId: string) => {
    setSlotData((prev) => ({
      ...prev,
      [slotId]: (prev[slotId] || []).filter((item) => item.id !== itemId),
    }));
  }, []);

  // 更新槽位中的字段
  const handleUpdateField = useCallback((slotId: string, itemId: string, updates: Partial<FieldItemData>) => {
    setSlotData((prev) => ({
      ...prev,
      [slotId]: (prev[slotId] || []).map((item) =>
        item.id === itemId ? { ...item, ...updates } : item
      ),
    }));
  }, []);

  // 重新排序槽位中的字段
  const handleReorderFields = useCallback((slotId: string, fromIndex: number, toIndex: number) => {
    setSlotData((prev) => ({
      ...prev,
      [slotId]: arrayMove(prev[slotId] || [], fromIndex, toIndex),
    }));
  }, []);

  // 受控模式：直接显示字段映射
  if (isControlledMode) {
    return (
      <SpaceBetween direction="vertical" size="l">
        {/* 数据映射槽位 */}
        {internalFields.length > 0 && (
          <SpaceBetween direction="vertical" size="m">
            <Box variant="h3">数据映射</Box>

            {dataSlots.map((slot) => (
              <DataSlot
                key={slot.id}
                slot={slot}
                items={slotData[slot.id] || []}
                availableFields={internalFields}
                onAddField={(fieldId) => handleAddField(slot.id, fieldId)}
                onRemoveField={(itemId) => handleRemoveField(slot.id, itemId)}
                onUpdateField={(itemId, updates) => handleUpdateField(slot.id, itemId, updates)}
                onReorderFields={(from, to) => handleReorderFields(slot.id, from, to)}
                disabled={isDisabled}
              />
            ))}
          </SpaceBetween>
        )}

        {/* 无字段提示 */}
        {internalFields.length === 0 && (
          <StatusIndicator type="warning">
            没有可用字段，请先配置数据源
          </StatusIndicator>
        )}
      </SpaceBetween>
    );
  }

  // 独立模式：显示数据集选择 + 字段映射

  // 加载状态
  if (isDatasetsLoading) {
    return (
      <Box textAlign="center" padding="l">
        <Spinner size="large" />
        <Box margin={{ top: 's' }}>加载数据集...</Box>
      </Box>
    );
  }

  return (
    <SpaceBetween direction="vertical" size="l">
      {/* 数据集选择 */}
      <FormField label="数据集" description="选择图表的数据来源">
        <Select
          selectedOption={
            datasetOptions.find((opt) => opt.value === selectedDatasetId) || null
          }
          onChange={handleDatasetChange}
          options={datasetOptions}
          placeholder="选择数据集..."
          disabled={isDisabled}
          filteringType="auto"
          expandToViewport
        />
      </FormField>

      {/* 字段加载状态 */}
      {selectedDatasetId && isFieldsLoading && (
        <Box textAlign="center" padding="m">
          <Spinner />
          <Box margin={{ top: 'xs' }}>加载字段...</Box>
        </Box>
      )}

      {/* 数据映射槽位 */}
      {selectedDatasetId && !isFieldsLoading && internalFields.length > 0 && (
        <SpaceBetween direction="vertical" size="m">
          <Box variant="h3">数据映射</Box>

          {dataSlots.map((slot) => (
            <DataSlot
              key={slot.id}
              slot={slot}
              items={slotData[slot.id] || []}
              availableFields={internalFields}
              onAddField={(fieldId) => handleAddField(slot.id, fieldId)}
              onRemoveField={(itemId) => handleRemoveField(slot.id, itemId)}
              onUpdateField={(itemId, updates) => handleUpdateField(slot.id, itemId, updates)}
              onReorderFields={(from, to) => handleReorderFields(slot.id, from, to)}
              disabled={isDisabled}
            />
          ))}
        </SpaceBetween>
      )}

      {/* 无字段提示 */}
      {selectedDatasetId && !isFieldsLoading && internalFields.length === 0 && (
        <StatusIndicator type="warning">
          所选数据集没有可用字段，请先配置数据集字段
        </StatusIndicator>
      )}

      {/* 未选择数据集提示 */}
      {!selectedDatasetId && (
        <Box
          padding="l"
          textAlign="center"
          color="text-status-inactive"
        >
          <Icon name="folder" size="large" />
          <Box margin={{ top: 's' }}>请先选择数据集</Box>
        </Box>
      )}
    </SpaceBetween>
  );
};

export default ChartDataMapper;
