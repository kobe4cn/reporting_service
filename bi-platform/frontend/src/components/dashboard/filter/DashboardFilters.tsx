/**
 * 仪表板筛选器栏组件
 * 显示所有全局筛选器
 */

import React from 'react';
import { SpaceBetween, Box, Button } from '@cloudscape-design/components';
import type { DashboardFilter, FilterValue } from '@/types';
import { useDashboardStore, useUIStore } from '@/stores';
import { FilterDropdown } from './FilterDropdown';

export interface DashboardFiltersProps {
  filters: DashboardFilter[];
  onFilterChange?: (filterId: string, value: unknown) => void;
  onClearAll?: () => void;
}

/**
 * 仪表板筛选器栏组件
 */
export const DashboardFilters: React.FC<DashboardFiltersProps> = ({
  filters,
  onFilterChange,
  onClearAll,
}) => {
  const { resolvedTheme } = useUIStore();
  const { filterValues, setFilterValue, clearFilterValues } = useDashboardStore();

  // 处理筛选值变化
  const handleFilterChange = (filterId: string, value: unknown) => {
    setFilterValue(filterId, value);
    onFilterChange?.(filterId, value);
  };

  // 清除所有筛选
  const handleClearAll = () => {
    clearFilterValues();
    onClearAll?.();
  };

  // 检查是否有活动筛选
  const hasActiveFilters = Object.keys(filterValues).length > 0;

  if (filters.length === 0) {
    return null;
  }

  return (
    <div
      style={{
        padding: '12px 16px',
        backgroundColor: resolvedTheme === 'dark' ? '#0f1b2a' : '#ffffff',
        borderBottom: `1px solid ${resolvedTheme === 'dark' ? '#354150' : '#e9ebed'}`,
      }}
    >
      <div
        style={{
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'space-between',
          marginBottom: 12,
        }}
      >
        <Box fontSize="body-s" fontWeight="bold" color="text-body-secondary">
          筛选条件
        </Box>
        {hasActiveFilters && (
          <Button variant="link" onClick={handleClearAll}>
            清除全部
          </Button>
        )}
      </div>

      <div
        style={{
          display: 'flex',
          flexWrap: 'wrap',
          gap: 12,
        }}
      >
        {filters.map((filter) => (
          <div key={filter.id} style={{ minWidth: 180, maxWidth: 300 }}>
            <FilterDropdown
              filter={filter}
              value={filterValues[filter.id] as FilterValue | undefined}
              onChange={(value) => handleFilterChange(filter.id, value)}
            />
          </div>
        ))}
      </div>
    </div>
  );
};

export default DashboardFilters;
