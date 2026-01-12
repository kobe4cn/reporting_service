/**
 * 筛选器下拉组件
 * 渲染单个筛选器控件
 */

import React, { useState } from 'react';
import {
  Select,
  Multiselect,
  DateRangePicker,
  Input,
  FormField,
} from '@cloudscape-design/components';
import type { DashboardFilter, FilterValue } from '@/types';

export interface FilterDropdownProps {
  filter: DashboardFilter;
  value?: FilterValue;
  onChange: (value: FilterValue) => void;
}

/**
 * 筛选器下拉组件
 */
export const FilterDropdown: React.FC<FilterDropdownProps> = ({
  filter,
  value,
  onChange,
}) => {
  // 日期范围本地状态
  const [dateRange, setDateRange] = useState<{ startDate: string; endDate: string } | null>(
    value?.dateRange || null
  );

  // 选项列表
  const options = filter.options?.map((opt) => ({
    label: opt.label || String(opt.value),
    value: String(opt.value),
  })) || [];

  // 根据筛选器类型渲染控件
  const renderControl = () => {
    switch (filter.type) {
      case 'select':
        return (
          <Select
            selectedOption={
              value?.selected
                ? { label: value.selected, value: value.selected }
                : null
            }
            onChange={(e) =>
              onChange({ selected: e.detail.selectedOption?.value })
            }
            options={options}
            placeholder={filter.placeholder || '请选择...'}
            filteringType="auto"
          />
        );

      case 'multiselect':
        return (
          <Multiselect
            selectedOptions={
              value?.selectedMultiple?.map((v) => ({
                label: v,
                value: v,
              })) || []
            }
            onChange={(e) =>
              onChange({
                selectedMultiple: e.detail.selectedOptions.map((o) => o.value || ''),
              })
            }
            options={options}
            placeholder={filter.placeholder || '请选择...'}
            filteringType="auto"
            tokenLimit={2}
          />
        );

      case 'dateRange':
        return (
          <DateRangePicker
            isValidRange={() => ({ valid: true })}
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
                onChange({ dateRange: range });
              } else if (newValue && newValue.type === 'relative') {
                onChange({
                  dateRange: {
                    startDate: '',
                    endDate: '',
                    relative: newValue.amount + newValue.unit,
                  },
                });
              } else {
                setDateRange(null);
                onChange({ dateRange: undefined });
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
            placeholder={filter.placeholder || '选择日期范围'}
          />
        );

      case 'search':
        return (
          <Input
            value={value?.searchText || ''}
            onChange={(e) => onChange({ searchText: e.detail.value })}
            placeholder={filter.placeholder || '搜索...'}
            type="search"
          />
        );

      default:
        return (
          <Select
            selectedOption={null}
            onChange={() => {}}
            options={[]}
            placeholder="未知筛选器类型"
            disabled
          />
        );
    }
  };

  return (
    <FormField label={filter.label || filter.field}>
      {renderControl()}
    </FormField>
  );
};

export default FilterDropdown;
