/**
 * 报表相关类型定义
 * 对应后端: backend/report-service/src/models.rs
 */

import type { BaseEntity, Status, Margins, ExportFormat } from './common';

// 报表类型（与后端 ReportType 枚举对应）
export type ReportType =
  | 'dashboard_snapshot' // 仪表板快照
  | 'data_export'        // 数据导出
  | 'custom'             // 自定义报表
  | 'summary';           // 汇总报表

// 报表状态（与后端 ReportStatus 枚举对应）
export type ReportStatus = 'draft' | 'active' | 'paused' | 'archived';

// 页面尺寸
export type PageSize = 'a4' | 'a3' | 'letter' | 'legal' | 'custom';

// 页面方向
export type Orientation = 'portrait' | 'landscape';

// 报表区块类型
export type SectionType = 'text' | 'chart' | 'table' | 'image' | 'page_break';

// 参数数据类型
export type ParameterDataType =
  | 'string'
  | 'integer'
  | 'float'
  | 'boolean'
  | 'date'
  | 'datetime'
  | 'list';

// 收件人类型
export type RecipientType = 'email' | 'user' | 'group' | 'webhook';

// 报表实体
export interface Report extends BaseEntity {
  name: string;
  description?: string;
  reportType: ReportType;
  dashboardId?: string;
  templateId?: string;
  config: ReportConfig;
  parameters?: ReportParameter[];
  schedule?: ReportSchedule;
  status: ReportStatus;
  lastRunAt?: string;
  lastRunStatus?: 'success' | 'failed';
  lastRunError?: string;
}

// 报表配置（与后端 ReportConfig 对应）
export interface ReportConfig {
  // 导出格式
  format?: ExportFormat;
  // 页面设置
  pageSize?: PageSize;
  customPageSize?: {
    width: number;
    height: number;
    unit: 'mm' | 'in' | 'px';
  };
  orientation?: Orientation;
  margins?: Margins;
  // 过滤器
  filters?: ReportFilter[];
  // 参数
  parameters?: Record<string, unknown>;
  // 包含的 Widget
  includedWidgets?: string[];
  // 时间范围
  timeRange?: TimeRange;
  // 页面元素
  header?: ReportSection;
  footer?: ReportSection;
  sections?: ReportSection[];
  pageNumbers?: PageNumberConfig;
  watermark?: WatermarkConfig;
}

// 报表过滤器
export interface ReportFilter {
  fieldId: string;
  operator: FilterOperator;
  value: unknown;
}

// 过滤器操作符
export type FilterOperator =
  | 'equal'
  | 'not_equal'
  | 'in'
  | 'not_in'
  | 'greater_than'
  | 'greater_equal'
  | 'less_than'
  | 'less_equal'
  | 'between'
  | 'like'
  | 'is_null'
  | 'is_not_null';

// 时间范围
export interface TimeRange {
  type: 'relative' | 'absolute';
  start?: string;
  end?: string;
  relativeValue?: number;
  relativeUnit?: 'hour' | 'day' | 'week' | 'month' | 'year';
}

// 报表区块
export interface ReportSection {
  id: string;
  sectionType: SectionType;
  content: SectionContent;
  style?: SectionStyle;
  pageBreakBefore?: boolean;
  pageBreakAfter?: boolean;
}

// 区块内容
export type SectionContent =
  | TextSectionContent
  | ChartSectionContent
  | TableSectionContent
  | ImageSectionContent;

// 文本区块内容
export interface TextSectionContent {
  type: 'text';
  text: string;
  format: 'plain' | 'html' | 'markdown';
}

// 图表区块内容
export interface ChartSectionContent {
  type: 'chart';
  widgetId?: string;
  chartConfig?: Record<string, unknown>;
}

// 表格区块内容
export interface TableSectionContent {
  type: 'table';
  widgetId?: string;
  datasetId?: string;
  columns?: string[];
  pageSize?: number;
}

// 图片区块内容
export interface ImageSectionContent {
  type: 'image';
  src: string;
  alt?: string;
  width?: number;
  height?: number;
}

// 区块样式
export interface SectionStyle {
  backgroundColor?: string;
  padding?: number | Margins;
  border?: {
    width: number;
    color: string;
    style: 'solid' | 'dashed' | 'dotted';
  };
  textAlign?: 'left' | 'center' | 'right';
  fontSize?: number;
  fontWeight?: 'normal' | 'bold';
  color?: string;
}

// 页码配置
export interface PageNumberConfig {
  show: boolean;
  position: 'header' | 'footer';
  alignment: 'left' | 'center' | 'right';
  format: 'page' | 'page_of_total';
  startFrom: number;
}

// 水印配置
export interface WatermarkConfig {
  enabled: boolean;
  text: string;
  fontSize: number;
  color: string;
  opacity: number;
  angle: number;
}

// 报表参数
export interface ReportParameter {
  id: string;
  name: string;
  label: string;
  dataType: ParameterDataType;
  defaultValue?: unknown;
  required: boolean;
  allowMultiple?: boolean;
  options?: ParameterOption[];
  validation?: ParameterValidation;
}

// 参数选项
export interface ParameterOption {
  label: string;
  value: unknown;
}

// 参数验证
export interface ParameterValidation {
  min?: number;
  max?: number;
  pattern?: string;
  message?: string;
}

// 报表调度
export interface ReportSchedule {
  enabled: boolean;
  cronExpression: string;
  timezone: string;
  exportFormat: ExportFormat;
  recipients: Recipient[];
  emailSubject?: string;
  emailBody?: string;
  lastRunAt?: string;
  nextRunAt?: string;
  retryOnFailure?: boolean;
  maxRetries?: number;
}

// 收件人
export interface Recipient {
  recipientType: RecipientType;
  value: string;
  name?: string;
}

// 报表模板
export interface ReportTemplate {
  id: string;
  name: string;
  description?: string;
  category: string;
  thumbnail?: string;
  config: ReportConfig;
  isSystem: boolean;
  createdAt: string;
  updatedAt: string;
}

// 报表执行记录
export interface ReportExecution {
  id: string;
  reportId: string;
  status: 'pending' | 'running' | 'completed' | 'failed' | 'cancelled';
  startedAt: string;
  completedAt?: string;
  durationMs?: number;
  parameters?: Record<string, unknown>;
  outputUrl?: string;
  outputFormat?: ExportFormat;
  error?: string;
  triggeredBy: 'manual' | 'schedule' | 'api';
  userId?: string;
}

// 创建报表请求
export interface CreateReportRequest {
  name: string;
  description?: string;
  reportType: ReportType;
  dashboardId?: string;
  templateId?: string;
  config?: Partial<ReportConfig>;
  parameters?: ReportParameter[];
}

// 更新报表请求
export interface UpdateReportRequest {
  name?: string;
  description?: string;
  config?: Partial<ReportConfig>;
  parameters?: ReportParameter[];
  status?: ReportStatus;
}

// 执行报表请求
export interface ExecuteReportRequest {
  parameters?: Record<string, unknown>;
  format: ExportFormat;
  async?: boolean;
}

// 执行报表结果
export interface ExecuteReportResult {
  executionId: string;
  status: 'pending' | 'running' | 'completed' | 'failed';
  outputUrl?: string;
  error?: string;
}

// 更新调度请求
export interface UpdateScheduleRequest {
  enabled?: boolean;
  cronExpression?: string;
  timezone?: string;
  exportFormat?: ExportFormat;
  recipients?: Recipient[];
  emailSubject?: string;
  emailBody?: string;
}

// 报表订阅
export interface ReportSubscription {
  id: string;
  reportId: string;
  userId: string;
  email: string;
  format: ExportFormat;
  frequency: 'immediate' | 'daily' | 'weekly' | 'monthly';
  dayOfWeek?: number;
  dayOfMonth?: number;
  time?: string;
  timezone: string;
  enabled: boolean;
  createdAt: string;
  lastSentAt?: string;
}

// 创建订阅请求
export interface CreateSubscriptionRequest {
  reportId: string;
  format: ExportFormat;
  frequency: 'immediate' | 'daily' | 'weekly' | 'monthly';
  dayOfWeek?: number;
  dayOfMonth?: number;
  time?: string;
  timezone: string;
}

// 预定义报表模板
export const REPORT_TEMPLATES: Omit<ReportTemplate, 'id' | 'createdAt' | 'updatedAt'>[] = [
  {
    name: '空白报表',
    description: '从空白开始创建报表',
    category: '基础',
    isSystem: true,
    config: {
      pageSize: 'a4',
      orientation: 'portrait',
      margins: { top: 20, right: 20, bottom: 20, left: 20 },
      sections: [],
    },
  },
  {
    name: '仪表板报表',
    description: '基于仪表板生成报表',
    category: '仪表板',
    isSystem: true,
    config: {
      pageSize: 'a4',
      orientation: 'landscape',
      margins: { top: 15, right: 15, bottom: 15, left: 15 },
      sections: [],
      pageNumbers: {
        show: true,
        position: 'footer',
        alignment: 'center',
        format: 'page_of_total',
        startFrom: 1,
      },
    },
  },
  {
    name: '数据表格报表',
    description: '展示数据表格的报表',
    category: '数据',
    isSystem: true,
    config: {
      pageSize: 'a4',
      orientation: 'landscape',
      margins: { top: 20, right: 10, bottom: 20, left: 10 },
      sections: [
        {
          id: 'header',
          sectionType: 'text',
          content: { type: 'text', text: '# 数据报表', format: 'markdown' },
        },
      ],
      pageNumbers: {
        show: true,
        position: 'footer',
        alignment: 'right',
        format: 'page_of_total',
        startFrom: 1,
      },
    },
  },
];

// Cron 表达式预设
export const CRON_PRESETS = [
  { label: '每天', value: '0 9 * * *', description: '每天早上9点' },
  { label: '每周一', value: '0 9 * * 1', description: '每周一早上9点' },
  { label: '每月1日', value: '0 9 1 * *', description: '每月1日早上9点' },
  { label: '每季度', value: '0 9 1 1,4,7,10 *', description: '每季度第一天早上9点' },
];
