/**
 * 筛选器 Widget 组件
 * 渲染各种类型的筛选控件
 */

import React, { useState, useEffect } from 'react';
import {
  Select,
  Multiselect,
  DateRangePicker,
  Input,
  FormField,
} from '@cloudscape-design/components';
import type { WidgetLayout, FilterConfig, FilterValue } from '@/types';
import { useDashboardStore } from '@/stores';

export interface FilterWidgetProps {
  widget: WidgetLayout;
  width: number;
  height: number;
}

/**
 * 筛选器 Widget 组件
 */
export const FilterWidget: React.FC<FilterWidgetProps> = ({
  widget,
  height,
}) => {
  const config = widget.config as FilterConfig | undefined;
  const { filterValues, setFilterValue } = useDashboardStore();

  // 获取当前筛选值
  const currentValue = filterValues[widget.id] as FilterValue | undefined;

  // 本地状态用于日期选择器
  const [dateRange, setDateRange] = useState<{ startDate: string; endDate: string } | null>(
    currentValue?.dateRange || null
  );

  // 更新筛选值
  const handleFilterChange = (value: FilterValue) => {
    setFilterValue(widget.id, value);
  };

  // 选项列表（从配置或数据源获取）
  const options = config?.options?.map((opt) => ({
    label: opt.label || String(opt.value),
    value: String(opt.value),
  })) || [];

  // 计算内容区域高度（减去头部）
  const contentHeight = height - 48;

  // 根据筛选器类型渲染不同控件
  const renderFilterControl = () => {
    // 将 filterType 转换为字符串进行比较，兼容不同的类型定义
    const filterType = String(config?.filterType || 'dropdown');
    switch (filterType) {
      case 'select':
      case 'dropdown':
        return (
          <Select
            selectedOption={
              currentValue?.selected
                ? { label: currentValue.selected, value: currentValue.selected }
                : null
            }
            onChange={(e) =>
              handleFilterChange({ selected: e.detail.selectedOption?.value })
            }
            options={options}
            placeholder={config?.placeholder || '请选择...'}
            filteringType="auto"
          />
        );

      case 'multiselect':
      case 'multi_select':
        return (
          <Multiselect
            selectedOptions={
              currentValue?.selectedMultiple?.map((v) => ({
                label: v,
                value: v,
              })) || []
            }
            onChange={(e) =>
              handleFilterChange({
                selectedMultiple: e.detail.selectedOptions.map((o) => o.value || ''),
              })
            }
            options={options}
            placeholder={config?.placeholder || '请选择...'}
            filteringType="auto"
            tokenLimit={2}
          />
        );

      case 'dateRange':
      case 'date_range':
        return (
          <DateRangePicker
            isValidRange={() => ({ valid: true })}  // 添加必需的验证函数
            value={
              dateRange
                ? {
                    type: 'absolute',
                    startDate: dateRange.startDate,
                    endDate: dateRange.endDate,
                  }
                : null
            }
            onChange={(e) => {
              const newValue = e.detail.value;
              if (newValue && newValue.type === 'absolute') {
                const range = {
                  startDate: newValue.startDate,
                  endDate: newValue.endDate,
                };
                setDateRange(range);
                handleFilterChange({ dateRange: range });
              } else if (newValue && newValue.type === 'relative') {
                // 相对日期处理
                handleFilterChange({
                  dateRange: {
                    startDate: '',
                    endDate: '',
                    relative: newValue.amount + newValue.unit,
                  },
                });
              } else {
                setDateRange(null);
                handleFilterChange({ dateRange: undefined });
              }
            }}
            relativeOptions={[
              { key: 'previous-7-days', amount: 7, unit: 'day', type: 'relative' },
              { key: 'previous-30-days', amount: 30, unit: 'day', type: 'relative' },
              { key: 'previous-90-days', amount: 90, unit: 'day', type: 'relative' },
            ]}
            i18nStrings={{
              todayAriaLabel: '今天',
              nextMonthAriaLabel: '下个月',
              previousMonthAriaLabel: '上个月',
              customRelativeRangeDurationLabel: '持续时间',
              customRelativeRangeDurationPlaceholder: '输入持续时间',
              customRelativeRangeOptionLabel: '自定义范围',
              customRelativeRangeOptionDescription: '设置自定义范围',
              customRelativeRangeUnitLabel: '时间单位',
              formatRelativeRange: (e) => `过去 ${e.amount} ${e.unit === 'day' ? '天' : e.unit}`,
              formatUnit: (e, n) => (n === 1 ? e : e),
              relativeModeTitle: '相对范围',
              absoluteModeTitle: '绝对范围',
              relativeRangeSelectionHeading: '选择范围',
              startDateLabel: '开始日期',
              endDateLabel: '结束日期',
              startTimeLabel: '开始时间',
              endTimeLabel: '结束时间',
              clearButtonLabel: '清除',
              cancelButtonLabel: '取消',
              applyButtonLabel: '应用',
            }}
            placeholder={config?.placeholder || '选择日期范围'}
          />
        );

      case 'search':
        return (
          <Input
            value={currentValue?.searchText || ''}
            onChange={(e) => handleFilterChange({ searchText: e.detail.value })}
            placeholder={config?.placeholder || '搜索...'}
            type="search"
          />
        );

      default:
        return (
          <Select
            selectedOption={null}
            onChange={() => {}}
            options={options}
            placeholder="请配置筛选器类型"
            disabled
          />
        );
    }
  };

  return (
    <div
      style={{
        height: contentHeight,
        padding: '8px 12px',
        display: 'flex',
        alignItems: 'center',
      }}
    >
      <div style={{ flex: 1 }}>
        {config?.label ? (
          <FormField label={config.label}>
            {renderFilterControl()}
          </FormField>
        ) : (
          renderFilterControl()
        )}
      </div>
    </div>
  );
};

export default FilterWidget;
