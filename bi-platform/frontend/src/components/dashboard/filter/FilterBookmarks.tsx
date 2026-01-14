/**
 * 过滤器书签组件
 * 允许用户保存、加载和管理筛选器状态
 */

import React, { useState, useMemo } from 'react';
import {
  Box,
  Button,
  SpaceBetween,
  Modal,
  FormField,
  Input,
  Textarea,
  Table,
  ButtonDropdown,
  Badge,
  StatusIndicator,
  Alert,
  Toggle,
  Popover,
  Icon,
} from '@cloudscape-design/components';
import type { FilterValue } from '../../../types';

// 检查 FilterValue 是否有实际值
function hasFilterValue(value: FilterValue | undefined | null): boolean {
  if (!value) return false;
  return !!(
    value.selected ||
    (value.selectedMultiple && value.selectedMultiple.length > 0) ||
    value.dateRange ||
    value.searchText ||
    value.rangeValue
  );
}

// 将 FilterValue 转换为可显示的字符串
function filterValueToString(value: FilterValue): string {
  if (value.selected) return value.selected;
  if (value.selectedMultiple && value.selectedMultiple.length > 0) {
    return value.selectedMultiple.join(', ');
  }
  if (value.dateRange) {
    return `${value.dateRange.startDate} - ${value.dateRange.endDate}`;
  }
  if (value.searchText) return value.searchText;
  if (value.rangeValue) {
    return `${value.rangeValue.min} - ${value.rangeValue.max}`;
  }
  return '';
}

// 书签数据结构
export interface FilterBookmark {
  id: string;
  name: string;
  description?: string;
  filters: Record<string, FilterValue>;
  createdAt: string;
  updatedAt: string;
  isDefault?: boolean;
  isShared?: boolean;
  createdBy?: string;
  tags?: string[];
}

export interface FilterBookmarksProps {
  /** 当前筛选器状态 */
  currentFilters: Record<string, FilterValue>;
  /** 书签列表 */
  bookmarks: FilterBookmark[];
  /** 保存书签回调 */
  onSaveBookmark: (bookmark: Omit<FilterBookmark, 'id' | 'createdAt' | 'updatedAt'>) => Promise<void>;
  /** 应用书签回调 */
  onApplyBookmark: (bookmark: FilterBookmark) => void;
  /** 删除书签回调 */
  onDeleteBookmark: (id: string) => Promise<void>;
  /** 更新书签回调 */
  onUpdateBookmark?: (id: string, updates: Partial<FilterBookmark>) => Promise<void>;
  /** 设置默认书签回调 */
  onSetDefault?: (id: string | null) => void;
  /** 是否显示紧凑模式 */
  compact?: boolean;
  /** 是否加载中 */
  loading?: boolean;
}

export function FilterBookmarks({
  currentFilters,
  bookmarks,
  onSaveBookmark,
  onApplyBookmark,
  onDeleteBookmark,
  onUpdateBookmark,
  onSetDefault,
  compact = false,
  loading = false,
}: FilterBookmarksProps) {
  const [showSaveModal, setShowSaveModal] = useState(false);
  const [showManageModal, setShowManageModal] = useState(false);
  const [newBookmarkName, setNewBookmarkName] = useState('');
  const [newBookmarkDescription, setNewBookmarkDescription] = useState('');
  const [isShared, setIsShared] = useState(false);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  // 获取默认书签
  const defaultBookmark = useMemo(
    () => bookmarks.find(b => b.isDefault),
    [bookmarks]
  );

  // 获取当前筛选器状态的描述
  const getFilterSummary = (filters: Record<string, FilterValue>) => {
    const count = Object.keys(filters).filter(k => hasFilterValue(filters[k])).length;
    return count > 0 ? `${count} 个筛选条件` : '无筛选条件';
  };

  // 保存新书签
  const handleSave = async () => {
    if (!newBookmarkName.trim()) {
      setError('请输入书签名称');
      return;
    }

    setSaving(true);
    setError(null);

    try {
      await onSaveBookmark({
        name: newBookmarkName.trim(),
        description: newBookmarkDescription.trim() || undefined,
        filters: currentFilters,
        isShared,
      });
      setShowSaveModal(false);
      setNewBookmarkName('');
      setNewBookmarkDescription('');
      setIsShared(false);
    } catch (err) {
      setError('保存书签失败');
    } finally {
      setSaving(false);
    }
  };

  // 快速应用下拉菜单项
  const quickApplyItems = bookmarks.slice(0, 5).map(bookmark => ({
    id: bookmark.id,
    text: bookmark.name,
    description: bookmark.isDefault ? '(默认)' : undefined,
  }));

  // 紧凑模式
  if (compact) {
    return (
      <SpaceBetween direction="horizontal" size="xs">
        {/* 快速应用下拉 */}
        <ButtonDropdown
          items={[
            ...quickApplyItems,
            ...(bookmarks.length > 5 ? [{ id: 'more', text: '更多...' }] : []),
            { id: 'divider', text: '-' },
            { id: 'save', text: '保存当前筛选' },
            { id: 'manage', text: '管理书签' },
          ]}
          onItemClick={({ detail }) => {
            if (detail.id === 'save') {
              setShowSaveModal(true);
            } else if (detail.id === 'manage' || detail.id === 'more') {
              setShowManageModal(true);
            } else if (detail.id !== 'divider') {
              const bookmark = bookmarks.find(b => b.id === detail.id);
              if (bookmark) {
                onApplyBookmark(bookmark);
              }
            }
          }}
          disabled={loading}
        >
          <Icon name="star" /> 书签
        </ButtonDropdown>
      </SpaceBetween>
    );
  }

  return (
    <>
      <SpaceBetween size="s">
        {/* 当前状态和操作按钮 */}
        <SpaceBetween direction="horizontal" size="xs">
          <Button onClick={() => setShowSaveModal(true)} iconName="add-plus">
            保存书签
          </Button>
          <Button onClick={() => setShowManageModal(true)} variant="link">
            管理书签 ({bookmarks.length})
          </Button>
        </SpaceBetween>

        {/* 最近使用的书签 */}
        {bookmarks.length > 0 && (
          <Box>
            <Box variant="awsui-key-label" padding={{ bottom: 'xxs' }}>
              快速应用
            </Box>
            <SpaceBetween direction="horizontal" size="xxs">
              {bookmarks.slice(0, 4).map(bookmark => (
                <Button
                  key={bookmark.id}
                  variant="link"
                  onClick={() => onApplyBookmark(bookmark)}
                >
                  {bookmark.isDefault && <Icon name="star" />}
                  {bookmark.name}
                </Button>
              ))}
            </SpaceBetween>
          </Box>
        )}

        {/* 默认书签提示 */}
        {defaultBookmark && (
          <Alert type="info" dismissible>
            默认书签: {defaultBookmark.name}
            <Button
              variant="link"
              onClick={() => onApplyBookmark(defaultBookmark)}
            >
              应用
            </Button>
          </Alert>
        )}
      </SpaceBetween>

      {/* 保存书签模态框 */}
      <Modal
        visible={showSaveModal}
        onDismiss={() => setShowSaveModal(false)}
        header="保存筛选器书签"
        footer={
          <Box float="right">
            <SpaceBetween direction="horizontal" size="xs">
              <Button onClick={() => setShowSaveModal(false)}>取消</Button>
              <Button variant="primary" onClick={handleSave} loading={saving}>
                保存
              </Button>
            </SpaceBetween>
          </Box>
        }
      >
        <SpaceBetween size="m">
          {error && <Alert type="error">{error}</Alert>}

          <FormField label="书签名称" errorText={!newBookmarkName.trim() ? '' : undefined}>
            <Input
              value={newBookmarkName}
              onChange={({ detail }) => setNewBookmarkName(detail.value)}
              placeholder="输入书签名称"
            />
          </FormField>

          <FormField label="描述" description="可选">
            <Textarea
              value={newBookmarkDescription}
              onChange={({ detail }) => setNewBookmarkDescription(detail.value)}
              placeholder="输入书签描述"
              rows={2}
            />
          </FormField>

          <FormField label="当前筛选状态">
            <Box color="text-body-secondary">
              {getFilterSummary(currentFilters)}
            </Box>
            <Box padding={{ top: 'xxs' }}>
              {Object.entries(currentFilters).map(([key, value]) => (
                hasFilterValue(value) && (
                  <Badge key={key} color="grey">
                    {key}: {filterValueToString(value)}
                  </Badge>
                )
              ))}
            </Box>
          </FormField>

          <Toggle
            checked={isShared}
            onChange={({ detail }) => setIsShared(detail.checked)}
          >
            与他人共享此书签
          </Toggle>
        </SpaceBetween>
      </Modal>

      {/* 管理书签模态框 */}
      <Modal
        visible={showManageModal}
        onDismiss={() => setShowManageModal(false)}
        header="管理筛选器书签"
        size="large"
      >
        <BookmarkManager
          bookmarks={bookmarks}
          onApply={onApplyBookmark}
          onDelete={onDeleteBookmark}
          onUpdate={onUpdateBookmark}
          onSetDefault={onSetDefault}
        />
      </Modal>
    </>
  );
}

/**
 * 书签管理器子组件
 */
interface BookmarkManagerProps {
  bookmarks: FilterBookmark[];
  onApply: (bookmark: FilterBookmark) => void;
  onDelete: (id: string) => Promise<void>;
  onUpdate?: (id: string, updates: Partial<FilterBookmark>) => Promise<void>;
  onSetDefault?: (id: string | null) => void;
}

function BookmarkManager({
  bookmarks,
  onApply,
  onDelete,
  onUpdate,
  onSetDefault,
}: BookmarkManagerProps) {
  const [deletingId, setDeletingId] = useState<string | null>(null);

  const handleDelete = async (id: string) => {
    setDeletingId(id);
    try {
      await onDelete(id);
    } finally {
      setDeletingId(null);
    }
  };

  if (bookmarks.length === 0) {
    return (
      <Box textAlign="center" color="text-body-secondary" padding="l">
        暂无保存的书签
      </Box>
    );
  }

  return (
    <Table
      items={bookmarks}
      columnDefinitions={[
        {
          id: 'name',
          header: '名称',
          cell: (item) => (
            <SpaceBetween direction="horizontal" size="xxs">
              {item.isDefault && <Icon name="star" variant="warning" />}
              <Box fontWeight="bold">{item.name}</Box>
              {item.isShared && (
                <Badge color="blue">共享</Badge>
              )}
            </SpaceBetween>
          ),
        },
        {
          id: 'filters',
          header: '筛选条件',
          cell: (item) => {
            const count = Object.keys(item.filters).filter(k => hasFilterValue(item.filters[k])).length;
            return (
              <Popover
                content={
                  <SpaceBetween size="xxs">
                    {Object.entries(item.filters).map(([key, value]) => (
                      hasFilterValue(value) && (
                        <Box key={key}>
                          <strong>{key}:</strong> {filterValueToString(value)}
                        </Box>
                      )
                    ))}
                  </SpaceBetween>
                }
                header="筛选条件详情"
              >
                <Box color="text-body-secondary" variant="samp">
                  {count} 个条件
                </Box>
              </Popover>
            );
          },
        },
        {
          id: 'createdAt',
          header: '创建时间',
          cell: (item) => new Date(item.createdAt).toLocaleDateString(),
        },
        {
          id: 'actions',
          header: '操作',
          cell: (item) => (
            <SpaceBetween direction="horizontal" size="xxs">
              <Button variant="link" onClick={() => onApply(item)}>
                应用
              </Button>
              {onSetDefault && (
                <Button
                  variant="link"
                  onClick={() => onSetDefault(item.isDefault ? null : item.id)}
                >
                  {item.isDefault ? '取消默认' : '设为默认'}
                </Button>
              )}
              <Button
                variant="link"
                onClick={() => handleDelete(item.id)}
                loading={deletingId === item.id}
              >
                删除
              </Button>
            </SpaceBetween>
          ),
        },
      ]}
    />
  );
}

/**
 * 书签选择器（用于工具栏）
 */
export interface BookmarkSelectorProps {
  bookmarks: FilterBookmark[];
  onApply: (bookmark: FilterBookmark) => void;
  onSaveNew: () => void;
  disabled?: boolean;
}

export function BookmarkSelector({
  bookmarks,
  onApply,
  onSaveNew,
  disabled,
}: BookmarkSelectorProps) {
  if (bookmarks.length === 0) {
    return (
      <Button variant="link" onClick={onSaveNew} disabled={disabled}>
        保存筛选
      </Button>
    );
  }

  return (
    <ButtonDropdown
      items={[
        ...bookmarks.slice(0, 10).map(b => ({
          id: b.id,
          text: b.name,
          iconName: b.isDefault ? 'star' as const : undefined,
        })),
        { id: 'divider', text: '-' },
        { id: 'save-new', text: '保存当前筛选...' },
      ]}
      onItemClick={({ detail }) => {
        if (detail.id === 'save-new') {
          onSaveNew();
        } else if (detail.id !== 'divider') {
          const bookmark = bookmarks.find(b => b.id === detail.id);
          if (bookmark) {
            onApply(bookmark);
          }
        }
      }}
      disabled={disabled}
    >
      <Icon name="star" /> 书签
    </ButtonDropdown>
  );
}
