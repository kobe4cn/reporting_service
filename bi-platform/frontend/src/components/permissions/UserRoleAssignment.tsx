/**
 * 用户角色分配组件
 * 用于管理用户与角色之间的关联关系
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
  Multiselect,
  TextFilter,
  Pagination,
  Badge,
  Alert,
  ButtonDropdown,
  Tabs,
} from '@cloudscape-design/components';
import type { TableProps, MultiselectProps } from '@cloudscape-design/components';
import { permissionService } from '@/services/permission.service';
import type { Role, UserRoleAssignment as UserRoleAssignmentType } from '@/types/permission';

interface UserRoleAssignmentProps {
  /** 指定角色 ID，仅显示该角色的用户 */
  roleId?: string;
  /** 变更时的回调 */
  onChange?: () => void;
}

export default function UserRoleAssignment({ roleId, onChange }: UserRoleAssignmentProps) {
  // 数据状态
  const [assignments, setAssignments] = useState<UserRoleAssignmentType[]>([]);
  const [roles, setRoles] = useState<Role[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  // 分页和筛选
  const [currentPage, setCurrentPage] = useState(1);
  const [totalCount, setTotalCount] = useState(0);
  const [filterText, setFilterText] = useState('');
  const pageSize = 10;

  // 选中状态
  const [selectedItems, setSelectedItems] = useState<UserRoleAssignmentType[]>([]);

  // 角色分配对话框状态
  const [showAssignModal, setShowAssignModal] = useState(false);
  const [assignTarget, setAssignTarget] = useState<UserRoleAssignmentType | null>(null);
  const [selectedRoleIds, setSelectedRoleIds] = useState<string[]>([]);
  const [assignLoading, setAssignLoading] = useState(false);

  /**
   * 加载角色列表（用于选择）
   */
  const loadRoles = useCallback(async () => {
    try {
      const response = await permissionService.listRoles({ pageSize: 100 });
      setRoles(response.items);
    } catch (err) {
      console.error('加载角色列表失败:', err);
    }
  }, []);

  /**
   * 加载用户角色分配列表
   */
  const loadAssignments = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      let response;
      if (roleId) {
        response = await permissionService.getRoleUsers(roleId, {
          page: currentPage,
          pageSize,
          keyword: filterText || undefined,
        });
      } else {
        response = await permissionService.listUserRoleAssignments({
          page: currentPage,
          pageSize,
          keyword: filterText || undefined,
        });
      }
      setAssignments(response.items);
      setTotalCount(response.total);
    } catch (err) {
      const message = err instanceof Error ? err.message : '加载数据失败';
      setError(message);
    } finally {
      setLoading(false);
    }
  }, [roleId, currentPage, filterText]);

  useEffect(() => {
    loadRoles();
  }, [loadRoles]);

  useEffect(() => {
    loadAssignments();
  }, [loadAssignments]);

  /**
   * 打开角色分配对话框
   */
  const openAssignModal = (user: UserRoleAssignmentType) => {
    setAssignTarget(user);
    setSelectedRoleIds(user.roleIds);
    setShowAssignModal(true);
  };

  /**
   * 关闭角色分配对话框
   */
  const closeAssignModal = () => {
    setShowAssignModal(false);
    setAssignTarget(null);
    setSelectedRoleIds([]);
  };

  /**
   * 保存角色分配
   */
  const handleSaveAssignment = async () => {
    if (!assignTarget) return;

    setAssignLoading(true);
    setError(null);

    try {
      await permissionService.assignRolesToUser({
        userId: assignTarget.userId,
        roleIds: selectedRoleIds,
      });
      closeAssignModal();
      loadAssignments();
      onChange?.();
    } catch (err) {
      const message = err instanceof Error ? err.message : '保存失败';
      setError(message);
    } finally {
      setAssignLoading(false);
    }
  };

  /**
   * 移除用户的某个角色
   */
  const handleRemoveRole = async (user: UserRoleAssignmentType, removeRoleId: string) => {
    try {
      await permissionService.removeRoleFromUser({
        userId: user.userId,
        roleId: removeRoleId,
      });
      loadAssignments();
      onChange?.();
    } catch (err) {
      const message = err instanceof Error ? err.message : '移除角色失败';
      setError(message);
    }
  };

  /**
   * 批量移除用户角色
   */
  const handleBatchRemove = async () => {
    if (selectedItems.length === 0 || !roleId) return;

    try {
      const entries = selectedItems.map((item) => ({
        userId: item.userId,
        roleId,
      }));
      await permissionService.batchRemoveRolesFromUsers(entries);
      setSelectedItems([]);
      loadAssignments();
      onChange?.();
    } catch (err) {
      const message = err instanceof Error ? err.message : '批量移除失败';
      setError(message);
    }
  };

  // 角色选择选项
  const roleOptions: MultiselectProps.Options = roles.map((role) => ({
    value: role.id,
    label: role.name,
    description: role.type === 'system' ? '系统角色' : '自定义角色',
  }));

  // 表格列定义
  const columnDefinitions: TableProps<UserRoleAssignmentType>['columnDefinitions'] = [
    {
      id: 'user',
      header: '用户',
      cell: (item) => (
        <Box>
          <SpaceBetween direction="horizontal" size="xs">
            {item.userAvatar && (
              <img
                src={item.userAvatar}
                alt={item.userName}
                style={{ width: 32, height: 32, borderRadius: '50%' }}
              />
            )}
            <Box>
              <Box fontWeight="bold">{item.userName}</Box>
              <Box color="text-body-secondary" fontSize="body-s">
                {item.userEmail}
              </Box>
            </Box>
          </SpaceBetween>
        </Box>
      ),
      width: 250,
    },
    {
      id: 'roles',
      header: '角色',
      cell: (item) => (
        <SpaceBetween direction="horizontal" size="xs">
          {item.roles.map((role) => (
            <Badge key={role.id} color={role.type === 'system' ? 'blue' : 'grey'}>
              {role.name}
            </Badge>
          ))}
          {item.roles.length === 0 && (
            <Box color="text-body-secondary">暂无角色</Box>
          )}
        </SpaceBetween>
      ),
      width: 300,
    },
    {
      id: 'assignedAt',
      header: '分配时间',
      cell: (item) => new Date(item.assignedAt).toLocaleString('zh-CN'),
      width: 180,
    },
    {
      id: 'assignedBy',
      header: '分配人',
      cell: (item) => item.assignedBy,
      width: 120,
    },
    {
      id: 'actions',
      header: '操作',
      cell: (item) => (
        <SpaceBetween direction="horizontal" size="xs">
          <Button variant="link" onClick={() => openAssignModal(item)}>
            编辑
          </Button>
          {roleId && (
            <Button variant="link" onClick={() => handleRemoveRole(item, roleId)}>
              移除
            </Button>
          )}
        </SpaceBetween>
      ),
      width: 120,
    },
  ];

  // 如果指定了 roleId，显示简化的列（隐藏角色列）
  const filteredColumnDefinitions = roleId
    ? columnDefinitions.filter((col) => col.id !== 'roles')
    : columnDefinitions;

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
            description={roleId ? '管理该角色关联的用户' : '查看和管理用户的角色分配'}
            counter={`(${totalCount})`}
            actions={
              <SpaceBetween direction="horizontal" size="xs">
                {roleId && selectedItems.length > 0 && (
                  <Button onClick={handleBatchRemove}>
                    批量移除
                  </Button>
                )}
              </SpaceBetween>
            }
          >
            用户角色分配
          </Header>
        }
        columnDefinitions={filteredColumnDefinitions}
        items={assignments}
        loading={loading}
        loadingText="加载中..."
        selectionType={roleId ? 'multi' : undefined}
        selectedItems={selectedItems}
        onSelectionChange={({ detail }) => setSelectedItems(detail.selectedItems)}
        trackBy="userId"
        empty={
          <Box textAlign="center" color="inherit">
            <b>暂无用户</b>
            <Box padding={{ bottom: 's' }} variant="p" color="inherit">
              {roleId ? '该角色暂未分配给任何用户' : '暂无用户角色分配记录'}
            </Box>
          </Box>
        }
        filter={
          <TextFilter
            filteringPlaceholder="搜索用户..."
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

      {/* 角色分配对话框 */}
      <Modal
        visible={showAssignModal}
        onDismiss={closeAssignModal}
        header={`编辑 ${assignTarget?.userName} 的角色`}
        footer={
          <Box float="right">
            <SpaceBetween direction="horizontal" size="xs">
              <Button variant="link" onClick={closeAssignModal}>
                取消
              </Button>
              <Button variant="primary" onClick={handleSaveAssignment} loading={assignLoading}>
                保存
              </Button>
            </SpaceBetween>
          </Box>
        }
      >
        <FormField
          label="分配角色"
          description="选择要分配给该用户的角色（可多选）"
        >
          <Multiselect
            selectedOptions={roleOptions.filter((o) =>
              selectedRoleIds.includes(o.value as string)
            )}
            onChange={({ detail }) =>
              setSelectedRoleIds(detail.selectedOptions.map((o) => o.value as string))
            }
            options={roleOptions}
            placeholder="选择角色..."
            filteringType="auto"
          />
        </FormField>
      </Modal>
    </SpaceBetween>
  );
}
