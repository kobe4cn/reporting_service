/**
 * 数据合规管理相关类型定义
 * 包含敏感数据分类、脱敏规则、审计日志等类型
 */

import type { BaseEntity, PageRequest, DateRange } from './common';

// ==================== 敏感数据分类 ====================

/** 敏感数据类型 */
export type SensitiveDataType = 'PII' | 'PHI' | 'PCI' | 'FINANCIAL' | 'CONFIDENTIAL';

/** 敏感数据分类标签（中文） */
export const SENSITIVE_DATA_TYPE_LABELS: Record<SensitiveDataType, string> = {
  PII: '个人身份信息',
  PHI: '健康信息',
  PCI: '支付卡信息',
  FINANCIAL: '财务数据',
  CONFIDENTIAL: '商业机密',
};

/** 敏感数据分类描述 */
export const SENSITIVE_DATA_TYPE_DESCRIPTIONS: Record<SensitiveDataType, string> = {
  PII: '包含姓名、身份证号、地址、电话等可识别个人身份的信息',
  PHI: '包含医疗记录、诊断结果、处方信息等健康相关数据',
  PCI: '包含信用卡号、CVV、有效期等支付卡相关信息',
  FINANCIAL: '包含银行账号、交易记录、财务报表等财务相关数据',
  CONFIDENTIAL: '包含商业计划、客户名单、技术专利等商业机密信息',
};

/** 敏感数据分类颜色 */
export const SENSITIVE_DATA_TYPE_COLORS: Record<SensitiveDataType, string> = {
  PII: '#e74c3c',
  PHI: '#9b59b6',
  PCI: '#f39c12',
  FINANCIAL: '#3498db',
  CONFIDENTIAL: '#1abc9c',
};

/** 敏感数据严重级别 */
export type SensitivityLevel = 'low' | 'medium' | 'high' | 'critical';

/** 敏感级别标签（中文） */
export const SENSITIVITY_LEVEL_LABELS: Record<SensitivityLevel, string> = {
  low: '低',
  medium: '中',
  high: '高',
  critical: '极高',
};

/** 敏感级别颜色 */
export const SENSITIVITY_LEVEL_COLORS: Record<SensitivityLevel, string> = {
  low: '#27ae60',
  medium: '#f39c12',
  high: '#e67e22',
  critical: '#e74c3c',
};

/** 敏感数据字段定义 */
export interface SensitiveDataField extends BaseEntity {
  /** 数据源 ID */
  datasourceId: string;
  /** 数据源名称 */
  datasourceName: string;
  /** 表名 */
  tableName: string;
  /** 字段名 */
  fieldName: string;
  /** 字段类型 */
  fieldType: string;
  /** 敏感数据类型 */
  sensitiveType: SensitiveDataType;
  /** 敏感级别 */
  sensitivityLevel: SensitivityLevel;
  /** 是否已确认分类 */
  confirmed: boolean;
  /** 分类置信度（0-100） */
  confidence: number;
  /** 检测方式 */
  detectionMethod: 'auto' | 'manual' | 'pattern';
  /** 匹配的模式规则 ID */
  patternRuleId?: string;
  /** 备注 */
  notes?: string;
  /** 示例数据（脱敏后） */
  sampleData?: string[];
}

/** 创建敏感数据字段请求 */
export interface CreateSensitiveFieldRequest {
  datasourceId: string;
  tableName: string;
  fieldName: string;
  fieldType: string;
  sensitiveType: SensitiveDataType;
  sensitivityLevel: SensitivityLevel;
  notes?: string;
}

/** 更新敏感数据字段请求 */
export interface UpdateSensitiveFieldRequest {
  sensitiveType?: SensitiveDataType;
  sensitivityLevel?: SensitivityLevel;
  confirmed?: boolean;
  notes?: string;
}

/** 敏感数据字段查询参数 */
export interface SensitiveFieldListParams extends PageRequest {
  datasourceId?: string;
  tableName?: string;
  sensitiveType?: SensitiveDataType;
  sensitivityLevel?: SensitivityLevel;
  confirmed?: boolean;
  keyword?: string;
}

/** 敏感数据扫描请求 */
export interface SensitiveDataScanRequest {
  datasourceId: string;
  tableNames?: string[];
  scanAllTables?: boolean;
  detectPatterns?: boolean;
}

/** 敏感数据扫描结果 */
export interface SensitiveDataScanResult {
  scanId: string;
  status: 'pending' | 'running' | 'completed' | 'failed';
  startTime: string;
  endTime?: string;
  tablesScanned: number;
  fieldsScanned: number;
  sensitiveFieldsFound: number;
  progress: number;
  results: SensitiveDataField[];
}

// ==================== 数据脱敏 ====================

/** 脱敏类型 */
export type MaskingType = 'partial' | 'full' | 'hash' | 'encrypt' | 'random';

/** 脱敏类型标签（中文） */
export const MASKING_TYPE_LABELS: Record<MaskingType, string> = {
  partial: '部分遮盖',
  full: '完全替换',
  hash: '哈希',
  encrypt: '加密',
  random: '随机化',
};

/** 脱敏类型描述 */
export const MASKING_TYPE_DESCRIPTIONS: Record<MaskingType, string> = {
  partial: '保留部分字符，其余用特定字符替换（如 ****1234）',
  full: '使用固定字符串完全替换原始值（如 XXXXX）',
  hash: '使用单向哈希函数转换原始值',
  encrypt: '使用可逆加密算法加密原始值',
  random: '使用随机生成的相同类型数据替换原始值',
};

/** 脱敏规则状态 */
export type MaskingRuleStatus = 'active' | 'inactive' | 'draft';

/** 脱敏规则 */
export interface MaskingRule extends BaseEntity {
  /** 规则名称 */
  name: string;
  /** 规则描述 */
  description?: string;
  /** 脱敏类型 */
  maskingType: MaskingType;
  /** 适用的敏感数据类型 */
  sensitiveTypes: SensitiveDataType[];
  /** 规则状态 */
  status: MaskingRuleStatus;
  /** 优先级（数值越高优先级越高） */
  priority: number;
  /** 脱敏配置参数 */
  config: MaskingConfig;
  /** 应用次数 */
  applyCount: number;
  /** 最后应用时间 */
  lastAppliedAt?: string;
}

/** 脱敏配置参数 */
export interface MaskingConfig {
  /** 部分遮盖配置 */
  partial?: {
    /** 保留前几位 */
    prefixLength: number;
    /** 保留后几位 */
    suffixLength: number;
    /** 遮盖字符 */
    maskChar: string;
  };
  /** 完全替换配置 */
  full?: {
    /** 替换字符串 */
    replacement: string;
  };
  /** 哈希配置 */
  hash?: {
    /** 哈希算法 */
    algorithm: 'MD5' | 'SHA1' | 'SHA256' | 'SHA512';
    /** 是否添加盐值 */
    useSalt: boolean;
  };
  /** 加密配置 */
  encrypt?: {
    /** 加密算法 */
    algorithm: 'AES128' | 'AES256' | 'RSA';
    /** 密钥 ID */
    keyId: string;
  };
  /** 随机化配置 */
  random?: {
    /** 保持格式 */
    preserveFormat: boolean;
    /** 保持长度 */
    preserveLength: boolean;
    /** 随机数据类型 */
    dataType: 'string' | 'number' | 'date' | 'email' | 'phone';
  };
}

/** 创建脱敏规则请求 */
export interface CreateMaskingRuleRequest {
  name: string;
  description?: string;
  maskingType: MaskingType;
  sensitiveTypes: SensitiveDataType[];
  priority: number;
  config: MaskingConfig;
}

/** 更新脱敏规则请求 */
export interface UpdateMaskingRuleRequest {
  name?: string;
  description?: string;
  maskingType?: MaskingType;
  sensitiveTypes?: SensitiveDataType[];
  status?: MaskingRuleStatus;
  priority?: number;
  config?: MaskingConfig;
}

/** 脱敏规则查询参数 */
export interface MaskingRuleListParams extends PageRequest {
  maskingType?: MaskingType;
  sensitiveType?: SensitiveDataType;
  status?: MaskingRuleStatus;
  keyword?: string;
}

/** 脱敏预览请求 */
export interface MaskingPreviewRequest {
  ruleId: string;
  sampleData: string[];
}

/** 脱敏预览结果 */
export interface MaskingPreviewResult {
  original: string[];
  masked: string[];
}

/** 字段脱敏配置 */
export interface FieldMaskingConfig {
  /** 敏感字段 ID */
  sensitiveFieldId: string;
  /** 脱敏规则 ID */
  maskingRuleId: string;
  /** 是否启用 */
  enabled: boolean;
}

// ==================== 审计日志 ====================

/** 审计事件类型 */
export type AuditEventType = 'DATA_ACCESS' | 'DATA_EXPORT' | 'PERMISSION_CHANGE' | 'CONFIG_CHANGE';

/** 审计事件类型标签（中文） */
export const AUDIT_EVENT_TYPE_LABELS: Record<AuditEventType, string> = {
  DATA_ACCESS: '数据访问',
  DATA_EXPORT: '数据导出',
  PERMISSION_CHANGE: '权限变更',
  CONFIG_CHANGE: '配置修改',
};

/** 审计事件类型颜色 */
export const AUDIT_EVENT_TYPE_COLORS: Record<AuditEventType, string> = {
  DATA_ACCESS: '#3498db',
  DATA_EXPORT: '#9b59b6',
  PERMISSION_CHANGE: '#f39c12',
  CONFIG_CHANGE: '#e67e22',
};

/** 审计日志结果 */
export type AuditLogResult = 'success' | 'failure' | 'denied';

/** 审计日志结果标签（中文） */
export const AUDIT_LOG_RESULT_LABELS: Record<AuditLogResult, string> = {
  success: '成功',
  failure: '失败',
  denied: '拒绝',
};

/** 审计日志条目 */
export interface AuditLogEntry {
  id: string;
  /** 事件类型 */
  eventType: AuditEventType;
  /** 事件时间 */
  timestamp: string;
  /** 操作用户 ID */
  userId: string;
  /** 操作用户名 */
  userName: string;
  /** 用户邮箱 */
  userEmail: string;
  /** 操作 IP 地址 */
  ipAddress: string;
  /** 用户代理 */
  userAgent?: string;
  /** 资源类型 */
  resourceType: string;
  /** 资源 ID */
  resourceId: string;
  /** 资源名称 */
  resourceName: string;
  /** 操作详情 */
  action: string;
  /** 操作结果 */
  result: AuditLogResult;
  /** 敏感数据类型（如有） */
  sensitiveDataTypes?: SensitiveDataType[];
  /** 访问的字段（如有） */
  accessedFields?: string[];
  /** 查询语句（如有） */
  query?: string;
  /** 返回记录数（如有） */
  rowCount?: number;
  /** 附加详情 */
  details?: Record<string, unknown>;
  /** 风险评分（0-100） */
  riskScore?: number;
  /** 会话 ID */
  sessionId?: string;
}

/** 审计日志查询参数 */
export interface AuditLogListParams extends PageRequest {
  eventType?: AuditEventType;
  userId?: string;
  resourceType?: string;
  resourceId?: string;
  result?: AuditLogResult;
  dateRange?: DateRange;
  ipAddress?: string;
  sensitiveDataType?: SensitiveDataType;
  keyword?: string;
  minRiskScore?: number;
}

/** 审计日志统计 */
export interface AuditLogStats {
  /** 时间范围 */
  dateRange: DateRange;
  /** 总事件数 */
  totalEvents: number;
  /** 按事件类型统计 */
  byEventType: Record<AuditEventType, number>;
  /** 按结果统计 */
  byResult: Record<AuditLogResult, number>;
  /** 按敏感数据类型统计 */
  bySensitiveType: Record<SensitiveDataType, number>;
  /** 高风险事件数 */
  highRiskEvents: number;
  /** 最活跃用户 */
  topUsers: Array<{
    userId: string;
    userName: string;
    eventCount: number;
  }>;
  /** 最频繁访问资源 */
  topResources: Array<{
    resourceType: string;
    resourceId: string;
    resourceName: string;
    accessCount: number;
  }>;
}

// ==================== 合规报告 ====================

/** 合规报告类型 */
export type ComplianceReportType = 'GDPR' | 'HIPAA' | 'PCI_DSS' | 'SOX' | 'CUSTOM';

/** 合规报告类型标签（中文） */
export const COMPLIANCE_REPORT_TYPE_LABELS: Record<ComplianceReportType, string> = {
  GDPR: 'GDPR 合规报告',
  HIPAA: 'HIPAA 合规报告',
  PCI_DSS: 'PCI-DSS 合规报告',
  SOX: 'SOX 合规报告',
  CUSTOM: '自定义报告',
};

/** 合规报告状态 */
export type ComplianceReportStatus = 'draft' | 'generating' | 'completed' | 'failed';

/** 合规报告 */
export interface ComplianceReport extends BaseEntity {
  /** 报告名称 */
  name: string;
  /** 报告类型 */
  reportType: ComplianceReportType;
  /** 报告状态 */
  status: ComplianceReportStatus;
  /** 报告时间范围 */
  dateRange: DateRange;
  /** 包含的数据源 */
  datasourceIds: string[];
  /** 生成时间 */
  generatedAt?: string;
  /** 文件大小 */
  fileSize?: number;
  /** 下载链接 */
  downloadUrl?: string;
  /** 报告摘要 */
  summary?: ComplianceReportSummary;
}

/** 合规报告摘要 */
export interface ComplianceReportSummary {
  /** 扫描的表数量 */
  tablesScanned: number;
  /** 扫描的字段数量 */
  fieldsScanned: number;
  /** 发现的敏感字段数量 */
  sensitiveFieldsFound: number;
  /** 已配置脱敏规则的字段数量 */
  maskedFieldsCount: number;
  /** 合规率 */
  complianceRate: number;
  /** 风险评估 */
  riskAssessment: 'low' | 'medium' | 'high' | 'critical';
  /** 问题列表 */
  issues: Array<{
    severity: 'info' | 'warning' | 'error';
    category: string;
    description: string;
    recommendation: string;
  }>;
}

/** 创建合规报告请求 */
export interface CreateComplianceReportRequest {
  name: string;
  reportType: ComplianceReportType;
  dateRange: DateRange;
  datasourceIds: string[];
}

// ==================== 访问策略 ====================

/** 访问策略状态 */
export type AccessPolicyStatus = 'active' | 'inactive' | 'draft';

/** 访问策略条件操作符 */
export type PolicyConditionOperator =
  | 'equals'
  | 'not_equals'
  | 'contains'
  | 'not_contains'
  | 'in'
  | 'not_in'
  | 'greater_than'
  | 'less_than'
  | 'between';

/** 访问策略条件 */
export interface PolicyCondition {
  /** 条件属性 */
  attribute: string;
  /** 操作符 */
  operator: PolicyConditionOperator;
  /** 值 */
  value: string | string[] | number | number[];
}

/** 访问策略动作 */
export type PolicyAction = 'allow' | 'deny' | 'mask' | 'audit';

/** 访问策略动作标签（中文） */
export const POLICY_ACTION_LABELS: Record<PolicyAction, string> = {
  allow: '允许访问',
  deny: '拒绝访问',
  mask: '脱敏显示',
  audit: '审计记录',
};

/** 访问策略 */
export interface AccessPolicy extends BaseEntity {
  /** 策略名称 */
  name: string;
  /** 策略描述 */
  description?: string;
  /** 策略状态 */
  status: AccessPolicyStatus;
  /** 优先级 */
  priority: number;
  /** 适用的敏感数据类型 */
  sensitiveTypes: SensitiveDataType[];
  /** 适用的角色 ID */
  roleIds: string[];
  /** 条件列表 */
  conditions: PolicyCondition[];
  /** 策略动作 */
  action: PolicyAction;
  /** 关联的脱敏规则 ID（当动作为 mask 时） */
  maskingRuleId?: string;
  /** 生效时间范围 */
  effectiveTimeRange?: {
    startTime: string;
    endTime: string;
    timezone: string;
  };
}

/** 创建访问策略请求 */
export interface CreateAccessPolicyRequest {
  name: string;
  description?: string;
  priority: number;
  sensitiveTypes: SensitiveDataType[];
  roleIds: string[];
  conditions: PolicyCondition[];
  action: PolicyAction;
  maskingRuleId?: string;
  effectiveTimeRange?: AccessPolicy['effectiveTimeRange'];
}

/** 更新访问策略请求 */
export interface UpdateAccessPolicyRequest {
  name?: string;
  description?: string;
  status?: AccessPolicyStatus;
  priority?: number;
  sensitiveTypes?: SensitiveDataType[];
  roleIds?: string[];
  conditions?: PolicyCondition[];
  action?: PolicyAction;
  maskingRuleId?: string;
  effectiveTimeRange?: AccessPolicy['effectiveTimeRange'];
}

/** 访问策略查询参数 */
export interface AccessPolicyListParams extends PageRequest {
  status?: AccessPolicyStatus;
  sensitiveType?: SensitiveDataType;
  roleId?: string;
  action?: PolicyAction;
  keyword?: string;
}

// ==================== 合规仪表板统计 ====================

/** 合规仪表板统计数据 */
export interface ComplianceDashboardStats {
  /** 敏感数据统计 */
  sensitiveData: {
    totalFields: number;
    byType: Record<SensitiveDataType, number>;
    byLevel: Record<SensitivityLevel, number>;
    unconfirmedCount: number;
  };
  /** 脱敏规则统计 */
  masking: {
    totalRules: number;
    activeRules: number;
    coveredFields: number;
    uncoveredFields: number;
    coverageRate: number;
  };
  /** 审计统计（最近 7 天） */
  audit: {
    totalEvents: number;
    byEventType: Record<AuditEventType, number>;
    highRiskEvents: number;
    deniedEvents: number;
    trend: Array<{
      date: string;
      count: number;
    }>;
  };
  /** 合规评分 */
  complianceScore: {
    overall: number;
    byCategory: Record<string, number>;
    trend: Array<{
      date: string;
      score: number;
    }>;
  };
  /** 最近告警 */
  recentAlerts: Array<{
    id: string;
    type: string;
    message: string;
    severity: 'info' | 'warning' | 'error';
    timestamp: string;
  }>;
}

/** 所有敏感数据类型 */
export const ALL_SENSITIVE_DATA_TYPES: SensitiveDataType[] = [
  'PII',
  'PHI',
  'PCI',
  'FINANCIAL',
  'CONFIDENTIAL',
];

/** 所有脱敏类型 */
export const ALL_MASKING_TYPES: MaskingType[] = [
  'partial',
  'full',
  'hash',
  'encrypt',
  'random',
];

/** 所有审计事件类型 */
export const ALL_AUDIT_EVENT_TYPES: AuditEventType[] = [
  'DATA_ACCESS',
  'DATA_EXPORT',
  'PERMISSION_CHANGE',
  'CONFIG_CHANGE',
];

/** 所有敏感级别 */
export const ALL_SENSITIVITY_LEVELS: SensitivityLevel[] = [
  'low',
  'medium',
  'high',
  'critical',
];
