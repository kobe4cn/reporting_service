/**
 * 路由权限守卫组件
 * 提供基于角色和权限的路由访问控制
 */

import React from 'react';
import { Navigate, useLocation } from 'react-router-dom';
import {
  Box,
  Container,
  Header,
  SpaceBetween,
  Button,
  StatusIndicator,
} from '@cloudscape-design/components';
import { useAuthStore } from '@stores/authStore';
import type { UserRole, AuthResourceType, AuthActionType } from '@/types';

// 使用认证模块的资源和操作类型
type ResourceType = AuthResourceType;
type ActionType = AuthActionType;

// 路由权限配置
export interface RoutePermission {
  /** 允许访问的角色列表 */
  roles?: UserRole[];
  /** 需要的权限（资源类型+操作） */
  permissions?: Array<{ resource: ResourceType; action: ActionType }>;
  /** 自定义权限检查函数 */
  customCheck?: (user: { role: UserRole; permissions: string[] }) => boolean;
}

export interface RouteGuardProps {
  /** 子组件 */
  children: React.ReactNode;
  /** 权限配置 */
  permission?: RoutePermission;
  /** 加载状态 */
  loading?: boolean;
  /** 未授权时的重定向路径 */
  redirectTo?: string;
  /** 显示访问拒绝页面而不是重定向 */
  showAccessDenied?: boolean;
  /** 访问拒绝时的自定义消息 */
  accessDeniedMessage?: string;
}

/**
 * 路由守卫组件
 * 验证用户的认证状态和权限，控制路由访问
 */
export function RouteGuard({
  children,
  permission,
  loading = false,
  redirectTo = '/login',
  showAccessDenied = true,
  accessDeniedMessage,
}: RouteGuardProps) {
  const location = useLocation();
  const { isAuthenticated, user, isLoading } = useAuthStore();

  // 显示加载状态
  if (loading || isLoading) {
    return (
      <Box textAlign="center" padding="xxl">
        <StatusIndicator type="loading">验证权限中...</StatusIndicator>
      </Box>
    );
  }

  // 检查认证状态
  if (!isAuthenticated || !user) {
    return <Navigate to={redirectTo} state={{ from: location }} replace />;
  }

  // 如果没有权限配置，直接放行
  if (!permission) {
    return <>{children}</>;
  }

  // 将 string 类型的 role 转换为 UserRole 类型
  const userRole = user.role as UserRole;

  // 检查角色权限
  const hasRoleAccess = checkRoleAccess(userRole, permission.roles);

  // 检查资源权限（从 JWT 或用户信息获取）
  const userPermissions = getUserPermissions({ role: userRole });
  const hasResourceAccess = checkResourceAccess(userPermissions, permission.permissions);

  // 执行自定义检查
  const passesCustomCheck = permission.customCheck
    ? permission.customCheck({ role: userRole, permissions: userPermissions })
    : true;

  // 综合判断是否有访问权限
  const hasAccess = hasRoleAccess && hasResourceAccess && passesCustomCheck;

  if (!hasAccess) {
    if (showAccessDenied) {
      return (
        <AccessDeniedPage
          message={accessDeniedMessage}
          userRole={userRole}
          requiredRoles={permission.roles}
        />
      );
    }
    return <Navigate to="/" replace />;
  }

  return <>{children}</>;
}

/**
 * 检查角色访问权限
 */
function checkRoleAccess(userRole: UserRole, allowedRoles?: UserRole[]): boolean {
  if (!allowedRoles || allowedRoles.length === 0) {
    return true;
  }

  // 管理员始终有访问权限
  if (userRole === 'admin') {
    return true;
  }

  return allowedRoles.includes(userRole);
}

/**
 * 获取用户权限列表
 */
function getUserPermissions(user: { role: UserRole }): string[] {
  // 基于角色的默认权限
  const rolePermissions: Record<UserRole, string[]> = {
    admin: ['*:*'], // 管理员拥有所有权限
    developer: [
      'datasource:*',
      'dataset:*',
      'dashboard:*',
      'report:*',
      'user:view',
    ],
    analyst: [
      'datasource:view',
      'dataset:view',
      'dataset:create',
      'dataset:edit',
      'dashboard:*',
      'report:*',
    ],
    viewer: [
      'datasource:view',
      'dataset:view',
      'dashboard:view',
      'dashboard:export',
      'report:view',
      'report:export',
    ],
  };

  return rolePermissions[user.role] || [];
}

/**
 * 检查资源访问权限
 */
function checkResourceAccess(
  userPermissions: string[],
  requiredPermissions?: Array<{ resource: ResourceType; action: ActionType }>
): boolean {
  if (!requiredPermissions || requiredPermissions.length === 0) {
    return true;
  }

  // 检查是否有通配符权限
  if (userPermissions.includes('*:*')) {
    return true;
  }

  return requiredPermissions.every(({ resource, action }) => {
    const permissionString = `${resource}:${action}`;
    const resourceWildcard = `${resource}:*`;

    return (
      userPermissions.includes(permissionString) ||
      userPermissions.includes(resourceWildcard) ||
      userPermissions.includes('*:*')
    );
  });
}

/**
 * 访问拒绝页面
 */
interface AccessDeniedPageProps {
  message?: string;
  userRole?: UserRole;
  requiredRoles?: UserRole[];
}

function AccessDeniedPage({ message, userRole, requiredRoles }: AccessDeniedPageProps) {
  const roleLabels: Record<UserRole, string> = {
    admin: '管理员',
    developer: '开发者',
    analyst: '分析师',
    viewer: '查看者',
  };

  return (
    <Container
      header={
        <Header variant="h1">
          <StatusIndicator type="error">访问被拒绝</StatusIndicator>
        </Header>
      }
    >
      <SpaceBetween size="l">
        <Box fontSize="heading-m">
          {message || '您没有权限访问此页面'}
        </Box>

        {userRole && (
          <Box color="text-body-secondary">
            您当前的角色: <strong>{roleLabels[userRole]}</strong>
          </Box>
        )}

        {requiredRoles && requiredRoles.length > 0 && (
          <Box color="text-body-secondary">
            需要的角色: {requiredRoles.map(r => roleLabels[r]).join('、')}
          </Box>
        )}

        <SpaceBetween direction="horizontal" size="xs">
          <Button onClick={() => window.history.back()}>返回上一页</Button>
          <Button variant="link" href="/">返回首页</Button>
        </SpaceBetween>
      </SpaceBetween>
    </Container>
  );
}

/**
 * 权限检查 Hook
 * 用于在组件内检查权限而不是路由级别
 */
export function usePermission() {
  const { user, isAuthenticated } = useAuthStore();

  // 将 string 类型的 role 转换为 UserRole 类型
  const userRole = user?.role as UserRole | undefined;

  const hasRole = (roles: UserRole | UserRole[]): boolean => {
    if (!isAuthenticated || !userRole) return false;

    const roleArray = Array.isArray(roles) ? roles : [roles];
    if (userRole === 'admin') return true;
    return roleArray.includes(userRole);
  };

  const hasPermission = (resource: ResourceType, action: ActionType): boolean => {
    if (!isAuthenticated || !userRole) return false;
    if (userRole === 'admin') return true;

    const userPermissions = getUserPermissions({ role: userRole });
    return checkResourceAccess(userPermissions, [{ resource, action }]);
  };

  const can = (resource: ResourceType, action: ActionType): boolean => {
    return hasPermission(resource, action);
  };

  return {
    hasRole,
    hasPermission,
    can,
    isAdmin: userRole === 'admin',
    isDeveloper: userRole === 'developer',
    isAnalyst: userRole === 'analyst',
    isViewer: userRole === 'viewer',
    user,
    isAuthenticated,
  };
}

/**
 * 权限控制的 HOC
 * 用于快速包装需要权限控制的组件
 */
export function withPermission<P extends object>(
  WrappedComponent: React.ComponentType<P>,
  permission: RoutePermission
) {
  return function WithPermissionComponent(props: P) {
    return (
      <RouteGuard permission={permission}>
        <WrappedComponent {...props} />
      </RouteGuard>
    );
  };
}

/**
 * 条件渲染组件
 * 根据权限决定是否渲染子组件
 */
export interface CanProps {
  /** 所需角色 */
  role?: UserRole | UserRole[];
  /** 资源类型 */
  resource?: ResourceType;
  /** 操作类型 */
  action?: ActionType;
  /** 自定义检查 */
  check?: () => boolean;
  /** 有权限时渲染的内容 */
  children: React.ReactNode;
  /** 无权限时渲染的内容 */
  fallback?: React.ReactNode;
}

export function Can({
  role,
  resource,
  action,
  check,
  children,
  fallback = null,
}: CanProps) {
  const { hasRole, hasPermission } = usePermission();

  let hasAccess = true;

  if (role) {
    hasAccess = hasAccess && hasRole(role);
  }

  if (resource && action) {
    hasAccess = hasAccess && hasPermission(resource, action);
  }

  if (check) {
    hasAccess = hasAccess && check();
  }

  return hasAccess ? <>{children}</> : <>{fallback}</>;
}

// 预定义的路由权限配置
export const ROUTE_PERMISSIONS: Record<string, RoutePermission> = {
  // 数据源管理 - 需要开发者以上权限
  datasources: {
    roles: ['admin', 'developer'],
    permissions: [{ resource: 'datasource', action: 'view' }],
  },
  datasourcesCreate: {
    roles: ['admin', 'developer'],
    permissions: [{ resource: 'datasource', action: 'create' }],
  },

  // 数据集管理
  datasets: {
    roles: ['admin', 'developer', 'analyst'],
    permissions: [{ resource: 'dataset', action: 'view' }],
  },
  datasetsCreate: {
    roles: ['admin', 'developer', 'analyst'],
    permissions: [{ resource: 'dataset', action: 'create' }],
  },

  // 仪表板管理
  dashboards: {
    roles: ['admin', 'developer', 'analyst', 'viewer'],
    permissions: [{ resource: 'dashboard', action: 'view' }],
  },
  dashboardsCreate: {
    roles: ['admin', 'developer', 'analyst'],
    permissions: [{ resource: 'dashboard', action: 'create' }],
  },
  dashboardsEdit: {
    roles: ['admin', 'developer', 'analyst'],
    permissions: [{ resource: 'dashboard', action: 'edit' }],
  },

  // 报表管理
  reports: {
    roles: ['admin', 'developer', 'analyst', 'viewer'],
    permissions: [{ resource: 'report', action: 'view' }],
  },
  reportsCreate: {
    roles: ['admin', 'developer', 'analyst'],
    permissions: [{ resource: 'report', action: 'create' }],
  },

  // 系统设置 - 仅管理员
  settings: {
    roles: ['admin'],
  },

  // 用户管理 - 仅管理员
  users: {
    roles: ['admin'],
    permissions: [{ resource: 'user', action: 'admin' }],
  },
};
