/**
 * 嵌入认证处理器
 * 负责嵌入令牌的验证、解析和权限检查
 */

import type {
  EmbedTokenPayload,
  EmbedResourceGrant,
  EmbedPermission,
  EmbedError,
  RLSPolicy,
  RLSContext,
} from '../types';

// ============================================================================
// 常量定义
// ============================================================================

/** 令牌刷新提前量（过期前 5 分钟刷新） */
const TOKEN_REFRESH_BUFFER = 5 * 60 * 1000;

/** 令牌存储键前缀 */
const TOKEN_STORAGE_KEY = 'insightflow_embed_token';

// ============================================================================
// Base64 URL 解码
// ============================================================================

/**
 * Base64 URL 解码
 * JWT 使用 URL 安全的 Base64 编码
 */
function base64UrlDecode(str: string): string {
  // 将 Base64 URL 字符替换回标准 Base64 字符
  let base64 = str.replace(/-/g, '+').replace(/_/g, '/');
  // 添加填充
  const padding = base64.length % 4;
  if (padding) {
    base64 += '='.repeat(4 - padding);
  }
  // 解码
  try {
    return decodeURIComponent(
      atob(base64)
        .split('')
        .map(c => '%' + ('00' + c.charCodeAt(0).toString(16)).slice(-2))
        .join('')
    );
  } catch {
    throw new Error('Invalid Base64 encoding');
  }
}

// ============================================================================
// AuthHandler 类
// ============================================================================

/**
 * 嵌入认证处理器
 */
export class AuthHandler {
  private token: string | null = null;
  private payload: EmbedTokenPayload | null = null;
  private refreshTimer: ReturnType<typeof setTimeout> | null = null;
  private onTokenRefresh?: (newToken: string) => void;
  private onAuthError?: (error: EmbedError) => void;

  constructor(options?: {
    onTokenRefresh?: (newToken: string) => void;
    onAuthError?: (error: EmbedError) => void;
  }) {
    this.onTokenRefresh = options?.onTokenRefresh;
    this.onAuthError = options?.onAuthError;
  }

  /**
   * 设置嵌入令牌
   */
  setToken(token: string): EmbedError | null {
    const parseResult = this.parseToken(token);
    if ('code' in parseResult) {
      return parseResult;
    }

    this.token = token;
    this.payload = parseResult;

    // 设置刷新定时器
    this.scheduleTokenRefresh();

    return null;
  }

  /**
   * 获取当前令牌
   */
  getToken(): string | null {
    return this.token;
  }

  /**
   * 获取令牌负载
   */
  getPayload(): EmbedTokenPayload | null {
    return this.payload;
  }

  /**
   * 解析 JWT 令牌
   */
  parseToken(token: string): EmbedTokenPayload | EmbedError {
    if (!token || typeof token !== 'string') {
      return {
        code: 'INVALID_TOKEN',
        message: '令牌不能为空',
      };
    }

    const parts = token.split('.');
    if (parts.length !== 3) {
      return {
        code: 'INVALID_TOKEN',
        message: '无效的令牌格式',
      };
    }

    try {
      const payloadStr = base64UrlDecode(parts[1]);
      const payload = JSON.parse(payloadStr) as EmbedTokenPayload;

      // 验证必需字段
      if (payload.type !== 'embed') {
        return {
          code: 'INVALID_TOKEN',
          message: '不是嵌入令牌',
        };
      }

      if (!payload.tenantId) {
        return {
          code: 'INVALID_TOKEN',
          message: '令牌缺少租户 ID',
        };
      }

      if (!payload.exp) {
        return {
          code: 'INVALID_TOKEN',
          message: '令牌缺少过期时间',
        };
      }

      // 检查是否过期
      const now = Math.floor(Date.now() / 1000);
      if (payload.exp < now) {
        return {
          code: 'TOKEN_EXPIRED',
          message: '令牌已过期',
        };
      }

      return payload;
    } catch (err) {
      return {
        code: 'INVALID_TOKEN',
        message: '解析令牌失败',
        originalError: err instanceof Error ? err : new Error(String(err)),
      };
    }
  }

  /**
   * 检查令牌是否有效
   */
  isTokenValid(): boolean {
    if (!this.token || !this.payload) {
      return false;
    }

    const now = Math.floor(Date.now() / 1000);
    return this.payload.exp > now;
  }

  /**
   * 检查令牌是否即将过期
   */
  isTokenExpiringSoon(): boolean {
    if (!this.payload) {
      return true;
    }

    const now = Date.now();
    const expTime = this.payload.exp * 1000;
    return expTime - now < TOKEN_REFRESH_BUFFER;
  }

  /**
   * 获取令牌剩余有效时间（毫秒）
   */
  getTokenTTL(): number {
    if (!this.payload) {
      return 0;
    }

    const now = Date.now();
    const expTime = this.payload.exp * 1000;
    return Math.max(0, expTime - now);
  }

  /**
   * 检查是否有权限访问特定资源
   */
  hasResourceAccess(
    resourceType: EmbedResourceGrant['type'],
    resourceId: string,
    action: EmbedResourceGrant['actions'][number] = 'view'
  ): boolean {
    if (!this.payload?.resources) {
      return false;
    }

    return this.payload.resources.some(
      grant =>
        grant.type === resourceType &&
        grant.id === resourceId &&
        grant.actions.includes(action)
    );
  }

  /**
   * 检查是否有特定权限
   */
  hasPermission(permission: EmbedPermission): boolean {
    if (!this.payload?.permissions) {
      return false;
    }

    return this.payload.permissions.includes(permission);
  }

  /**
   * 获取授权的资源列表
   */
  getGrantedResources(type?: EmbedResourceGrant['type']): EmbedResourceGrant[] {
    if (!this.payload?.resources) {
      return [];
    }

    if (type) {
      return this.payload.resources.filter(r => r.type === type);
    }

    return this.payload.resources;
  }

  /**
   * 获取 RLS 策略
   */
  getRLSPolicies(): RLSPolicy[] {
    if (!this.payload?.rls?.enabled) {
      return [];
    }

    return this.payload.rls.policies ?? [];
  }

  /**
   * 合并 RLS 上下文
   * 将令牌中的 RLS 策略与运行时 RLS 上下文合并
   */
  mergeRLSContext(runtimeContext?: RLSContext): RLSPolicy[] {
    const tokenPolicies = this.getRLSPolicies();
    const runtimePolicies = runtimeContext?.filters ?? [];

    // 运行时策略覆盖令牌策略（相同 datasetId + field 时）
    const policyMap = new Map<string, RLSPolicy>();

    for (const policy of tokenPolicies) {
      const key = `${policy.datasetId}:${policy.field}`;
      policyMap.set(key, policy);
    }

    for (const policy of runtimePolicies) {
      const key = `${policy.datasetId}:${policy.field}`;
      policyMap.set(key, policy);
    }

    return Array.from(policyMap.values());
  }

  /**
   * 获取租户 ID
   */
  getTenantId(): string | null {
    return this.payload?.tenantId ?? null;
  }

  /**
   * 获取用户 ID
   */
  getUserId(): string | null {
    return this.payload?.userId ?? null;
  }

  /**
   * 设置令牌刷新定时器
   */
  private scheduleTokenRefresh(): void {
    this.clearRefreshTimer();

    if (!this.payload) {
      return;
    }

    const ttl = this.getTokenTTL();
    const refreshTime = Math.max(0, ttl - TOKEN_REFRESH_BUFFER);

    if (refreshTime > 0) {
      this.refreshTimer = setTimeout(() => {
        this.handleTokenRefresh();
      }, refreshTime);
    }
  }

  /**
   * 处理令牌刷新
   */
  private async handleTokenRefresh(): Promise<void> {
    // 触发刷新回调，由外部处理实际的刷新逻辑
    // 因为嵌入场景下，刷新令牌通常需要与父页面通信
    if (this.onTokenRefresh && this.token) {
      try {
        // 发送消息到父页面请求新令牌
        if (window.parent !== window) {
          window.parent.postMessage(
            {
              type: 'INSIGHTFLOW_TOKEN_REFRESH_REQUEST',
              currentToken: this.token,
            },
            '*'
          );
        }
      } catch (err) {
        this.onAuthError?.({
          code: 'TOKEN_EXPIRED',
          message: '令牌刷新失败',
          originalError: err instanceof Error ? err : new Error(String(err)),
        });
      }
    }
  }

  /**
   * 清除刷新定时器
   */
  private clearRefreshTimer(): void {
    if (this.refreshTimer) {
      clearTimeout(this.refreshTimer);
      this.refreshTimer = null;
    }
  }

  /**
   * 监听令牌刷新消息
   */
  listenForTokenRefresh(): () => void {
    const handler = (event: MessageEvent) => {
      if (event.data?.type === 'INSIGHTFLOW_TOKEN_REFRESH_RESPONSE') {
        const newToken = event.data.token;
        if (newToken) {
          const error = this.setToken(newToken);
          if (!error && this.onTokenRefresh) {
            this.onTokenRefresh(newToken);
          }
        }
      }
    };

    window.addEventListener('message', handler);

    return () => {
      window.removeEventListener('message', handler);
    };
  }

  /**
   * 清理资源
   */
  destroy(): void {
    this.clearRefreshTimer();
    this.token = null;
    this.payload = null;
  }

  /**
   * 生成授权请求头
   */
  getAuthHeaders(): Record<string, string> {
    const headers: Record<string, string> = {};

    if (this.token) {
      headers['Authorization'] = `Bearer ${this.token}`;
    }

    if (this.payload?.tenantId) {
      headers['X-Tenant-ID'] = this.payload.tenantId;
    }

    return headers;
  }
}

// ============================================================================
// 单例实例和工厂函数
// ============================================================================

/** 全局 AuthHandler 实例 */
let globalAuthHandler: AuthHandler | null = null;

/**
 * 获取全局 AuthHandler 实例
 */
export function getAuthHandler(): AuthHandler {
  if (!globalAuthHandler) {
    globalAuthHandler = new AuthHandler();
  }
  return globalAuthHandler;
}

/**
 * 创建新的 AuthHandler 实例
 */
export function createAuthHandler(options?: {
  onTokenRefresh?: (newToken: string) => void;
  onAuthError?: (error: EmbedError) => void;
}): AuthHandler {
  return new AuthHandler(options);
}

/**
 * 初始化全局认证
 */
export function initializeAuth(
  token: string,
  options?: {
    onTokenRefresh?: (newToken: string) => void;
    onAuthError?: (error: EmbedError) => void;
  }
): EmbedError | null {
  globalAuthHandler = new AuthHandler(options);
  return globalAuthHandler.setToken(token);
}

/**
 * 清理全局认证
 */
export function clearAuth(): void {
  if (globalAuthHandler) {
    globalAuthHandler.destroy();
    globalAuthHandler = null;
  }
}
