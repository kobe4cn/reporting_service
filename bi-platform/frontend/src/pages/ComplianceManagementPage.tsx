/**
 * 合规管理页面
 * 提供敏感数据分类、脱敏规则、审计日志、合规报告和访问策略的统一管理界面
 */

import { useState, useEffect, useMemo } from 'react';
import {
  AppLayout,
  BreadcrumbGroup,
  ContentLayout,
  Header,
  SpaceBetween,
  Container,
  Grid,
  Box,
  Tabs,
  Button,
  StatusIndicator,
  ColumnLayout,
  Select,
  DateRangePicker,
  Alert,
  ProgressBar,
  Table,
  Badge,
  Link,
  Flashbar,
  Modal,
  FormField,
  Input,
  Textarea,
  Toggle,
  TextFilter,
  Pagination,
  ButtonDropdown,
  Multiselect,
  SideNavigation,
  Tiles,
} from '@cloudscape-design/components';
import type {
  FlashbarProps,
  SelectProps,
  TableProps,
  DateRangePickerProps,
} from '@cloudscape-design/components';
import ReactECharts from 'echarts-for-react';
import type { EChartsOption } from 'echarts';

import { ComplianceDashboard, SensitiveDataClassifier } from '@/components/governance';
import type {
  MaskingRule,
  MaskingType,
  MaskingConfig,
  AuditLogEntry,
  AuditEventType,
  AuditLogResult,
  ComplianceReport,
  ComplianceReportType,
  AccessPolicy,
  PolicyAction,
  SensitiveDataType,
  SensitivityLevel,
} from '@/types/compliance';
import {
  MASKING_TYPE_LABELS,
  MASKING_TYPE_DESCRIPTIONS,
  ALL_MASKING_TYPES,
  AUDIT_EVENT_TYPE_LABELS,
  AUDIT_LOG_RESULT_LABELS,
  ALL_AUDIT_EVENT_TYPES,
  COMPLIANCE_REPORT_TYPE_LABELS,
  POLICY_ACTION_LABELS,
  SENSITIVE_DATA_TYPE_LABELS,
  ALL_SENSITIVE_DATA_TYPES,
} from '@/types/compliance';

// ==================== Mock 数据 ====================

const mockMaskingRules: MaskingRule[] = [
  {
    id: 'rule-1',
    name: '身份证号部分遮盖',
    description: '保留前4位和后4位，中间用*遮盖',
    maskingType: 'partial',
    sensitiveTypes: ['PII'],
    status: 'active',
    priority: 100,
    config: {
      partial: { prefixLength: 4, suffixLength: 4, maskChar: '*' },
    },
    applyCount: 15620,
    lastAppliedAt: new Date(Date.now() - 3600000).toISOString(),
    tenantId: 'tenant-1',
    createdAt: '2024-01-01T00:00:00Z',
    updatedAt: '2024-01-15T00:00:00Z',
    createdBy: 'admin',
  },
  {
    id: 'rule-2',
    name: '信用卡号遮盖',
    description: '仅显示后4位',
    maskingType: 'partial',
    sensitiveTypes: ['PCI'],
    status: 'active',
    priority: 100,
    config: {
      partial: { prefixLength: 0, suffixLength: 4, maskChar: '*' },
    },
    applyCount: 8920,
    lastAppliedAt: new Date(Date.now() - 7200000).toISOString(),
    tenantId: 'tenant-1',
    createdAt: '2024-01-05T00:00:00Z',
    updatedAt: '2024-01-10T00:00:00Z',
    createdBy: 'admin',
  },
  {
    id: 'rule-3',
    name: '手机号遮盖',
    description: '保留前3位和后4位',
    maskingType: 'partial',
    sensitiveTypes: ['PII'],
    status: 'active',
    priority: 90,
    config: {
      partial: { prefixLength: 3, suffixLength: 4, maskChar: '*' },
    },
    applyCount: 23450,
    lastAppliedAt: new Date(Date.now() - 1800000).toISOString(),
    tenantId: 'tenant-1',
    createdAt: '2024-01-08T00:00:00Z',
    updatedAt: '2024-01-08T00:00:00Z',
    createdBy: 'admin',
  },
  {
    id: 'rule-4',
    name: '邮箱哈希',
    description: '使用 SHA256 哈希邮箱地址',
    maskingType: 'hash',
    sensitiveTypes: ['PII'],
    status: 'active',
    priority: 80,
    config: {
      hash: { algorithm: 'SHA256', useSalt: true },
    },
    applyCount: 5680,
    tenantId: 'tenant-1',
    createdAt: '2024-01-10T00:00:00Z',
    updatedAt: '2024-01-10T00:00:00Z',
    createdBy: 'admin',
  },
];

const mockAuditLogs: AuditLogEntry[] = Array.from({ length: 50 }, (_, i) => {
  const eventTypes: AuditEventType[] = ['DATA_ACCESS', 'DATA_EXPORT', 'PERMISSION_CHANGE', 'CONFIG_CHANGE'];
  const results: AuditLogResult[] = ['success', 'success', 'success', 'failure', 'denied'];
  const users = [
    { id: 'user-1', name: '张三', email: 'zhang.san@company.com' },
    { id: 'user-2', name: '李四', email: 'li.si@company.com' },
    { id: 'user-3', name: '王五', email: 'wang.wu@company.com' },
  ];
  const resources = [
    { type: 'dataset', id: 'ds-1', name: '销售订单数据' },
    { type: 'dashboard', id: 'dash-1', name: '销售分析仪表板' },
    { type: 'report', id: 'rpt-1', name: '月度销售报告' },
  ];

  const user = users[Math.floor(Math.random() * users.length)];
  const resource = resources[Math.floor(Math.random() * resources.length)];
  const eventType = eventTypes[Math.floor(Math.random() * eventTypes.length)];
  const result = results[Math.floor(Math.random() * results.length)];

  return {
    id: `log-${i + 1}`,
    eventType,
    timestamp: new Date(Date.now() - i * 3600000 - Math.random() * 3600000).toISOString(),
    userId: user.id,
    userName: user.name,
    userEmail: user.email,
    ipAddress: `192.168.1.${Math.floor(Math.random() * 255)}`,
    resourceType: resource.type,
    resourceId: resource.id,
    resourceName: resource.name,
    action: eventType === 'DATA_ACCESS' ? 'SELECT' : eventType === 'DATA_EXPORT' ? 'EXPORT' : 'UPDATE',
    result,
    riskScore: Math.floor(Math.random() * 100),
    rowCount: eventType === 'DATA_ACCESS' ? Math.floor(Math.random() * 1000) : undefined,
  };
});

const mockReports: ComplianceReport[] = [
  {
    id: 'report-1',
    name: 'GDPR 合规审计报告 - 2024年1月',
    reportType: 'GDPR',
    status: 'completed',
    dateRange: { start: '2024-01-01', end: '2024-01-31' },
    datasourceIds: ['ds-1', 'ds-2'],
    generatedAt: '2024-02-01T10:00:00Z',
    fileSize: 2456789,
    downloadUrl: '/reports/gdpr-2024-01.pdf',
    summary: {
      tablesScanned: 45,
      fieldsScanned: 890,
      sensitiveFieldsFound: 156,
      maskedFieldsCount: 132,
      complianceRate: 84.6,
      riskAssessment: 'medium',
      issues: [],
    },
    tenantId: 'tenant-1',
    createdAt: '2024-02-01T09:00:00Z',
    updatedAt: '2024-02-01T10:00:00Z',
    createdBy: 'admin',
  },
  {
    id: 'report-2',
    name: 'PCI-DSS 合规报告 - Q4 2023',
    reportType: 'PCI_DSS',
    status: 'completed',
    dateRange: { start: '2023-10-01', end: '2023-12-31' },
    datasourceIds: ['ds-1'],
    generatedAt: '2024-01-05T15:30:00Z',
    fileSize: 1890234,
    downloadUrl: '/reports/pci-q4-2023.pdf',
    summary: {
      tablesScanned: 12,
      fieldsScanned: 156,
      sensitiveFieldsFound: 32,
      maskedFieldsCount: 32,
      complianceRate: 100,
      riskAssessment: 'low',
      issues: [],
    },
    tenantId: 'tenant-1',
    createdAt: '2024-01-05T14:00:00Z',
    updatedAt: '2024-01-05T15:30:00Z',
    createdBy: 'admin',
  },
];

const mockPolicies: AccessPolicy[] = [
  {
    id: 'policy-1',
    name: '敏感数据访问限制',
    description: '限制普通用户访问高敏感级别数据',
    status: 'active',
    priority: 100,
    sensitiveTypes: ['PII', 'PHI', 'PCI'],
    roleIds: ['role-user'],
    conditions: [
      { attribute: 'sensitivityLevel', operator: 'in', value: ['high', 'critical'] },
    ],
    action: 'mask',
    maskingRuleId: 'rule-1',
    tenantId: 'tenant-1',
    createdAt: '2024-01-01T00:00:00Z',
    updatedAt: '2024-01-15T00:00:00Z',
    createdBy: 'admin',
  },
  {
    id: 'policy-2',
    name: '数据导出审计',
    description: '所有数据导出操作强制审计',
    status: 'active',
    priority: 90,
    sensitiveTypes: ALL_SENSITIVE_DATA_TYPES,
    roleIds: [],
    conditions: [],
    action: 'audit',
    tenantId: 'tenant-1',
    createdAt: '2024-01-05T00:00:00Z',
    updatedAt: '2024-01-05T00:00:00Z',
    createdBy: 'admin',
  },
  {
    id: 'policy-3',
    name: '财务数据访问限制',
    description: '仅财务角色可访问财务敏感数据',
    status: 'active',
    priority: 95,
    sensitiveTypes: ['FINANCIAL'],
    roleIds: ['role-user', 'role-analyst'],
    conditions: [],
    action: 'deny',
    tenantId: 'tenant-1',
    createdAt: '2024-01-10T00:00:00Z',
    updatedAt: '2024-01-10T00:00:00Z',
    createdBy: 'admin',
  },
];

// ==================== 子组件 ====================

/**
 * 脱敏规则管理
 */
function MaskingRulesManager({
  onSuccess,
  onError,
}: {
  onSuccess: (message: string) => void;
  onError: (message: string) => void;
}) {
  const [rules, setRules] = useState<MaskingRule[]>(mockMaskingRules);
  const [loading, setLoading] = useState(false);
  const [selectedItems, setSelectedItems] = useState<MaskingRule[]>([]);
  const [filterText, setFilterText] = useState('');
  const [selectedType, setSelectedType] = useState<MaskingType | null>(null);

  // 编辑弹窗
  const [editorVisible, setEditorVisible] = useState(false);
  const [editingRule, setEditingRule] = useState<MaskingRule | null>(null);
  const [editorForm, setEditorForm] = useState({
    name: '',
    description: '',
    maskingType: 'partial' as MaskingType,
    sensitiveTypes: [] as SensitiveDataType[],
    priority: 50,
    config: {} as MaskingConfig,
  });

  const handleCreateRule = () => {
    setEditingRule(null);
    setEditorForm({
      name: '',
      description: '',
      maskingType: 'partial',
      sensitiveTypes: [],
      priority: 50,
      config: {
        partial: { prefixLength: 3, suffixLength: 4, maskChar: '*' },
      },
    });
    setEditorVisible(true);
  };

  const handleEditRule = (rule: MaskingRule) => {
    setEditingRule(rule);
    setEditorForm({
      name: rule.name,
      description: rule.description || '',
      maskingType: rule.maskingType,
      sensitiveTypes: rule.sensitiveTypes,
      priority: rule.priority,
      config: rule.config,
    });
    setEditorVisible(true);
  };

  const handleSaveRule = async () => {
    // 模拟保存
    await new Promise((resolve) => setTimeout(resolve, 1000));
    onSuccess(editingRule ? '规则已更新' : '规则已创建');
    setEditorVisible(false);
  };

  const handleToggleStatus = async (rule: MaskingRule) => {
    setRules((prev) =>
      prev.map((r) =>
        r.id === rule.id
          ? { ...r, status: r.status === 'active' ? 'inactive' : 'active' }
          : r
      )
    );
    onSuccess(`规则已${rule.status === 'active' ? '停用' : '启用'}`);
  };

  const filteredRules = useMemo(() => {
    return rules.filter((rule) => {
      if (filterText && !rule.name.toLowerCase().includes(filterText.toLowerCase())) {
        return false;
      }
      if (selectedType && rule.maskingType !== selectedType) {
        return false;
      }
      return true;
    });
  }, [rules, filterText, selectedType]);

  const typeOptions: SelectProps.Options = [
    { value: '', label: '全部类型' },
    ...ALL_MASKING_TYPES.map((type) => ({
      value: type,
      label: MASKING_TYPE_LABELS[type],
    })),
  ];

  const columnDefinitions: TableProps<MaskingRule>['columnDefinitions'] = [
    {
      id: 'name',
      header: '规则名称',
      cell: (item) => (
        <Link onFollow={() => handleEditRule(item)}>{item.name}</Link>
      ),
      sortingField: 'name',
    },
    {
      id: 'maskingType',
      header: '脱敏类型',
      cell: (item) => <Badge>{MASKING_TYPE_LABELS[item.maskingType]}</Badge>,
      sortingField: 'maskingType',
    },
    {
      id: 'sensitiveTypes',
      header: '适用数据类型',
      cell: (item) => (
        <SpaceBetween direction="horizontal" size="xxs">
          {item.sensitiveTypes.map((type) => (
            <Badge key={type} color="blue">
              {SENSITIVE_DATA_TYPE_LABELS[type]}
            </Badge>
          ))}
        </SpaceBetween>
      ),
    },
    {
      id: 'status',
      header: '状态',
      cell: (item) => (
        <StatusIndicator type={item.status === 'active' ? 'success' : 'stopped'}>
          {item.status === 'active' ? '启用' : '停用'}
        </StatusIndicator>
      ),
      sortingField: 'status',
    },
    {
      id: 'priority',
      header: '优先级',
      cell: (item) => item.priority,
      sortingField: 'priority',
    },
    {
      id: 'applyCount',
      header: '应用次数',
      cell: (item) => item.applyCount.toLocaleString(),
      sortingField: 'applyCount',
    },
    {
      id: 'actions',
      header: '操作',
      cell: (item) => (
        <SpaceBetween direction="horizontal" size="xs">
          <Button variant="inline-link" onClick={() => handleEditRule(item)}>
            编辑
          </Button>
          <Button variant="inline-link" onClick={() => handleToggleStatus(item)}>
            {item.status === 'active' ? '停用' : '启用'}
          </Button>
        </SpaceBetween>
      ),
    },
  ];

  return (
    <SpaceBetween size="l">
      <Table
        loading={loading}
        items={filteredRules}
        columnDefinitions={columnDefinitions}
        selectionType="multi"
        selectedItems={selectedItems}
        onSelectionChange={({ detail }) => setSelectedItems(detail.selectedItems)}
        trackBy="id"
        empty={
          <Box textAlign="center" padding="xl" color="text-body-secondary">
            <SpaceBetween size="m">
              <Box fontWeight="bold">暂无脱敏规则</Box>
              <Button onClick={handleCreateRule}>创建规则</Button>
            </SpaceBetween>
          </Box>
        }
        header={
          <Header
            counter={`(${filteredRules.length})`}
            actions={
              <Button variant="primary" onClick={handleCreateRule}>
                创建规则
              </Button>
            }
            description="配置数据脱敏规则，保护敏感数据安全"
          >
            脱敏规则
          </Header>
        }
        filter={
          <SpaceBetween direction="horizontal" size="m">
            <TextFilter
              filteringText={filterText}
              filteringPlaceholder="搜索规则名称..."
              onChange={({ detail }) => setFilterText(detail.filteringText)}
            />
            <Select
              selectedOption={
                selectedType
                  ? typeOptions.find((o) => o.value === selectedType) || null
                  : typeOptions[0]
              }
              onChange={({ detail }) =>
                setSelectedType((detail.selectedOption?.value as MaskingType) || null)
              }
              options={typeOptions}
            />
          </SpaceBetween>
        }
        stickyHeader
        variant="container"
      />

      {/* 编辑器弹窗 */}
      <Modal
        visible={editorVisible}
        onDismiss={() => setEditorVisible(false)}
        size="medium"
        header={editingRule ? '编辑脱敏规则' : '创建脱敏规则'}
        footer={
          <Box float="right">
            <SpaceBetween direction="horizontal" size="xs">
              <Button onClick={() => setEditorVisible(false)}>取消</Button>
              <Button variant="primary" onClick={handleSaveRule}>
                保存
              </Button>
            </SpaceBetween>
          </Box>
        }
      >
        <SpaceBetween size="l">
          <FormField label="规则名称">
            <Input
              value={editorForm.name}
              onChange={({ detail }) =>
                setEditorForm({ ...editorForm, name: detail.value })
              }
              placeholder="输入规则名称"
            />
          </FormField>
          <FormField label="规则描述">
            <Textarea
              value={editorForm.description}
              onChange={({ detail }) =>
                setEditorForm({ ...editorForm, description: detail.value })
              }
              placeholder="描述规则的用途..."
              rows={2}
            />
          </FormField>
          <FormField label="脱敏类型">
            <Tiles
              value={editorForm.maskingType}
              onChange={({ detail }) =>
                setEditorForm({ ...editorForm, maskingType: detail.value as MaskingType })
              }
              columns={3}
              items={ALL_MASKING_TYPES.map((type) => ({
                value: type,
                label: MASKING_TYPE_LABELS[type],
                description: MASKING_TYPE_DESCRIPTIONS[type],
              }))}
            />
          </FormField>
          <FormField label="适用数据类型">
            <Multiselect
              selectedOptions={editorForm.sensitiveTypes.map((t) => ({
                label: SENSITIVE_DATA_TYPE_LABELS[t],
                value: t,
              }))}
              onChange={({ detail }) =>
                setEditorForm({
                  ...editorForm,
                  sensitiveTypes: detail.selectedOptions.map(
                    (o) => o.value as SensitiveDataType
                  ),
                })
              }
              options={ALL_SENSITIVE_DATA_TYPES.map((type) => ({
                label: SENSITIVE_DATA_TYPE_LABELS[type],
                value: type,
              }))}
              placeholder="选择数据类型"
            />
          </FormField>
          <FormField label="优先级" description="数值越高优先级越高">
            <Input
              type="number"
              value={String(editorForm.priority)}
              onChange={({ detail }) =>
                setEditorForm({ ...editorForm, priority: Number(detail.value) })
              }
            />
          </FormField>
        </SpaceBetween>
      </Modal>
    </SpaceBetween>
  );
}

/**
 * 审计日志查看器
 */
function AuditLogViewer({
  onError,
}: {
  onError: (message: string) => void;
}) {
  const [logs, setLogs] = useState<AuditLogEntry[]>(mockAuditLogs);
  const [loading, setLoading] = useState(false);
  const [filterText, setFilterText] = useState('');
  const [selectedEventType, setSelectedEventType] = useState<AuditEventType | null>(null);
  const [selectedResult, setSelectedResult] = useState<AuditLogResult | null>(null);
  const [currentPage, setCurrentPage] = useState(1);
  const pageSize = 20;

  // 详情弹窗
  const [detailVisible, setDetailVisible] = useState(false);
  const [selectedLog, setSelectedLog] = useState<AuditLogEntry | null>(null);

  const filteredLogs = useMemo(() => {
    return logs.filter((log) => {
      if (filterText) {
        const searchText = filterText.toLowerCase();
        if (
          !log.userName.toLowerCase().includes(searchText) &&
          !log.resourceName.toLowerCase().includes(searchText)
        ) {
          return false;
        }
      }
      if (selectedEventType && log.eventType !== selectedEventType) {
        return false;
      }
      if (selectedResult && log.result !== selectedResult) {
        return false;
      }
      return true;
    });
  }, [logs, filterText, selectedEventType, selectedResult]);

  const paginatedLogs = useMemo(() => {
    const start = (currentPage - 1) * pageSize;
    return filteredLogs.slice(start, start + pageSize);
  }, [filteredLogs, currentPage]);

  const eventTypeOptions: SelectProps.Options = [
    { value: '', label: '全部类型' },
    ...ALL_AUDIT_EVENT_TYPES.map((type) => ({
      value: type,
      label: AUDIT_EVENT_TYPE_LABELS[type],
    })),
  ];

  const resultOptions: SelectProps.Options = [
    { value: '', label: '全部结果' },
    { value: 'success', label: '成功' },
    { value: 'failure', label: '失败' },
    { value: 'denied', label: '拒绝' },
  ];

  const columnDefinitions: TableProps<AuditLogEntry>['columnDefinitions'] = [
    {
      id: 'timestamp',
      header: '时间',
      cell: (item) => new Date(item.timestamp).toLocaleString('zh-CN'),
      sortingField: 'timestamp',
      width: 160,
    },
    {
      id: 'eventType',
      header: '事件类型',
      cell: (item) => <Badge>{AUDIT_EVENT_TYPE_LABELS[item.eventType]}</Badge>,
      sortingField: 'eventType',
      width: 120,
    },
    {
      id: 'user',
      header: '操作用户',
      cell: (item) => (
        <SpaceBetween size="xxs">
          <Box fontWeight="bold">{item.userName}</Box>
          <Box color="text-body-secondary" fontSize="body-s">
            {item.userEmail}
          </Box>
        </SpaceBetween>
      ),
      width: 150,
    },
    {
      id: 'resource',
      header: '资源',
      cell: (item) => (
        <SpaceBetween size="xxs">
          <Box>{item.resourceName}</Box>
          <Box color="text-body-secondary" fontSize="body-s">
            {item.resourceType}
          </Box>
        </SpaceBetween>
      ),
    },
    {
      id: 'action',
      header: '操作',
      cell: (item) => item.action,
      width: 100,
    },
    {
      id: 'result',
      header: '结果',
      cell: (item) => (
        <StatusIndicator
          type={
            item.result === 'success'
              ? 'success'
              : item.result === 'denied'
              ? 'error'
              : 'warning'
          }
        >
          {AUDIT_LOG_RESULT_LABELS[item.result]}
        </StatusIndicator>
      ),
      width: 80,
    },
    {
      id: 'riskScore',
      header: '风险分',
      cell: (item) => (
        <Box
          color={
            (item.riskScore || 0) >= 80
              ? 'text-status-error'
              : (item.riskScore || 0) >= 50
              ? 'text-status-warning'
              : undefined
          }
          fontWeight={(item.riskScore || 0) >= 50 ? 'bold' : undefined}
        >
          {item.riskScore ?? '--'}
        </Box>
      ),
      width: 80,
    },
    {
      id: 'ipAddress',
      header: 'IP 地址',
      cell: (item) => item.ipAddress,
      width: 120,
    },
    {
      id: 'actions',
      header: '操作',
      cell: (item) => (
        <Button
          variant="inline-link"
          onClick={() => {
            setSelectedLog(item);
            setDetailVisible(true);
          }}
        >
          详情
        </Button>
      ),
      width: 80,
    },
  ];

  return (
    <SpaceBetween size="l">
      <Table
        loading={loading}
        items={paginatedLogs}
        columnDefinitions={columnDefinitions}
        trackBy="id"
        empty={
          <Box textAlign="center" padding="xl" color="text-body-secondary">
            <Box fontWeight="bold">暂无审计日志</Box>
          </Box>
        }
        header={
          <Header
            counter={`(${filteredLogs.length})`}
            description="查看系统操作审计日志，追踪敏感数据访问记录"
            actions={
              <Button iconName="download">导出日志</Button>
            }
          >
            审计日志
          </Header>
        }
        filter={
          <SpaceBetween direction="horizontal" size="m">
            <TextFilter
              filteringText={filterText}
              filteringPlaceholder="搜索用户名或资源..."
              onChange={({ detail }) => setFilterText(detail.filteringText)}
            />
            <Select
              selectedOption={
                selectedEventType
                  ? eventTypeOptions.find((o) => o.value === selectedEventType) || null
                  : eventTypeOptions[0]
              }
              onChange={({ detail }) =>
                setSelectedEventType((detail.selectedOption?.value as AuditEventType) || null)
              }
              options={eventTypeOptions}
            />
            <Select
              selectedOption={
                selectedResult
                  ? resultOptions.find((o) => o.value === selectedResult) || null
                  : resultOptions[0]
              }
              onChange={({ detail }) =>
                setSelectedResult((detail.selectedOption?.value as AuditLogResult) || null)
              }
              options={resultOptions}
            />
          </SpaceBetween>
        }
        pagination={
          <Pagination
            currentPageIndex={currentPage}
            pagesCount={Math.ceil(filteredLogs.length / pageSize)}
            onChange={({ detail }) => setCurrentPage(detail.currentPageIndex)}
          />
        }
        stickyHeader
        variant="container"
      />

      {/* 详情弹窗 */}
      <Modal
        visible={detailVisible}
        onDismiss={() => setDetailVisible(false)}
        size="medium"
        header="审计日志详情"
      >
        {selectedLog && (
          <SpaceBetween size="l">
            <ColumnLayout columns={2}>
              <FormField label="事件类型">
                <Badge>{AUDIT_EVENT_TYPE_LABELS[selectedLog.eventType]}</Badge>
              </FormField>
              <FormField label="时间">
                {new Date(selectedLog.timestamp).toLocaleString('zh-CN')}
              </FormField>
              <FormField label="操作用户">
                <Box>{selectedLog.userName} ({selectedLog.userEmail})</Box>
              </FormField>
              <FormField label="IP 地址">
                {selectedLog.ipAddress}
              </FormField>
              <FormField label="资源">
                {selectedLog.resourceName} ({selectedLog.resourceType})
              </FormField>
              <FormField label="操作">
                {selectedLog.action}
              </FormField>
              <FormField label="结果">
                <StatusIndicator
                  type={
                    selectedLog.result === 'success'
                      ? 'success'
                      : selectedLog.result === 'denied'
                      ? 'error'
                      : 'warning'
                  }
                >
                  {AUDIT_LOG_RESULT_LABELS[selectedLog.result]}
                </StatusIndicator>
              </FormField>
              <FormField label="风险评分">
                {selectedLog.riskScore ?? '--'}
              </FormField>
            </ColumnLayout>
            {selectedLog.rowCount !== undefined && (
              <FormField label="返回记录数">
                {selectedLog.rowCount.toLocaleString()}
              </FormField>
            )}
            {selectedLog.query && (
              <FormField label="查询语句">
                <Box padding="s" variant="code">
                  <code>{selectedLog.query}</code>
                </Box>
              </FormField>
            )}
          </SpaceBetween>
        )}
      </Modal>
    </SpaceBetween>
  );
}

/**
 * 合规报告管理
 */
function ComplianceReportsManager({
  onSuccess,
  onError,
}: {
  onSuccess: (message: string) => void;
  onError: (message: string) => void;
}) {
  const [reports, setReports] = useState<ComplianceReport[]>(mockReports);
  const [loading, setLoading] = useState(false);

  // 创建报告弹窗
  const [createVisible, setCreateVisible] = useState(false);
  const [createForm, setCreateForm] = useState({
    name: '',
    reportType: 'GDPR' as ComplianceReportType,
    startDate: '',
    endDate: '',
  });

  const handleCreateReport = async () => {
    setLoading(true);
    try {
      await new Promise((resolve) => setTimeout(resolve, 2000));
      onSuccess('报告生成任务已提交');
      setCreateVisible(false);
    } finally {
      setLoading(false);
    }
  };

  const reportTypeOptions: SelectProps.Options = [
    { value: 'GDPR', label: 'GDPR 合规报告' },
    { value: 'HIPAA', label: 'HIPAA 合规报告' },
    { value: 'PCI_DSS', label: 'PCI-DSS 合规报告' },
    { value: 'SOX', label: 'SOX 合规报告' },
    { value: 'CUSTOM', label: '自定义报告' },
  ];

  const columnDefinitions: TableProps<ComplianceReport>['columnDefinitions'] = [
    {
      id: 'name',
      header: '报告名称',
      cell: (item) => item.name,
      sortingField: 'name',
    },
    {
      id: 'reportType',
      header: '报告类型',
      cell: (item) => <Badge>{COMPLIANCE_REPORT_TYPE_LABELS[item.reportType]}</Badge>,
      sortingField: 'reportType',
    },
    {
      id: 'dateRange',
      header: '时间范围',
      cell: (item) => `${item.dateRange.start} - ${item.dateRange.end}`,
    },
    {
      id: 'status',
      header: '状态',
      cell: (item) => (
        <StatusIndicator
          type={
            item.status === 'completed'
              ? 'success'
              : item.status === 'generating'
              ? 'in-progress'
              : item.status === 'failed'
              ? 'error'
              : 'pending'
          }
        >
          {item.status === 'completed'
            ? '已完成'
            : item.status === 'generating'
            ? '生成中'
            : item.status === 'failed'
            ? '失败'
            : '草稿'}
        </StatusIndicator>
      ),
      sortingField: 'status',
    },
    {
      id: 'complianceRate',
      header: '合规率',
      cell: (item) =>
        item.summary ? (
          <ProgressBar
            value={item.summary.complianceRate}
            status={item.summary.complianceRate < 80 ? 'error' : undefined}
            additionalInfo={`${item.summary.complianceRate.toFixed(1)}%`}
          />
        ) : (
          '--'
        ),
    },
    {
      id: 'generatedAt',
      header: '生成时间',
      cell: (item) =>
        item.generatedAt ? new Date(item.generatedAt).toLocaleString('zh-CN') : '--',
      sortingField: 'generatedAt',
    },
    {
      id: 'actions',
      header: '操作',
      cell: (item) => (
        <SpaceBetween direction="horizontal" size="xs">
          {item.status === 'completed' && item.downloadUrl && (
            <Button variant="inline-link" iconName="download">
              下载
            </Button>
          )}
          <Button variant="inline-link">查看</Button>
        </SpaceBetween>
      ),
    },
  ];

  return (
    <SpaceBetween size="l">
      <Table
        loading={loading}
        items={reports}
        columnDefinitions={columnDefinitions}
        trackBy="id"
        empty={
          <Box textAlign="center" padding="xl" color="text-body-secondary">
            <SpaceBetween size="m">
              <Box fontWeight="bold">暂无合规报告</Box>
              <Button onClick={() => setCreateVisible(true)}>创建报告</Button>
            </SpaceBetween>
          </Box>
        }
        header={
          <Header
            counter={`(${reports.length})`}
            actions={
              <Button variant="primary" onClick={() => setCreateVisible(true)}>
                创建报告
              </Button>
            }
            description="生成和管理各类合规审计报告"
          >
            合规报告
          </Header>
        }
        stickyHeader
        variant="container"
      />

      {/* 创建报告弹窗 */}
      <Modal
        visible={createVisible}
        onDismiss={() => setCreateVisible(false)}
        header="创建合规报告"
        footer={
          <Box float="right">
            <SpaceBetween direction="horizontal" size="xs">
              <Button onClick={() => setCreateVisible(false)}>取消</Button>
              <Button variant="primary" onClick={handleCreateReport} loading={loading}>
                生成报告
              </Button>
            </SpaceBetween>
          </Box>
        }
      >
        <SpaceBetween size="l">
          <FormField label="报告名称">
            <Input
              value={createForm.name}
              onChange={({ detail }) =>
                setCreateForm({ ...createForm, name: detail.value })
              }
              placeholder="输入报告名称"
            />
          </FormField>
          <FormField label="报告类型">
            <Select
              selectedOption={
                reportTypeOptions.find((o) => o.value === createForm.reportType) || null
              }
              onChange={({ detail }) =>
                setCreateForm({
                  ...createForm,
                  reportType: detail.selectedOption?.value as ComplianceReportType,
                })
              }
              options={reportTypeOptions}
            />
          </FormField>
          <ColumnLayout columns={2}>
            <FormField label="开始日期">
              <Input
                value={createForm.startDate}
                placeholder="YYYY-MM-DD"
                onChange={({ detail }) =>
                  setCreateForm({ ...createForm, startDate: detail.value })
                }
              />
            </FormField>
            <FormField label="结束日期">
              <Input
                value={createForm.endDate}
                placeholder="YYYY-MM-DD"
                onChange={({ detail }) =>
                  setCreateForm({ ...createForm, endDate: detail.value })
                }
              />
            </FormField>
          </ColumnLayout>
        </SpaceBetween>
      </Modal>
    </SpaceBetween>
  );
}

/**
 * 访问策略管理
 */
function AccessPoliciesManager({
  onSuccess,
  onError,
}: {
  onSuccess: (message: string) => void;
  onError: (message: string) => void;
}) {
  const [policies, setPolicies] = useState<AccessPolicy[]>(mockPolicies);
  const [loading, setLoading] = useState(false);

  const handleToggleStatus = async (policy: AccessPolicy) => {
    setPolicies((prev) =>
      prev.map((p) =>
        p.id === policy.id
          ? { ...p, status: p.status === 'active' ? 'inactive' : 'active' }
          : p
      )
    );
    onSuccess(`策略已${policy.status === 'active' ? '停用' : '启用'}`);
  };

  const columnDefinitions: TableProps<AccessPolicy>['columnDefinitions'] = [
    {
      id: 'name',
      header: '策略名称',
      cell: (item) => (
        <SpaceBetween size="xxs">
          <Box fontWeight="bold">{item.name}</Box>
          {item.description && (
            <Box color="text-body-secondary" fontSize="body-s">
              {item.description}
            </Box>
          )}
        </SpaceBetween>
      ),
      sortingField: 'name',
    },
    {
      id: 'action',
      header: '动作',
      cell: (item) => (
        <Badge
          color={
            item.action === 'deny'
              ? 'red'
              : item.action === 'mask'
              ? 'blue'
              : item.action === 'audit'
              ? 'grey'
              : 'green'
          }
        >
          {POLICY_ACTION_LABELS[item.action]}
        </Badge>
      ),
      sortingField: 'action',
    },
    {
      id: 'sensitiveTypes',
      header: '数据类型',
      cell: (item) => (
        <SpaceBetween direction="horizontal" size="xxs">
          {item.sensitiveTypes.slice(0, 3).map((type) => (
            <Badge key={type}>{SENSITIVE_DATA_TYPE_LABELS[type]}</Badge>
          ))}
          {item.sensitiveTypes.length > 3 && (
            <Badge>+{item.sensitiveTypes.length - 3}</Badge>
          )}
        </SpaceBetween>
      ),
    },
    {
      id: 'status',
      header: '状态',
      cell: (item) => (
        <StatusIndicator type={item.status === 'active' ? 'success' : 'stopped'}>
          {item.status === 'active' ? '启用' : '停用'}
        </StatusIndicator>
      ),
      sortingField: 'status',
    },
    {
      id: 'priority',
      header: '优先级',
      cell: (item) => item.priority,
      sortingField: 'priority',
    },
    {
      id: 'actions',
      header: '操作',
      cell: (item) => (
        <SpaceBetween direction="horizontal" size="xs">
          <Button variant="inline-link">编辑</Button>
          <Button variant="inline-link" onClick={() => handleToggleStatus(item)}>
            {item.status === 'active' ? '停用' : '启用'}
          </Button>
        </SpaceBetween>
      ),
    },
  ];

  return (
    <Table
      loading={loading}
      items={policies}
      columnDefinitions={columnDefinitions}
      trackBy="id"
      empty={
        <Box textAlign="center" padding="xl" color="text-body-secondary">
          <SpaceBetween size="m">
            <Box fontWeight="bold">暂无访问策略</Box>
            <Button>创建策略</Button>
          </SpaceBetween>
        </Box>
      }
      header={
        <Header
          counter={`(${policies.length})`}
          actions={
            <Button variant="primary">创建策略</Button>
          }
          description="配置敏感数据的访问控制策略"
        >
          访问策略
        </Header>
      }
      stickyHeader
      variant="container"
    />
  );
}

// ==================== 主组件 ====================

export default function ComplianceManagementPage() {
  // 状态管理
  const [activeTab, setActiveTab] = useState('overview');
  const [flashItems, setFlashItems] = useState<FlashbarProps.MessageDefinition[]>([]);

  const showSuccess = (message: string) => {
    setFlashItems([
      {
        type: 'success',
        content: message,
        dismissible: true,
        onDismiss: () => setFlashItems([]),
      },
    ]);
  };

  const showError = (message: string) => {
    setFlashItems([
      {
        type: 'error',
        content: message,
        dismissible: true,
        onDismiss: () => setFlashItems([]),
      },
    ]);
  };

  return (
    <AppLayout
      contentType="default"
      breadcrumbs={
        <BreadcrumbGroup
          items={[
            { text: '首页', href: '/' },
            { text: '数据治理', href: '/governance' },
            { text: '合规管理', href: '/governance/compliance' },
          ]}
        />
      }
      content={
        <ContentLayout
          header={
            <Header
              variant="h1"
              description="管理敏感数据分类、脱敏规则、审计日志和合规报告，确保数据安全合规"
            >
              合规管理
            </Header>
          }
        >
          <SpaceBetween size="l">
            <Flashbar items={flashItems} />

            <Tabs
              activeTabId={activeTab}
              onChange={({ detail }) => setActiveTab(detail.activeTabId)}
              tabs={[
                {
                  id: 'overview',
                  label: '概览',
                  content: <ComplianceDashboard onError={showError} />,
                },
                {
                  id: 'sensitive-data',
                  label: '敏感数据分类',
                  content: (
                    <SensitiveDataClassifier
                      onSuccess={showSuccess}
                      onError={showError}
                    />
                  ),
                },
                {
                  id: 'masking',
                  label: '脱敏规则',
                  content: (
                    <MaskingRulesManager
                      onSuccess={showSuccess}
                      onError={showError}
                    />
                  ),
                },
                {
                  id: 'audit',
                  label: '审计日志',
                  content: <AuditLogViewer onError={showError} />,
                },
                {
                  id: 'reports',
                  label: '合规报告',
                  content: (
                    <ComplianceReportsManager
                      onSuccess={showSuccess}
                      onError={showError}
                    />
                  ),
                },
                {
                  id: 'policies',
                  label: '访问策略',
                  content: (
                    <AccessPoliciesManager
                      onSuccess={showSuccess}
                      onError={showError}
                    />
                  ),
                },
              ]}
            />
          </SpaceBetween>
        </ContentLayout>
      }
      navigationHide
    />
  );
}
