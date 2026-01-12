/**
 * 角色编辑器组件
 * 用于创建和编辑角色，包含角色基本信息和权限配置
 */

import { useState, useEffect } from 'react';
import {
  Modal,
  Box,
  SpaceBetween,
  Button,
  Form,
  FormField,
  Input,
  Textarea,
  Toggle,
  ExpandableSection,
  Checkbox,
  ColumnLayout,
  Alert,
} from '@cloudscape-design/components';
import { permissionService } from '@/services/permission.service';
import type {
  Role,
  CreateRoleRequest,
  UpdateRoleRequest,
  ResourcePermissionConfig,
  PermissionAction,
  ResourceType,
  ALL_PERMISSION_ACTIONS,
  ALL_RESOURCE_TYPES,
  PERMISSION_ACTION_LABELS,
  RESOURCE_TYPE_LABELS,
} from '@/types/permission';

import {
  ALL_PERMISSION_ACTIONS as ACTIONS,
  ALL_RESOURCE_TYPES as RESOURCES,
  PERMISSION_ACTION_LABELS as ACTION_LABELS,
  RESOURCE_TYPE_LABELS as TYPE_LABELS,
} from '@/types/permission';

interface RoleEditorProps {
  /** 要编辑的角色，如果为 null 则为创建模式 */
  role: Role | null;
  /** 是否显示编辑器 */
  visible: boolean;
  /** 关闭编辑器时的回调 */
  onClose: () => void;
  /** 保存成功时的回调 */
  onSave: (role: Role) => void;
}

/** 初始权限配置：为每种资源类型设置空权限数组 */
const getInitialPermissions = (): ResourcePermissionConfig[] => {
  return RESOURCES.map((resourceType) => ({
    resourceType,
    permissions: [],
  }));
};

export default function RoleEditor({ role, visible, onClose, onSave }: RoleEditorProps) {
  // 表单状态
  const [name, setName] = useState('');
  const [description, setDescription] = useState('');
  const [isActive, setIsActive] = useState(true);
  const [permissions, setPermissions] = useState<ResourcePermissionConfig[]>(getInitialPermissions());

  // UI 状态
  const [loading, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  // 是否为编辑模式
  const isEditMode = role !== null;

  /**
   * 初始化表单数据
   */
  useEffect(() => {
    if (role) {
      setName(role.name);
      setDescription(role.description || '');
      setIsActive(role.status === 'active');
      // 确保所有资源类型都有配置
      const mergedPermissions = RESOURCES.map((resourceType) => {
        const existing = role.permissions.find((p) => p.resourceType === resourceType);
        return existing || { resourceType, permissions: [] };
      });
      setPermissions(mergedPermissions);
    } else {
      // 重置为初始状态
      setName('');
      setDescription('');
      setIsActive(true);
      setPermissions(getInitialPermissions());
    }
    setError(null);
  }, [role, visible]);

  /**
   * 切换某个资源类型的某个权限
   */
  const handleTogglePermission = (resourceType: ResourceType, action: PermissionAction) => {
    setPermissions((prev) =>
      prev.map((config) => {
        if (config.resourceType !== resourceType) return config;

        const hasPermission = config.permissions.includes(action);
        return {
          ...config,
          permissions: hasPermission
            ? config.permissions.filter((p) => p !== action)
            : [...config.permissions, action],
        };
      })
    );
  };

  /**
   * 全选/取消全选某个资源类型的所有权限
   */
  const handleToggleAllForResource = (resourceType: ResourceType, selectAll: boolean) => {
    setPermissions((prev) =>
      prev.map((config) => {
        if (config.resourceType !== resourceType) return config;
        return {
          ...config,
          permissions: selectAll ? [...ACTIONS] : [],
        };
      })
    );
  };

  /**
   * 检查某个资源类型是否已全选
   */
  const isAllSelectedForResource = (resourceType: ResourceType): boolean => {
    const config = permissions.find((p) => p.resourceType === resourceType);
    return config ? config.permissions.length === ACTIONS.length : false;
  };

  /**
   * 检查某个资源类型是否有部分选中
   */
  const isPartiallySelectedForResource = (resourceType: ResourceType): boolean => {
    const config = permissions.find((p) => p.resourceType === resourceType);
    return config ? config.permissions.length > 0 && config.permissions.length < ACTIONS.length : false;
  };

  /**
   * 保存角色
   */
  const handleSave = async () => {
    // 表单验证
    if (!name.trim()) {
      setError('角色名称不能为空');
      return;
    }

    setSaving(true);
    setError(null);

    try {
      let savedRole: Role;

      if (isEditMode && role) {
        // 更新角色
        const updateData: UpdateRoleRequest = {
          name: name.trim(),
          description: description.trim() || undefined,
          status: isActive ? 'active' : 'inactive',
          permissions: permissions.filter((p) => p.permissions.length > 0),
        };
        savedRole = await permissionService.updateRole(role.id, updateData);
      } else {
        // 创建角色
        const createData: CreateRoleRequest = {
          name: name.trim(),
          description: description.trim() || undefined,
          permissions: permissions.filter((p) => p.permissions.length > 0),
        };
        savedRole = await permissionService.createRole(createData);
      }

      onSave(savedRole);
      onClose();
    } catch (err) {
      const message = err instanceof Error ? err.message : '保存失败，请重试';
      setError(message);
    } finally {
      setSaving(false);
    }
  };

  return (
    <Modal
      visible={visible}
      onDismiss={onClose}
      header={isEditMode ? '编辑角色' : '创建角色'}
      size="large"
      footer={
        <Box float="right">
          <SpaceBetween direction="horizontal" size="xs">
            <Button variant="link" onClick={onClose} disabled={loading}>
              取消
            </Button>
            <Button variant="primary" onClick={handleSave} loading={loading}>
              {isEditMode ? '保存' : '创建'}
            </Button>
          </SpaceBetween>
        </Box>
      }
    >
      <Form>
        <SpaceBetween size="l">
          {error && <Alert type="error" dismissible onDismiss={() => setError(null)}>{error}</Alert>}

          {/* 基本信息 */}
          <ExpandableSection headerText="基本信息" defaultExpanded>
            <SpaceBetween size="m">
              <FormField label="角色名称" description="为角色设置一个易于识别的名称">
                <Input
                  value={name}
                  onChange={({ detail }) => setName(detail.value)}
                  placeholder="例如：数据分析师"
                  disabled={role?.type === 'system'}
                />
              </FormField>

              <FormField label="描述" description="简要说明该角色的职责和权限范围">
                <Textarea
                  value={description}
                  onChange={({ detail }) => setDescription(detail.value)}
                  placeholder="例如：可以查看和分析数据，创建仪表板和报表"
                  rows={3}
                />
              </FormField>

              <FormField label="状态">
                <Toggle checked={isActive} onChange={({ detail }) => setIsActive(detail.checked)}>
                  {isActive ? '启用' : '禁用'}
                </Toggle>
              </FormField>
            </SpaceBetween>
          </ExpandableSection>

          {/* 权限配置 */}
          <ExpandableSection headerText="权限配置" defaultExpanded>
            <SpaceBetween size="m">
              <Box color="text-body-secondary" fontSize="body-s">
                为该角色配置对各类资源的操作权限。勾选相应的权限后，拥有该角色的用户将获得对应的操作能力。
              </Box>

              {RESOURCES.map((resourceType) => {
                const config = permissions.find((p) => p.resourceType === resourceType);
                const currentPermissions = config?.permissions || [];

                return (
                  <Box key={resourceType} padding={{ vertical: 's' }}>
                    <SpaceBetween size="s">
                      <Box>
                        <Checkbox
                          checked={isAllSelectedForResource(resourceType)}
                          indeterminate={isPartiallySelectedForResource(resourceType)}
                          onChange={({ detail }) =>
                            handleToggleAllForResource(resourceType, detail.checked)
                          }
                        >
                          <Box fontWeight="bold">{TYPE_LABELS[resourceType]}</Box>
                        </Checkbox>
                      </Box>

                      <Box padding={{ left: 'l' }}>
                        <ColumnLayout columns={5}>
                          {ACTIONS.map((action) => (
                            <Checkbox
                              key={action}
                              checked={currentPermissions.includes(action)}
                              onChange={() => handleTogglePermission(resourceType, action)}
                            >
                              {ACTION_LABELS[action]}
                            </Checkbox>
                          ))}
                        </ColumnLayout>
                      </Box>
                    </SpaceBetween>
                  </Box>
                );
              })}
            </SpaceBetween>
          </ExpandableSection>
        </SpaceBetween>
      </Form>
    </Modal>
  );
}
