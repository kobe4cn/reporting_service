/**
 * 权限管理相关类型定义
 */

import type { BaseEntity, PageRequest } from './common';

// ==================== 权限类型枚举 ====================

/** 权限操作类型 */
export type PermissionAction = 'view' | 'edit' | 'delete' | 'share' | 'admin';

/** 资源类型 */
export type ResourceType = 'dashboard' | 'dataset' | 'datasource' | 'report';

// ==================== 权限相关接口 ====================

/** 权限定义 - 用于描述某项操作在某类资源上的权限 */
export interface PermissionDefinition {
  action: PermissionAction;
  resourceType: ResourceType;
  description: string;
}

/** 资源权限配置 - 用于配置某个角色在某类资源上的权限集合 */
export interface ResourcePermissionConfig {
  resourceType: ResourceType;
  permissions: PermissionAction[];
}

/** 权限矩阵单元格 - 表示某个角色是否拥有某项权限 */
export interface PermissionMatrixCell {
  roleId: string;
  resourceType: ResourceType;
  action: PermissionAction;
  granted: boolean;
}

// ==================== 角色相关接口 ====================

/** 角色状态 */
export type RoleStatus = 'active' | 'inactive';

/** 角色类型 - 系统内置或用户自定义 */
export type RoleType = 'system' | 'custom';

/** 角色实体 */
export interface Role extends BaseEntity {
  name: string;
  description?: string;
  type: RoleType;
  status: RoleStatus;
  permissions: ResourcePermissionConfig[];
  userCount?: number;
}

/** 创建角色请求 */
export interface CreateRoleRequest {
  name: string;
  description?: string;
  permissions: ResourcePermissionConfig[];
}

/** 更新角色请求 */
export interface UpdateRoleRequest {
  name?: string;
  description?: string;
  status?: RoleStatus;
  permissions?: ResourcePermissionConfig[];
}

/** 角色列表查询参数 */
export interface RoleListParams extends PageRequest {
  keyword?: string;
  status?: RoleStatus;
  type?: RoleType;
}

// ==================== 用户角色分配相关接口 ====================

/** 用户角色分配信息 */
export interface UserRoleAssignment {
  userId: string;
  userName: string;
  userEmail: string;
  userAvatar?: string;
  roleIds: string[];
  roles: Pick<Role, 'id' | 'name' | 'type'>[];
  assignedAt: string;
  assignedBy: string;
}

/** 分配角色给用户请求 */
export interface AssignRoleToUsersRequest {
  roleId: string;
  userIds: string[];
}

/** 分配多个角色给用户请求 */
export interface AssignRolesToUserRequest {
  userId: string;
  roleIds: string[];
}

/** 移除用户角色请求 */
export interface RemoveRoleFromUserRequest {
  userId: string;
  roleId: string;
}

/** 用户角色分配查询参数 */
export interface UserRoleAssignmentParams extends PageRequest {
  keyword?: string;
  roleId?: string;
}

// ==================== 资源级别权限 ====================

/** 资源权限条目 - 用于配置单个资源的具体权限 */
export interface ResourcePermissionEntry {
  id: string;
  resourceType: ResourceType;
  resourceId: string;
  resourceName: string;
  principalType: 'user' | 'role';
  principalId: string;
  principalName: string;
  permissions: PermissionAction[];
  createdAt: string;
  createdBy: string;
}

/** 设置资源权限请求 */
export interface SetResourcePermissionRequest {
  resourceType: ResourceType;
  resourceId: string;
  principalType: 'user' | 'role';
  principalId: string;
  permissions: PermissionAction[];
}

/** 批量设置资源权限请求 */
export interface BatchSetResourcePermissionRequest {
  resourceType: ResourceType;
  resourceId: string;
  entries: Array<{
    principalType: 'user' | 'role';
    principalId: string;
    permissions: PermissionAction[];
  }>;
}

/** 资源权限查询参数 */
export interface ResourcePermissionParams extends PageRequest {
  resourceType?: ResourceType;
  resourceId?: string;
  principalType?: 'user' | 'role';
  principalId?: string;
}

// ==================== 权限检查 ====================

/** 权限检查请求 */
export interface CheckPermissionRequest {
  userId?: string;
  resourceType: ResourceType;
  resourceId?: string;
  action: PermissionAction;
}

/** 权限检查响应 */
export interface CheckPermissionResponse {
  allowed: boolean;
  reason?: string;
  grantedBy?: 'role' | 'resource' | 'admin';
}

/** 批量权限检查请求 */
export interface BatchCheckPermissionRequest {
  userId?: string;
  checks: Array<{
    resourceType: ResourceType;
    resourceId?: string;
    action: PermissionAction;
  }>;
}

/** 批量权限检查响应 */
export interface BatchCheckPermissionResponse {
  results: Array<{
    resourceType: ResourceType;
    resourceId?: string;
    action: PermissionAction;
    allowed: boolean;
  }>;
}

// ==================== 常量定义 ====================

/** 权限操作标签映射（中文） */
export const PERMISSION_ACTION_LABELS: Record<PermissionAction, string> = {
  view: '查看',
  edit: '编辑',
  delete: '删除',
  share: '分享',
  admin: '管理',
};

/** 资源类型标签映射（中文） */
export const RESOURCE_TYPE_LABELS: Record<ResourceType, string> = {
  dashboard: '仪表板',
  dataset: '数据集',
  datasource: '数据源',
  report: '报表',
};

/** 所有权限操作列表 */
export const ALL_PERMISSION_ACTIONS: PermissionAction[] = [
  'view',
  'edit',
  'delete',
  'share',
  'admin',
];

/** 所有资源类型列表 */
export const ALL_RESOURCE_TYPES: ResourceType[] = [
  'dashboard',
  'dataset',
  'datasource',
  'report',
];

/** 系统内置角色 ID */
export const SYSTEM_ROLE_IDS = {
  SUPER_ADMIN: 'super_admin',
  ADMIN: 'admin',
  DEVELOPER: 'developer',
  ANALYST: 'analyst',
  VIEWER: 'viewer',
} as const;
