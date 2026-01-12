/**
 * 认证相关 Hooks
 */

import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { useNavigate } from 'react-router-dom';
import { authService } from '@/services';
import { useAuthStore } from '@/stores';
import type { LoginRequest, RegisterRequest, ChangePasswordRequest } from '@/types';

// Query Keys
export const authKeys = {
  all: ['auth'] as const,
  currentUser: () => [...authKeys.all, 'currentUser'] as const,
};

/**
 * 获取当前用户信息
 */
export function useCurrentUser() {
  const { isAuthenticated, token } = useAuthStore();

  return useQuery({
    queryKey: authKeys.currentUser(),
    queryFn: () => authService.getCurrentUser(),
    enabled: isAuthenticated && !!token,
    staleTime: 5 * 60 * 1000, // 5 分钟
    retry: false,
  });
}

/**
 * 登录
 */
export function useLogin() {
  const queryClient = useQueryClient();
  const navigate = useNavigate();
  const { setUser, setToken } = useAuthStore();

  return useMutation({
    mutationFn: (data: LoginRequest) => authService.login(data),
    onSuccess: (response) => {
      setUser(response.user);
      setToken(response.accessToken);
      queryClient.setQueryData(authKeys.currentUser(), response.user);
      navigate('/');
    },
  });
}

/**
 * 登出
 */
export function useLogout() {
  const queryClient = useQueryClient();
  const navigate = useNavigate();
  const { logout } = useAuthStore();

  return useMutation({
    mutationFn: () => authService.logout(),
    onSuccess: () => {
      logout();
      queryClient.clear();
      navigate('/login');
    },
    onError: () => {
      // 即使 API 调用失败也清除本地状态
      logout();
      queryClient.clear();
      navigate('/login');
    },
  });
}

/**
 * 注册
 */
export function useRegister() {
  const queryClient = useQueryClient();
  const navigate = useNavigate();
  const { setUser, setToken } = useAuthStore();

  return useMutation({
    mutationFn: (data: RegisterRequest) => authService.register(data),
    onSuccess: (response) => {
      setUser(response.user);
      setToken(response.accessToken);
      queryClient.setQueryData(authKeys.currentUser(), response.user);
      navigate('/');
    },
  });
}

/**
 * 修改密码
 */
export function useChangePassword() {
  return useMutation({
    mutationFn: (data: ChangePasswordRequest) => authService.changePassword(data),
  });
}

/**
 * 忘记密码
 */
export function useForgotPassword() {
  return useMutation({
    mutationFn: (email: string) => authService.forgotPassword({ email }),
  });
}

/**
 * 重置密码
 */
export function useResetPassword() {
  const navigate = useNavigate();

  return useMutation({
    mutationFn: (data: { token: string; newPassword: string }) =>
      authService.resetPassword(data),
    onSuccess: () => {
      navigate('/login');
    },
  });
}

/**
 * 更新用户信息
 */
export function useUpdateProfile() {
  const queryClient = useQueryClient();
  const { setUser } = useAuthStore();

  return useMutation({
    mutationFn: (data: Parameters<typeof authService.updateCurrentUser>[0]) =>
      authService.updateCurrentUser(data),
    onSuccess: (user) => {
      setUser(user);
      queryClient.setQueryData(authKeys.currentUser(), user);
    },
  });
}

/**
 * Token 刷新
 */
export function useRefreshToken() {
  const { token, setToken, logout } = useAuthStore();

  return useMutation({
    mutationFn: () => {
      if (!token) throw new Error('No refresh token');
      return authService.refreshToken({ refreshToken: token });
    },
    onSuccess: (response) => {
      setToken(response.accessToken);
    },
    onError: () => {
      logout();
    },
  });
}
