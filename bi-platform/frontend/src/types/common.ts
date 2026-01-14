/**
 * 通用类型定义
 */

// API 响应包装
export interface ApiResponse<T> {
  success: boolean;
  data: T;
  error?: ApiError;
}

export interface ApiError {
  code: string;
  message: string;
  details?: Record<string, unknown>;
}

// 分页请求
export interface PageRequest {
  page?: number;
  pageSize?: number;
  sortBy?: string;
  sortOrder?: 'asc' | 'desc';
}

// 分页响应
export interface PageResponse<T> {
  items: T[];
  total: number;
  page: number;
  pageSize: number;
  totalPages: number;
}

// 排序方向
export type SortDirection = 'asc' | 'desc';

// 时间戳字段
export interface Timestamps {
  createdAt: string;
  updatedAt: string;
}

// 审计字段
export interface Auditable extends Timestamps {
  createdBy: string;
  updatedBy?: string;
}

// 租户隔离字段
export interface TenantScoped {
  tenantId: string;
  workspaceId?: string;
}

// 基础实体
export interface BaseEntity extends Auditable, TenantScoped {
  id: string;
}

// 选项类型（用于下拉框等）
export interface SelectOption<T = string> {
  label: string;
  value: T;
  description?: string;
  disabled?: boolean;
}

// 键值对
export interface KeyValue<K = string, V = unknown> {
  key: K;
  value: V;
}

// 范围类型
export interface Range<T> {
  min: T;
  max: T;
}

// 日期范围
export interface DateRange {
  start: string;
  end: string;
}

// 位置
export interface Position {
  x: number;
  y: number;
}

// 尺寸
export interface Size {
  width: number;
  height: number;
}

// 矩形区域
export interface Rectangle extends Position, Size {}

// 边距
export interface Margins {
  top: number;
  right: number;
  bottom: number;
  left: number;
}

// 颜色主题
export interface ColorPalette {
  primary: string;
  secondary: string;
  success: string;
  warning: string;
  error: string;
  info: string;
  background: string;
  text: string;
}

// 操作结果
export interface OperationResult {
  success: boolean;
  message?: string;
  affectedCount?: number;
}

// 批量操作请求
export interface BatchRequest<T> {
  items: T[];
}

// 批量操作结果
export interface BatchResult<T> {
  succeeded: T[];
  failed: Array<{
    item: T;
    error: string;
  }>;
}

// 文件上传
export interface FileUpload {
  name: string;
  size: number;
  type: string;
  url?: string;
}

// 导出格式
export type ExportFormat = 'pdf' | 'excel' | 'csv' | 'png' | 'pptx' | 'html';

// 状态基类
export type Status = 'draft' | 'published' | 'archived';

// 数据集状态（扩展）
export type DatasetBuildStatus = 'draft' | 'published' | 'archived' | 'building' | 'ready' | 'error';

// 连接状态
export type ConnectionStatus = 'connected' | 'disconnected' | 'error' | 'syncing';
