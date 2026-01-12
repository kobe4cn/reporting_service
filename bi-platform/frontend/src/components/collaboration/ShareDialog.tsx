/**
 * 分享对话框组件
 * 提供完整的资源分享功能，包括用户/组分享和公开链接
 */

import { useState, useCallback, useEffect } from 'react';
import {
  Modal,
  SpaceBetween,
  Box,
  Button,
  FormField,
  Tabs,
  Table,
  Header,
  Alert,
  Autosuggest,
  AutosuggestProps,
  Icon,
  Spinner,
  Badge,
  ColumnLayout,
} from '@cloudscape-design/components';
import type {
  ShareSettings,
  ShareItem,
  ShareableTarget,
  SharePermissionLevel,
  ShareableResourceType,
  CreateShareRequest,
  ShareLink as ShareLinkType,
  CreateShareLinkRequest,
} from '@/services/collaboration.service';
import SharePermissions from './SharePermissions';
import ShareLink from './ShareLink';

export interface ShareDialogProps {
  /** 是否显示对话框 */
  visible: boolean;
  /** 关闭对话框回调 */
  onDismiss: () => void;
  /** 资源类型 */
  resourceType: ShareableResourceType;
  /** 资源 ID */
  resourceId: string;
  /** 资源名称 */
  resourceName: string;
  /** 获取分享设置 */
  onLoadShareSettings: () => Promise<ShareSettings>;
  /** 搜索可分享目标 */
  onSearchTargets: (query: string) => Promise<ShareableTarget[]>;
  /** 创建分享 */
  onCreateShare: (data: CreateShareRequest) => Promise<ShareItem>;
  /** 更新分享 */
  onUpdateShare: (shareId: string, permission: SharePermissionLevel) => Promise<ShareItem>;
  /** 删除分享 */
  onDeleteShare: (shareId: string) => Promise<void>;
  /** 创建分享链接 */
  onCreateShareLink: (data: CreateShareLinkRequest) => Promise<ShareLinkType>;
  /** 更新分享链接 */
  onUpdateShareLink?: (linkId: string, data: Partial<CreateShareLinkRequest>) => Promise<ShareLinkType>;
  /** 禁用分享链接 */
  onDisableShareLink?: (linkId: string) => Promise<void>;
}

/**
 * 分享对话框组件
 * 提供用户/组分享和公开链接两种分享方式
 */
export default function ShareDialog({
  visible,
  onDismiss,
  resourceType,
  resourceId,
  resourceName,
  onLoadShareSettings,
  onSearchTargets,
  onCreateShare,
  onUpdateShare,
  onDeleteShare,
  onCreateShareLink,
  onUpdateShareLink,
  onDisableShareLink,
}: ShareDialogProps) {
  // 状态
  const [activeTab, setActiveTab] = useState('users');
  const [loading, setLoading] = useState(true);
  const [shareSettings, setShareSettings] = useState<ShareSettings | null>(null);
  const [error, setError] = useState<string | null>(null);

  // 搜索相关状态
  const [searchQuery, setSearchQuery] = useState('');
  const [searchResults, setSearchResults] = useState<ShareableTarget[]>([]);
  const [isSearching, setIsSearching] = useState(false);
  const [selectedTarget, setSelectedTarget] = useState<ShareableTarget | null>(null);
  const [newPermission, setNewPermission] = useState<SharePermissionLevel>('view');
  const [isAdding, setIsAdding] = useState(false);

  // 加载分享设置
  const loadSettings = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const settings = await onLoadShareSettings();
      setShareSettings(settings);
    } catch (err) {
      setError(err instanceof Error ? err.message : '加载分享设置失败');
    } finally {
      setLoading(false);
    }
  }, [onLoadShareSettings]);

  useEffect(() => {
    if (visible) {
      loadSettings();
    }
  }, [visible, loadSettings]);

  // 搜索用户/组
  const handleSearch = useCallback(
    async (query: string) => {
      if (query.length < 2) {
        setSearchResults([]);
        return;
      }

      setIsSearching(true);
      try {
        const results = await onSearchTargets(query);
        // 过滤掉已分享的目标
        const existingIds = new Set(shareSettings?.shares.map((s) => s.targetId) || []);
        setSearchResults(results.filter((r) => !existingIds.has(r.id)));
      } catch (err) {
        console.error('搜索失败:', err);
        setSearchResults([]);
      } finally {
        setIsSearching(false);
      }
    },
    [onSearchTargets, shareSettings]
  );

  // 添加分享
  const handleAddShare = useCallback(async () => {
    if (!selectedTarget) return;

    setIsAdding(true);
    setError(null);
    try {
      const newShare = await onCreateShare({
        resourceType,
        resourceId,
        targetType: selectedTarget.type,
        targetId: selectedTarget.id,
        permission: newPermission,
        notifyRecipient: true,
      });

      setShareSettings((prev) =>
        prev
          ? {
              ...prev,
              shares: [...prev.shares, newShare],
            }
          : null
      );
      setSelectedTarget(null);
      setSearchQuery('');
      setNewPermission('view');
    } catch (err) {
      setError(err instanceof Error ? err.message : '添加分享失败');
    } finally {
      setIsAdding(false);
    }
  }, [selectedTarget, newPermission, resourceType, resourceId, onCreateShare]);

  // 更新分享权限
  const handleUpdatePermission = useCallback(
    async (shareId: string, permission: SharePermissionLevel) => {
      setError(null);
      try {
        const updated = await onUpdateShare(shareId, permission);
        setShareSettings((prev) =>
          prev
            ? {
                ...prev,
                shares: prev.shares.map((s) => (s.id === shareId ? updated : s)),
              }
            : null
        );
      } catch (err) {
        setError(err instanceof Error ? err.message : '更新权限失败');
      }
    },
    [onUpdateShare]
  );

  // 删除分享
  const handleDeleteShare = useCallback(
    async (shareId: string) => {
      setError(null);
      try {
        await onDeleteShare(shareId);
        setShareSettings((prev) =>
          prev
            ? {
                ...prev,
                shares: prev.shares.filter((s) => s.id !== shareId),
              }
            : null
        );
      } catch (err) {
        setError(err instanceof Error ? err.message : '删除分享失败');
      }
    },
    [onDeleteShare]
  );

  // 处理分享链接创建
  const handleCreateLink = useCallback(
    async (data: Omit<CreateShareLinkRequest, 'resourceType' | 'resourceId'>) => {
      const link = await onCreateShareLink({
        ...data,
        resourceType,
        resourceId,
      });
      setShareSettings((prev) =>
        prev
          ? {
              ...prev,
              publicLink: link,
            }
          : null
      );
      return link;
    },
    [resourceType, resourceId, onCreateShareLink]
  );

  // 处理分享链接禁用
  const handleDisableLink = useCallback(
    async (linkId: string) => {
      if (onDisableShareLink) {
        await onDisableShareLink(linkId);
        setShareSettings((prev) =>
          prev
            ? {
                ...prev,
                publicLink: undefined,
              }
            : null
        );
      }
    },
    [onDisableShareLink]
  );

  // 搜索建议选项
  const searchOptions: AutosuggestProps.Option[] = searchResults.map((target) => ({
    value: target.id,
    label: target.name,
    description: target.email,
    labelTag: target.type === 'group' ? '组' : target.type === 'role' ? '角色' : undefined,
    iconName: target.type === 'user' ? 'user-profile' : target.type === 'group' ? 'group' : 'status-positive',
  }));

  // 资源类型显示名称
  const resourceTypeLabels: Record<ShareableResourceType, string> = {
    dashboard: '仪表板',
    report: '报表',
    dataset: '数据集',
    datasource: '数据源',
  };

  return (
    <Modal
      visible={visible}
      onDismiss={onDismiss}
      size="large"
      header={`分享 ${resourceTypeLabels[resourceType]}: ${resourceName}`}
      footer={
        <Box float="right">
          <Button variant="primary" onClick={onDismiss}>
            完成
          </Button>
        </Box>
      }
    >
      {loading ? (
        <Box textAlign="center" padding="xl">
          <Spinner size="large" />
          <Box margin={{ top: 's' }}>加载中...</Box>
        </Box>
      ) : (
        <SpaceBetween size="l">
          {error && (
            <Alert type="error" dismissible onDismiss={() => setError(null)}>
              {error}
            </Alert>
          )}

          <Tabs
            activeTabId={activeTab}
            onChange={({ detail }) => setActiveTab(detail.activeTabId)}
            tabs={[
              {
                id: 'users',
                label: '用户和组',
                content: (
                  <SpaceBetween size="l">
                    {/* 添加分享 */}
                    <SpaceBetween size="s">
                      <Box variant="h4">添加成员</Box>
                      <ColumnLayout columns={3}>
                        <FormField label="搜索用户或组">
                          <Autosuggest
                            value={searchQuery}
                            onChange={({ detail }) => {
                              setSearchQuery(detail.value);
                              handleSearch(detail.value);
                            }}
                            onSelect={({ detail }) => {
                              const target = searchResults.find(
                                (r) => r.id === detail.value
                              );
                              if (target) {
                                setSelectedTarget(target);
                                setSearchQuery(target.name);
                              }
                            }}
                            options={searchOptions}
                            placeholder="输入名称或邮箱搜索"
                            statusType={isSearching ? 'loading' : undefined}
                            loadingText="搜索中..."
                            empty="未找到匹配的用户或组"
                          />
                        </FormField>
                        <FormField label="权限">
                          <SharePermissions
                            value={newPermission}
                            onChange={setNewPermission}
                          />
                        </FormField>
                        <FormField label=" ">
                          <Button
                            onClick={handleAddShare}
                            disabled={!selectedTarget}
                            loading={isAdding}
                            iconName="add-plus"
                          >
                            添加
                          </Button>
                        </FormField>
                      </ColumnLayout>
                    </SpaceBetween>

                    {/* 已分享列表 */}
                    <Table
                      header={
                        <Header
                          counter={`(${shareSettings?.shares.length || 0})`}
                        >
                          已分享的成员
                        </Header>
                      }
                      items={shareSettings?.shares || []}
                      columnDefinitions={[
                        {
                          id: 'target',
                          header: '成员',
                          cell: (item) => (
                            <SpaceBetween direction="horizontal" size="xs">
                              <Icon
                                name={
                                  item.targetType === 'user'
                                    ? 'user-profile'
                                    : item.targetType === 'group'
                                    ? 'group'
                                    : 'status-positive'
                                }
                              />
                              <Box>
                                <Box>{item.targetName}</Box>
                                {item.targetEmail && (
                                  <Box variant="small" color="text-body-secondary">
                                    {item.targetEmail}
                                  </Box>
                                )}
                              </Box>
                              {item.targetType === 'group' && (
                                <Badge color="blue">组</Badge>
                              )}
                              {item.targetType === 'role' && (
                                <Badge color="green">角色</Badge>
                              )}
                            </SpaceBetween>
                          ),
                          width: 250,
                        },
                        {
                          id: 'permission',
                          header: '权限',
                          cell: (item) => (
                            <SharePermissions
                              value={item.permission}
                              onChange={(permission) =>
                                handleUpdatePermission(item.id, permission)
                              }
                              size="small"
                            />
                          ),
                          width: 150,
                        },
                        {
                          id: 'expiry',
                          header: '过期时间',
                          cell: (item) =>
                            item.expiresAt
                              ? new Date(item.expiresAt).toLocaleDateString('zh-CN')
                              : '永不过期',
                          width: 120,
                        },
                        {
                          id: 'actions',
                          header: '操作',
                          cell: (item) => (
                            <Button
                              variant="icon"
                              iconName="remove"
                              onClick={() => handleDeleteShare(item.id)}
                            />
                          ),
                          width: 80,
                        },
                      ]}
                      empty={
                        <Box textAlign="center" color="inherit">
                          <Box variant="p" color="inherit">
                            尚未分享给任何成员
                          </Box>
                          <Box variant="small" color="text-body-secondary">
                            搜索并添加用户或组来分享此{resourceTypeLabels[resourceType]}
                          </Box>
                        </Box>
                      }
                      sortingDisabled
                      variant="embedded"
                    />
                  </SpaceBetween>
                ),
              },
              {
                id: 'link',
                label: '公开链接',
                content: (
                  <ShareLink
                    resourceType={resourceType}
                    resourceId={resourceId}
                    existingLink={shareSettings?.publicLink}
                    onCreateLink={handleCreateLink}
                    onUpdateLink={onUpdateShareLink}
                    onDisableLink={handleDisableLink}
                  />
                ),
              },
            ]}
          />

          {/* 分享设置概览 */}
          {shareSettings && (
            <Box variant="small" color="text-body-secondary" textAlign="center">
              {shareSettings.allowReshare
                ? '被分享者可以继续分享此资源'
                : '被分享者无法继续分享此资源'}
              {shareSettings.inheritedFrom && (
                <>
                  {' | '}
                  部分权限继承自上级资源
                </>
              )}
            </Box>
          )}
        </SpaceBetween>
      )}
    </Modal>
  );
}

// 简化版分享按钮组件
export interface ShareButtonProps {
  resourceType: ShareableResourceType;
  resourceId: string;
  resourceName: string;
  shareCount?: number;
  onClick: () => void;
}

export function ShareButton({
  resourceType: _resourceType,
  resourceId: _resourceId,
  resourceName: _resourceName,
  shareCount = 0,
  onClick,
}: ShareButtonProps) {
  return (
    <Button onClick={onClick} iconName="share">
      分享
      {shareCount > 0 && <Badge color="blue">{shareCount}</Badge>}
    </Button>
  );
}
