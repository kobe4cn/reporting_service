/**
 * 数据资产卡片组件
 * 以卡片形式展示数据资产摘要信息
 */

import React from 'react';
import {
  Box,
  Badge,
  SpaceBetween,
  Link,
  Icon,
  Popover,
  StatusIndicator,
} from '@cloudscape-design/components';
import type { DataAssetSummary, DataAssetType, DataClassification } from '@/types';

export interface DataAssetCardProps {
  asset: DataAssetSummary;
  onClick?: (asset: DataAssetSummary) => void;
  onTagClick?: (tagId: string) => void;
  showLineageLink?: boolean;
  selected?: boolean;
}

/**
 * 获取资产类型图标
 */
const getAssetTypeIcon = (type: DataAssetType): React.ReactNode => {
  const iconMap: Record<DataAssetType, string> = {
    table: 'view-horizontal',
    column: 'status-pending',
    dataset: 'folder',
    dashboard: 'multiscreen',
    report: 'file',
  };
  return <Icon name={iconMap[type] as any} />;
};

/**
 * 获取资产类型中文名称
 */
const getAssetTypeName = (type: DataAssetType): string => {
  const nameMap: Record<DataAssetType, string> = {
    table: '表',
    column: '列',
    dataset: '数据集',
    dashboard: '仪表板',
    report: '报表',
  };
  return nameMap[type];
};

/**
 * 获取分类级别颜色
 */
const getClassificationColor = (
  classification: DataClassification
): 'blue' | 'green' | 'red' | 'grey' => {
  const colorMap: Record<DataClassification, 'blue' | 'green' | 'red' | 'grey'> = {
    public: 'green',
    internal: 'blue',
    confidential: 'red',
    restricted: 'red',
  };
  return colorMap[classification];
};

/**
 * 获取分类级别中文名称
 */
const getClassificationName = (classification: DataClassification): string => {
  const nameMap: Record<DataClassification, string> = {
    public: '公开',
    internal: '内部',
    confidential: '机密',
    restricted: '限制',
  };
  return nameMap[classification];
};

/**
 * 获取质量评分状态
 */
const getQualityStatus = (
  score: number
): { type: 'success' | 'warning' | 'error'; label: string } => {
  if (score >= 80) {
    return { type: 'success', label: '良好' };
  } else if (score >= 60) {
    return { type: 'warning', label: '一般' };
  }
  return { type: 'error', label: '较差' };
};

/**
 * 数据资产卡片组件
 */
export const DataAssetCard: React.FC<DataAssetCardProps> = ({
  asset,
  onClick,
  onTagClick,
  showLineageLink = true,
  selected = false,
}) => {
  const qualityStatus = getQualityStatus(asset.qualityScore);

  const handleClick = () => {
    onClick?.(asset);
  };

  const handleTagClick = (e: React.MouseEvent, tagId: string) => {
    e.stopPropagation();
    onTagClick?.(tagId);
  };

  return (
    <div
      onClick={handleClick}
      style={{
        padding: '16px',
        border: `2px solid ${selected ? '#0972d3' : '#e9ebed'}`,
        borderRadius: '8px',
        backgroundColor: selected ? '#f4f8ff' : '#ffffff',
        cursor: onClick ? 'pointer' : 'default',
        transition: 'all 0.2s ease',
      }}
      onMouseEnter={(e) => {
        if (!selected) {
          e.currentTarget.style.borderColor = '#b6d4f8';
          e.currentTarget.style.backgroundColor = '#fafafa';
        }
      }}
      onMouseLeave={(e) => {
        if (!selected) {
          e.currentTarget.style.borderColor = '#e9ebed';
          e.currentTarget.style.backgroundColor = '#ffffff';
        }
      }}
    >
      <SpaceBetween size="s">
        {/* 头部: 类型和分类 */}
        <Box>
          <SpaceBetween direction="horizontal" size="xs">
            <Badge color="blue">
              <SpaceBetween direction="horizontal" size="xxs">
                {getAssetTypeIcon(asset.type)}
                <span>{getAssetTypeName(asset.type)}</span>
              </SpaceBetween>
            </Badge>
            <Badge color={getClassificationColor(asset.classification)}>
              {getClassificationName(asset.classification)}
            </Badge>
          </SpaceBetween>
        </Box>

        {/* 资产名称 */}
        <Box>
          <Link
            href={`/governance/assets/${asset.id}`}
            fontSize="heading-m"
            onFollow={(e) => {
              if (onClick) {
                e.preventDefault();
                handleClick();
              }
            }}
          >
            {asset.displayName || asset.name}
          </Link>
          <Box color="text-body-secondary" fontSize="body-s">
            {asset.path}
          </Box>
        </Box>

        {/* 描述 */}
        {asset.description && (
          <Box color="text-body-secondary" fontSize="body-s">
            <div
              style={{
                overflow: 'hidden',
                textOverflow: 'ellipsis',
                display: '-webkit-box',
                WebkitLineClamp: 2,
                WebkitBoxOrient: 'vertical',
              }}
            >
              {asset.description}
            </div>
          </Box>
        )}

        {/* 标签 */}
        {asset.tags && asset.tags.length > 0 && (
          <Box>
            <SpaceBetween direction="horizontal" size="xxs">
              {asset.tags.slice(0, 3).map((tag) => (
                <span
                  key={tag.id}
                  onClick={(e) => handleTagClick(e, tag.id)}
                  style={{ cursor: 'pointer' }}
                >
                  <Badge color="grey">
                    {tag.name}
                  </Badge>
                </span>
              ))}
              {asset.tags.length > 3 && (
                <Popover
                  dismissButton={false}
                  position="top"
                  size="small"
                  triggerType="text"
                  content={
                    <SpaceBetween size="xxs">
                      {asset.tags.slice(3).map((tag) => (
                        <Badge key={tag.id} color="grey">
                          {tag.name}
                        </Badge>
                      ))}
                    </SpaceBetween>
                  }
                >
                  <Badge color="grey">+{asset.tags.length - 3}</Badge>
                </Popover>
              )}
            </SpaceBetween>
          </Box>
        )}

        {/* 底部信息 */}
        <Box>
          <SpaceBetween direction="horizontal" size="l">
            {/* 质量评分 */}
            <Popover
              dismissButton={false}
              position="top"
              size="small"
              triggerType="text"
              content={`数据质量评分: ${asset.qualityScore}%`}
            >
              <StatusIndicator type={qualityStatus.type}>
                质量 {asset.qualityScore}%
              </StatusIndicator>
            </Popover>

            {/* 所有者 */}
            <Box fontSize="body-s" color="text-body-secondary">
              <Icon name="user-profile" /> {asset.owner.name}
            </Box>

            {/* 更新时间 */}
            <Box fontSize="body-s" color="text-body-secondary">
              <Icon name="calendar" /> {new Date(asset.lastUpdated).toLocaleDateString('zh-CN')}
            </Box>

            {/* 血缘链接 */}
            {showLineageLink && (
              <Link
                href={`/governance/assets/${asset.id}?tab=lineage`}
                fontSize="body-s"
                onFollow={(e) => e.stopPropagation()}
              >
                <Icon name="share" /> 血缘
              </Link>
            )}
          </SpaceBetween>
        </Box>
      </SpaceBetween>
    </div>
  );
};

export default DataAssetCard;
