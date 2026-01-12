/**
 * 认证服务 API
 * 对接后端: /api/v1/auth/*
 */

import { apiClient } from './api';
import type {
  User,
  LoginRequest,
  LoginResponse,
  RefreshTokenRequest,
  RefreshTokenResponse,
  RegisterRequest,
  ForgotPasswordRequest,
  ResetPasswordRequest,
  ChangePasswordRequest,
} from '@/types';

const BASE_PATH = '/auth';

// OAuth 提供商类型
export type OAuthProvider = 'google' | 'github' | 'azure';

// OAuth 授权 URL 响应
export interface OAuthAuthorizeResponse {
  authorizeUrl: string;
  state: string;
}

// OAuth 回调请求
export interface OAuthCallbackRequest {
  provider: OAuthProvider;
  code: string;
  state: string;
}

// OAuth 回调响应（与普通登录响应相同）
export type OAuthCallbackResponse = LoginResponse;

export const authService = {
  /**
   * 用户登录
   * POST /api/v1/auth/login
   */
  login: (data: LoginRequest): Promise<LoginResponse> =>
    apiClient.post<LoginResponse>(`${BASE_PATH}/login`, data),

  /**
   * 用户登出
   * POST /api/v1/auth/logout
   */
  logout: (): Promise<void> =>
    apiClient.post(`${BASE_PATH}/logout`),

  /**
   * 刷新 Token
   * POST /api/v1/auth/refresh
   */
  refreshToken: (data: RefreshTokenRequest): Promise<RefreshTokenResponse> =>
    apiClient.post<RefreshTokenResponse>(`${BASE_PATH}/refresh`, data),

  /**
   * 用户注册
   * POST /api/v1/auth/register
   */
  register: (data: RegisterRequest): Promise<LoginResponse> =>
    apiClient.post<LoginResponse>(`${BASE_PATH}/register`, data),

  /**
   * 忘记密码
   * POST /api/v1/auth/forgot-password
   */
  forgotPassword: (data: ForgotPasswordRequest): Promise<{ message: string }> =>
    apiClient.post(`${BASE_PATH}/forgot-password`, data),

  /**
   * 重置密码
   * POST /api/v1/auth/reset-password
   */
  resetPassword: (data: ResetPasswordRequest): Promise<{ message: string }> =>
    apiClient.post(`${BASE_PATH}/reset-password`, data),

  /**
   * 修改密码
   * POST /api/v1/auth/change-password
   */
  changePassword: (data: ChangePasswordRequest): Promise<{ message: string }> =>
    apiClient.post(`${BASE_PATH}/change-password`, data),

  /**
   * 获取当前用户信息
   * GET /api/v1/auth/me
   */
  getCurrentUser: (): Promise<User> =>
    apiClient.get<User>(`${BASE_PATH}/me`),

  /**
   * 更新用户信息
   * PUT /api/v1/auth/me
   */
  updateCurrentUser: (data: Partial<User>): Promise<User> =>
    apiClient.put<User>(`${BASE_PATH}/me`, data),

  /**
   * 验证 Token
   * POST /api/v1/auth/verify
   */
  verifyToken: (token: string): Promise<{ valid: boolean; user?: User }> =>
    apiClient.post(`${BASE_PATH}/verify`, { token }),

  // ==================== OAuth 相关方法 ====================

  /**
   * 获取 OAuth 授权 URL
   * GET /api/v1/auth/oauth/:provider/authorize
   * 后端返回重定向到第三方登录页面的 URL
   */
  getOAuthAuthorizeUrl: (provider: OAuthProvider): Promise<OAuthAuthorizeResponse> =>
    apiClient.get<OAuthAuthorizeResponse>(`${BASE_PATH}/oauth/${provider}/authorize`),

  /**
   * OAuth 回调处理
   * POST /api/v1/auth/oauth/:provider/callback
   * 处理第三方登录回调，完成用户认证
   */
  handleOAuthCallback: (data: OAuthCallbackRequest): Promise<OAuthCallbackResponse> =>
    apiClient.post<OAuthCallbackResponse>(
      `${BASE_PATH}/oauth/${data.provider}/callback`,
      { code: data.code, state: data.state }
    ),

  /**
   * 发起 OAuth 登录
   * 直接跳转到第三方登录页面
   */
  initiateOAuthLogin: async (provider: OAuthProvider): Promise<void> => {
    const response = await authService.getOAuthAuthorizeUrl(provider);
    // 存储 state 用于回调验证
    sessionStorage.setItem('oauth_state', response.state);
    sessionStorage.setItem('oauth_provider', provider);
    // 重定向到授权页面
    window.location.href = response.authorizeUrl;
  },

  /**
   * 断开 OAuth 连接
   * DELETE /api/v1/auth/oauth/:provider
   * 解除用户与第三方账号的绑定
   */
  disconnectOAuth: (provider: OAuthProvider): Promise<{ message: string }> =>
    apiClient.delete(`${BASE_PATH}/oauth/${provider}`),

  /**
   * 获取用户已连接的 OAuth 提供商列表
   * GET /api/v1/auth/oauth/connections
   */
  getOAuthConnections: (): Promise<{ providers: OAuthProvider[] }> =>
    apiClient.get(`${BASE_PATH}/oauth/connections`),
};
