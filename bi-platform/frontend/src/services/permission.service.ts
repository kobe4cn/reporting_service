/**
 * 权限管理 API 服务
 * 提供角色管理、权限配置、用户角色分配等功能的 API 接口
 */

import { apiClient } from './api';
import type { PageResponse } from '@/types/common';
import type {
  Role,
  CreateRoleRequest,
  UpdateRoleRequest,
  RoleListParams,
  UserRoleAssignment,
  UserRoleAssignmentParams,
  AssignRoleToUsersRequest,
  AssignRolesToUserRequest,
  RemoveRoleFromUserRequest,
  ResourcePermissionEntry,
  ResourcePermissionParams,
  SetResourcePermissionRequest,
  BatchSetResourcePermissionRequest,
  CheckPermissionRequest,
  CheckPermissionResponse,
  BatchCheckPermissionRequest,
  BatchCheckPermissionResponse,
} from '@/types/permission';

const BASE_URL = '/permissions';
const ROLES_URL = '/roles';

/**
 * 权限管理服务
 */
export const permissionService = {
  // ==================== 角色管理 ====================

  /**
   * 获取角色列表
   */
  async listRoles(params?: RoleListParams): Promise<PageResponse<Role>> {
    return apiClient.get<PageResponse<Role>>(ROLES_URL, { params });
  },

  /**
   * 获取单个角色详情
   */
  async getRole(roleId: string): Promise<Role> {
    return apiClient.get<Role>(`${ROLES_URL}/${roleId}`);
  },

  /**
   * 创建角色
   */
  async createRole(data: CreateRoleRequest): Promise<Role> {
    return apiClient.post<Role>(ROLES_URL, data);
  },

  /**
   * 更新角色
   */
  async updateRole(roleId: string, data: UpdateRoleRequest): Promise<Role> {
    return apiClient.put<Role>(`${ROLES_URL}/${roleId}`, data);
  },

  /**
   * 删除角色
   */
  async deleteRole(roleId: string): Promise<void> {
    return apiClient.delete<void>(`${ROLES_URL}/${roleId}`);
  },

  /**
   * 批量删除角色
   */
  async deleteRoles(roleIds: string[]): Promise<void> {
    return apiClient.post<void>(`${ROLES_URL}/batch-delete`, { roleIds });
  },

  /**
   * 复制角色（基于现有角色创建新角色）
   */
  async duplicateRole(roleId: string, newName: string): Promise<Role> {
    return apiClient.post<Role>(`${ROLES_URL}/${roleId}/duplicate`, { name: newName });
  },

  // ==================== 用户角色分配 ====================

  /**
   * 获取用户角色分配列表
   */
  async listUserRoleAssignments(
    params?: UserRoleAssignmentParams
  ): Promise<PageResponse<UserRoleAssignment>> {
    return apiClient.get<PageResponse<UserRoleAssignment>>(`${ROLES_URL}/assignments`, { params });
  },

  /**
   * 获取指定角色的用户列表
   */
  async getRoleUsers(
    roleId: string,
    params?: UserRoleAssignmentParams
  ): Promise<PageResponse<UserRoleAssignment>> {
    return apiClient.get<PageResponse<UserRoleAssignment>>(`${ROLES_URL}/${roleId}/users`, {
      params,
    });
  },

  /**
   * 获取指定用户的角色列表
   */
  async getUserRoles(userId: string): Promise<Role[]> {
    return apiClient.get<Role[]>(`/users/${userId}/roles`);
  },

  /**
   * 将角色分配给多个用户
   */
  async assignRoleToUsers(data: AssignRoleToUsersRequest): Promise<void> {
    return apiClient.post<void>(`${ROLES_URL}/${data.roleId}/assign-users`, {
      userIds: data.userIds,
    });
  },

  /**
   * 将多个角色分配给用户
   */
  async assignRolesToUser(data: AssignRolesToUserRequest): Promise<void> {
    return apiClient.post<void>(`/users/${data.userId}/assign-roles`, { roleIds: data.roleIds });
  },

  /**
   * 移除用户的角色
   */
  async removeRoleFromUser(data: RemoveRoleFromUserRequest): Promise<void> {
    return apiClient.delete<void>(`/users/${data.userId}/roles/${data.roleId}`);
  },

  /**
   * 批量移除用户的角色
   */
  async batchRemoveRolesFromUsers(
    entries: Array<{ userId: string; roleId: string }>
  ): Promise<void> {
    return apiClient.post<void>(`${ROLES_URL}/batch-remove`, { entries });
  },

  // ==================== 资源级别权限 ====================

  /**
   * 获取资源权限列表
   */
  async listResourcePermissions(
    params?: ResourcePermissionParams
  ): Promise<PageResponse<ResourcePermissionEntry>> {
    return apiClient.get<PageResponse<ResourcePermissionEntry>>(`${BASE_URL}/resources`, {
      params,
    });
  },

  /**
   * 获取指定资源的权限配置
   */
  async getResourcePermissions(
    resourceType: string,
    resourceId: string
  ): Promise<ResourcePermissionEntry[]> {
    return apiClient.get<ResourcePermissionEntry[]>(
      `${BASE_URL}/resources/${resourceType}/${resourceId}`
    );
  },

  /**
   * 设置资源权限
   */
  async setResourcePermission(data: SetResourcePermissionRequest): Promise<ResourcePermissionEntry> {
    return apiClient.post<ResourcePermissionEntry>(`${BASE_URL}/resources`, data);
  },

  /**
   * 批量设置资源权限
   */
  async batchSetResourcePermissions(
    data: BatchSetResourcePermissionRequest
  ): Promise<ResourcePermissionEntry[]> {
    return apiClient.post<ResourcePermissionEntry[]>(`${BASE_URL}/resources/batch`, data);
  },

  /**
   * 删除资源权限
   */
  async deleteResourcePermission(
    resourceType: string,
    resourceId: string,
    principalType: 'user' | 'role',
    principalId: string
  ): Promise<void> {
    return apiClient.delete<void>(
      `${BASE_URL}/resources/${resourceType}/${resourceId}/${principalType}/${principalId}`
    );
  },

  // ==================== 权限检查 ====================

  /**
   * 检查单个权限
   */
  async checkPermission(data: CheckPermissionRequest): Promise<CheckPermissionResponse> {
    return apiClient.post<CheckPermissionResponse>(`${BASE_URL}/check`, data);
  },

  /**
   * 批量检查权限
   */
  async batchCheckPermissions(
    data: BatchCheckPermissionRequest
  ): Promise<BatchCheckPermissionResponse> {
    return apiClient.post<BatchCheckPermissionResponse>(`${BASE_URL}/check-batch`, data);
  },

  /**
   * 获取当前用户在指定资源上的有效权限
   */
  async getEffectivePermissions(
    resourceType: string,
    resourceId?: string
  ): Promise<string[]> {
    const params = resourceId ? { resourceId } : {};
    return apiClient.get<string[]>(`${BASE_URL}/effective/${resourceType}`, { params });
  },

  // ==================== 权限模板 ====================

  /**
   * 获取角色权限模板（预设的权限配置）
   */
  async getPermissionTemplates(): Promise<
    Array<{ id: string; name: string; description: string; permissions: Role['permissions'] }>
  > {
    return apiClient.get(`${BASE_URL}/templates`);
  },

  /**
   * 应用权限模板到角色
   */
  async applyPermissionTemplate(roleId: string, templateId: string): Promise<Role> {
    return apiClient.post<Role>(`${ROLES_URL}/${roleId}/apply-template`, { templateId });
  },
};

export type PermissionService = typeof permissionService;
