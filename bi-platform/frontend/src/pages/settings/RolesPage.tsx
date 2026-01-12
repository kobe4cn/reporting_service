/**
 * 角色管理页面
 * 提供角色的创建、编辑、删除和用户分配等功能
 */

import { useState, useCallback } from 'react';
import {
  Box,
  SpaceBetween,
  Header,
  Container,
  Modal,
  Button,
  Alert,
  BreadcrumbGroup,
  ContentLayout,
} from '@cloudscape-design/components';
import RoleList from '@/components/permissions/RoleList';
import RoleEditor from '@/components/permissions/RoleEditor';
import UserRoleAssignment from '@/components/permissions/UserRoleAssignment';
import { permissionService } from '@/services/permission.service';
import type { Role } from '@/types/permission';

export default function RolesPage() {
  // 编辑器状态
  const [editorVisible, setEditorVisible] = useState(false);
  const [editingRole, setEditingRole] = useState<Role | null>(null);

  // 用户分配对话框状态
  const [userAssignmentVisible, setUserAssignmentVisible] = useState(false);
  const [selectedRoleForUsers, setSelectedRoleForUsers] = useState<Role | null>(null);

  // 删除确认对话框状态
  const [deleteConfirmVisible, setDeleteConfirmVisible] = useState(false);
  const [roleToDelete, setRoleToDelete] = useState<Role | null>(null);
  const [deleteLoading, setDeleteLoading] = useState(false);

  // 提示消息
  const [successMessage, setSuccessMessage] = useState<string | null>(null);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);

  // 刷新标记
  const [refreshKey, setRefreshKey] = useState(0);

  /**
   * 触发列表刷新
   */
  const refreshList = () => {
    setRefreshKey((prev) => prev + 1);
  };

  /**
   * 打开创建角色编辑器
   */
  const handleCreateRole = () => {
    setEditingRole(null);
    setEditorVisible(true);
  };

  /**
   * 打开编辑角色编辑器
   */
  const handleEditRole = (role: Role) => {
    setEditingRole(role);
    setEditorVisible(true);
  };

  /**
   * 关闭编辑器
   */
  const handleCloseEditor = () => {
    setEditorVisible(false);
    setEditingRole(null);
  };

  /**
   * 保存角色成功
   */
  const handleSaveRole = (role: Role) => {
    setSuccessMessage(editingRole ? '角色更新成功' : '角色创建成功');
    handleCloseEditor();
    refreshList();
    setTimeout(() => setSuccessMessage(null), 3000);
  };

  /**
   * 打开删除确认对话框
   */
  const handleDeleteRole = (role: Role) => {
    setRoleToDelete(role);
    setDeleteConfirmVisible(true);
  };

  /**
   * 确认删除角色
   */
  const handleConfirmDelete = async () => {
    if (!roleToDelete) return;

    setDeleteLoading(true);
    try {
      await permissionService.deleteRole(roleToDelete.id);
      setSuccessMessage('角色删除成功');
      setDeleteConfirmVisible(false);
      setRoleToDelete(null);
      refreshList();
      setTimeout(() => setSuccessMessage(null), 3000);
    } catch (err) {
      const message = err instanceof Error ? err.message : '删除失败';
      setErrorMessage(message);
    } finally {
      setDeleteLoading(false);
    }
  };

  /**
   * 取消删除
   */
  const handleCancelDelete = () => {
    setDeleteConfirmVisible(false);
    setRoleToDelete(null);
  };

  /**
   * 查看角色用户
   */
  const handleViewRoleUsers = (role: Role) => {
    setSelectedRoleForUsers(role);
    setUserAssignmentVisible(true);
  };

  /**
   * 关闭用户分配对话框
   */
  const handleCloseUserAssignment = () => {
    setUserAssignmentVisible(false);
    setSelectedRoleForUsers(null);
  };

  return (
    <ContentLayout
      header={
        <SpaceBetween size="m">
          <BreadcrumbGroup
            items={[
              { text: '首页', href: '/' },
              { text: '设置', href: '/settings' },
              { text: '角色管理', href: '/settings/roles' },
            ]}
          />
          <Header
            variant="h1"
            description="管理系统中的角色，配置角色权限，以及将角色分配给用户"
          >
            角色管理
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

        {/* 角色列表 */}
        <Container>
          <RoleList
            key={refreshKey}
            onCreateRole={handleCreateRole}
            onEditRole={handleEditRole}
            onDeleteRole={handleDeleteRole}
            onViewRoleUsers={handleViewRoleUsers}
          />
        </Container>

        {/* 角色编辑器 */}
        <RoleEditor
          role={editingRole}
          visible={editorVisible}
          onClose={handleCloseEditor}
          onSave={handleSaveRole}
        />

        {/* 删除确认对话框 */}
        <Modal
          visible={deleteConfirmVisible}
          onDismiss={handleCancelDelete}
          header="确认删除"
          footer={
            <Box float="right">
              <SpaceBetween direction="horizontal" size="xs">
                <Button variant="link" onClick={handleCancelDelete}>
                  取消
                </Button>
                <Button
                  variant="primary"
                  onClick={handleConfirmDelete}
                  loading={deleteLoading}
                >
                  确认删除
                </Button>
              </SpaceBetween>
            </Box>
          }
        >
          <SpaceBetween size="m">
            <Box>
              确定要删除角色 <strong>{roleToDelete?.name}</strong> 吗？
            </Box>
            <Alert type="warning">
              删除角色后，所有拥有该角色的用户将失去对应的权限。此操作不可撤销。
            </Alert>
          </SpaceBetween>
        </Modal>

        {/* 用户分配对话框 */}
        <Modal
          visible={userAssignmentVisible}
          onDismiss={handleCloseUserAssignment}
          header={`${selectedRoleForUsers?.name} - 用户列表`}
          size="large"
          footer={
            <Box float="right">
              <Button variant="primary" onClick={handleCloseUserAssignment}>
                关闭
              </Button>
            </Box>
          }
        >
          {selectedRoleForUsers && (
            <UserRoleAssignment
              roleId={selectedRoleForUsers.id}
              onChange={refreshList}
            />
          )}
        </Modal>
      </SpaceBetween>
    </ContentLayout>
  );
}
