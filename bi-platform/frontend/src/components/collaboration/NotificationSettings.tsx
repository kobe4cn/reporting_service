/**
 * 通知偏好设置面板
 * 允许用户配置各类通知的接收渠道、免打扰时间和通知频率
 */

import { useState, useCallback, useMemo } from 'react';
import {
  SpaceBetween,
  Box,
  Button,
  Header,
  Container,
  Toggle,
  Select,
  SelectProps,
  FormField,
  ColumnLayout,
  Checkbox,
  TimeInput,
  ExpandableSection,
  Alert,
  Spinner,
} from '@cloudscape-design/components';
import type { NotificationType, NotificationPreferences } from '@/services/collaboration.service';

// 扩展的通知偏好设置类型，包含免打扰和频率设置
export interface ExtendedNotificationPreferences extends NotificationPreferences {
  doNotDisturb?: {
    enabled: boolean;
    startTime: string; // HH:mm 格式
    endTime: string;
    timezone?: string;
    daysOfWeek?: number[]; // 0-6, 0 = 周日
  };
  digestFrequency?: 'realtime' | 'daily' | 'weekly';
}

export interface NotificationSettingsProps {
  /** 当前通知偏好设置 */
  preferences: ExtendedNotificationPreferences;
  /** 设置变更回调 */
  onChange: (preferences: ExtendedNotificationPreferences) => void;
  /** 保存设置回调 */
  onSave: () => Promise<void>;
  /** 加载状态 */
  loading?: boolean;
  /** 错误信息 */
  error?: string | null;
  /** 是否只读模式 */
  readOnly?: boolean;
}

// 通知类型配置
const NOTIFICATION_TYPE_CONFIG: Record<
  NotificationType,
  {
    label: string;
    description: string;
    category: 'share' | 'comment' | 'alert' | 'system';
  }
> = {
  share_received: {
    label: '收到分享',
    description: '当有人与您分享资源时',
    category: 'share',
  },
  share_accepted: {
    label: '分享已接受',
    description: '当您的分享被接受时',
    category: 'share',
  },
  comment_added: {
    label: '新评论',
    description: '当您关注的资源有新评论时',
    category: 'comment',
  },
  comment_reply: {
    label: '评论回复',
    description: '当您的评论收到回复时',
    category: 'comment',
  },
  comment_mention: {
    label: '被提及',
    description: '当有人在评论中 @提及您时',
    category: 'comment',
  },
  comment_resolved: {
    label: '评论已解决',
    description: '当评论被标记为已解决时',
    category: 'comment',
  },
  alert_triggered: {
    label: '告警触发',
    description: '当监控的告警规则被触发时',
    category: 'alert',
  },
  alert_resolved: {
    label: '告警已解决',
    description: '当告警被解决时',
    category: 'alert',
  },
  report_ready: {
    label: '报表就绪',
    description: '当定时报表生成完成时',
    category: 'system',
  },
  dashboard_updated: {
    label: '仪表板更新',
    description: '当您关注的仪表板有更新时',
    category: 'system',
  },
  permission_changed: {
    label: '权限变更',
    description: '当您的资源权限发生变化时',
    category: 'system',
  },
  system_announcement: {
    label: '系统公告',
    description: '重要的系统通知和公告',
    category: 'system',
  },
};

// 通知类型分类
const NOTIFICATION_CATEGORIES = [
  { id: 'share', label: '分享通知' },
  { id: 'comment', label: '评论通知' },
  { id: 'alert', label: '告警通知' },
  { id: 'system', label: '系统通知' },
] as const;

// 通知频率选项
const FREQUENCY_OPTIONS: SelectProps.Option[] = [
  { value: 'realtime', label: '实时通知', description: '立即接收所有通知' },
  { value: 'daily', label: '每日摘要', description: '每天汇总发送一次' },
  { value: 'weekly', label: '每周摘要', description: '每周汇总发送一次' },
];

// 星期选项
const DAY_OPTIONS = [
  { value: 0, label: '周日' },
  { value: 1, label: '周一' },
  { value: 2, label: '周二' },
  { value: 3, label: '周三' },
  { value: 4, label: '周四' },
  { value: 5, label: '周五' },
  { value: 6, label: '周六' },
];

/**
 * 通知偏好设置面板组件
 */
export default function NotificationSettings({
  preferences,
  onChange,
  onSave,
  loading = false,
  error = null,
  readOnly = false,
}: NotificationSettingsProps) {
  const [isSaving, setIsSaving] = useState(false);
  const [hasChanges, setHasChanges] = useState(false);

  // 更新设置并标记有变更
  const updatePreferences = useCallback(
    (updater: (prev: ExtendedNotificationPreferences) => ExtendedNotificationPreferences) => {
      const updated = updater(preferences);
      onChange(updated);
      setHasChanges(true);
    },
    [preferences, onChange]
  );

  // 更新特定渠道的通知类型设置
  const updateChannelType = useCallback(
    (channel: 'email' | 'push' | 'inApp', type: NotificationType, enabled: boolean) => {
      updatePreferences((prev) => ({
        ...prev,
        [channel]: {
          ...prev[channel],
          types: {
            ...prev[channel].types,
            [type]: enabled,
          },
        },
      }));
    },
    [updatePreferences]
  );

  // 批量更新某个渠道的所有通知类型
  const updateChannelAllTypes = useCallback(
    (channel: 'email' | 'push' | 'inApp', enabled: boolean) => {
      const allTypes: Partial<Record<NotificationType, boolean>> = {};
      Object.keys(NOTIFICATION_TYPE_CONFIG).forEach((type) => {
        allTypes[type as NotificationType] = enabled;
      });

      updatePreferences((prev) => ({
        ...prev,
        [channel]: {
          ...prev[channel],
          types: allTypes,
        },
      }));
    },
    [updatePreferences]
  );

  // 保存设置
  const handleSave = useCallback(async () => {
    setIsSaving(true);
    try {
      await onSave();
      setHasChanges(false);
    } finally {
      setIsSaving(false);
    }
  }, [onSave]);

  // 按分类分组通知类型
  const notificationTypesByCategory = useMemo(() => {
    const grouped: Record<string, NotificationType[]> = {};
    Object.entries(NOTIFICATION_TYPE_CONFIG).forEach(([type, config]) => {
      if (!grouped[config.category]) {
        grouped[config.category] = [];
      }
      grouped[config.category].push(type as NotificationType);
    });
    return grouped;
  }, []);

  // 检查某个渠道的某个分类是否全选
  const isCategoryAllSelected = useCallback(
    (channel: 'email' | 'push' | 'inApp', category: string) => {
      const types = notificationTypesByCategory[category] || [];
      return types.every((type) => preferences[channel].types?.[type] !== false);
    },
    [preferences, notificationTypesByCategory]
  );

  // 切换某个分类的全选状态
  const toggleCategoryAll = useCallback(
    (channel: 'email' | 'push' | 'inApp', category: string) => {
      const types = notificationTypesByCategory[category] || [];
      const allSelected = isCategoryAllSelected(channel, category);

      updatePreferences((prev) => {
        const newTypes = { ...prev[channel].types };
        types.forEach((type) => {
          newTypes[type] = !allSelected;
        });
        return {
          ...prev,
          [channel]: {
            ...prev[channel],
            types: newTypes,
          },
        };
      });
    },
    [notificationTypesByCategory, isCategoryAllSelected, updatePreferences]
  );

  // 渲染通知类型设置表格
  const renderNotificationTypeSettings = () => {
    return (
      <Container header={<Header variant="h3">通知类型设置</Header>}>
        <SpaceBetween size="l">
          {NOTIFICATION_CATEGORIES.map((category) => {
            const types = notificationTypesByCategory[category.id] || [];

            return (
              <ExpandableSection
                key={category.id}
                headerText={category.label}
                variant="default"
                defaultExpanded
              >
                <SpaceBetween size="s">
                  {/* 分类全选控制 */}
                  <Box padding={{ bottom: 's' }}>
                    <SpaceBetween direction="horizontal" size="l">
                      <Box fontWeight="bold" color="text-body-secondary">
                        全选此分类：
                      </Box>
                      <SpaceBetween direction="horizontal" size="s">
                        <Checkbox
                          checked={isCategoryAllSelected('inApp', category.id)}
                          onChange={() => toggleCategoryAll('inApp', category.id)}
                          disabled={readOnly || !preferences.inApp.enabled}
                        >
                          应用内
                        </Checkbox>
                        <Checkbox
                          checked={isCategoryAllSelected('email', category.id)}
                          onChange={() => toggleCategoryAll('email', category.id)}
                          disabled={readOnly || !preferences.email.enabled}
                        >
                          邮件
                        </Checkbox>
                        <Checkbox
                          checked={isCategoryAllSelected('push', category.id)}
                          onChange={() => toggleCategoryAll('push', category.id)}
                          disabled={readOnly || !preferences.push.enabled}
                        >
                          推送
                        </Checkbox>
                      </SpaceBetween>
                    </SpaceBetween>
                  </Box>

                  {/* 各通知类型设置 */}
                  {types.map((type) => {
                    const config = NOTIFICATION_TYPE_CONFIG[type];
                    return (
                      <div
                        key={type}
                        style={{
                          display: 'flex',
                          alignItems: 'center',
                          padding: '8px 0',
                          borderBottom: '1px solid var(--color-border-divider-default)',
                        }}
                      >
                        <div style={{ flex: 1 }}>
                          <Box fontWeight="bold">{config.label}</Box>
                          <Box variant="small" color="text-body-secondary">
                            {config.description}
                          </Box>
                        </div>
                        <SpaceBetween direction="horizontal" size="m">
                          <Checkbox
                            checked={preferences.inApp.types?.[type] !== false}
                            onChange={({ detail }) =>
                              updateChannelType('inApp', type, detail.checked)
                            }
                            disabled={readOnly || !preferences.inApp.enabled}
                          >
                            应用内
                          </Checkbox>
                          <Checkbox
                            checked={preferences.email.types?.[type] !== false}
                            onChange={({ detail }) =>
                              updateChannelType('email', type, detail.checked)
                            }
                            disabled={readOnly || !preferences.email.enabled}
                          >
                            邮件
                          </Checkbox>
                          <Checkbox
                            checked={preferences.push.types?.[type] !== false}
                            onChange={({ detail }) =>
                              updateChannelType('push', type, detail.checked)
                            }
                            disabled={readOnly || !preferences.push.enabled}
                          >
                            推送
                          </Checkbox>
                        </SpaceBetween>
                      </div>
                    );
                  })}
                </SpaceBetween>
              </ExpandableSection>
            );
          })}
        </SpaceBetween>
      </Container>
    );
  };

  if (loading) {
    return (
      <Box textAlign="center" padding="xxl">
        <Spinner size="large" />
        <Box margin={{ top: 's' }}>加载设置中...</Box>
      </Box>
    );
  }

  return (
    <SpaceBetween size="l">
      {/* 错误提示 */}
      {error && (
        <Alert type="error" dismissible>
          {error}
        </Alert>
      )}

      {/* 头部 */}
      <Header
        variant="h1"
        description="配置您希望接收通知的方式和时间"
        actions={
          <SpaceBetween direction="horizontal" size="xs">
            <Button onClick={handleSave} variant="primary" loading={isSaving} disabled={!hasChanges || readOnly}>
              保存设置
            </Button>
          </SpaceBetween>
        }
      >
        通知设置
      </Header>

      {/* 通知渠道总开关 */}
      <Container header={<Header variant="h3">通知渠道</Header>}>
        <ColumnLayout columns={3} variant="text-grid">
          {/* 应用内通知 */}
          <SpaceBetween size="s">
            <Toggle
              checked={preferences.inApp.enabled}
              onChange={({ detail }) =>
                updatePreferences((prev) => ({
                  ...prev,
                  inApp: { ...prev.inApp, enabled: detail.checked },
                }))
              }
              disabled={readOnly}
            >
              <Box fontWeight="bold">应用内通知</Box>
            </Toggle>
            {preferences.inApp.enabled && (
              <SpaceBetween size="xs">
                <Toggle
                  checked={preferences.inApp.playSound}
                  onChange={({ detail }) =>
                    updatePreferences((prev) => ({
                      ...prev,
                      inApp: { ...prev.inApp, playSound: detail.checked },
                    }))
                  }
                  disabled={readOnly}
                >
                  播放提示音
                </Toggle>
                <Toggle
                  checked={preferences.inApp.showDesktopNotification}
                  onChange={({ detail }) =>
                    updatePreferences((prev) => ({
                      ...prev,
                      inApp: { ...prev.inApp, showDesktopNotification: detail.checked },
                    }))
                  }
                  disabled={readOnly}
                >
                  显示桌面通知
                </Toggle>
              </SpaceBetween>
            )}
          </SpaceBetween>

          {/* 邮件通知 */}
          <SpaceBetween size="s">
            <Toggle
              checked={preferences.email.enabled}
              onChange={({ detail }) =>
                updatePreferences((prev) => ({
                  ...prev,
                  email: { ...prev.email, enabled: detail.checked },
                }))
              }
              disabled={readOnly}
            >
              <Box fontWeight="bold">邮件通知</Box>
            </Toggle>
            {preferences.email.enabled && (
              <FormField label="邮件频率">
                <Select
                  selectedOption={{
                    value: preferences.email.digestFrequency,
                    label:
                      {
                        instant: '即时',
                        hourly: '每小时',
                        daily: '每天',
                        weekly: '每周',
                        never: '从不',
                      }[preferences.email.digestFrequency] || '即时',
                  }}
                  onChange={({ detail }) =>
                    updatePreferences((prev) => ({
                      ...prev,
                      email: {
                        ...prev.email,
                        digestFrequency: detail.selectedOption.value as any,
                      },
                    }))
                  }
                  options={[
                    { value: 'instant', label: '即时' },
                    { value: 'hourly', label: '每小时' },
                    { value: 'daily', label: '每天' },
                    { value: 'weekly', label: '每周' },
                    { value: 'never', label: '从不' },
                  ]}
                  disabled={readOnly}
                />
              </FormField>
            )}
          </SpaceBetween>

          {/* 浏览器推送 */}
          <SpaceBetween size="s">
            <Toggle
              checked={preferences.push.enabled}
              onChange={({ detail }) =>
                updatePreferences((prev) => ({
                  ...prev,
                  push: { ...prev.push, enabled: detail.checked },
                }))
              }
              disabled={readOnly}
            >
              <Box fontWeight="bold">浏览器推送</Box>
            </Toggle>
            {preferences.push.enabled && (
              <Box variant="small" color="text-body-secondary">
                需要浏览器授权才能接收推送通知
              </Box>
            )}
          </SpaceBetween>
        </ColumnLayout>
      </Container>

      {/* 通知频率设置 */}
      <Container header={<Header variant="h3">通知频率</Header>}>
        <FormField
          label="接收通知的频率"
          description="选择您希望接收通知汇总的频率"
        >
          <Select
            selectedOption={
              FREQUENCY_OPTIONS.find((opt) => opt.value === preferences.digestFrequency) ||
              FREQUENCY_OPTIONS[0]
            }
            onChange={({ detail }) =>
              updatePreferences((prev) => ({
                ...prev,
                digestFrequency: detail.selectedOption.value as any,
              }))
            }
            options={FREQUENCY_OPTIONS}
            disabled={readOnly}
          />
        </FormField>
      </Container>

      {/* 免打扰设置 */}
      <Container header={<Header variant="h3">免打扰时间</Header>}>
        <SpaceBetween size="m">
          <Toggle
            checked={preferences.doNotDisturb?.enabled || false}
            onChange={({ detail }) =>
              updatePreferences((prev) => ({
                ...prev,
                doNotDisturb: {
                  ...prev.doNotDisturb,
                  enabled: detail.checked,
                  startTime: prev.doNotDisturb?.startTime || '22:00',
                  endTime: prev.doNotDisturb?.endTime || '08:00',
                },
              }))
            }
            disabled={readOnly}
          >
            <Box fontWeight="bold">启用免打扰</Box>
          </Toggle>

          {preferences.doNotDisturb?.enabled && (
            <SpaceBetween size="m">
              <ColumnLayout columns={2}>
                <FormField label="开始时间">
                  <TimeInput
                    value={preferences.doNotDisturb.startTime || '22:00'}
                    onChange={({ detail }) =>
                      updatePreferences((prev) => ({
                        ...prev,
                        doNotDisturb: {
                          ...prev.doNotDisturb!,
                          startTime: detail.value,
                        },
                      }))
                    }
                    format="hh:mm"
                    placeholder="22:00"
                    disabled={readOnly}
                  />
                </FormField>
                <FormField label="结束时间">
                  <TimeInput
                    value={preferences.doNotDisturb.endTime || '08:00'}
                    onChange={({ detail }) =>
                      updatePreferences((prev) => ({
                        ...prev,
                        doNotDisturb: {
                          ...prev.doNotDisturb!,
                          endTime: detail.value,
                        },
                      }))
                    }
                    format="hh:mm"
                    placeholder="08:00"
                    disabled={readOnly}
                  />
                </FormField>
              </ColumnLayout>

              <FormField label="免打扰日期">
                <SpaceBetween direction="horizontal" size="s">
                  {DAY_OPTIONS.map((day) => (
                    <Checkbox
                      key={day.value}
                      checked={preferences.doNotDisturb?.daysOfWeek?.includes(day.value) ?? true}
                      onChange={({ detail }) => {
                        const currentDays = preferences.doNotDisturb?.daysOfWeek || [0, 1, 2, 3, 4, 5, 6];
                        const newDays = detail.checked
                          ? [...currentDays, day.value]
                          : currentDays.filter((d) => d !== day.value);
                        updatePreferences((prev) => ({
                          ...prev,
                          doNotDisturb: {
                            ...prev.doNotDisturb!,
                            daysOfWeek: newDays.sort(),
                          },
                        }));
                      }}
                      disabled={readOnly}
                    >
                      {day.label}
                    </Checkbox>
                  ))}
                </SpaceBetween>
              </FormField>

              <Alert type="info">
                在免打扰时间内，您将不会收到应用内弹窗通知和桌面通知，但通知仍会被记录在通知中心。
              </Alert>
            </SpaceBetween>
          )}
        </SpaceBetween>
      </Container>

      {/* 通知类型详细设置 */}
      {renderNotificationTypeSettings()}

      {/* 快捷操作 */}
      <Container header={<Header variant="h3">快捷操作</Header>}>
        <SpaceBetween direction="horizontal" size="s">
          <Button
            onClick={() => updateChannelAllTypes('inApp', true)}
            disabled={readOnly || !preferences.inApp.enabled}
          >
            启用所有应用内通知
          </Button>
          <Button
            onClick={() => updateChannelAllTypes('email', true)}
            disabled={readOnly || !preferences.email.enabled}
          >
            启用所有邮件通知
          </Button>
          <Button
            onClick={() => updateChannelAllTypes('push', true)}
            disabled={readOnly || !preferences.push.enabled}
          >
            启用所有推送通知
          </Button>
          <Button
            onClick={() => {
              updateChannelAllTypes('inApp', false);
              updateChannelAllTypes('email', false);
              updateChannelAllTypes('push', false);
            }}
            disabled={readOnly}
          >
            关闭所有通知
          </Button>
        </SpaceBetween>
      </Container>

      {/* 底部保存按钮 */}
      <Box float="right">
        <SpaceBetween direction="horizontal" size="xs">
          <Button onClick={handleSave} variant="primary" loading={isSaving} disabled={!hasChanges || readOnly}>
            保存设置
          </Button>
        </SpaceBetween>
      </Box>
    </SpaceBetween>
  );
}

// 导出类型
export type { NotificationType };
