/**
 * 权限矩阵组件
 * 以矩阵形式展示角色与资源权限的对应关系，支持可视化编辑
 */

import { useState, useEffect, useCallback } from 'react';
import {
  Table,
  Box,
  SpaceBetween,
  Button,
  Header,
  Checkbox,
  Select,
  Alert,
  Badge,
  Spinner,
} from '@cloudscape-design/components';
import type { TableProps, SelectProps } from '@cloudscape-design/components';
import { permissionService } from '@/services/permission.service';
import type {
  Role,
  PermissionAction,
  ResourceType,
  ResourcePermissionConfig,
} from '@/types/permission';
import {
  ALL_PERMISSION_ACTIONS,
  ALL_RESOURCE_TYPES,
  PERMISSION_ACTION_LABELS,
  RESOURCE_TYPE_LABELS,
} from '@/types/permission';

interface PermissionMatrixProps {
  /** 保存成功时的回调 */
  onSave?: () => void;
  /** 是否只读模式 */
  readonly?: boolean;
}

interface MatrixRow {
  resourceType: ResourceType;
  resourceLabel: string;
  permissions: Record<string, Record<PermissionAction, boolean>>;
}

export default function PermissionMatrix({ onSave, readonly = false }: PermissionMatrixProps) {
  // 数据状态
  const [roles, setRoles] = useState<Role[]>([]);
  const [matrixData, setMatrixData] = useState<MatrixRow[]>([]);
  const [loading, setLoading] = useState(false);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [hasChanges, setHasChanges] = useState(false);

  // 选中显示的角色
  const [selectedRoleIds, setSelectedRoleIds] = useState<string[]>([]);

  /**
   * 加载角色数据并构建矩阵
   */
  const loadData = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const response = await permissionService.listRoles({ pageSize: 100 });
      const loadedRoles = response.items;
      setRoles(loadedRoles);

      // 默认显示所有角色（最多5个）
      const defaultSelected = loadedRoles.slice(0, 5).map((r) => r.id);
      setSelectedRoleIds(defaultSelected);

      // 构建矩阵数据
      buildMatrixData(loadedRoles, defaultSelected);
    } catch (err) {
      const message = err instanceof Error ? err.message : '加载数据失败';
      setError(message);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    loadData();
  }, [loadData]);

  /**
   * 构建矩阵数据结构
   */
  const buildMatrixData = (allRoles: Role[], displayRoleIds: string[]) => {
    const displayRoles = allRoles.filter((r) => displayRoleIds.includes(r.id));

    const rows: MatrixRow[] = ALL_RESOURCE_TYPES.map((resourceType) => {
      const permissions: Record<string, Record<PermissionAction, boolean>> = {};

      displayRoles.forEach((role) => {
        const rolePermissions = role.permissions.find((p) => p.resourceType === resourceType);
        permissions[role.id] = {} as Record<PermissionAction, boolean>;

        ALL_PERMISSION_ACTIONS.forEach((action) => {
          permissions[role.id][action] = rolePermissions?.permissions.includes(action) || false;
        });
      });

      return {
        resourceType,
        resourceLabel: RESOURCE_TYPE_LABELS[resourceType],
        permissions,
      };
    });

    setMatrixData(rows);
  };

  /**
   * 当选中的角色变化时重建矩阵
   */
  useEffect(() => {
    if (roles.length > 0) {
      buildMatrixData(roles, selectedRoleIds);
    }
  }, [selectedRoleIds, roles]);

  /**
   * 切换权限
   */
  const handleTogglePermission = (
    resourceType: ResourceType,
    roleId: string,
    action: PermissionAction
  ) => {
    if (readonly) return;

    const role = roles.find((r) => r.id === roleId);
    if (role?.type === 'system') return;

    setMatrixData((prev) =>
      prev.map((row) => {
        if (row.resourceType !== resourceType) return row;

        return {
          ...row,
          permissions: {
            ...row.permissions,
            [roleId]: {
              ...row.permissions[roleId],
              [action]: !row.permissions[roleId][action],
            },
          },
        };
      })
    );

    setHasChanges(true);
  };

  /**
   * 保存所有修改
   */
  const handleSave = async () => {
    setSaving(true);
    setError(null);

    try {
      // 为每个角色收集其权限配置
      const updatePromises = selectedRoleIds
        .filter((roleId) => {
          const role = roles.find((r) => r.id === roleId);
          return role?.type !== 'system';
        })
        .map((roleId) => {
          const permissions: ResourcePermissionConfig[] = matrixData.map((row) => ({
            resourceType: row.resourceType,
            permissions: ALL_PERMISSION_ACTIONS.filter(
              (action) => row.permissions[roleId]?.[action]
            ),
          }));

          return permissionService.updateRole(roleId, {
            permissions: permissions.filter((p) => p.permissions.length > 0),
          });
        });

      await Promise.all(updatePromises);
      setHasChanges(false);
      onSave?.();
    } catch (err) {
      const message = err instanceof Error ? err.message : '保存失败';
      setError(message);
    } finally {
      setSaving(false);
    }
  };

  /**
   * 重置修改
   */
  const handleReset = () => {
    buildMatrixData(roles, selectedRoleIds);
    setHasChanges(false);
  };

  // 角色选择选项
  const roleOptions: SelectProps.Options = roles.map((role) => ({
    value: role.id,
    label: role.name,
    description: role.type === 'system' ? '系统角色' : '自定义角色',
  }));

  // 获取显示的角色
  const displayRoles = roles.filter((r) => selectedRoleIds.includes(r.id));

  // 动态生成列定义
  const columnDefinitions: TableProps<MatrixRow>['columnDefinitions'] = [
    {
      id: 'resource',
      header: '资源类型',
      cell: (item) => <Box fontWeight="bold">{item.resourceLabel}</Box>,
      width: 120,
    },
    ...displayRoles.flatMap((role) =>
      ALL_PERMISSION_ACTIONS.map((action) => ({
        id: `${role.id}-${action}`,
        header: (
          <Box textAlign="center">
            <Box fontSize="body-s">{role.name}</Box>
            <Box fontSize="body-s" color="text-body-secondary">
              {PERMISSION_ACTION_LABELS[action]}
            </Box>
          </Box>
        ),
        cell: (item: MatrixRow) => {
          const isChecked = item.permissions[role.id]?.[action] || false;
          const isSystem = role.type === 'system';

          return (
            <Box textAlign="center">
              <Checkbox
                checked={isChecked}
                onChange={() => handleTogglePermission(item.resourceType, role.id, action)}
                disabled={readonly || isSystem}
              />
            </Box>
          );
        },
        width: 100,
      }))
    ),
  ];

  if (loading) {
    return (
      <Box textAlign="center" padding="xxl">
        <Spinner size="large" />
        <Box padding={{ top: 's' }}>加载权限矩阵...</Box>
      </Box>
    );
  }

  return (
    <SpaceBetween size="l">
      {error && (
        <Alert type="error" dismissible onDismiss={() => setError(null)}>
          {error}
        </Alert>
      )}

      <Header
        variant="h2"
        description="以矩阵形式查看和编辑各角色对不同资源类型的权限配置"
        actions={
          <SpaceBetween direction="horizontal" size="xs">
            {hasChanges && !readonly && (
              <>
                <Button onClick={handleReset}>重置</Button>
                <Button variant="primary" onClick={handleSave} loading={saving}>
                  保存修改
                </Button>
              </>
            )}
          </SpaceBetween>
        }
      >
        权限矩阵
        {hasChanges && (
          <Badge color="blue">未保存</Badge>
        )}
      </Header>

      {/* 角色选择器 */}
      <Box>
        <SpaceBetween direction="horizontal" size="s">
          <Box fontWeight="bold" padding={{ top: 'xs' }}>
            显示角色:
          </Box>
          {roles.map((role) => (
            <Checkbox
              key={role.id}
              checked={selectedRoleIds.includes(role.id)}
              onChange={({ detail }) => {
                if (detail.checked) {
                  setSelectedRoleIds((prev) => [...prev, role.id]);
                } else {
                  setSelectedRoleIds((prev) => prev.filter((id) => id !== role.id));
                }
              }}
            >
              {role.name}
              {role.type === 'system' && (
                <Badge color="blue" >系统</Badge>
              )}
            </Checkbox>
          ))}
        </SpaceBetween>
      </Box>

      {selectedRoleIds.length === 0 ? (
        <Box textAlign="center" padding="xxl" color="text-body-secondary">
          请选择至少一个角色来显示权限矩阵
        </Box>
      ) : (
        <Table
          columnDefinitions={columnDefinitions}
          items={matrixData}
          variant="embedded"
          stripedRows
          wrapLines
          trackBy="resourceType"
          empty={
            <Box textAlign="center" color="inherit">
              <b>暂无数据</b>
            </Box>
          }
        />
      )}

      {/* 图例说明 */}
      <Box padding={{ top: 's' }}>
        <SpaceBetween direction="horizontal" size="m">
          <Box color="text-body-secondary" fontSize="body-s">
            <Checkbox checked disabled /> 已授予权限
          </Box>
          <Box color="text-body-secondary" fontSize="body-s">
            <Checkbox checked={false} disabled /> 未授予权限
          </Box>
          <Box color="text-body-secondary" fontSize="body-s">
            系统角色的权限不可修改
          </Box>
        </SpaceBetween>
      </Box>
    </SpaceBetween>
  );
}
