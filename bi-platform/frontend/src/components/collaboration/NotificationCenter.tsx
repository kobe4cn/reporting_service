/**
 * 通知中心组件
 * 提供完整的通知管理功能
 */

import { useState, useCallback, useEffect } from 'react';
import {
  SpaceBetween,
  Box,
  Button,
  Header,
  Tabs,
  Spinner,
  Alert,
  Pagination,
  Toggle,
  Select,
  SelectProps,
  FormField,
  Container,
  ColumnLayout,
  Modal,
} from '@cloudscape-design/components';
import NotificationItem, {
  NotificationItemSkeleton,
  EmptyNotifications,
} from './NotificationItem';
import type {
  Notification,
  NotificationType,
  NotificationPriority,
  NotificationStats,
  NotificationPreferences,
  CollaborationMessage,
} from '@/services/collaboration.service';

export interface NotificationCenterProps {
  /** 通知列表 */
  notifications: Notification[];
  /** 通知统计 */
  stats: NotificationStats;
  /** 加载状态 */
  loading?: boolean;
  /** 错误信息 */
  error?: string | null;
  /** 当前页码 */
  currentPage: number;
  /** 总页数 */
  totalPages: number;
  /** 标记已读 */
  onMarkAsRead: (id: string) => Promise<void>;
  /** 批量标记已读 */
  onMarkAllAsRead: () => Promise<void>;
  /** 删除通知 */
  onDelete: (id: string) => Promise<void>;
  /** 批量删除 */
  onDeleteAll: (ids: string[]) => Promise<void>;
  /** 点击通知 */
  onNotificationClick?: (notification: Notification) => void;
  /** 执行操作 */
  onAction?: (notificationId: string, actionId: string) => void;
  /** 翻页 */
  onPageChange: (page: number) => void;
  /** 筛选变更 */
  onFilterChange: (filters: NotificationFilters) => void;
  /** 订阅实时通知 */
  onSubscribe?: (handler: (msg: CollaborationMessage) => void) => () => void;
  /** 通知偏好设置 */
  preferences?: NotificationPreferences;
  /** 更新偏好设置 */
  onUpdatePreferences?: (preferences: Partial<NotificationPreferences>) => Promise<void>;
}

// 通知筛选条件
export interface NotificationFilters {
  isRead?: boolean;
  types?: NotificationType[];
  priority?: NotificationPriority[];
}

// 通知类型选项
const NOTIFICATION_TYPE_OPTIONS: SelectProps.Option[] = [
  { value: 'all', label: '全部类型' },
  { value: 'share_received', label: '收到分享' },
  { value: 'comment_added', label: '新评论' },
  { value: 'comment_mention', label: '被提及' },
  { value: 'alert_triggered', label: '告警' },
  { value: 'report_ready', label: '报表就绪' },
  { value: 'system_announcement', label: '系统公告' },
];

/**
 * 通知中心组件
 */
export default function NotificationCenter({
  notifications,
  stats,
  loading = false,
  error = null,
  currentPage,
  totalPages,
  onMarkAsRead,
  onMarkAllAsRead,
  onDelete,
  onDeleteAll: _onDeleteAll,
  onNotificationClick,
  onAction,
  onPageChange,
  onFilterChange,
  onSubscribe,
  preferences,
  onUpdatePreferences,
}: NotificationCenterProps) {
  const [activeTab, setActiveTab] = useState('all');
  const [selectedType, setSelectedType] = useState<string>('all');
  const [isMarkingAllRead, setIsMarkingAllRead] = useState(false);
  const [showSettings, setShowSettings] = useState(false);

  // 订阅实时通知
  useEffect(() => {
    if (!onSubscribe) return;

    const unsubscribe = onSubscribe((msg) => {
      if (msg.type === 'notification_received') {
        // 实时通知处理逻辑（由父组件处理刷新）
        console.log('收到新通知:', msg);
      }
    });

    return unsubscribe;
  }, [onSubscribe]);

  // 处理标签切换
  const handleTabChange = useCallback(
    (tabId: string) => {
      setActiveTab(tabId);
      const filters: NotificationFilters = {};

      if (tabId === 'unread') {
        filters.isRead = false;
      } else if (tabId === 'high_priority') {
        filters.priority = ['high', 'urgent'];
      }

      if (selectedType !== 'all') {
        filters.types = [selectedType as NotificationType];
      }

      onFilterChange(filters);
    },
    [selectedType, onFilterChange]
  );

  // 处理类型筛选
  const handleTypeChange = useCallback(
    (type: string) => {
      setSelectedType(type);
      const filters: NotificationFilters = {};

      if (activeTab === 'unread') {
        filters.isRead = false;
      } else if (activeTab === 'high_priority') {
        filters.priority = ['high', 'urgent'];
      }

      if (type !== 'all') {
        filters.types = [type as NotificationType];
      }

      onFilterChange(filters);
    },
    [activeTab, onFilterChange]
  );

  // 全部标记已读
  const handleMarkAllAsRead = useCallback(async () => {
    setIsMarkingAllRead(true);
    try {
      await onMarkAllAsRead();
    } finally {
      setIsMarkingAllRead(false);
    }
  }, [onMarkAllAsRead]);

  // 渲染通知列表
  const renderNotificationList = () => {
    if (loading) {
      return (
        <SpaceBetween size="s">
          {[1, 2, 3].map((i) => (
            <NotificationItemSkeleton key={i} />
          ))}
        </SpaceBetween>
      );
    }

    if (error) {
      return (
        <Alert type="error" header="加载失败">
          {error}
        </Alert>
      );
    }

    if (notifications.length === 0) {
      return <EmptyNotifications message={activeTab === 'unread' ? '没有未读通知' : '暂无通知'} />;
    }

    return (
      <SpaceBetween size="s">
        {notifications.map((notification) => (
          <NotificationItem
            key={notification.id}
            notification={notification}
            onMarkAsRead={onMarkAsRead}
            onDelete={onDelete}
            onClick={onNotificationClick}
            onAction={onAction}
          />
        ))}
      </SpaceBetween>
    );
  };

  return (
    <SpaceBetween size="l">
      {/* 头部 */}
      <Header
        variant="h1"
        description={`${stats.unread} 条未读通知`}
        actions={
          <SpaceBetween direction="horizontal" size="xs">
            <Button
              onClick={handleMarkAllAsRead}
              loading={isMarkingAllRead}
              disabled={stats.unread === 0}
            >
              全部标记已读
            </Button>
            <Button iconName="settings" onClick={() => setShowSettings(true)}>
              设置
            </Button>
          </SpaceBetween>
        }
      >
        通知中心
      </Header>

      {/* 统计卡片 */}
      <ColumnLayout columns={4} variant="text-grid">
        <div>
          <Box variant="awsui-key-label">未读通知</Box>
          <Box variant="awsui-value-large">{stats.unread}</Box>
        </div>
        <div>
          <Box variant="awsui-key-label">全部通知</Box>
          <Box variant="awsui-value-large">{stats.total}</Box>
        </div>
        <div>
          <Box variant="awsui-key-label">高优先级</Box>
          <Box variant="awsui-value-large">
            {(stats.byPriority?.high || 0) + (stats.byPriority?.urgent || 0)}
          </Box>
        </div>
        <div>
          <Box variant="awsui-key-label">告警通知</Box>
          <Box variant="awsui-value-large">{stats.byType?.alert_triggered || 0}</Box>
        </div>
      </ColumnLayout>

      {/* 筛选 */}
      <SpaceBetween direction="horizontal" size="m">
        <FormField label="类型筛选">
          <Select
            selectedOption={
              NOTIFICATION_TYPE_OPTIONS.find((opt) => opt.value === selectedType) || null
            }
            onChange={({ detail }) => handleTypeChange(detail.selectedOption.value || 'all')}
            options={NOTIFICATION_TYPE_OPTIONS}
          />
        </FormField>
      </SpaceBetween>

      {/* 标签页 */}
      <Tabs
        activeTabId={activeTab}
        onChange={({ detail }) => handleTabChange(detail.activeTabId)}
        tabs={[
          {
            id: 'all',
            label: `全部 (${stats.total})`,
            content: renderNotificationList(),
          },
          {
            id: 'unread',
            label: `未读 (${stats.unread})`,
            content: renderNotificationList(),
          },
          {
            id: 'high_priority',
            label: `高优先级 (${(stats.byPriority?.high || 0) + (stats.byPriority?.urgent || 0)})`,
            content: renderNotificationList(),
          },
        ]}
      />

      {/* 分页 */}
      {totalPages > 1 && (
        <Pagination
          currentPageIndex={currentPage}
          pagesCount={totalPages}
          onChange={({ detail }) => onPageChange(detail.currentPageIndex)}
        />
      )}

      {/* 设置对话框 */}
      <NotificationSettingsModal
        visible={showSettings}
        onDismiss={() => setShowSettings(false)}
        preferences={preferences}
        onSave={onUpdatePreferences}
      />
    </SpaceBetween>
  );
}

// 通知设置对话框
interface NotificationSettingsModalProps {
  visible: boolean;
  onDismiss: () => void;
  preferences?: NotificationPreferences;
  onSave?: (preferences: Partial<NotificationPreferences>) => Promise<void>;
}

function NotificationSettingsModal({
  visible,
  onDismiss,
  preferences,
  onSave,
}: NotificationSettingsModalProps) {
  const [localPrefs, setLocalPrefs] = useState<NotificationPreferences | undefined>(preferences);
  const [isSaving, setIsSaving] = useState(false);

  useEffect(() => {
    setLocalPrefs(preferences);
  }, [preferences]);

  const handleSave = useCallback(async () => {
    if (!onSave || !localPrefs) return;
    setIsSaving(true);
    try {
      await onSave(localPrefs);
      onDismiss();
    } finally {
      setIsSaving(false);
    }
  }, [localPrefs, onSave, onDismiss]);

  if (!localPrefs) {
    return null;
  }

  return (
    <Modal
      visible={visible}
      onDismiss={onDismiss}
      header="通知设置"
      footer={
        <Box float="right">
          <SpaceBetween direction="horizontal" size="xs">
            <Button onClick={onDismiss}>取消</Button>
            <Button variant="primary" onClick={handleSave} loading={isSaving}>
              保存
            </Button>
          </SpaceBetween>
        </Box>
      }
    >
      <SpaceBetween size="l">
        {/* 邮件通知 */}
        <Container header={<Header variant="h3">邮件通知</Header>}>
          <SpaceBetween size="m">
            <Toggle
              checked={localPrefs.email.enabled}
              onChange={({ detail }) =>
                setLocalPrefs({
                  ...localPrefs,
                  email: { ...localPrefs.email, enabled: detail.checked },
                })
              }
            >
              启用邮件通知
            </Toggle>
            {localPrefs.email.enabled && (
              <FormField label="摘要频率">
                <Select
                  selectedOption={{
                    value: localPrefs.email.digestFrequency,
                    label: {
                      instant: '即时',
                      hourly: '每小时',
                      daily: '每天',
                      weekly: '每周',
                      never: '从不',
                    }[localPrefs.email.digestFrequency],
                  }}
                  onChange={({ detail }) =>
                    setLocalPrefs({
                      ...localPrefs,
                      email: {
                        ...localPrefs.email,
                        digestFrequency: detail.selectedOption.value as any,
                      },
                    })
                  }
                  options={[
                    { value: 'instant', label: '即时' },
                    { value: 'hourly', label: '每小时' },
                    { value: 'daily', label: '每天' },
                    { value: 'weekly', label: '每周' },
                    { value: 'never', label: '从不' },
                  ]}
                />
              </FormField>
            )}
          </SpaceBetween>
        </Container>

        {/* 推送通知 */}
        <Container header={<Header variant="h3">推送通知</Header>}>
          <Toggle
            checked={localPrefs.push.enabled}
            onChange={({ detail }) =>
              setLocalPrefs({
                ...localPrefs,
                push: { ...localPrefs.push, enabled: detail.checked },
              })
            }
          >
            启用推送通知
          </Toggle>
        </Container>

        {/* 应用内通知 */}
        <Container header={<Header variant="h3">应用内通知</Header>}>
          <SpaceBetween size="m">
            <Toggle
              checked={localPrefs.inApp.enabled}
              onChange={({ detail }) =>
                setLocalPrefs({
                  ...localPrefs,
                  inApp: { ...localPrefs.inApp, enabled: detail.checked },
                })
              }
            >
              启用应用内通知
            </Toggle>
            {localPrefs.inApp.enabled && (
              <>
                <Toggle
                  checked={localPrefs.inApp.playSound}
                  onChange={({ detail }) =>
                    setLocalPrefs({
                      ...localPrefs,
                      inApp: { ...localPrefs.inApp, playSound: detail.checked },
                    })
                  }
                >
                  播放提示音
                </Toggle>
                <Toggle
                  checked={localPrefs.inApp.showDesktopNotification}
                  onChange={({ detail }) =>
                    setLocalPrefs({
                      ...localPrefs,
                      inApp: {
                        ...localPrefs.inApp,
                        showDesktopNotification: detail.checked,
                      },
                    })
                  }
                >
                  显示桌面通知
                </Toggle>
              </>
            )}
          </SpaceBetween>
        </Container>
      </SpaceBetween>
    </Modal>
  );
}

// 通知预览组件（用于顶部导航栏的下拉预览）
export interface NotificationPreviewProps {
  notifications: Notification[];
  loading?: boolean;
  onMarkAsRead: (id: string) => void;
  onNotificationClick?: (notification: Notification) => void;
}

export function NotificationPreview({
  notifications,
  loading = false,
  onMarkAsRead,
  onNotificationClick,
}: NotificationPreviewProps) {
  if (loading) {
    return (
      <Box padding="m" textAlign="center">
        <Spinner />
      </Box>
    );
  }

  if (notifications.length === 0) {
    return <EmptyNotifications message="暂无新通知" />;
  }

  return (
    <div>
      {notifications.slice(0, 5).map((notification) => (
        <NotificationItem
          key={notification.id}
          notification={notification}
          onMarkAsRead={onMarkAsRead}
          onClick={onNotificationClick}
          compact
          showActions={false}
        />
      ))}
    </div>
  );
}

// 重新导出子组件
export { default as NotificationBadge, NotificationButton } from './NotificationBadge';
export { default as NotificationItem } from './NotificationItem';
