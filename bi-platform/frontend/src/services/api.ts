import axios, { AxiosInstance, AxiosRequestConfig, AxiosError, InternalAxiosRequestConfig } from 'axios';
import { useAuthStore } from '@stores/authStore';

const API_BASE_URL = import.meta.env.VITE_API_BASE_URL || '/api/v1';

// Token 刷新管理器 - 确保并发请求只触发一次刷新
class TokenRefreshManager {
  private isRefreshing = false;
  private refreshSubscribers: Array<(token: string) => void> = [];
  private refreshFailSubscribers: Array<(error: Error) => void> = [];

  // 订阅刷新结果
  subscribeToRefresh(): Promise<string> {
    return new Promise((resolve, reject) => {
      this.refreshSubscribers.push(resolve);
      this.refreshFailSubscribers.push(reject);
    });
  }

  // 通知所有订阅者刷新成功
  onRefreshed(token: string) {
    this.refreshSubscribers.forEach(callback => callback(token));
    this.refreshSubscribers = [];
    this.refreshFailSubscribers = [];
  }

  // 通知所有订阅者刷新失败
  onRefreshFailed(error: Error) {
    this.refreshFailSubscribers.forEach(callback => callback(error));
    this.refreshSubscribers = [];
    this.refreshFailSubscribers = [];
  }

  // 执行刷新
  async doRefresh(): Promise<string> {
    if (this.isRefreshing) {
      return this.subscribeToRefresh();
    }

    this.isRefreshing = true;

    try {
      await useAuthStore.getState().refreshToken();
      const newToken = useAuthStore.getState().token;

      if (!newToken) {
        throw new Error('Token refresh returned null');
      }

      this.onRefreshed(newToken);
      return newToken;
    } catch (error) {
      this.onRefreshFailed(error instanceof Error ? error : new Error('Token refresh failed'));
      throw error;
    } finally {
      this.isRefreshing = false;
    }
  }

  getIsRefreshing() {
    return this.isRefreshing;
  }
}

const tokenRefreshManager = new TokenRefreshManager();

// 检查 token 是否即将过期（提前 5 分钟刷新）
function isTokenExpiringSoon(token: string): boolean {
  try {
    const payload = JSON.parse(atob(token.split('.')[1]));
    const exp = payload.exp * 1000;
    const bufferTime = 5 * 60 * 1000; // 5 分钟缓冲
    return Date.now() > exp - bufferTime;
  } catch {
    return false;
  }
}

// 不需要认证的路径
const PUBLIC_PATHS = ['/auth/login', '/auth/register', '/auth/refresh', '/auth/forgot-password'];

function isPublicPath(url: string | undefined): boolean {
  if (!url) return false;
  return PUBLIC_PATHS.some(path => url.includes(path));
}

// Create axios instance
// 数据分析类请求可能需要较长时间（CSV 文件处理、复杂聚合等），默认超时设为 5 分钟
const api: AxiosInstance = axios.create({
  baseURL: API_BASE_URL,
  timeout: 300000,
  headers: {
    'Content-Type': 'application/json',
  },
});

// 扩展请求配置类型以支持重试标记
interface ExtendedAxiosRequestConfig extends InternalAxiosRequestConfig {
  _retry?: boolean;
  _refreshAttempted?: boolean;
}

// Request interceptor - 添加 token 并检查是否需要主动刷新
api.interceptors.request.use(
  async (config: ExtendedAxiosRequestConfig) => {
    const token = useAuthStore.getState().token;

    if (token && !isPublicPath(config.url)) {
      // 主动刷新：检查 token 是否即将过期
      if (isTokenExpiringSoon(token) && !config._refreshAttempted) {
        config._refreshAttempted = true;
        try {
          const newToken = await tokenRefreshManager.doRefresh();
          config.headers.Authorization = `Bearer ${newToken}`;
        } catch {
          // 主动刷新失败，使用现有 token 继续（让响应拦截器处理401）
          config.headers.Authorization = `Bearer ${token}`;
        }
      } else {
        config.headers.Authorization = `Bearer ${token}`;
      }
    }
    return config;
  },
  (error) => Promise.reject(error)
);

// Response interceptor - 处理 401 错误并刷新 token
api.interceptors.response.use(
  (response) => response,
  async (error: AxiosError) => {
    const originalRequest = error.config as ExtendedAxiosRequestConfig | undefined;

    if (!originalRequest) {
      return Promise.reject(error);
    }

    // 处理 401 错误 - 尝试刷新 token
    if (error.response?.status === 401 && !originalRequest._retry && !isPublicPath(originalRequest.url)) {
      originalRequest._retry = true;

      try {
        const newToken = await tokenRefreshManager.doRefresh();
        originalRequest.headers.Authorization = `Bearer ${newToken}`;
        return api(originalRequest);
      } catch (refreshError) {
        // Token 刷新失败，登出用户
        useAuthStore.getState().logout();

        // 避免在登录页面重复重定向
        if (window.location.pathname !== '/login') {
          // 保存当前路径以便登录后重定向回来
          sessionStorage.setItem('redirect_after_login', window.location.pathname + window.location.search);
          window.location.href = '/login';
        }

        return Promise.reject(error);
      }
    }

    // 处理 403 错误 - 权限不足
    if (error.response?.status === 403) {
      console.warn('Access denied:', originalRequest.url);
    }

    // 处理网络错误
    if (!error.response) {
      console.error('Network error:', error.message);
    }

    return Promise.reject(error);
  }
);

// 暴露刷新管理器以供外部使用
export { tokenRefreshManager };

// API methods
export const apiClient = {
  get: <T>(url: string, config?: AxiosRequestConfig): Promise<T> =>
    api.get(url, config).then((res) => res.data),

  post: <T>(url: string, data?: unknown, config?: AxiosRequestConfig): Promise<T> =>
    api.post(url, data, config).then((res) => res.data),

  put: <T>(url: string, data?: unknown, config?: AxiosRequestConfig): Promise<T> =>
    api.put(url, data, config).then((res) => res.data),

  patch: <T>(url: string, data?: unknown, config?: AxiosRequestConfig): Promise<T> =>
    api.patch(url, data, config).then((res) => res.data),

  delete: <T>(url: string, config?: AxiosRequestConfig): Promise<T> =>
    api.delete(url, config).then((res) => res.data),

  // 暴露 axios defaults 以支持 URL 构建
  defaults: {
    baseURL: API_BASE_URL,
  },
};

export default api;
