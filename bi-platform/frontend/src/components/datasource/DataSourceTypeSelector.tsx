/**
 * 数据源类型选择器组件
 * 网格展示所有支持的数据源类型，按类别分组显示
 */

import React, { useMemo } from 'react';
import {
  Box,
  Cards,
  Container,
  Header,
  Icon,
  SpaceBetween,
  Badge,
} from '@cloudscape-design/components';
import type {
  DataSourceType,
  DataSourceCategory,
  DataSourceTypeInfo,
} from '@/types';
import { getDataSourceTypeInfo } from '@/types';

// ============================================================================
// 类型定义
// ============================================================================

export interface DataSourceTypeSelectorProps {
  /** 当前选中的数据源类型 */
  selectedType?: DataSourceType;
  /** 类型选择回调 */
  onSelect: (type: DataSourceType) => void;
  /** 禁用的类型列表 */
  disabledTypes?: DataSourceType[];
}

interface CategoryInfo {
  category: DataSourceCategory;
  label: string;
  description: string;
  icon: string;
}

// ============================================================================
// 常量定义
// ============================================================================

// 所有支持的数据源类型
const ALL_DATA_SOURCE_TYPES: DataSourceType[] = [
  // 数据库
  'postgresql',
  'mysql',
  'sqlserver',
  'oracle',
  'sqlite',
  // 数据仓库
  'bigquery',
  'snowflake',
  'redshift',
  'databricks',
  'clickhouse',
  // 文件
  'csv',
  'excel',
  'json',
  'parquet',
  // API
  'rest_api',
  'graphql',
  // 流
  'kafka',
  'kinesis',
];

// 类别信息
const CATEGORY_INFO: Record<DataSourceCategory, CategoryInfo> = {
  database: {
    category: 'database',
    label: '数据库',
    description: '关系型数据库连接',
    icon: 'database',
  },
  warehouse: {
    category: 'warehouse',
    label: '数据仓库',
    description: '云数据仓库和分析引擎',
    icon: 'storage',
  },
  file: {
    category: 'file',
    label: '文件',
    description: '文件数据源',
    icon: 'file',
  },
  api: {
    category: 'api',
    label: 'API',
    description: 'RESTful 和 GraphQL API',
    icon: 'share',
  },
  stream: {
    category: 'stream',
    label: '流数据',
    description: '实时流数据源',
    icon: 'notification',
  },
};

// 类别顺序
const CATEGORY_ORDER: DataSourceCategory[] = [
  'database',
  'warehouse',
  'file',
  'api',
  'stream',
];

// 数据源图标映射（用于展示，因为 Cloudscape 没有所有品牌图标）
const DATA_SOURCE_ICONS: Partial<Record<DataSourceType, string>> = {
  postgresql: 'status-positive',
  mysql: 'status-positive',
  sqlserver: 'status-positive',
  oracle: 'status-positive',
  sqlite: 'status-positive',
  bigquery: 'status-info',
  snowflake: 'status-info',
  redshift: 'status-info',
  databricks: 'status-info',
  clickhouse: 'status-info',
  csv: 'file',
  excel: 'file',
  json: 'file',
  parquet: 'file',
  rest_api: 'share',
  graphql: 'share',
  kafka: 'notification',
  kinesis: 'notification',
};

// ============================================================================
// 组件实现
// ============================================================================

export default function DataSourceTypeSelector({
  selectedType,
  onSelect,
  disabledTypes = [],
}: DataSourceTypeSelectorProps) {
  // 按类别分组的数据源类型
  const groupedTypes = useMemo(() => {
    const groups: Record<DataSourceCategory, DataSourceTypeInfo[]> = {
      database: [],
      warehouse: [],
      file: [],
      api: [],
      stream: [],
    };

    ALL_DATA_SOURCE_TYPES.forEach((type) => {
      const info = getDataSourceTypeInfo(type);
      groups[info.category].push(info);
    });

    return groups;
  }, []);

  // 渲染单个数据源类型卡片
  const renderTypeCard = (typeInfo: DataSourceTypeInfo) => {
    const isSelected = selectedType === typeInfo.type;
    const isDisabled = disabledTypes.includes(typeInfo.type);
    const iconName = DATA_SOURCE_ICONS[typeInfo.type] || 'status-info';

    return (
      <div
        key={typeInfo.type}
        onClick={() => !isDisabled && onSelect(typeInfo.type)}
        style={{
          padding: '16px',
          border: `2px solid ${isSelected ? '#0972d3' : '#d1d5db'}`,
          borderRadius: '8px',
          cursor: isDisabled ? 'not-allowed' : 'pointer',
          backgroundColor: isDisabled
            ? '#f3f4f6'
            : isSelected
              ? '#eff6ff'
              : '#ffffff',
          opacity: isDisabled ? 0.6 : 1,
          transition: 'all 0.2s ease',
          minWidth: '140px',
        }}
        className="datasource-type-card"
      >
        <SpaceBetween size="xs">
          <Box textAlign="center">
            <Icon
              name={iconName as any}
              size="big"
              variant={isSelected ? 'link' : 'normal'}
            />
          </Box>
          <Box textAlign="center">
            <Box fontWeight="bold" fontSize="body-m">
              {typeInfo.name}
            </Box>
            <Box color="text-body-secondary" fontSize="body-s">
              {typeInfo.description}
            </Box>
          </Box>
          {typeInfo.defaultPort && (
            <Box textAlign="center">
              <Badge color="grey">端口 {typeInfo.defaultPort}</Badge>
            </Box>
          )}
        </SpaceBetween>
      </div>
    );
  };

  // 渲染类别分组
  const renderCategory = (category: DataSourceCategory) => {
    const categoryInfo = CATEGORY_INFO[category];
    const types = groupedTypes[category];

    if (types.length === 0) return null;

    return (
      <Container
        key={category}
        header={
          <Header
            variant="h3"
            description={categoryInfo.description}
          >
            <SpaceBetween direction="horizontal" size="xs">
              <Icon name={categoryInfo.icon as any} />
              <span>{categoryInfo.label}</span>
              <Badge color="grey">{types.length}</Badge>
            </SpaceBetween>
          </Header>
        }
      >
        <div
          style={{
            display: 'grid',
            gridTemplateColumns: 'repeat(auto-fill, minmax(160px, 1fr))',
            gap: '12px',
          }}
        >
          {types.map(renderTypeCard)}
        </div>
      </Container>
    );
  };

  return (
    <SpaceBetween size="l">
      {CATEGORY_ORDER.map(renderCategory)}

      {/* 悬停样式 */}
      <style>{`
        .datasource-type-card:hover:not([style*="not-allowed"]) {
          border-color: #0972d3 !important;
          box-shadow: 0 2px 8px rgba(0, 0, 0, 0.1);
        }
      `}</style>
    </SpaceBetween>
  );
}

export { DataSourceTypeSelector };
