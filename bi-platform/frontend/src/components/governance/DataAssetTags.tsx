/**
 * 数据资产标签管理组件
 * 支持标签展示、添加、删除和编辑
 */

import React, { useState, useMemo } from 'react';
import {
  Box,
  Button,
  FormField,
  Input,
  Modal,
  SpaceBetween,
  Badge,
  Select,
  Autosuggest,
  TokenGroup,
  Container,
  Header,
  Icon,
  Popover,
  Grid,
} from '@cloudscape-design/components';
import type { DataAssetTag, TagCategory } from '@/types';

export interface DataAssetTagsProps {
  tags: DataAssetTag[];
  availableTags?: DataAssetTag[];
  categories?: TagCategory[];
  editable?: boolean;
  onTagsChange?: (tagIds: string[]) => void;
  onCreateTag?: (tag: Omit<DataAssetTag, 'id'>) => Promise<DataAssetTag>;
  onTagClick?: (tagId: string) => void;
  loading?: boolean;
  maxDisplayCount?: number;
}

// 预定义颜色选项
const colorOptions = [
  { value: '#0972d3', label: '蓝色' },
  { value: '#037f0c', label: '绿色' },
  { value: '#d91515', label: '红色' },
  { value: '#8b5cf6', label: '紫色' },
  { value: '#f59e0b', label: '橙色' },
  { value: '#ec4899', label: '粉色' },
  { value: '#6b7280', label: '灰色' },
  { value: '#14b8a6', label: '青色' },
];

/**
 * 颜色选择器组件
 */
const ColorPicker: React.FC<{
  value: string;
  onChange: (color: string) => void;
}> = ({ value, onChange }) => (
  <SpaceBetween direction="horizontal" size="xs">
    {colorOptions.map((color) => (
      <div
        key={color.value}
        onClick={() => onChange(color.value)}
        style={{
          width: '24px',
          height: '24px',
          borderRadius: '4px',
          backgroundColor: color.value,
          border: value === color.value ? '2px solid #0972d3' : '2px solid transparent',
          cursor: 'pointer',
          transition: 'transform 0.1s',
        }}
        title={color.label}
        onMouseEnter={(e) => {
          e.currentTarget.style.transform = 'scale(1.1)';
        }}
        onMouseLeave={(e) => {
          e.currentTarget.style.transform = 'scale(1)';
        }}
      />
    ))}
  </SpaceBetween>
);

/**
 * 标签徽章组件
 */
const TagBadge: React.FC<{
  tag: DataAssetTag;
  removable?: boolean;
  onRemove?: () => void;
  onClick?: () => void;
}> = ({ tag, removable, onRemove, onClick }) => (
  <div
    onClick={onClick}
    style={{
      display: 'inline-flex',
      alignItems: 'center',
      gap: '4px',
      padding: '2px 8px',
      borderRadius: '4px',
      backgroundColor: `${tag.color}20`,
      border: `1px solid ${tag.color}`,
      cursor: onClick ? 'pointer' : 'default',
      transition: 'all 0.2s',
    }}
    onMouseEnter={(e) => {
      if (onClick) {
        e.currentTarget.style.backgroundColor = `${tag.color}30`;
      }
    }}
    onMouseLeave={(e) => {
      if (onClick) {
        e.currentTarget.style.backgroundColor = `${tag.color}20`;
      }
    }}
  >
    <span
      style={{
        width: '8px',
        height: '8px',
        borderRadius: '50%',
        backgroundColor: tag.color,
      }}
    />
    <span style={{ color: tag.color, fontSize: '12px', fontWeight: 500 }}>
      {tag.name}
    </span>
    {removable && (
      <button
        onClick={(e) => {
          e.stopPropagation();
          onRemove?.();
        }}
        style={{
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'center',
          width: '14px',
          height: '14px',
          padding: 0,
          border: 'none',
          borderRadius: '50%',
          backgroundColor: 'transparent',
          cursor: 'pointer',
          color: tag.color,
        }}
        title="移除标签"
      >
        <Icon name="close" size="small" />
      </button>
    )}
  </div>
);

/**
 * 数据资产标签管理组件
 */
export const DataAssetTags: React.FC<DataAssetTagsProps> = ({
  tags,
  availableTags = [],
  categories = [],
  editable = false,
  onTagsChange,
  onCreateTag,
  onTagClick,
  loading = false,
  maxDisplayCount = 5,
}) => {
  const [isAddModalOpen, setIsAddModalOpen] = useState(false);
  const [isCreateModalOpen, setIsCreateModalOpen] = useState(false);
  const [searchValue, setSearchValue] = useState('');
  const [newTag, setNewTag] = useState({
    name: '',
    color: colorOptions[0].value,
    description: '',
    category: '',
  });

  // 当前标签 ID 集合
  const currentTagIds = useMemo(() => new Set(tags.map((t) => t.id)), [tags]);

  // 可添加的标签（排除已有的）
  const addableTags = useMemo(
    () => availableTags.filter((t) => !currentTagIds.has(t.id)),
    [availableTags, currentTagIds]
  );

  // 搜索过滤后的标签
  const filteredTags = useMemo(() => {
    if (!searchValue) return addableTags;
    const lower = searchValue.toLowerCase();
    return addableTags.filter(
      (t) =>
        t.name.toLowerCase().includes(lower) ||
        t.description?.toLowerCase().includes(lower)
    );
  }, [addableTags, searchValue]);

  // 按分类分组的标签
  const groupedTags = useMemo(() => {
    const groups: Record<string, DataAssetTag[]> = {};
    filteredTags.forEach((tag) => {
      const category = tag.category || '未分类';
      if (!groups[category]) {
        groups[category] = [];
      }
      groups[category].push(tag);
    });
    return groups;
  }, [filteredTags]);

  // 添加标签
  const handleAddTag = (tagId: string) => {
    const newTagIds = [...Array.from(currentTagIds), tagId];
    onTagsChange?.(newTagIds);
  };

  // 移除标签
  const handleRemoveTag = (tagId: string) => {
    const newTagIds = Array.from(currentTagIds).filter((id) => id !== tagId);
    onTagsChange?.(newTagIds);
  };

  // 创建新标签
  const handleCreateTag = async () => {
    if (!newTag.name.trim() || !onCreateTag) return;

    try {
      const createdTag = await onCreateTag({
        name: newTag.name.trim(),
        color: newTag.color,
        description: newTag.description.trim() || undefined,
        category: newTag.category || undefined,
      });
      handleAddTag(createdTag.id);
      setIsCreateModalOpen(false);
      setNewTag({
        name: '',
        color: colorOptions[0].value,
        description: '',
        category: '',
      });
    } catch (error) {
      console.error('创建标签失败:', error);
    }
  };

  // 显示的标签和折叠的标签
  const displayTags = tags.slice(0, maxDisplayCount);
  const collapsedTags = tags.slice(maxDisplayCount);

  return (
    <SpaceBetween size="xs">
      {/* 标签列表 */}
      <Box>
        <SpaceBetween direction="horizontal" size="xs">
          {displayTags.map((tag) => (
            <TagBadge
              key={tag.id}
              tag={tag}
              removable={editable}
              onRemove={() => handleRemoveTag(tag.id)}
              onClick={() => onTagClick?.(tag.id)}
            />
          ))}

          {/* 折叠的标签 */}
          {collapsedTags.length > 0 && (
            <Popover
              dismissButton={false}
              position="bottom"
              size="medium"
              triggerType="custom"
              content={
                <SpaceBetween size="xxs">
                  {collapsedTags.map((tag) => (
                    <TagBadge
                      key={tag.id}
                      tag={tag}
                      removable={editable}
                      onRemove={() => handleRemoveTag(tag.id)}
                      onClick={() => onTagClick?.(tag.id)}
                    />
                  ))}
                </SpaceBetween>
              }
            >
              <Badge color="grey">+{collapsedTags.length}</Badge>
            </Popover>
          )}

          {/* 添加标签按钮 */}
          {editable && (
            <Button
              variant="inline-icon"
              iconName="add-plus"
              onClick={() => setIsAddModalOpen(true)}
              disabled={loading}
            />
          )}
        </SpaceBetween>
      </Box>

      {/* 空状态 */}
      {tags.length === 0 && !editable && (
        <Box color="text-body-secondary" fontSize="body-s">
          暂无标签
        </Box>
      )}

      {/* 添加标签模态框 */}
      <Modal
        visible={isAddModalOpen}
        onDismiss={() => {
          setIsAddModalOpen(false);
          setSearchValue('');
        }}
        header="添加标签"
        size="medium"
        footer={
          <Box float="right">
            <SpaceBetween direction="horizontal" size="xs">
              <Button
                variant="link"
                onClick={() => {
                  setIsAddModalOpen(false);
                  setIsCreateModalOpen(true);
                }}
              >
                创建新标签
              </Button>
              <Button onClick={() => setIsAddModalOpen(false)}>关闭</Button>
            </SpaceBetween>
          </Box>
        }
      >
        <SpaceBetween size="m">
          {/* 搜索框 */}
          <FormField label="搜索标签">
            <Autosuggest
              value={searchValue}
              onChange={({ detail }) => setSearchValue(detail.value)}
              placeholder="输入标签名称搜索..."
              options={filteredTags.slice(0, 10).map((t) => ({
                value: t.id,
                label: t.name,
                description: t.description,
              }))}
              onSelect={({ detail }) => {
                handleAddTag(detail.value);
                setSearchValue('');
              }}
              empty="未找到匹配的标签"
            />
          </FormField>

          {/* 分类标签列表 */}
          {Object.keys(groupedTags).length > 0 ? (
            <SpaceBetween size="m">
              {Object.entries(groupedTags).map(([category, categoryTags]) => (
                <Box key={category}>
                  <Box fontSize="body-s" color="text-body-secondary" padding={{ bottom: 'xs' }}>
                    {category}
                  </Box>
                  <SpaceBetween direction="horizontal" size="xs">
                    {categoryTags.map((tag) => (
                      <TagBadge
                        key={tag.id}
                        tag={tag}
                        onClick={() => {
                          handleAddTag(tag.id);
                        }}
                      />
                    ))}
                  </SpaceBetween>
                </Box>
              ))}
            </SpaceBetween>
          ) : (
            <Box textAlign="center" color="text-body-secondary" padding="l">
              {searchValue ? '未找到匹配的标签' : '暂无可用标签'}
            </Box>
          )}
        </SpaceBetween>
      </Modal>

      {/* 创建标签模态框 */}
      <Modal
        visible={isCreateModalOpen}
        onDismiss={() => setIsCreateModalOpen(false)}
        header="创建新标签"
        size="medium"
        footer={
          <Box float="right">
            <SpaceBetween direction="horizontal" size="xs">
              <Button onClick={() => setIsCreateModalOpen(false)}>取消</Button>
              <Button
                variant="primary"
                onClick={handleCreateTag}
                disabled={!newTag.name.trim()}
              >
                创建
              </Button>
            </SpaceBetween>
          </Box>
        }
      >
        <SpaceBetween size="l">
          <FormField label="标签名称" constraintText="必填">
            <Input
              value={newTag.name}
              onChange={({ detail }) =>
                setNewTag((prev) => ({ ...prev, name: detail.value }))
              }
              placeholder="输入标签名称"
            />
          </FormField>

          <FormField label="标签颜色">
            <ColorPicker
              value={newTag.color}
              onChange={(color) =>
                setNewTag((prev) => ({ ...prev, color }))
              }
            />
          </FormField>

          <FormField label="标签描述">
            <Input
              value={newTag.description}
              onChange={({ detail }) =>
                setNewTag((prev) => ({ ...prev, description: detail.value }))
              }
              placeholder="输入标签描述（可选）"
            />
          </FormField>

          <FormField label="所属分类">
            <Select
              selectedOption={
                newTag.category
                  ? {
                      value: newTag.category,
                      label:
                        categories.find((c) => c.id === newTag.category)?.name ||
                        newTag.category,
                    }
                  : null
              }
              onChange={({ detail }) =>
                setNewTag((prev) => ({
                  ...prev,
                  category: detail.selectedOption?.value || '',
                }))
              }
              options={categories.map((c) => ({
                value: c.id,
                label: c.name,
                description: c.description,
              }))}
              placeholder="选择分类（可选）"
            />
          </FormField>

          {/* 预览 */}
          <FormField label="预览">
            <TagBadge
              tag={{
                id: 'preview',
                name: newTag.name || '标签名称',
                color: newTag.color,
                description: newTag.description,
              }}
            />
          </FormField>
        </SpaceBetween>
      </Modal>
    </SpaceBetween>
  );
};

export default DataAssetTags;
