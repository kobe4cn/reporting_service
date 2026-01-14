/**
 * 报表列表页面
 *
 * 展示报表列表，支持搜索、筛选、分页和 CRUD 操作
 * 支持三种报表类型：即时报表、定时报表、分页报表
 */

import { useState, useEffect, useCallback } from 'react';
import {
  Box,
  Button,
  Header,
  SpaceBetween,
  Table,
  TextFilter,
  Pagination,
  Badge,
  Link,
  ButtonDropdown,
  Spinner,
  Modal,
  FormField,
  Input,
  Textarea,
  Select,
  Alert,
  ColumnLayout,
  Container,
  Toggle,
  DatePicker,
  TimeInput,
} from '@cloudscape-design/components';
import { reportService, CreateReportRequest } from '@/services/report.service';
import type { Report, ReportType, ReportStatus, ExportFormat } from '@/types';

// 报表类型映射到后端
const REPORT_TYPE_MAP: Record<string, ReportType> = {
  adhoc: 'dashboard_snapshot',
  scheduled: 'data_export',
  paginated: 'custom',
};

// 报表类型显示名称
const REPORT_TYPE_LABELS: Record<string, string> = {
  dashboard_snapshot: '仪表板快照',
  data_export: '数据导出',
  custom: '自定义报表',
  summary: '汇总报表',
  adhoc: '即时报表',
  scheduled: '定时报表',
  paginated: '分页报表',
};

// 导出格式选项
const FORMAT_OPTIONS = [
  { label: 'PDF', value: 'pdf' },
  { label: 'Excel', value: 'excel' },
  { label: 'CSV', value: 'csv' },
  { label: 'HTML', value: 'html' },
];

export default function ReportListPage() {
  const [reports, setReports] = useState<Report[]>([]);
  const [loading, setLoading] = useState(true);
  const [filterText, setFilterText] = useState('');
  const [currentPage, setCurrentPage] = useState(1);
  const [totalPages, setTotalPages] = useState(1);
  const [total, setTotal] = useState(0);
  const pageSize = 10;

  // 创建报表对话框状态
  const [showCreateModal, setShowCreateModal] = useState(false);
  const [createReportType, setCreateReportType] = useState<string>('');
  const [formName, setFormName] = useState('');
  const [formDescription, setFormDescription] = useState('');
  const [formFormat, setFormFormat] = useState<ExportFormat>('pdf');
  const [formDashboardId, setFormDashboardId] = useState('');

  // 定时报表配置
  const [scheduleEnabled, setScheduleEnabled] = useState(false);
  const [scheduleCron, setScheduleCron] = useState('0 9 * * *');
  const [scheduleTimezone, setScheduleTimezone] = useState('Asia/Shanghai');

  // 操作状态
  const [creating, setCreating] = useState(false);
  const [executing, setExecuting] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  // 加载报表列表
  const loadReports = useCallback(async () => {
    try {
      setLoading(true);
      setError(null);
      const response = await reportService.list({
        page: currentPage,
        pageSize,
        search: filterText || undefined,
      });
      setReports(response.items || []);
      setTotal(response.total || 0);
      setTotalPages(response.totalPages || Math.ceil((response.total || 0) / pageSize));
    } catch (err: any) {
      console.error('Failed to load reports:', err);
      setError(err.message || '加载报表列表失败');
      setReports([]);
    } finally {
      setLoading(false);
    }
  }, [currentPage, filterText]);

  useEffect(() => {
    loadReports();
  }, [loadReports]);

  // 重置表单
  const resetForm = useCallback(() => {
    setFormName('');
    setFormDescription('');
    setFormFormat('pdf');
    setFormDashboardId('');
    setScheduleEnabled(false);
    setScheduleCron('0 9 * * *');
    setScheduleTimezone('Asia/Shanghai');
    setError(null);
  }, []);

  // 打开创建对话框
  const handleOpenCreate = useCallback((reportType: string) => {
    resetForm();
    setCreateReportType(reportType);
    // 定时报表默认开启调度
    if (reportType === 'scheduled') {
      setScheduleEnabled(true);
    }
    setShowCreateModal(true);
  }, [resetForm]);

  // 创建报表
  const handleCreateReport = useCallback(async () => {
    if (!formName.trim()) {
      setError('请输入报表名称');
      return;
    }

    try {
      setCreating(true);
      setError(null);

      // 映射报表类型到后端格式
      const backendType = REPORT_TYPE_MAP[createReportType] || 'data_export';

      const request: CreateReportRequest = {
        name: formName.trim(),
        description: formDescription.trim() || undefined,
        dashboardId: formDashboardId || '',
        config: {
          format: formFormat,
        },
      };

      // 如果是定时报表，添加调度配置
      if (scheduleEnabled) {
        request.schedule = {
          enabled: true,
          cronExpression: scheduleCron,
          timezone: scheduleTimezone,
          exportFormat: formFormat,
          recipients: [],
        };
      }

      await reportService.create(request);
      setShowCreateModal(false);
      resetForm();
      loadReports();
    } catch (err: any) {
      console.error('Failed to create report:', err);
      setError(err.message || '创建报表失败');
    } finally {
      setCreating(false);
    }
  }, [
    formName,
    formDescription,
    formFormat,
    formDashboardId,
    createReportType,
    scheduleEnabled,
    scheduleCron,
    scheduleTimezone,
    resetForm,
    loadReports,
  ]);

  // 运行报表（执行）
  const handleRunReport = useCallback(async (reportId: string) => {
    try {
      setExecuting(reportId);
      await reportService.execute(reportId);
      loadReports();
    } catch (err: any) {
      console.error('Failed to execute report:', err);
      setError(err.message || '执行报表失败');
    } finally {
      setExecuting(null);
    }
  }, [loadReports]);

  // 删除报表
  const handleDeleteReport = useCallback(async (reportId: string) => {
    if (!window.confirm('确定要删除此报表吗？')) return;

    try {
      await reportService.delete(reportId);
      loadReports();
    } catch (err: any) {
      console.error('Failed to delete report:', err);
      setError(err.message || '删除报表失败');
    }
  }, [loadReports]);

  const getStatusBadge = (status: ReportStatus) => {
    const colors: Record<string, 'green' | 'blue' | 'red' | 'grey'> = {
      active: 'green',
      paused: 'grey',
      draft: 'grey',
      archived: 'grey',
      running: 'blue',
      failed: 'red',
      scheduled: 'blue',
    };
    const labels: Record<string, string> = {
      active: '活动',
      paused: '已暂停',
      draft: '草稿',
      archived: '已归档',
      running: '运行中',
      failed: '失败',
      scheduled: '已调度',
    };
    return <Badge color={colors[status] || 'grey'}>{labels[status] || status}</Badge>;
  };

  const getTypeBadge = (type: ReportType | string) => {
    const label = REPORT_TYPE_LABELS[type] || type;
    return <Badge>{label}</Badge>;
  };

  const getLastRunStatus = (report: Report) => {
    if (!report.lastRunAt) return '-';
    const status = report.lastRunStatus;
    const time = new Date(report.lastRunAt).toLocaleString('zh-CN');
    if (status === 'success') {
      return <span style={{ color: 'green' }}>{time} ✓</span>;
    } else if (status === 'failed') {
      return <span style={{ color: 'red' }}>{time} ✗</span>;
    }
    return time;
  };

  // 获取报表创建对话框标题
  const getCreateModalTitle = () => {
    switch (createReportType) {
      case 'adhoc':
        return '创建即时报表';
      case 'scheduled':
        return '创建定时报表';
      case 'paginated':
        return '创建分页报表';
      default:
        return '创建报表';
    }
  };

  // 获取报表创建对话框描述
  const getCreateModalDescription = () => {
    switch (createReportType) {
      case 'adhoc':
        return '即时报表可以手动触发生成，适合一次性数据导出需求';
      case 'scheduled':
        return '定时报表会按照设定的时间自动生成并发送给收件人';
      case 'paginated':
        return '分页报表支持交互式参数和分页浏览，适合大量数据的展示';
      default:
        return '';
    }
  };

  return (
    <SpaceBetween size="l">
      <Header
        variant="h1"
        description="创建和管理自动化报表"
        actions={
          <ButtonDropdown
            items={[
              { id: 'adhoc', text: '即时报表', description: '手动触发一次性报表' },
              { id: 'scheduled', text: '定时报表', description: '按计划自动生成报表' },
              { id: 'paginated', text: '分页报表', description: '交互式分页报表' },
            ]}
            variant="primary"
            onItemClick={({ detail }) => handleOpenCreate(detail.id)}
          >
            创建报表
          </ButtonDropdown>
        }
      >
        报表
      </Header>

      {/* 错误提示 */}
      {error && (
        <Alert type="error" dismissible onDismiss={() => setError(null)}>
          {error}
        </Alert>
      )}

      <Table
        loading={loading}
        loadingText="加载报表中..."
        columnDefinitions={[
          {
            id: 'name',
            header: '名称',
            cell: (item) => <Link href={`/reports/${item.id}`}>{item.name}</Link>,
            sortingField: 'name',
          },
          {
            id: 'type',
            header: '类型',
            cell: (item) => getTypeBadge(item.reportType),
          },
          {
            id: 'format',
            header: '格式',
            cell: (item) => item.config?.format?.toUpperCase() || '-',
          },
          {
            id: 'status',
            header: '状态',
            cell: (item) => getStatusBadge(item.status),
          },
          {
            id: 'lastRun',
            header: '最后运行',
            cell: (item) => getLastRunStatus(item),
          },
          {
            id: 'actions',
            header: '操作',
            cell: (item) => (
              <SpaceBetween direction="horizontal" size="xs">
                <Button
                  variant="link"
                  onClick={() => handleRunReport(item.id)}
                  loading={executing === item.id}
                >
                  立即运行
                </Button>
                <Button variant="link" href={`/reports/${item.id}/edit`}>
                  编辑
                </Button>
                <Button variant="link" onClick={() => handleDeleteReport(item.id)}>
                  删除
                </Button>
              </SpaceBetween>
            ),
          },
        ]}
        items={reports}
        filter={
          <TextFilter
            filteringText={filterText}
            filteringPlaceholder="搜索报表"
            onChange={({ detail }) => {
              setFilterText(detail.filteringText);
              setCurrentPage(1);
            }}
          />
        }
        pagination={
          <Pagination
            currentPageIndex={currentPage}
            pagesCount={totalPages}
            onChange={({ detail }) => setCurrentPage(detail.currentPageIndex)}
          />
        }
        empty={
          <Box textAlign="center" color="inherit" padding="l">
            <SpaceBetween size="m">
              <b>暂无报表</b>
              <Box color="text-body-secondary">
                创建您的第一个报表来开始
              </Box>
              <Button onClick={() => handleOpenCreate('adhoc')}>创建报表</Button>
            </SpaceBetween>
          </Box>
        }
      />

      {/* 创建报表对话框 */}
      <Modal
        visible={showCreateModal}
        size="medium"
        onDismiss={() => {
          setShowCreateModal(false);
          resetForm();
        }}
        header={getCreateModalTitle()}
        footer={
          <Box float="right">
            <SpaceBetween direction="horizontal" size="xs">
              <Button
                variant="link"
                onClick={() => {
                  setShowCreateModal(false);
                  resetForm();
                }}
              >
                取消
              </Button>
              <Button
                variant="primary"
                onClick={handleCreateReport}
                loading={creating}
                disabled={!formName.trim()}
              >
                创建
              </Button>
            </SpaceBetween>
          </Box>
        }
      >
        <SpaceBetween size="l">
          {/* 类型说明 */}
          <Alert type="info">{getCreateModalDescription()}</Alert>

          {/* 错误提示 */}
          {error && <Alert type="error">{error}</Alert>}

          {/* 基本信息 */}
          <Container header={<Header variant="h3">基本信息</Header>}>
            <SpaceBetween size="m">
              <FormField label="报表名称" description="为报表设置一个易于识别的名称">
                <Input
                  value={formName}
                  onChange={({ detail }) => setFormName(detail.value)}
                  placeholder="例如：每日销售报表、月度用户分析"
                />
              </FormField>

              <FormField label="描述" description="可选，添加报表的用途说明">
                <Textarea
                  value={formDescription}
                  onChange={({ detail }) => setFormDescription(detail.value)}
                  placeholder="描述这个报表的用途..."
                  rows={2}
                />
              </FormField>

              <FormField label="导出格式" description="选择报表的输出格式">
                <Select
                  selectedOption={
                    FORMAT_OPTIONS.find((opt) => opt.value === formFormat) || FORMAT_OPTIONS[0]
                  }
                  onChange={({ detail }) =>
                    setFormFormat(detail.selectedOption.value as ExportFormat)
                  }
                  options={FORMAT_OPTIONS}
                />
              </FormField>

              <FormField
                label="关联仪表板 ID"
                description="可选，关联一个仪表板作为数据源"
              >
                <Input
                  value={formDashboardId}
                  onChange={({ detail }) => setFormDashboardId(detail.value)}
                  placeholder="输入仪表板 ID"
                />
              </FormField>
            </SpaceBetween>
          </Container>

          {/* 定时配置（仅定时报表显示） */}
          {(createReportType === 'scheduled' || scheduleEnabled) && (
            <Container header={<Header variant="h3">调度配置</Header>}>
              <SpaceBetween size="m">
                <FormField label="启用定时调度">
                  <Toggle
                    checked={scheduleEnabled}
                    onChange={({ detail }) => setScheduleEnabled(detail.checked)}
                  >
                    {scheduleEnabled ? '已启用' : '未启用'}
                  </Toggle>
                </FormField>

                {scheduleEnabled && (
                  <>
                    <FormField
                      label="Cron 表达式"
                      description="定义报表生成的时间规则，例如：0 9 * * * 表示每天早上9点"
                    >
                      <Input
                        value={scheduleCron}
                        onChange={({ detail }) => setScheduleCron(detail.value)}
                        placeholder="0 9 * * *"
                      />
                    </FormField>

                    <FormField label="时区" description="报表调度使用的时区">
                      <Select
                        selectedOption={{ label: scheduleTimezone, value: scheduleTimezone }}
                        onChange={({ detail }) =>
                          setScheduleTimezone(detail.selectedOption.value || 'Asia/Shanghai')
                        }
                        options={[
                          { label: 'Asia/Shanghai (中国标准时间)', value: 'Asia/Shanghai' },
                          { label: 'UTC (协调世界时)', value: 'UTC' },
                          { label: 'America/New_York (美国东部时间)', value: 'America/New_York' },
                          { label: 'Europe/London (伦敦时间)', value: 'Europe/London' },
                        ]}
                      />
                    </FormField>

                    {/* Cron 快捷选项 */}
                    <FormField label="常用调度" description="点击快速设置">
                      <SpaceBetween direction="horizontal" size="xs">
                        <Button variant="link" onClick={() => setScheduleCron('0 9 * * *')}>
                          每天 9:00
                        </Button>
                        <Button variant="link" onClick={() => setScheduleCron('0 9 * * 1')}>
                          每周一 9:00
                        </Button>
                        <Button variant="link" onClick={() => setScheduleCron('0 9 1 * *')}>
                          每月1日 9:00
                        </Button>
                        <Button variant="link" onClick={() => setScheduleCron('0 9 1 1,4,7,10 *')}>
                          每季度
                        </Button>
                      </SpaceBetween>
                    </FormField>
                  </>
                )}
              </SpaceBetween>
            </Container>
          )}
        </SpaceBetween>
      </Modal>
    </SpaceBetween>
  );
}
