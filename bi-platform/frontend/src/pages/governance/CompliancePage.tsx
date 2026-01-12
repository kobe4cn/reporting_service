/**
 * 数据合规管理页面
 * 提供敏感数据分类、脱敏配置、审计日志查看和合规报告功能
 */

import { useState } from 'react';
import {
  ContentLayout,
  SpaceBetween,
  Header,
  BreadcrumbGroup,
  Tabs,
  Container,
  Alert,
} from '@cloudscape-design/components';
import ComplianceDashboard from '@/components/governance/ComplianceDashboard';
import SensitiveDataClassifier from '@/components/governance/SensitiveDataClassifier';
import DataMaskingConfig from '@/components/governance/DataMaskingConfig';
import AuditLogViewer from '@/components/governance/AuditLogViewer';
import ComplianceReportGenerator from '@/components/governance/ComplianceReportGenerator';
import AccessPolicyEditor from '@/components/governance/AccessPolicyEditor';

export default function CompliancePage() {
  const [activeTabId, setActiveTabId] = useState('dashboard');
  const [successMessage, setSuccessMessage] = useState<string | null>(null);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);

  /**
   * 显示成功消息
   */
  const showSuccess = (message: string) => {
    setSuccessMessage(message);
    setTimeout(() => setSuccessMessage(null), 3000);
  };

  /**
   * 显示错误消息
   */
  const showError = (message: string) => {
    setErrorMessage(message);
  };

  return (
    <ContentLayout
      header={
        <SpaceBetween size="m">
          <BreadcrumbGroup
            items={[
              { text: '首页', href: '/' },
              { text: '数据治理', href: '/governance' },
              { text: '合规管理', href: '/governance/compliance' },
            ]}
          />
          <Header
            variant="h1"
            description="管理敏感数据分类、配置数据脱敏规则、查看审计日志并生成合规报告"
          >
            数据合规管理
          </Header>
        </SpaceBetween>
      }
    >
      <SpaceBetween size="l">
        {successMessage && (
          <Alert
            type="success"
            dismissible
            onDismiss={() => setSuccessMessage(null)}
          >
            {successMessage}
          </Alert>
        )}

        {errorMessage && (
          <Alert
            type="error"
            dismissible
            onDismiss={() => setErrorMessage(null)}
          >
            {errorMessage}
          </Alert>
        )}

        <Container>
          <Tabs
            activeTabId={activeTabId}
            onChange={({ detail }) => setActiveTabId(detail.activeTabId)}
            tabs={[
              {
                id: 'dashboard',
                label: '合规概览',
                content: (
                  <ComplianceDashboard
                    onError={showError}
                  />
                ),
              },
              {
                id: 'classification',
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
                label: '数据脱敏配置',
                content: (
                  <DataMaskingConfig
                    onSuccess={showSuccess}
                    onError={showError}
                  />
                ),
              },
              {
                id: 'audit',
                label: '审计日志',
                content: (
                  <AuditLogViewer
                    onError={showError}
                  />
                ),
              },
              {
                id: 'policies',
                label: '访问策略',
                content: (
                  <AccessPolicyEditor
                    onSuccess={showSuccess}
                    onError={showError}
                  />
                ),
              },
              {
                id: 'reports',
                label: '合规报告',
                content: (
                  <ComplianceReportGenerator
                    onSuccess={showSuccess}
                    onError={showError}
                  />
                ),
              },
            ]}
          />
        </Container>
      </SpaceBetween>
    </ContentLayout>
  );
}
