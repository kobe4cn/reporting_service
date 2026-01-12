/**
 * 数据资产高级搜索组件
 * 支持关键词搜索和多维度筛选
 */

import React, { useState, useCallback } from 'react';
import {
  Box,
  Button,
  FormField,
  Input,
  Select,
  Multiselect,
  SpaceBetween,
  ExpandableSection,
  Slider,
  DateRangePicker,
  Container,
  Header,
  Grid,
  Badge,
  Icon,
  TokenGroup,
} from '@cloudscape-design/components';
import type {
  DataAssetSearchFilters,
  DataAssetType,
  DataAssetStatus,
  DataClassification,
  UpdateFrequency,
  DataAssetTag,
  DataAssetOwner,
} from '@/types';

export interface DataAssetSearchProps {
  onSearch: (keyword: string, filters: DataAssetSearchFilters) => void;
  onReset?: () => void;
  tags?: DataAssetTag[];
  owners?: DataAssetOwner[];
  datasources?: Array<{ id: string; name: string }>;
  initialKeyword?: string;
  initialFilters?: DataAssetSearchFilters;
  loading?: boolean;
  showAdvanced?: boolean;
}

// 资产类型选项
const assetTypeOptions: Array<{ value: DataAssetType; label: string }> = [
  { value: 'table', label: '表' },
  { value: 'column', label: '列' },
  { value: 'dataset', label: '数据集' },
  { value: 'dashboard', label: '仪表板' },
  { value: 'report', label: '报表' },
];

// 资产状态选项
const statusOptions: Array<{ value: DataAssetStatus; label: string }> = [
  { value: 'active', label: '活跃' },
  { value: 'deprecated', label: '已废弃' },
  { value: 'draft', label: '草稿' },
  { value: 'archived', label: '已归档' },
];

// 分类级别选项
const classificationOptions: Array<{ value: DataClassification; label: string }> = [
  { value: 'public', label: '公开' },
  { value: 'internal', label: '内部' },
  { value: 'confidential', label: '机密' },
  { value: 'restricted', label: '限制' },
];

// 更新频率选项
const frequencyOptions: Array<{ value: UpdateFrequency; label: string }> = [
  { value: 'realtime', label: '实时' },
  { value: 'hourly', label: '每小时' },
  { value: 'daily', label: '每天' },
  { value: 'weekly', label: '每周' },
  { value: 'monthly', label: '每月' },
  { value: 'quarterly', label: '每季度' },
  { value: 'yearly', label: '每年' },
  { value: 'manual', label: '手动' },
];

/**
 * 数据资产高级搜索组件
 */
export const DataAssetSearch: React.FC<DataAssetSearchProps> = ({
  onSearch,
  onReset,
  tags = [],
  owners = [],
  datasources = [],
  initialKeyword = '',
  initialFilters = {},
  loading = false,
  showAdvanced = true,
}) => {
  const [keyword, setKeyword] = useState(initialKeyword);
  const [filters, setFilters] = useState<DataAssetSearchFilters>(initialFilters);
  const [isAdvancedOpen, setIsAdvancedOpen] = useState(false);

  // 计算已应用的筛选条件数量
  const getActiveFilterCount = useCallback(() => {
    let count = 0;
    if (filters.types?.length) count++;
    if (filters.statuses?.length) count++;
    if (filters.classifications?.length) count++;
    if (filters.tagIds?.length) count++;
    if (filters.ownerIds?.length) count++;
    if (filters.datasourceIds?.length) count++;
    if (filters.qualityScoreMin !== undefined || filters.qualityScoreMax !== undefined) count++;
    if (filters.updateFrequencies?.length) count++;
    if (filters.createdAfter || filters.createdBefore) count++;
    if (filters.updatedAfter || filters.updatedBefore) count++;
    return count;
  }, [filters]);

  // 更新筛选条件
  const updateFilter = <K extends keyof DataAssetSearchFilters>(
    key: K,
    value: DataAssetSearchFilters[K]
  ) => {
    setFilters((prev) => ({
      ...prev,
      [key]: value,
    }));
  };

  // 执行搜索
  const handleSearch = () => {
    onSearch(keyword, filters);
  };

  // 重置搜索
  const handleReset = () => {
    setKeyword('');
    setFilters({});
    onReset?.();
  };

  // 移除单个筛选条件
  const removeFilter = (key: keyof DataAssetSearchFilters) => {
    setFilters((prev) => {
      const newFilters = { ...prev };
      delete newFilters[key];
      return newFilters;
    });
  };

  // 获取已应用筛选条件的标签
  const getFilterTokens = () => {
    const tokens: Array<{ label: string; dismissLabel: string; key: keyof DataAssetSearchFilters }> = [];

    if (filters.types?.length) {
      const labels = filters.types.map(
        (t) => assetTypeOptions.find((o) => o.value === t)?.label || t
      );
      tokens.push({
        label: `类型: ${labels.join(', ')}`,
        dismissLabel: '移除类型筛选',
        key: 'types',
      });
    }

    if (filters.statuses?.length) {
      const labels = filters.statuses.map(
        (s) => statusOptions.find((o) => o.value === s)?.label || s
      );
      tokens.push({
        label: `状态: ${labels.join(', ')}`,
        dismissLabel: '移除状态筛选',
        key: 'statuses',
      });
    }

    if (filters.classifications?.length) {
      const labels = filters.classifications.map(
        (c) => classificationOptions.find((o) => o.value === c)?.label || c
      );
      tokens.push({
        label: `分类: ${labels.join(', ')}`,
        dismissLabel: '移除分类筛选',
        key: 'classifications',
      });
    }

    if (filters.tagIds?.length) {
      const tagLabels = filters.tagIds.map(
        (id) => tags.find((t) => t.id === id)?.name || id
      );
      tokens.push({
        label: `标签: ${tagLabels.join(', ')}`,
        dismissLabel: '移除标签筛选',
        key: 'tagIds',
      });
    }

    if (filters.ownerIds?.length) {
      const ownerLabels = filters.ownerIds.map(
        (id) => owners.find((o) => o.id === id)?.name || id
      );
      tokens.push({
        label: `所有者: ${ownerLabels.join(', ')}`,
        dismissLabel: '移除所有者筛选',
        key: 'ownerIds',
      });
    }

    if (filters.qualityScoreMin !== undefined || filters.qualityScoreMax !== undefined) {
      tokens.push({
        label: `质量分: ${filters.qualityScoreMin ?? 0} - ${filters.qualityScoreMax ?? 100}`,
        dismissLabel: '移除质量分筛选',
        key: 'qualityScoreMin',
      });
    }

    return tokens;
  };

  const activeFilterCount = getActiveFilterCount();

  return (
    <SpaceBetween size="m">
      {/* 主搜索栏 */}
      <Container>
        <SpaceBetween size="m">
          <Grid
            gridDefinition={[
              { colspan: { default: 12, s: 8 } },
              { colspan: { default: 12, s: 4 } },
            ]}
          >
            {/* 关键词搜索 */}
            <FormField label="搜索关键词">
              <Input
                value={keyword}
                onChange={({ detail }) => setKeyword(detail.value)}
                placeholder="输入资产名称、描述或路径..."
                type="search"
                onKeyDown={({ detail }) => {
                  if (detail.key === 'Enter') {
                    handleSearch();
                  }
                }}
              />
            </FormField>

            {/* 快捷资产类型筛选 */}
            <FormField label="资产类型">
              <Multiselect
                selectedOptions={
                  filters.types?.map((t) => ({
                    value: t,
                    label: assetTypeOptions.find((o) => o.value === t)?.label || t,
                  })) || []
                }
                onChange={({ detail }) => {
                  updateFilter(
                    'types',
                    detail.selectedOptions.map((o) => o.value as DataAssetType)
                  );
                }}
                options={assetTypeOptions.map((o) => ({ value: o.value, label: o.label }))}
                placeholder="选择资产类型"
                hideTokens
              />
            </FormField>
          </Grid>

          {/* 搜索按钮 */}
          <Box>
            <SpaceBetween direction="horizontal" size="s">
              <Button
                variant="primary"
                onClick={handleSearch}
                loading={loading}
                iconName="search"
              >
                搜索
              </Button>
              <Button onClick={handleReset} disabled={loading}>
                重置
              </Button>
              {showAdvanced && (
                <Button
                  variant="link"
                  onClick={() => setIsAdvancedOpen(!isAdvancedOpen)}
                  iconName={isAdvancedOpen ? 'angle-up' : 'angle-down'}
                  iconAlign="right"
                >
                  高级筛选
                  {activeFilterCount > 0 && (
                    <Badge color="blue">{activeFilterCount}</Badge>
                  )}
                </Button>
              )}
            </SpaceBetween>
          </Box>

          {/* 已应用筛选条件标签 */}
          {activeFilterCount > 0 && (
            <TokenGroup
              items={getFilterTokens()}
              onDismiss={({ detail }) => {
                removeFilter(detail.itemIndex as any);
              }}
              i18nStrings={{
                limitShowFewer: '收起',
                limitShowMore: '展开更多',
              }}
            />
          )}
        </SpaceBetween>
      </Container>

      {/* 高级筛选面板 */}
      {showAdvanced && isAdvancedOpen && (
        <Container
          header={
            <Header variant="h3">
              <Icon name="filter" /> 高级筛选
            </Header>
          }
        >
          <SpaceBetween size="l">
            <Grid
              gridDefinition={[
                { colspan: { default: 12, s: 6, m: 4 } },
                { colspan: { default: 12, s: 6, m: 4 } },
                { colspan: { default: 12, s: 6, m: 4 } },
                { colspan: { default: 12, s: 6, m: 4 } },
                { colspan: { default: 12, s: 6, m: 4 } },
                { colspan: { default: 12, s: 6, m: 4 } },
              ]}
            >
              {/* 状态筛选 */}
              <FormField label="资产状态">
                <Multiselect
                  selectedOptions={
                    filters.statuses?.map((s) => ({
                      value: s,
                      label: statusOptions.find((o) => o.value === s)?.label || s,
                    })) || []
                  }
                  onChange={({ detail }) => {
                    updateFilter(
                      'statuses',
                      detail.selectedOptions.map((o) => o.value as DataAssetStatus)
                    );
                  }}
                  options={statusOptions.map((o) => ({ value: o.value, label: o.label }))}
                  placeholder="选择状态"
                />
              </FormField>

              {/* 分类级别筛选 */}
              <FormField label="数据分类">
                <Multiselect
                  selectedOptions={
                    filters.classifications?.map((c) => ({
                      value: c,
                      label: classificationOptions.find((o) => o.value === c)?.label || c,
                    })) || []
                  }
                  onChange={({ detail }) => {
                    updateFilter(
                      'classifications',
                      detail.selectedOptions.map((o) => o.value as DataClassification)
                    );
                  }}
                  options={classificationOptions.map((o) => ({ value: o.value, label: o.label }))}
                  placeholder="选择分类"
                />
              </FormField>

              {/* 更新频率筛选 */}
              <FormField label="更新频率">
                <Multiselect
                  selectedOptions={
                    filters.updateFrequencies?.map((f) => ({
                      value: f,
                      label: frequencyOptions.find((o) => o.value === f)?.label || f,
                    })) || []
                  }
                  onChange={({ detail }) => {
                    updateFilter(
                      'updateFrequencies',
                      detail.selectedOptions.map((o) => o.value as UpdateFrequency)
                    );
                  }}
                  options={frequencyOptions.map((o) => ({ value: o.value, label: o.label }))}
                  placeholder="选择频率"
                />
              </FormField>

              {/* 标签筛选 */}
              <FormField label="标签">
                <Multiselect
                  selectedOptions={
                    filters.tagIds?.map((id) => ({
                      value: id,
                      label: tags.find((t) => t.id === id)?.name || id,
                    })) || []
                  }
                  onChange={({ detail }) => {
                    updateFilter(
                      'tagIds',
                      detail.selectedOptions.map((o) => o.value!)
                    );
                  }}
                  options={tags.map((t) => ({
                    value: t.id,
                    label: t.name,
                    description: t.description,
                  }))}
                  placeholder="选择标签"
                  filteringType="auto"
                />
              </FormField>

              {/* 所有者筛选 */}
              <FormField label="所有者">
                <Multiselect
                  selectedOptions={
                    filters.ownerIds?.map((id) => ({
                      value: id,
                      label: owners.find((o) => o.id === id)?.name || id,
                    })) || []
                  }
                  onChange={({ detail }) => {
                    updateFilter(
                      'ownerIds',
                      detail.selectedOptions.map((o) => o.value!)
                    );
                  }}
                  options={owners.map((o) => ({
                    value: o.id,
                    label: o.name,
                    description: o.department,
                  }))}
                  placeholder="选择所有者"
                  filteringType="auto"
                />
              </FormField>

              {/* 数据源筛选 */}
              <FormField label="数据源">
                <Multiselect
                  selectedOptions={
                    filters.datasourceIds?.map((id) => ({
                      value: id,
                      label: datasources.find((d) => d.id === id)?.name || id,
                    })) || []
                  }
                  onChange={({ detail }) => {
                    updateFilter(
                      'datasourceIds',
                      detail.selectedOptions.map((o) => o.value!)
                    );
                  }}
                  options={datasources.map((d) => ({
                    value: d.id,
                    label: d.name,
                  }))}
                  placeholder="选择数据源"
                  filteringType="auto"
                />
              </FormField>
            </Grid>

            {/* 质量评分范围 */}
            <FormField label="质量评分范围" stretch>
              <Box padding={{ horizontal: 'm' }}>
                <Slider
                  value={filters.qualityScoreMax || 100}
                  min={0}
                  max={100}
                  step={5}
                  onChange={({ detail }) => {
                    updateFilter('qualityScoreMax', detail.value);
                  }}
                  valueFormatter={(value) => `${filters.qualityScoreMin || 0} - ${value}%`}
                />
              </Box>
            </FormField>

            {/* 时间范围 */}
            <Grid
              gridDefinition={[
                { colspan: { default: 12, s: 6 } },
                { colspan: { default: 12, s: 6 } },
              ]}
            >
              <FormField label="创建时间">
                <DateRangePicker
                  isValidRange={() => ({ valid: true })}
                  value={
                    filters.createdAfter || filters.createdBefore
                      ? {
                          type: 'absolute',
                          startDate: filters.createdAfter || '',
                          endDate: filters.createdBefore || '',
                        }
                      : null
                  }
                  onChange={({ detail }) => {
                    if (detail.value?.type === 'absolute') {
                      updateFilter('createdAfter', detail.value.startDate);
                      updateFilter('createdBefore', detail.value.endDate);
                    } else {
                      updateFilter('createdAfter', undefined);
                      updateFilter('createdBefore', undefined);
                    }
                  }}
                  placeholder="选择创建时间范围"
                  i18nStrings={{
                    todayAriaLabel: '今天',
                    nextMonthAriaLabel: '下个月',
                    previousMonthAriaLabel: '上个月',
                    customRelativeRangeDurationLabel: '持续时间',
                    customRelativeRangeDurationPlaceholder: '输入持续时间',
                    customRelativeRangeOptionLabel: '自定义范围',
                    customRelativeRangeOptionDescription: '在过去设置自定义范围',
                    customRelativeRangeUnitLabel: '时间单位',
                    formatRelativeRange: (e) => `过去 ${e.amount} ${e.unit}`,
                    formatUnit: (e, n) => (n === 1 ? e : `${e}s`),
                    dateTimeConstraintText: '',
                    relativeModeTitle: '相对时间',
                    absoluteModeTitle: '绝对时间',
                    relativeRangeSelectionHeading: '选择范围',
                    startDateLabel: '开始日期',
                    endDateLabel: '结束日期',
                    startTimeLabel: '开始时间',
                    endTimeLabel: '结束时间',
                    clearButtonLabel: '清除',
                    cancelButtonLabel: '取消',
                    applyButtonLabel: '应用',
                  }}
                  relativeOptions={[
                    { key: 'previous-7-days', amount: 7, unit: 'day', type: 'relative' },
                    { key: 'previous-30-days', amount: 30, unit: 'day', type: 'relative' },
                    { key: 'previous-90-days', amount: 90, unit: 'day', type: 'relative' },
                  ]}
                />
              </FormField>

              <FormField label="更新时间">
                <DateRangePicker
                  isValidRange={() => ({ valid: true })}
                  value={
                    filters.updatedAfter || filters.updatedBefore
                      ? {
                          type: 'absolute',
                          startDate: filters.updatedAfter || '',
                          endDate: filters.updatedBefore || '',
                        }
                      : null
                  }
                  onChange={({ detail }) => {
                    if (detail.value?.type === 'absolute') {
                      updateFilter('updatedAfter', detail.value.startDate);
                      updateFilter('updatedBefore', detail.value.endDate);
                    } else {
                      updateFilter('updatedAfter', undefined);
                      updateFilter('updatedBefore', undefined);
                    }
                  }}
                  placeholder="选择更新时间范围"
                  i18nStrings={{
                    todayAriaLabel: '今天',
                    nextMonthAriaLabel: '下个月',
                    previousMonthAriaLabel: '上个月',
                    customRelativeRangeDurationLabel: '持续时间',
                    customRelativeRangeDurationPlaceholder: '输入持续时间',
                    customRelativeRangeOptionLabel: '自定义范围',
                    customRelativeRangeOptionDescription: '在过去设置自定义范围',
                    customRelativeRangeUnitLabel: '时间单位',
                    formatRelativeRange: (e) => `过去 ${e.amount} ${e.unit}`,
                    formatUnit: (e, n) => (n === 1 ? e : `${e}s`),
                    dateTimeConstraintText: '',
                    relativeModeTitle: '相对时间',
                    absoluteModeTitle: '绝对时间',
                    relativeRangeSelectionHeading: '选择范围',
                    startDateLabel: '开始日期',
                    endDateLabel: '结束日期',
                    startTimeLabel: '开始时间',
                    endTimeLabel: '结束时间',
                    clearButtonLabel: '清除',
                    cancelButtonLabel: '取消',
                    applyButtonLabel: '应用',
                  }}
                  relativeOptions={[
                    { key: 'previous-7-days', amount: 7, unit: 'day', type: 'relative' },
                    { key: 'previous-30-days', amount: 30, unit: 'day', type: 'relative' },
                    { key: 'previous-90-days', amount: 90, unit: 'day', type: 'relative' },
                  ]}
                />
              </FormField>
            </Grid>
          </SpaceBetween>
        </Container>
      )}
    </SpaceBetween>
  );
};

export default DataAssetSearch;
