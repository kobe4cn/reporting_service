/**
 * 资源权限配置组件
 * 用于配置单个资源（如某个仪表板）的具体访问权限
 */

import { useState, useEffect, useCallback } from 'react';
import {
  Table,
  Box,
  SpaceBetween,
  Button,
  Header,
  Modal,
  FormField,
  Select,
  Multiselect,
  TextFilter,
  Pagination,
  StatusIndicator,
  Alert,
  Badge,
  ButtonDropdown,
} from '@cloudscape-design/components';
import type { TableProps, SelectProps, MultiselectProps } from '@cloudscape-design/components';
import { permissionService } from '@/services/permission.service';
import type {
  ResourcePermissionEntry,
  ResourceType,
  PermissionAction,
  SetResourcePermissionRequest,
} from '@/types/permission';
import {
  RESOURCE_TYPE_LABELS,
  PERMISSION_ACTION_LABELS,
  ALL_PERMISSION_ACTIONS,
  ALL_RESOURCE_TYPES,
} from '@/types/permission';

interface ResourcePermissionsProps {
  /** 资源类型 */
  resourceType: ResourceType;
  /** 资源 ID */
  resourceId: string;
  /** 资源名称（用于显示） */
  resourceName?: string;
  /** 权限变更时的回调 */
  onChange?: () => void;
  /** 是否只读模式 */
  readonly?: boolean;
}

export default function ResourcePermissions({
  resourceType,
  resourceId,
  resourceName,
  onChange,
  readonly = false,
}: ResourcePermissionsProps) {
  // 数据状态
  const [entries, setEntries] = useState<ResourcePermissionEntry[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  // 分页和筛选
  const [currentPage, setCurrentPage] = useState(1);
  const [totalCount, setTotalCount] = useState(0);
  const [filterText, setFilterText] = useState('');
  const pageSize = 10;

  // 添加权限对话框状态
  const [showAddModal, setShowAddModal] = useState(false);
  const [addFormData, setAddFormData] = useState<{
    principalType: 'user' | 'role';
    principalId: string;
    principalName: string;
    permissions: PermissionAction[];
  }>({
    principalType: 'user',
    principalId: '',
    principalName: '',
    permissions: [],
  });
  const [addLoading, setAddLoading] = useState(false);

  /**
   * 加载资源权限列表
   */
  const loadEntries = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const data = await permissionService.getResourcePermissions(resourceType, resourceId);
      // 客户端筛选
      let filtered = data;
      if (filterText) {
        const keyword = filterText.toLowerCase();
        filtered = data.filter(
          (e) =>
            e.principalName.toLowerCase().includes(keyword) ||
            e.permissions.some((p) => PERMISSION_ACTION_LABELS[p].includes(keyword))
        );
      }
      setTotalCount(filtered.length);
      // 客户端分页
      const start = (currentPage - 1) * pageSize;
      setEntries(filtered.slice(start, start + pageSize));
    } catch (err) {
      const message = err instanceof Error ? err.message : '加载权限列表失败';
      setError(message);
    } finally {
      setLoading(false);
    }
  }, [resourceType, resourceId, currentPage, filterText]);

  useEffect(() => {
    loadEntries();
  }, [loadEntries]);

  /**
   * 删除权限条目
   */
  const handleDelete = async (entry: ResourcePermissionEntry) => {
    if (readonly) return;

    try {
      await permissionService.deleteResourcePermission(
        entry.resourceType,
        entry.resourceId,
        entry.principalType,
        entry.principalId
      );
      loadEntries();
      onChange?.();
    } catch (err) {
      const message = err instanceof Error ? err.message : '删除失败';
      setError(message);
    }
  };

  /**
   * 添加或更新权限
   */
  const handleAddPermission = async () => {
    if (!addFormData.principalId || addFormData.permissions.length === 0) {
      setError('请选择授权对象和权限');
      return;
    }

    setAddLoading(true);
    setError(null);

    try {
      const request: SetResourcePermissionRequest = {
        resourceType,
        resourceId,
        principalType: addFormData.principalType,
        principalId: addFormData.principalId,
        permissions: addFormData.permissions,
      };
      await permissionService.setResourcePermission(request);
      setShowAddModal(false);
      setAddFormData({
        principalType: 'user',
        principalId: '',
        principalName: '',
        permissions: [],
      });
      loadEntries();
      onChange?.();
    } catch (err) {
      const message = err instanceof Error ? err.message : '添加权限失败';
      setError(message);
    } finally {
      setAddLoading(false);
    }
  };

  // 权限操作选项
  const permissionOptions: MultiselectProps.Options = ALL_PERMISSION_ACTIONS.map((action) => ({
    value: action,
    label: PERMISSION_ACTION_LABELS[action],
  }));

  // 主体类型选项
  const principalTypeOptions: SelectProps.Options = [
    { value: 'user', label: '用户' },
    { value: 'role', label: '角色' },
  ];

  // 表格列定义
  const columnDefinitions: TableProps<ResourcePermissionEntry>['columnDefinitions'] = [
    {
      id: 'principal',
      header: '授权对象',
      cell: (item) => (
        <Box>
          <Box fontWeight="bold">{item.principalName}</Box>
          <Box color="text-body-secondary" fontSize="body-s">
            {item.principalType === 'user' ? '用户' : '角色'}
          </Box>
        </Box>
      ),
      width: 200,
    },
    {
      id: 'permissions',
      header: '权限',
      cell: (item) => (
        <SpaceBetween direction="horizontal" size="xs">
          {item.permissions.map((p) => (
            <Badge key={p} color="blue">
              {PERMISSION_ACTION_LABELS[p]}
            </Badge>
          ))}
        </SpaceBetween>
      ),
      width: 300,
    },
    {
      id: 'createdAt',
      header: '授权时间',
      cell: (item) => new Date(item.createdAt).toLocaleString('zh-CN'),
      width: 180,
    },
    {
      id: 'createdBy',
      header: '授权人',
      cell: (item) => item.createdBy,
      width: 120,
    },
    {
      id: 'actions',
      header: '操作',
      cell: (item) =>
        !readonly && (
          <ButtonDropdown
            items={[
              { id: 'edit', text: '编辑' },
              { id: 'delete', text: '删除' },
            ]}
            variant="inline-icon"
            onItemClick={({ detail }) => {
              if (detail.id === 'delete') {
                handleDelete(item);
              } else if (detail.id === 'edit') {
                // 打开编辑对话框，预填数据
                setAddFormData({
                  principalType: item.principalType,
                  principalId: item.principalId,
                  principalName: item.principalName,
                  permissions: [...item.permissions],
                });
                setShowAddModal(true);
              }
            }}
          />
        ),
      width: 80,
    },
  ];

  return (
    <SpaceBetween size="l">
      {error && (
        <Alert type="error" dismissible onDismiss={() => setError(null)}>
          {error}
        </Alert>
      )}

      <Table
        header={
          <Header
            variant="h3"
            description={`配置谁可以访问此${RESOURCE_TYPE_LABELS[resourceType]}及其具体权限`}
            counter={`(${totalCount})`}
            actions={
              !readonly && (
                <Button variant="primary" onClick={() => setShowAddModal(true)}>
                  添加授权
                </Button>
              )
            }
          >
            {resourceName ? `${resourceName} - 权限配置` : '资源权限配置'}
          </Header>
        }
        columnDefinitions={columnDefinitions}
        items={entries}
        loading={loading}
        loadingText="加载中..."
        trackBy="id"
        empty={
          <Box textAlign="center" color="inherit">
            <b>暂无权限配置</b>
            <Box padding={{ bottom: 's' }} variant="p" color="inherit">
              点击"添加授权"按钮为用户或角色授予访问权限
            </Box>
          </Box>
        }
        filter={
          <TextFilter
            filteringPlaceholder="搜索授权对象..."
            filteringText={filterText}
            onChange={({ detail }) => {
              setFilterText(detail.filteringText);
              setCurrentPage(1);
            }}
          />
        }
        pagination={
          <Pagination
            currentPageIndex={currentPage}
            pagesCount={Math.ceil(totalCount / pageSize)}
            onChange={({ detail }) => setCurrentPage(detail.currentPageIndex)}
          />
        }
      />

      {/* 添加/编辑权限对话框 */}
      <Modal
        visible={showAddModal}
        onDismiss={() => {
          setShowAddModal(false);
          setAddFormData({
            principalType: 'user',
            principalId: '',
            principalName: '',
            permissions: [],
          });
        }}
        header={addFormData.principalId ? '编辑权限' : '添加授权'}
        footer={
          <Box float="right">
            <SpaceBetween direction="horizontal" size="xs">
              <Button
                variant="link"
                onClick={() => {
                  setShowAddModal(false);
                  setAddFormData({
                    principalType: 'user',
                    principalId: '',
                    principalName: '',
                    permissions: [],
                  });
                }}
              >
                取消
              </Button>
              <Button variant="primary" onClick={handleAddPermission} loading={addLoading}>
                确定
              </Button>
            </SpaceBetween>
          </Box>
        }
      >
        <SpaceBetween size="l">
          <FormField label="授权类型">
            <Select
              selectedOption={
                principalTypeOptions.find((o) => o.value === addFormData.principalType) || null
              }
              onChange={({ detail }) =>
                setAddFormData((prev) => ({
                  ...prev,
                  principalType: detail.selectedOption?.value as 'user' | 'role',
                  principalId: '',
                  principalName: '',
                }))
              }
              options={principalTypeOptions}
              disabled={!!addFormData.principalId}
            />
          </FormField>

          <FormField
            label={addFormData.principalType === 'user' ? '选择用户' : '选择角色'}
            description="输入 ID 或从列表中选择"
          >
            <Select
              selectedOption={
                addFormData.principalId
                  ? { value: addFormData.principalId, label: addFormData.principalName || addFormData.principalId }
                  : null
              }
              onChange={({ detail }) =>
                setAddFormData((prev) => ({
                  ...prev,
                  principalId: detail.selectedOption?.value || '',
                  principalName: detail.selectedOption?.label || '',
                }))
              }
              options={[
                // 实际使用时应该从 API 获取用户/角色列表
                { value: 'user-1', label: '张三' },
                { value: 'user-2', label: '李四' },
                { value: 'role-analyst', label: '数据分析师' },
                { value: 'role-viewer', label: '查看者' },
              ]}
              placeholder={`选择${addFormData.principalType === 'user' ? '用户' : '角色'}...`}
              filteringType="auto"
              disabled={!!addFormData.principalId}
            />
          </FormField>

          <FormField label="权限" description="选择要授予的权限">
            <Multiselect
              selectedOptions={addFormData.permissions.map((p) => ({
                value: p,
                label: PERMISSION_ACTION_LABELS[p],
              }))}
              onChange={({ detail }) =>
                setAddFormData((prev) => ({
                  ...prev,
                  permissions: detail.selectedOptions.map((o) => o.value as PermissionAction),
                }))
              }
              options={permissionOptions}
              placeholder="选择权限..."
            />
          </FormField>
        </SpaceBetween>
      </Modal>
    </SpaceBetween>
  );
}
