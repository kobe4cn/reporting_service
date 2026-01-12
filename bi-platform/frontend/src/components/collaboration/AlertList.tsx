/**
 * 告警列表组件
 * 显示告警规则和告警实例列表
 */

import { useState, useCallback } from 'react';
import {
  SpaceBetween,
  Box,
  Button,
  Header,
  Table,
  TableProps,
  Badge,
  StatusIndicator,
  StatusIndicatorProps,
  Tabs,
  Modal,
  Alert,
  Pagination,
  Select,
  SelectProps,
  FormField,
  ColumnLayout,
  Link,
  Toggle,
  TextFilter,
  Input,
} from '@cloudscape-design/components';
import type {
  AlertRule,
  AlertInstance,
} from '@/services/collaboration.service';
import { formatDistanceToNow, format } from 'date-fns';
import { zhCN } from 'date-fns/locale';

// 严重程度配置
const SEVERITY_CONFIG: Record<
  AlertRule['severity'],
  {
    color: 'blue' | 'grey' | 'red' | 'green';
    label: string;
    statusType: StatusIndicatorProps.Type;
  }
> = {
  info: { color: 'blue', label: '信息', statusType: 'info' },
  warning: { color: 'grey', label: '警告', statusType: 'warning' },
  error: { color: 'red', label: '错误', statusType: 'error' },
  critical: { color: 'red', label: '严重', statusType: 'error' },
};

// 告警实例状态配置
const ALERT_STATUS_CONFIG: Record<
  AlertInstance['status'],
  {
    color: 'blue' | 'grey' | 'red' | 'green';
    label: string;
    statusType: StatusIndicatorProps.Type;
  }
> = {
  triggered: { color: 'red', label: '已触发', statusType: 'error' },
  acknowledged: { color: 'blue', label: '已确认', statusType: 'in-progress' },
  resolved: { color: 'green', label: '已解决', statusType: 'success' },
  snoozed: { color: 'grey', label: '已暂停', statusType: 'stopped' },
};

export interface AlertListProps {
  /** 告警规则列表 */
  rules: AlertRule[];
  /** 告警实例列表 */
  instances: AlertInstance[];
  /** 规则加载状态 */
  rulesLoading?: boolean;
  /** 实例加载状态 */
  instancesLoading?: boolean;
  /** 错误信息 */
  error?: string | null;
  /** 创建规则回调 */
  onCreateRule: () => void;
  /** 编辑规则回调 */
  onEditRule: (rule: AlertRule) => void;
  /** 删除规则回调 */
  onDeleteRule: (ruleId: string) => Promise<void>;
  /** 切换规则启用状态 */
  onToggleRule: (ruleId: string, enabled: boolean) => Promise<void>;
  /** 确认告警 */
  onAcknowledgeAlert: (instanceId: string, message?: string) => Promise<void>;
  /** 解决告警 */
  onResolveAlert: (instanceId: string, message?: string) => Promise<void>;
  /** 暂停告警 */
  onSnoozeAlert: (instanceId: string, duration: number) => Promise<void>;
  /** 查看告警详情 */
  onViewAlert?: (instance: AlertInstance) => void;
  /** 刷新回调 */
  onRefresh?: () => void;
  /** 分页 - 规则 */
  rulesPage?: number;
  rulesTotalPages?: number;
  onRulesPageChange?: (page: number) => void;
  /** 分页 - 实例 */
  instancesPage?: number;
  instancesTotalPages?: number;
  onInstancesPageChange?: (page: number) => void;
  /** 筛选 */
  onFilterChange?: (filters: { severity?: AlertRule['severity'][]; status?: AlertInstance['status'][] }) => void;
}

/**
 * 告警列表组件
 */
export default function AlertList({
  rules,
  instances,
  rulesLoading = false,
  instancesLoading = false,
  error = null,
  onCreateRule,
  onEditRule,
  onDeleteRule,
  onToggleRule,
  onAcknowledgeAlert,
  onResolveAlert,
  onSnoozeAlert,
  onViewAlert,
  onRefresh,
  rulesPage = 1,
  rulesTotalPages = 1,
  onRulesPageChange,
  instancesPage = 1,
  instancesTotalPages = 1,
  onInstancesPageChange,
}: AlertListProps) {
  const [activeTab, setActiveTab] = useState('instances');
  const [deleteConfirmRule, setDeleteConfirmRule] = useState<AlertRule | null>(null);
  const [isDeleting, setIsDeleting] = useState(false);
  const [alertActionModal, setAlertActionModal] = useState<{
    type: 'acknowledge' | 'resolve' | 'snooze';
    instance: AlertInstance;
  } | null>(null);
  const [actionMessage, setActionMessage] = useState('');
  const [snoozeDuration, setSnoozeDuration] = useState(60);
  const [isProcessing, setIsProcessing] = useState(false);

  // 筛选状态
  const [severityFilter, setSeverityFilter] = useState<string>('all');
  const [statusFilter, setStatusFilter] = useState<string>('all');
  const [searchText, setSearchText] = useState('');

  // 删除规则
  const handleDeleteRule = useCallback(async () => {
    if (!deleteConfirmRule) return;

    setIsDeleting(true);
    try {
      await onDeleteRule(deleteConfirmRule.id);
      setDeleteConfirmRule(null);
    } finally {
      setIsDeleting(false);
    }
  }, [deleteConfirmRule, onDeleteRule]);

  // 处理告警操作
  const handleAlertAction = useCallback(async () => {
    if (!alertActionModal) return;

    setIsProcessing(true);
    try {
      switch (alertActionModal.type) {
        case 'acknowledge':
          await onAcknowledgeAlert(alertActionModal.instance.id, actionMessage || undefined);
          break;
        case 'resolve':
          await onResolveAlert(alertActionModal.instance.id, actionMessage || undefined);
          break;
        case 'snooze':
          await onSnoozeAlert(alertActionModal.instance.id, snoozeDuration);
          break;
      }
      setAlertActionModal(null);
      setActionMessage('');
    } finally {
      setIsProcessing(false);
    }
  }, [alertActionModal, actionMessage, snoozeDuration, onAcknowledgeAlert, onResolveAlert, onSnoozeAlert]);

  // 格式化时间
  const formatTime = (dateString?: string) => {
    if (!dateString) return '-';
    try {
      return formatDistanceToNow(new Date(dateString), {
        addSuffix: true,
        locale: zhCN,
      });
    } catch {
      return dateString;
    }
  };

  // 规则表格列定义
  const ruleColumnDefinitions: TableProps.ColumnDefinition<AlertRule>[] = [
    {
      id: 'name',
      header: '规则名称',
      cell: (item) => (
        <SpaceBetween direction="horizontal" size="xs">
          <Link onFollow={() => onEditRule(item)}>{item.name}</Link>
          {!item.enabled && <Badge color="grey">已禁用</Badge>}
        </SpaceBetween>
      ),
      sortingField: 'name',
      width: 200,
    },
    {
      id: 'resource',
      header: '监控资源',
      cell: (item) => item.resourceName,
      width: 150,
    },
    {
      id: 'severity',
      header: '严重程度',
      cell: (item) => {
        const config = SEVERITY_CONFIG[item.severity];
        return <Badge color={config.color}>{config.label}</Badge>;
      },
      width: 100,
    },
    {
      id: 'conditions',
      header: '触发条件',
      cell: (item) => (
        <Box variant="small">
          {item.trigger.conditions.length} 个条件
          ({item.trigger.logic === 'and' ? '全部满足' : '任一满足'})
        </Box>
      ),
      width: 120,
    },
    {
      id: 'channels',
      header: '通知渠道',
      cell: (item) => (
        <SpaceBetween direction="horizontal" size="xxs">
          {item.channels.slice(0, 3).map((ch, i) => (
            <Badge key={i} color="blue">
              {ch.type}
            </Badge>
          ))}
          {item.channels.length > 3 && (
            <Box variant="small">+{item.channels.length - 3}</Box>
          )}
        </SpaceBetween>
      ),
      width: 150,
    },
    {
      id: 'lastTriggered',
      header: '上次触发',
      cell: (item) => formatTime(item.lastTriggeredAt),
      width: 120,
    },
    {
      id: 'enabled',
      header: '状态',
      cell: (item) => (
        <Toggle
          checked={item.enabled}
          onChange={({ detail }) => onToggleRule(item.id, detail.checked)}
        />
      ),
      width: 80,
    },
    {
      id: 'actions',
      header: '操作',
      cell: (item) => (
        <SpaceBetween direction="horizontal" size="xxs">
          <Button variant="icon" iconName="edit" onClick={() => onEditRule(item)} />
          <Button
            variant="icon"
            iconName="remove"
            onClick={() => setDeleteConfirmRule(item)}
          />
        </SpaceBetween>
      ),
      width: 100,
    },
  ];

  // 告警实例表格列定义
  const instanceColumnDefinitions: TableProps.ColumnDefinition<AlertInstance>[] = [
    {
      id: 'ruleName',
      header: '规则名称',
      cell: (item) => (
        <Link onFollow={() => onViewAlert?.(item)}>{item.ruleName}</Link>
      ),
      sortingField: 'ruleName',
      width: 180,
    },
    {
      id: 'resource',
      header: '资源',
      cell: (item) => item.resourceName,
      width: 150,
    },
    {
      id: 'severity',
      header: '严重程度',
      cell: (item) => {
        const config = SEVERITY_CONFIG[item.severity];
        return <Badge color={config.color}>{config.label}</Badge>;
      },
      width: 100,
    },
    {
      id: 'status',
      header: '状态',
      cell: (item) => {
        const config = ALERT_STATUS_CONFIG[item.status];
        return (
          <StatusIndicator type={config.statusType}>{config.label}</StatusIndicator>
        );
      },
      width: 100,
    },
    {
      id: 'message',
      header: '消息',
      cell: (item) => (
        <span title={item.message} style={{ fontSize: '12px' }}>
          {item.message.length > 50 ? item.message.substring(0, 50) + '...' : item.message}
        </span>
      ),
      width: 200,
    },
    {
      id: 'triggeredAt',
      header: '触发时间',
      cell: (item) => formatTime(item.triggeredAt),
      sortingField: 'triggeredAt',
      width: 120,
    },
    {
      id: 'actions',
      header: '操作',
      cell: (item) => {
        if (item.status === 'resolved') {
          return <Box variant="small" color="text-body-secondary">-</Box>;
        }

        return (
          <SpaceBetween direction="horizontal" size="xxs">
            {item.status === 'triggered' && (
              <Button
                variant="icon"
                iconName="check"
                onClick={() =>
                  setAlertActionModal({ type: 'acknowledge', instance: item })
                }
                ariaLabel="确认"
              />
            )}
            {(item.status === 'triggered' || item.status === 'acknowledged') && (
              <>
                <Button
                  variant="icon"
                  iconName="status-positive"
                  onClick={() =>
                    setAlertActionModal({ type: 'resolve', instance: item })
                  }
                  ariaLabel="解决"
                />
                <Button
                  variant="icon"
                  iconName="status-stopped"
                  onClick={() =>
                    setAlertActionModal({ type: 'snooze', instance: item })
                  }
                  ariaLabel="暂停"
                />
              </>
            )}
          </SpaceBetween>
        );
      },
      width: 120,
    },
  ];

  // 筛选选项
  const severityOptions: SelectProps.Option[] = [
    { value: 'all', label: '全部严重程度' },
    { value: 'info', label: '信息' },
    { value: 'warning', label: '警告' },
    { value: 'error', label: '错误' },
    { value: 'critical', label: '严重' },
  ];

  const statusOptions: SelectProps.Option[] = [
    { value: 'all', label: '全部状态' },
    { value: 'triggered', label: '已触发' },
    { value: 'acknowledged', label: '已确认' },
    { value: 'resolved', label: '已解决' },
    { value: 'snoozed', label: '已暂停' },
  ];

  // 活动告警数量
  const activeAlerts = instances.filter(
    (i) => i.status === 'triggered' || i.status === 'acknowledged'
  ).length;

  return (
    <SpaceBetween size="l">
      {error && (
        <Alert type="error" dismissible>
          {error}
        </Alert>
      )}

      {/* 头部统计 */}
      <ColumnLayout columns={4} variant="text-grid">
        <div>
          <Box variant="awsui-key-label">告警规则</Box>
          <Box variant="awsui-value-large">{rules.length}</Box>
        </div>
        <div>
          <Box variant="awsui-key-label">活动告警</Box>
          <Box variant="awsui-value-large" color={activeAlerts > 0 ? 'text-status-error' : undefined}>
            {activeAlerts}
          </Box>
        </div>
        <div>
          <Box variant="awsui-key-label">已启用规则</Box>
          <Box variant="awsui-value-large">
            {rules.filter((r) => r.enabled).length}
          </Box>
        </div>
        <div>
          <Box variant="awsui-key-label">今日触发</Box>
          <Box variant="awsui-value-large">
            {instances.filter((i) => {
              const today = new Date().toDateString();
              return new Date(i.triggeredAt).toDateString() === today;
            }).length}
          </Box>
        </div>
      </ColumnLayout>

      {/* 标签页 */}
      <Tabs
        activeTabId={activeTab}
        onChange={({ detail }) => setActiveTab(detail.activeTabId)}
        tabs={[
          {
            id: 'instances',
            label: (
              <SpaceBetween direction="horizontal" size="xs">
                <span>告警</span>
                {activeAlerts > 0 && <Badge color="red">{activeAlerts}</Badge>}
              </SpaceBetween>
            ),
            content: (
              <SpaceBetween size="m">
                {/* 筛选器 */}
                <ColumnLayout columns={3}>
                  <FormField label="严重程度">
                    <Select
                      selectedOption={
                        severityOptions.find((o) => o.value === severityFilter) || null
                      }
                      onChange={({ detail }) =>
                        setSeverityFilter(detail.selectedOption.value || 'all')
                      }
                      options={severityOptions}
                    />
                  </FormField>
                  <FormField label="状态">
                    <Select
                      selectedOption={
                        statusOptions.find((o) => o.value === statusFilter) || null
                      }
                      onChange={({ detail }) =>
                        setStatusFilter(detail.selectedOption.value || 'all')
                      }
                      options={statusOptions}
                    />
                  </FormField>
                  <FormField label="搜索">
                    <TextFilter
                      filteringText={searchText}
                      onChange={({ detail }) => setSearchText(detail.filteringText)}
                      filteringPlaceholder="搜索规则名称或消息"
                    />
                  </FormField>
                </ColumnLayout>

                {/* 告警表格 */}
                <Table
                  header={
                    <Header
                      counter={`(${instances.length})`}
                      actions={
                        onRefresh && (
                          <Button
                            iconName="refresh"
                            onClick={onRefresh}
                            loading={instancesLoading}
                          >
                            刷新
                          </Button>
                        )
                      }
                    >
                      告警列表
                    </Header>
                  }
                  items={instances}
                  columnDefinitions={instanceColumnDefinitions}
                  loading={instancesLoading}
                  loadingText="加载中..."
                  empty={
                    <Box textAlign="center" color="inherit">
                      <Box variant="p" color="inherit">
                        暂无告警
                      </Box>
                    </Box>
                  }
                  sortingDisabled
                  variant="full-page"
                />

                {instancesTotalPages > 1 && onInstancesPageChange && (
                  <Pagination
                    currentPageIndex={instancesPage}
                    pagesCount={instancesTotalPages}
                    onChange={({ detail }) =>
                      onInstancesPageChange(detail.currentPageIndex)
                    }
                  />
                )}
              </SpaceBetween>
            ),
          },
          {
            id: 'rules',
            label: '规则管理',
            content: (
              <SpaceBetween size="m">
                {/* 规则表格 */}
                <Table
                  header={
                    <Header
                      counter={`(${rules.length})`}
                      actions={
                        <SpaceBetween direction="horizontal" size="xs">
                          {onRefresh && (
                            <Button
                              iconName="refresh"
                              onClick={onRefresh}
                              loading={rulesLoading}
                            >
                              刷新
                            </Button>
                          )}
                          <Button variant="primary" iconName="add-plus" onClick={onCreateRule}>
                            创建规则
                          </Button>
                        </SpaceBetween>
                      }
                    >
                      告警规则
                    </Header>
                  }
                  items={rules}
                  columnDefinitions={ruleColumnDefinitions}
                  loading={rulesLoading}
                  loadingText="加载中..."
                  empty={
                    <Box textAlign="center" color="inherit">
                      <Box variant="p" color="inherit">
                        暂无告警规则
                      </Box>
                      <Box variant="small" color="inherit">
                        创建告警规则以监控数据变化
                      </Box>
                    </Box>
                  }
                  sortingDisabled
                  variant="full-page"
                />

                {rulesTotalPages > 1 && onRulesPageChange && (
                  <Pagination
                    currentPageIndex={rulesPage}
                    pagesCount={rulesTotalPages}
                    onChange={({ detail }) => onRulesPageChange(detail.currentPageIndex)}
                  />
                )}
              </SpaceBetween>
            ),
          },
        ]}
      />

      {/* 删除确认对话框 */}
      <Modal
        visible={!!deleteConfirmRule}
        onDismiss={() => setDeleteConfirmRule(null)}
        header="删除告警规则"
        footer={
          <Box float="right">
            <SpaceBetween direction="horizontal" size="xs">
              <Button onClick={() => setDeleteConfirmRule(null)}>取消</Button>
              <Button
                variant="primary"
                onClick={handleDeleteRule}
                loading={isDeleting}
              >
                删除
              </Button>
            </SpaceBetween>
          </Box>
        }
      >
        <SpaceBetween size="m">
          <Box>确定要删除告警规则 "{deleteConfirmRule?.name}" 吗？</Box>
          <Alert type="warning">
            删除后，相关的告警历史记录将被保留，但规则将无法恢复。
          </Alert>
        </SpaceBetween>
      </Modal>

      {/* 告警操作对话框 */}
      <Modal
        visible={!!alertActionModal}
        onDismiss={() => {
          setAlertActionModal(null);
          setActionMessage('');
        }}
        header={
          alertActionModal?.type === 'acknowledge'
            ? '确认告警'
            : alertActionModal?.type === 'resolve'
            ? '解决告警'
            : '暂停告警'
        }
        footer={
          <Box float="right">
            <SpaceBetween direction="horizontal" size="xs">
              <Button
                onClick={() => {
                  setAlertActionModal(null);
                  setActionMessage('');
                }}
              >
                取消
              </Button>
              <Button
                variant="primary"
                onClick={handleAlertAction}
                loading={isProcessing}
              >
                确认
              </Button>
            </SpaceBetween>
          </Box>
        }
      >
        <SpaceBetween size="m">
          <Box>
            规则: {alertActionModal?.instance.ruleName}
            <br />
            消息: {alertActionModal?.instance.message}
          </Box>

          {alertActionModal?.type === 'snooze' ? (
            <FormField label="暂停时长（分钟）">
              <Input
                type="number"
                value={String(snoozeDuration)}
                onChange={({ detail }) =>
                  setSnoozeDuration(parseInt(detail.value) || 60)
                }
              />
            </FormField>
          ) : (
            <FormField label="备注（可选）">
              <Input
                value={actionMessage}
                onChange={({ detail }) => setActionMessage(detail.value)}
                placeholder="添加处理备注..."
              />
            </FormField>
          )}
        </SpaceBetween>
      </Modal>
    </SpaceBetween>
  );
}

// 告警详情卡片
export interface AlertDetailCardProps {
  instance: AlertInstance;
  onAcknowledge?: () => void;
  onResolve?: () => void;
  onSnooze?: () => void;
  onViewRule?: () => void;
}

export function AlertDetailCard({
  instance,
  onAcknowledge,
  onResolve,
  onSnooze,
  onViewRule,
}: AlertDetailCardProps) {
  const severityConfig = SEVERITY_CONFIG[instance.severity];
  const statusConfig = ALERT_STATUS_CONFIG[instance.status];

  return (
    <div
      style={{
        padding: '16px',
        backgroundColor: 'var(--color-background-container-content)',
        borderRadius: '8px',
        border: `2px solid ${
          instance.status === 'triggered'
            ? 'var(--color-border-status-error)'
            : 'var(--color-border-divider-default)'
        }`,
      }}
    >
      <SpaceBetween size="m">
        <SpaceBetween direction="horizontal" size="xs">
          <Badge color={severityConfig.color}>{severityConfig.label}</Badge>
          <StatusIndicator type={statusConfig.statusType}>
            {statusConfig.label}
          </StatusIndicator>
        </SpaceBetween>

        <Box variant="h3">{instance.ruleName}</Box>
        <Box>{instance.message}</Box>

        <ColumnLayout columns={2} variant="text-grid">
          <div>
            <Box variant="awsui-key-label">资源</Box>
            <Box>{instance.resourceName}</Box>
          </div>
          <div>
            <Box variant="awsui-key-label">触发时间</Box>
            <Box>
              {format(new Date(instance.triggeredAt), 'yyyy-MM-dd HH:mm:ss', {
                locale: zhCN,
              })}
            </Box>
          </div>
          {instance.acknowledgedAt && (
            <div>
              <Box variant="awsui-key-label">确认时间</Box>
              <Box>
                {format(new Date(instance.acknowledgedAt), 'yyyy-MM-dd HH:mm:ss', {
                  locale: zhCN,
                })}
                {instance.acknowledgedBy && ` (${instance.acknowledgedBy})`}
              </Box>
            </div>
          )}
          {instance.resolvedAt && (
            <div>
              <Box variant="awsui-key-label">解决时间</Box>
              <Box>
                {format(new Date(instance.resolvedAt), 'yyyy-MM-dd HH:mm:ss', {
                  locale: zhCN,
                })}
                {instance.resolvedBy && ` (${instance.resolvedBy})`}
              </Box>
            </div>
          )}
        </ColumnLayout>

        {instance.status !== 'resolved' && (
          <SpaceBetween direction="horizontal" size="xs">
            {instance.status === 'triggered' && onAcknowledge && (
              <Button onClick={onAcknowledge}>确认</Button>
            )}
            {onResolve && <Button onClick={onResolve}>解决</Button>}
            {onSnooze && <Button onClick={onSnooze}>暂停</Button>}
            {onViewRule && (
              <Button variant="link" onClick={onViewRule}>
                查看规则
              </Button>
            )}
          </SpaceBetween>
        )}
      </SpaceBetween>
    </div>
  );
}
