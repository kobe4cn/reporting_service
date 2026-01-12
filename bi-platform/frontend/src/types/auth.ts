/**
 * 认证相关类型定义
 */

// 用户状态
export type UserStatus = 'active' | 'inactive' | 'pending' | 'locked';

// 用户角色
export type UserRole = 'admin' | 'developer' | 'analyst' | 'viewer';

// 用户信息
export interface User {
  id: string;
  tenantId: string;
  email: string;
  name: string;
  avatarUrl?: string;
  status: UserStatus;
  role: UserRole;
  preferences?: UserPreferences;
  lastLoginAt?: string;
  createdAt: string;
  updatedAt: string;
}

// 用户偏好设置
export interface UserPreferences {
  locale?: string;
  timezone?: string;
  theme?: 'light' | 'dark' | 'system';
  dashboardLayout?: string;
  notifications?: NotificationPreferences;
}

// 通知偏好
export interface NotificationPreferences {
  email: boolean;
  push: boolean;
  inApp: boolean;
  digest?: 'daily' | 'weekly' | 'none';
}

// 登录请求
export interface LoginRequest {
  email: string;
  password: string;
  rememberMe?: boolean;
}

// 登录响应
export interface LoginResponse {
  user: User;
  accessToken: string;
  refreshToken: string;
  expiresIn: number;
}

// Token 刷新请求
export interface RefreshTokenRequest {
  refreshToken: string;
}

// Token 刷新响应
export interface RefreshTokenResponse {
  accessToken: string;
  refreshToken: string;
  expiresIn: number;
}

// 注册请求
export interface RegisterRequest {
  email: string;
  password: string;
  name: string;
  tenantName?: string;
}

// 密码重置请求
export interface ForgotPasswordRequest {
  email: string;
}

// 密码重置确认
export interface ResetPasswordRequest {
  token: string;
  newPassword: string;
}

// 修改密码
export interface ChangePasswordRequest {
  currentPassword: string;
  newPassword: string;
}

// JWT Claims
export interface JwtClaims {
  sub: string;
  tenantId: string;
  email: string;
  role: UserRole;
  permissions: string[];
  exp: number;
  iat: number;
  iss: string;
}

// 权限资源类型
export type ResourceType =
  | 'tenant'
  | 'workspace'
  | 'datasource'
  | 'dataset'
  | 'dashboard'
  | 'report'
  | 'user'
  | 'role'
  | 'api_key';

// 权限操作类型
export type ActionType =
  | 'view'
  | 'create'
  | 'edit'
  | 'delete'
  | 'share'
  | 'export'
  | 'execute'
  | 'admin';

// 权限定义
export interface Permission {
  resourceType: ResourceType;
  resourceId?: string;
  action: ActionType;
}

// 租户状态
export type TenantStatus = 'active' | 'suspended' | 'pending' | 'deleted';

// 租户计划
export type TenantPlan = 'free' | 'starter' | 'professional' | 'enterprise';

// 租户信息
export interface Tenant {
  id: string;
  name: string;
  slug: string;
  status: TenantStatus;
  plan: TenantPlan;
  settings?: TenantSettings;
  quotas?: TenantQuotas;
  createdAt: string;
  updatedAt: string;
}

// 租户设置
export interface TenantSettings {
  locale?: string;
  timezone?: string;
  dateFormat?: string;
  numberFormat?: string;
  theme?: string;
  customDomain?: string;
  ssoConfig?: SsoConfig;
}

// SSO 配置
export interface SsoConfig {
  provider: 'okta' | 'azure_ad' | 'google' | 'auth0' | 'custom';
  clientId: string;
  issuerUrl: string;
  enabled: boolean;
}

// 租户配额
export interface TenantQuotas {
  maxUsers: number;
  maxDatasources: number;
  maxDatasets: number;
  maxDashboards: number;
  maxReports: number;
  maxStorageGb: number;
  maxQueryRows: number;
}
