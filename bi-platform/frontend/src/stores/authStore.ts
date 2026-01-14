import { create } from 'zustand';
import { persist } from 'zustand/middleware';
import { changeLanguage } from '@/i18n';

export interface UserPreferences {
  theme?: 'light' | 'dark' | 'system';
  language?: string;
  timezone?: string;
}

export interface User {
  id: string;
  email: string;
  name: string;
  role: string;
  tenantId: string;
  avatarUrl?: string;
  preferences?: UserPreferences;
}

export interface AuthState {
  user: User | null;
  token: string | null;
  isAuthenticated: boolean;
  isLoading: boolean;

  // Actions
  login: (email: string, password: string) => Promise<void>;
  logout: () => void;
  setUser: (user: User) => void;
  setToken: (token: string) => void;
  refreshToken: () => Promise<void>;
  updatePreferences: (preferences: UserPreferences) => Promise<void>;
  updateProfile: (data: { name?: string }) => Promise<void>;
}

export const useAuthStore = create<AuthState>()(
  persist(
    (set, get) => ({
      user: null,
      token: null,
      isAuthenticated: false,
      isLoading: false,

      login: async (email: string, password: string) => {
        set({ isLoading: true });
        try {
          const response = await fetch('/api/v1/auth/login', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ email, password }),
          });

          const result = await response.json();

          if (!response.ok || !result.success) {
            throw new Error(result.error?.message || 'Login failed');
          }

          // 后端返回格式: { success: true, data: { access_token, user, ... } }
          const { access_token, user } = result.data;

          // 同步用户语言偏好到 i18n
          if (user.preferences?.language) {
            changeLanguage(user.preferences.language);
          }

          set({
            user,
            token: access_token,
            isAuthenticated: true,
            isLoading: false,
          });
        } catch (error) {
          set({ isLoading: false });
          throw error;
        }
      },

      logout: () => {
        set({
          user: null,
          token: null,
          isAuthenticated: false,
        });
      },

      setUser: (user: User) => {
        set({ user });
      },

      setToken: (token: string) => {
        set({ token, isAuthenticated: true });
      },

      refreshToken: async () => {
        const { token } = get();
        if (!token) return;

        try {
          const response = await fetch('/api/v1/auth/refresh', {
            method: 'POST',
            headers: {
              'Content-Type': 'application/json',
            },
            body: JSON.stringify({ refresh_token: token }),
          });

          const result = await response.json();

          if (!response.ok || !result.success) {
            throw new Error('Token refresh failed');
          }

          // 后端返回格式: { success: true, data: { access_token, ... } }
          set({ token: result.data.access_token });
        } catch {
          // Token refresh failed, logout
          get().logout();
        }
      },

      updatePreferences: async (preferences: UserPreferences) => {
        const { token, user } = get();
        if (!token || !user) return;

        const response = await fetch('/api/v1/auth/me/preferences', {
          method: 'PUT',
          headers: {
            'Content-Type': 'application/json',
            Authorization: `Bearer ${token}`,
          },
          body: JSON.stringify(preferences),
        });

        const result = await response.json();

        if (!response.ok || !result.success) {
          throw new Error(result.error?.message || 'Failed to update preferences');
        }

        // 同步语言偏好到 i18n
        if (preferences.language) {
          changeLanguage(preferences.language);
        }

        // 更新本地用户偏好
        set({
          user: {
            ...user,
            preferences: { ...user.preferences, ...preferences },
          },
        });
      },

      updateProfile: async (data: { name?: string }) => {
        const { token, user } = get();
        if (!token || !user) return;

        const response = await fetch('/api/v1/auth/me', {
          method: 'PUT',
          headers: {
            'Content-Type': 'application/json',
            Authorization: `Bearer ${token}`,
          },
          body: JSON.stringify(data),
        });

        const result = await response.json();

        if (!response.ok || !result.success) {
          throw new Error(result.error?.message || 'Failed to update profile');
        }

        // 更新本地用户信息
        set({
          user: { ...user, ...data },
        });
      },
    }),
    {
      name: 'auth-storage',
      partialize: (state) => ({
        user: state.user,
        token: state.token,
        isAuthenticated: state.isAuthenticated,
      }),
    }
  )
);
