/**
 * 数据合规管理 API 服务
 * 提供敏感数据分类、脱敏配置、审计日志、合规报告等功能的 API 接口
 */

import { apiClient } from './api';
import type { PageResponse } from '@/types/common';
import type {
  SensitiveDataField,
  SensitiveFieldListParams,
  CreateSensitiveFieldRequest,
  UpdateSensitiveFieldRequest,
  SensitiveDataScanRequest,
  SensitiveDataScanResult,
  MaskingRule,
  MaskingRuleListParams,
  CreateMaskingRuleRequest,
  UpdateMaskingRuleRequest,
  MaskingPreviewRequest,
  MaskingPreviewResult,
  FieldMaskingConfig,
  AuditLogEntry,
  AuditLogListParams,
  AuditLogStats,
  ComplianceReport,
  CreateComplianceReportRequest,
  AccessPolicy,
  AccessPolicyListParams,
  CreateAccessPolicyRequest,
  UpdateAccessPolicyRequest,
  ComplianceDashboardStats,
} from '@/types/compliance';

const BASE_URL = '/compliance';

/**
 * 合规管理服务
 */
export const complianceService = {
  // ==================== 敏感数据分类 ====================

  /**
   * 获取敏感数据字段列表
   */
  async listSensitiveFields(
    params?: SensitiveFieldListParams
  ): Promise<PageResponse<SensitiveDataField>> {
    return apiClient.get<PageResponse<SensitiveDataField>>(
      `${BASE_URL}/sensitive-fields`,
      { params }
    );
  },

  /**
   * 获取单个敏感数据字段详情
   */
  async getSensitiveField(fieldId: string): Promise<SensitiveDataField> {
    return apiClient.get<SensitiveDataField>(`${BASE_URL}/sensitive-fields/${fieldId}`);
  },

  /**
   * 创建敏感数据字段
   */
  async createSensitiveField(data: CreateSensitiveFieldRequest): Promise<SensitiveDataField> {
    return apiClient.post<SensitiveDataField>(`${BASE_URL}/sensitive-fields`, data);
  },

  /**
   * 更新敏感数据字段
   */
  async updateSensitiveField(
    fieldId: string,
    data: UpdateSensitiveFieldRequest
  ): Promise<SensitiveDataField> {
    return apiClient.put<SensitiveDataField>(`${BASE_URL}/sensitive-fields/${fieldId}`, data);
  },

  /**
   * 删除敏感数据字段
   */
  async deleteSensitiveField(fieldId: string): Promise<void> {
    return apiClient.delete<void>(`${BASE_URL}/sensitive-fields/${fieldId}`);
  },

  /**
   * 批量确认敏感数据分类
   */
  async confirmSensitiveFields(fieldIds: string[]): Promise<void> {
    return apiClient.post<void>(`${BASE_URL}/sensitive-fields/batch-confirm`, { fieldIds });
  },

  /**
   * 启动敏感数据扫描
   */
  async startSensitiveDataScan(data: SensitiveDataScanRequest): Promise<SensitiveDataScanResult> {
    return apiClient.post<SensitiveDataScanResult>(`${BASE_URL}/sensitive-scan`, data);
  },

  /**
   * 获取扫描状态
   */
  async getScanStatus(scanId: string): Promise<SensitiveDataScanResult> {
    return apiClient.get<SensitiveDataScanResult>(`${BASE_URL}/sensitive-scan/${scanId}`);
  },

  // ==================== 脱敏规则管理 ====================

  /**
   * 获取脱敏规则列表
   */
  async listMaskingRules(params?: MaskingRuleListParams): Promise<PageResponse<MaskingRule>> {
    return apiClient.get<PageResponse<MaskingRule>>(`${BASE_URL}/masking-rules`, { params });
  },

  /**
   * 获取单个脱敏规则详情
   */
  async getMaskingRule(ruleId: string): Promise<MaskingRule> {
    return apiClient.get<MaskingRule>(`${BASE_URL}/masking-rules/${ruleId}`);
  },

  /**
   * 创建脱敏规则
   */
  async createMaskingRule(data: CreateMaskingRuleRequest): Promise<MaskingRule> {
    return apiClient.post<MaskingRule>(`${BASE_URL}/masking-rules`, data);
  },

  /**
   * 更新脱敏规则
   */
  async updateMaskingRule(ruleId: string, data: UpdateMaskingRuleRequest): Promise<MaskingRule> {
    return apiClient.put<MaskingRule>(`${BASE_URL}/masking-rules/${ruleId}`, data);
  },

  /**
   * 删除脱敏规则
   */
  async deleteMaskingRule(ruleId: string): Promise<void> {
    return apiClient.delete<void>(`${BASE_URL}/masking-rules/${ruleId}`);
  },

  /**
   * 预览脱敏效果
   */
  async previewMasking(data: MaskingPreviewRequest): Promise<MaskingPreviewResult> {
    return apiClient.post<MaskingPreviewResult>(`${BASE_URL}/masking-rules/preview`, data);
  },

  /**
   * 获取字段脱敏配置
   */
  async getFieldMaskingConfigs(fieldIds: string[]): Promise<FieldMaskingConfig[]> {
    return apiClient.post<FieldMaskingConfig[]>(`${BASE_URL}/field-masking`, { fieldIds });
  },

  /**
   * 设置字段脱敏配置
   */
  async setFieldMaskingConfig(config: FieldMaskingConfig): Promise<void> {
    return apiClient.put<void>(`${BASE_URL}/field-masking/${config.sensitiveFieldId}`, config);
  },

  /**
   * 批量设置字段脱敏配置
   */
  async batchSetFieldMaskingConfigs(configs: FieldMaskingConfig[]): Promise<void> {
    return apiClient.post<void>(`${BASE_URL}/field-masking/batch`, { configs });
  },

  // ==================== 审计日志 ====================

  /**
   * 获取审计日志列表
   */
  async listAuditLogs(params?: AuditLogListParams): Promise<PageResponse<AuditLogEntry>> {
    return apiClient.get<PageResponse<AuditLogEntry>>(`${BASE_URL}/audit-logs`, { params });
  },

  /**
   * 获取单条审计日志详情
   */
  async getAuditLog(logId: string): Promise<AuditLogEntry> {
    return apiClient.get<AuditLogEntry>(`${BASE_URL}/audit-logs/${logId}`);
  },

  /**
   * 获取审计日志统计
   */
  async getAuditLogStats(params?: AuditLogListParams): Promise<AuditLogStats> {
    return apiClient.get<AuditLogStats>(`${BASE_URL}/audit-logs/stats`, { params });
  },

  /**
   * 导出审计日志
   */
  async exportAuditLogs(
    params: AuditLogListParams,
    format: 'csv' | 'excel'
  ): Promise<{ downloadUrl: string }> {
    return apiClient.post<{ downloadUrl: string }>(`${BASE_URL}/audit-logs/export`, {
      ...params,
      format,
    });
  },

  // ==================== 合规报告 ====================

  /**
   * 获取合规报告列表
   */
  async listComplianceReports(): Promise<PageResponse<ComplianceReport>> {
    return apiClient.get<PageResponse<ComplianceReport>>(`${BASE_URL}/reports`);
  },

  /**
   * 获取单个合规报告详情
   */
  async getComplianceReport(reportId: string): Promise<ComplianceReport> {
    return apiClient.get<ComplianceReport>(`${BASE_URL}/reports/${reportId}`);
  },

  /**
   * 创建合规报告
   */
  async createComplianceReport(data: CreateComplianceReportRequest): Promise<ComplianceReport> {
    return apiClient.post<ComplianceReport>(`${BASE_URL}/reports`, data);
  },

  /**
   * 删除合规报告
   */
  async deleteComplianceReport(reportId: string): Promise<void> {
    return apiClient.delete<void>(`${BASE_URL}/reports/${reportId}`);
  },

  /**
   * 下载合规报告
   */
  async downloadComplianceReport(reportId: string): Promise<{ downloadUrl: string }> {
    return apiClient.get<{ downloadUrl: string }>(`${BASE_URL}/reports/${reportId}/download`);
  },

  // ==================== 访问策略 ====================

  /**
   * 获取访问策略列表
   */
  async listAccessPolicies(
    params?: AccessPolicyListParams
  ): Promise<PageResponse<AccessPolicy>> {
    return apiClient.get<PageResponse<AccessPolicy>>(`${BASE_URL}/access-policies`, { params });
  },

  /**
   * 获取单个访问策略详情
   */
  async getAccessPolicy(policyId: string): Promise<AccessPolicy> {
    return apiClient.get<AccessPolicy>(`${BASE_URL}/access-policies/${policyId}`);
  },

  /**
   * 创建访问策略
   */
  async createAccessPolicy(data: CreateAccessPolicyRequest): Promise<AccessPolicy> {
    return apiClient.post<AccessPolicy>(`${BASE_URL}/access-policies`, data);
  },

  /**
   * 更新访问策略
   */
  async updateAccessPolicy(
    policyId: string,
    data: UpdateAccessPolicyRequest
  ): Promise<AccessPolicy> {
    return apiClient.put<AccessPolicy>(`${BASE_URL}/access-policies/${policyId}`, data);
  },

  /**
   * 删除访问策略
   */
  async deleteAccessPolicy(policyId: string): Promise<void> {
    return apiClient.delete<void>(`${BASE_URL}/access-policies/${policyId}`);
  },

  /**
   * 测试访问策略
   */
  async testAccessPolicy(
    policyId: string,
    testData: {
      userId: string;
      resourceType: string;
      resourceId: string;
      action: string;
    }
  ): Promise<{ allowed: boolean; matchedPolicy?: string; reason?: string }> {
    return apiClient.post(`${BASE_URL}/access-policies/${policyId}/test`, testData);
  },

  // ==================== 仪表板统计 ====================

  /**
   * 获取合规仪表板统计数据
   */
  async getDashboardStats(): Promise<ComplianceDashboardStats> {
    return apiClient.get<ComplianceDashboardStats>(`${BASE_URL}/dashboard/stats`);
  },
};

export type ComplianceService = typeof complianceService;
