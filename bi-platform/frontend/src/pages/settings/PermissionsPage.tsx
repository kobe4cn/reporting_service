/**
 * 权限管理页面
 * 提供权限矩阵查看、资源权限配置等功能
 */

import { useState } from 'react';
import {
  Box,
  SpaceBetween,
  Header,
  Container,
  Tabs,
  BreadcrumbGroup,
  ContentLayout,
  Alert,
  FormField,
  Select,
  Button,
} from '@cloudscape-design/components';
import type { SelectProps } from '@cloudscape-design/components';
import PermissionMatrix from '@/components/permissions/PermissionMatrix';
import ResourcePermissions from '@/components/permissions/ResourcePermissions';
import UserRoleAssignment from '@/components/permissions/UserRoleAssignment';
import type { ResourceType } from '@/types/permission';
import { ALL_RESOURCE_TYPES, RESOURCE_TYPE_LABELS } from '@/types/permission';

export default function PermissionsPage() {
  // 当前选中的 Tab
  const [activeTabId, setActiveTabId] = useState('matrix');

  // 资源权限配置相关状态
  const [selectedResourceType, setSelectedResourceType] = useState<ResourceType | null>(null);
  const [selectedResourceId, setSelectedResourceId] = useState<string>('');
  const [selectedResourceName, setSelectedResourceName] = useState<string>('');

  // 提示消息
  const [successMessage, setSuccessMessage] = useState<string | null>(null);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);

  // 资源类型选项
  const resourceTypeOptions: SelectProps.Options = ALL_RESOURCE_TYPES.map((type) => ({
    value: type,
    label: RESOURCE_TYPE_LABELS[type],
  }));

  // 模拟资源列表（实际应从 API 获取）
  const mockResourceOptions: Record<ResourceType, SelectProps.Options> = {
    dashboard: [
      { value: 'dash-1', label: '销售分析仪表板' },
      { value: 'dash-2', label: '财务报表仪表板' },
      { value: 'dash-3', label: '用户行为分析' },
    ],
    dataset: [
      { value: 'ds-1', label: '销售数据集' },
      { value: 'ds-2', label: '用户数据集' },
      { value: 'ds-3', label: '产品数据集' },
    ],
    datasource: [
      { value: 'src-1', label: 'MySQL 生产库' },
      { value: 'src-2', label: 'PostgreSQL 分析库' },
      { value: 'src-3', label: 'Redis 缓存' },
    ],
    report: [
      { value: 'rpt-1', label: '月度销售报告' },
      { value: 'rpt-2', label: '季度财务报告' },
      { value: 'rpt-3', label: '年度汇总报告' },
    ],
  };

  /**
   * 处理权限矩阵保存成功
   */
  const handleMatrixSave = () => {
    setSuccessMessage('权限矩阵保存成功');
    setTimeout(() => setSuccessMessage(null), 3000);
  };

  /**
   * 处理资源权限变更
   */
  const handleResourcePermissionChange = () => {
    setSuccessMessage('资源权限更新成功');
    setTimeout(() => setSuccessMessage(null), 3000);
  };

  /**
   * 清除资源选择
   */
  const handleClearResourceSelection = () => {
    setSelectedResourceId('');
    setSelectedResourceName('');
  };

  return (
    <ContentLayout
      header={
        <SpaceBetween size="m">
          <BreadcrumbGroup
            items={[
              { text: '首页', href: '/' },
              { text: '设置', href: '/settings' },
              { text: '权限管理', href: '/settings/permissions' },
            ]}
          />
          <Header
            variant="h1"
            description="查看和管理系统权限配置，包括角色权限矩阵和资源级别权限"
          >
            权限管理
          </Header>
        </SpaceBetween>
      }
    >
      <SpaceBetween size="l">
        {/* 成功提示 */}
        {successMessage && (
          <Alert
            type="success"
            dismissible
            onDismiss={() => setSuccessMessage(null)}
          >
            {successMessage}
          </Alert>
        )}

        {/* 错误提示 */}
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
                id: 'matrix',
                label: '权限矩阵',
                content: (
                  <Box padding={{ top: 'l' }}>
                    <PermissionMatrix onSave={handleMatrixSave} />
                  </Box>
                ),
              },
              {
                id: 'resource',
                label: '资源权限',
                content: (
                  <Box padding={{ top: 'l' }}>
                    <SpaceBetween size="l">
                      <Header
                        variant="h2"
                        description="配置特定资源的访问权限，可以为用户或角色授予对单个资源的特定权限"
                      >
                        资源权限配置
                      </Header>

                      {/* 资源选择器 */}
                      <SpaceBetween direction="horizontal" size="l">
                        <FormField label="资源类型">
                          <Select
                            selectedOption={
                              selectedResourceType
                                ? resourceTypeOptions.find((o) => o.value === selectedResourceType) || null
                                : null
                            }
                            onChange={({ detail }) => {
                              setSelectedResourceType(detail.selectedOption?.value as ResourceType);
                              handleClearResourceSelection();
                            }}
                            options={resourceTypeOptions}
                            placeholder="选择资源类型..."
                          />
                        </FormField>

                        {selectedResourceType && (
                          <FormField label="选择资源">
                            <Select
                              selectedOption={
                                selectedResourceId
                                  ? {
                                      value: selectedResourceId,
                                      label: selectedResourceName,
                                    }
                                  : null
                              }
                              onChange={({ detail }) => {
                                setSelectedResourceId(detail.selectedOption?.value || '');
                                setSelectedResourceName(detail.selectedOption?.label || '');
                              }}
                              options={mockResourceOptions[selectedResourceType]}
                              placeholder="选择具体资源..."
                              filteringType="auto"
                            />
                          </FormField>
                        )}

                        {selectedResourceId && (
                          <Box padding={{ top: 'l' }}>
                            <Button
                              iconName="close"
                              variant="icon"
                              onClick={handleClearResourceSelection}
                              ariaLabel="清除选择"
                            />
                          </Box>
                        )}
                      </SpaceBetween>

                      {/* 资源权限配置表格 */}
                      {selectedResourceType && selectedResourceId ? (
                        <ResourcePermissions
                          resourceType={selectedResourceType}
                          resourceId={selectedResourceId}
                          resourceName={selectedResourceName}
                          onChange={handleResourcePermissionChange}
                        />
                      ) : (
                        <Box
                          textAlign="center"
                          padding="xxl"
                          color="text-body-secondary"
                        >
                          请先选择资源类型和具体资源以查看和配置权限
                        </Box>
                      )}
                    </SpaceBetween>
                  </Box>
                ),
              },
              {
                id: 'users',
                label: '用户权限',
                content: (
                  <Box padding={{ top: 'l' }}>
                    <SpaceBetween size="l">
                      <Header
                        variant="h2"
                        description="查看系统中所有用户的角色分配情况"
                      >
                        用户权限分配
                      </Header>
                      <UserRoleAssignment />
                    </SpaceBetween>
                  </Box>
                ),
              },
            ]}
          />
        </Container>

        {/* 权限说明 */}
        <Container
          header={<Header variant="h3">权限说明</Header>}
        >
          <SpaceBetween size="m">
            <Box>
              <Box fontWeight="bold" padding={{ bottom: 'xs' }}>权限类型</Box>
              <Box>
                <ul style={{ margin: 0, paddingLeft: '20px' }}>
                  <li><strong>查看 (view)</strong>: 可以查看资源内容</li>
                  <li><strong>编辑 (edit)</strong>: 可以修改资源内容</li>
                  <li><strong>删除 (delete)</strong>: 可以删除资源</li>
                  <li><strong>分享 (share)</strong>: 可以将资源分享给其他用户</li>
                  <li><strong>管理 (admin)</strong>: 可以管理资源的权限配置</li>
                </ul>
              </Box>
            </Box>

            <Box>
              <Box fontWeight="bold" padding={{ bottom: 'xs' }}>权限优先级</Box>
              <Box color="text-body-secondary">
                用户的有效权限由以下因素决定（按优先级从高到低）：
              </Box>
              <Box>
                <ol style={{ margin: 0, paddingLeft: '20px' }}>
                  <li>资源级别的直接授权</li>
                  <li>用户所属角色的权限配置</li>
                  <li>系统默认权限（如管理员拥有所有权限）</li>
                </ol>
              </Box>
            </Box>

            <Box>
              <Box fontWeight="bold" padding={{ bottom: 'xs' }}>注意事项</Box>
              <Box color="text-body-secondary">
                <ul style={{ margin: 0, paddingLeft: '20px' }}>
                  <li>系统内置角色的权限不可修改</li>
                  <li>删除角色会自动移除该角色的所有用户关联</li>
                  <li>建议使用角色来管理权限，而非直接为用户授权</li>
                </ul>
              </Box>
            </Box>
          </SpaceBetween>
        </Container>
      </SpaceBetween>
    </ContentLayout>
  );
}
