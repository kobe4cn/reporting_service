/**
 * AuthHandler 测试
 * 测试 SDK 的令牌解析和认证功能
 */

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import {
  AuthHandler,
  getAuthHandler,
  createAuthHandler,
  initializeAuth,
  clearAuth,
} from '../core/AuthHandler';

// 创建有效的 JWT 令牌（仅用于测试）
function createTestToken(payload: object): string {
  const header = { alg: 'HS256', typ: 'JWT' };
  const encodeBase64Url = (obj: object) => {
    const json = JSON.stringify(obj);
    const base64 = btoa(json);
    return base64.replace(/\+/g, '-').replace(/\//g, '_').replace(/=/g, '');
  };
  const headerPart = encodeBase64Url(header);
  const payloadPart = encodeBase64Url(payload);
  const signature = 'test-signature';
  return `${headerPart}.${payloadPart}.${signature}`;
}

// 创建有效的嵌入令牌
function createValidEmbedToken(options: { exp?: number; tenantId?: string } = {}): string {
  const now = Math.floor(Date.now() / 1000);
  return createTestToken({
    type: 'embed',
    tenantId: options.tenantId ?? 'test-tenant',
    userId: 'test-user',
    exp: options.exp ?? now + 3600, // 默认 1 小时后过期
    iat: now,
    permissions: ['view', 'export'],
    resources: [
      { type: 'dashboard', id: 'dash-1', actions: ['view'] },
      { type: 'chart', id: 'chart-1', actions: ['view', 'export'] },
    ],
    rls: {
      enabled: true,
      policies: [
        { datasetId: 'ds-1', field: 'region', operator: 'eq', value: 'APAC' },
      ],
    },
  });
}

describe('AuthHandler', () => {
  let authHandler: AuthHandler;

  beforeEach(() => {
    authHandler = new AuthHandler();
  });

  afterEach(() => {
    authHandler.destroy();
  });

  describe('constructor', () => {
    it('creates new instance', () => {
      expect(authHandler).toBeDefined();
    });

    it('accepts optional callbacks', () => {
      const onTokenRefresh = vi.fn();
      const onAuthError = vi.fn();

      const handler = new AuthHandler({ onTokenRefresh, onAuthError });
      expect(handler).toBeDefined();
      handler.destroy();
    });
  });

  describe('setToken', () => {
    it('parses valid embed token successfully', () => {
      const token = createValidEmbedToken();
      const error = authHandler.setToken(token);

      expect(error).toBeNull();
      expect(authHandler.getToken()).toBe(token);
      expect(authHandler.isTokenValid()).toBe(true);
    });

    it('returns error for empty token', () => {
      const error = authHandler.setToken('');

      expect(error).not.toBeNull();
      expect(error?.code).toBe('INVALID_TOKEN');
    });

    it('returns error for invalid format', () => {
      const error = authHandler.setToken('not-a-jwt');

      expect(error).not.toBeNull();
      expect(error?.code).toBe('INVALID_TOKEN');
      expect(error?.message).toContain('格式');
    });

    it('returns error for expired token', () => {
      const expiredToken = createValidEmbedToken({ exp: Math.floor(Date.now() / 1000) - 100 });
      const error = authHandler.setToken(expiredToken);

      expect(error).not.toBeNull();
      expect(error?.code).toBe('TOKEN_EXPIRED');
    });

    it('returns error for non-embed token', () => {
      const token = createTestToken({
        type: 'access',
        tenantId: 'test-tenant',
        exp: Math.floor(Date.now() / 1000) + 3600,
      });
      const error = authHandler.setToken(token);

      expect(error).not.toBeNull();
      expect(error?.code).toBe('INVALID_TOKEN');
    });

    it('returns error for token without tenantId', () => {
      const token = createTestToken({
        type: 'embed',
        exp: Math.floor(Date.now() / 1000) + 3600,
      });
      const error = authHandler.setToken(token);

      expect(error).not.toBeNull();
      expect(error?.code).toBe('INVALID_TOKEN');
    });
  });

  describe('getPayload', () => {
    it('returns null before token is set', () => {
      expect(authHandler.getPayload()).toBeNull();
    });

    it('returns payload after token is set', () => {
      const token = createValidEmbedToken();
      authHandler.setToken(token);

      const payload = authHandler.getPayload();
      expect(payload).not.toBeNull();
      expect(payload?.type).toBe('embed');
      expect(payload?.tenantId).toBe('test-tenant');
    });
  });

  describe('isTokenValid', () => {
    it('returns false before token is set', () => {
      expect(authHandler.isTokenValid()).toBe(false);
    });

    it('returns true for valid token', () => {
      const token = createValidEmbedToken();
      authHandler.setToken(token);

      expect(authHandler.isTokenValid()).toBe(true);
    });
  });

  describe('isTokenExpiringSoon', () => {
    it('returns true before token is set', () => {
      expect(authHandler.isTokenExpiringSoon()).toBe(true);
    });

    it('returns false for token with plenty of time', () => {
      const token = createValidEmbedToken({ exp: Math.floor(Date.now() / 1000) + 3600 });
      authHandler.setToken(token);

      expect(authHandler.isTokenExpiringSoon()).toBe(false);
    });

    it('returns true for token expiring within 5 minutes', () => {
      const token = createValidEmbedToken({ exp: Math.floor(Date.now() / 1000) + 60 }); // 1 minute
      authHandler.setToken(token);

      expect(authHandler.isTokenExpiringSoon()).toBe(true);
    });
  });

  describe('getTokenTTL', () => {
    it('returns 0 before token is set', () => {
      expect(authHandler.getTokenTTL()).toBe(0);
    });

    it('returns positive value for valid token', () => {
      const token = createValidEmbedToken();
      authHandler.setToken(token);

      const ttl = authHandler.getTokenTTL();
      expect(ttl).toBeGreaterThan(0);
      expect(ttl).toBeLessThanOrEqual(3600 * 1000); // 1 hour in ms
    });
  });

  describe('hasResourceAccess', () => {
    beforeEach(() => {
      const token = createValidEmbedToken();
      authHandler.setToken(token);
    });

    it('returns true for granted resource', () => {
      expect(authHandler.hasResourceAccess('dashboard', 'dash-1', 'view')).toBe(true);
    });

    it('returns false for non-existent resource', () => {
      expect(authHandler.hasResourceAccess('dashboard', 'non-existent', 'view')).toBe(false);
    });

    it('returns false for non-granted action', () => {
      expect(authHandler.hasResourceAccess('dashboard', 'dash-1', 'edit')).toBe(false);
    });

    it('checks export action on chart', () => {
      expect(authHandler.hasResourceAccess('chart', 'chart-1', 'export')).toBe(true);
    });
  });

  describe('hasPermission', () => {
    beforeEach(() => {
      const token = createValidEmbedToken();
      authHandler.setToken(token);
    });

    it('returns true for granted permission', () => {
      expect(authHandler.hasPermission('view')).toBe(true);
      expect(authHandler.hasPermission('export')).toBe(true);
    });

    it('returns false for non-granted permission', () => {
      expect(authHandler.hasPermission('edit')).toBe(false);
    });
  });

  describe('getGrantedResources', () => {
    beforeEach(() => {
      const token = createValidEmbedToken();
      authHandler.setToken(token);
    });

    it('returns all resources', () => {
      const resources = authHandler.getGrantedResources();
      expect(resources).toHaveLength(2);
    });

    it('filters by type', () => {
      const dashboards = authHandler.getGrantedResources('dashboard');
      expect(dashboards).toHaveLength(1);
      expect(dashboards[0].id).toBe('dash-1');
    });
  });

  describe('getRLSPolicies', () => {
    it('returns empty array before token is set', () => {
      expect(authHandler.getRLSPolicies()).toEqual([]);
    });

    it('returns RLS policies from token', () => {
      const token = createValidEmbedToken();
      authHandler.setToken(token);

      const policies = authHandler.getRLSPolicies();
      expect(policies).toHaveLength(1);
      expect(policies[0].datasetId).toBe('ds-1');
      expect(policies[0].field).toBe('region');
    });
  });

  describe('mergeRLSContext', () => {
    beforeEach(() => {
      const token = createValidEmbedToken();
      authHandler.setToken(token);
    });

    it('returns token policies when no runtime context', () => {
      const merged = authHandler.mergeRLSContext();
      expect(merged).toHaveLength(1);
    });

    it('merges runtime policies with token policies', () => {
      const merged = authHandler.mergeRLSContext({
        filters: [
          { datasetId: 'ds-2', field: 'country', operator: 'eq', value: 'US' },
        ],
      });
      expect(merged).toHaveLength(2);
    });

    it('runtime policy overrides token policy for same field', () => {
      const merged = authHandler.mergeRLSContext({
        filters: [
          { datasetId: 'ds-1', field: 'region', operator: 'eq', value: 'EMEA' },
        ],
      });
      expect(merged).toHaveLength(1);
      expect(merged[0].value).toBe('EMEA');
    });
  });

  describe('getTenantId', () => {
    it('returns null before token is set', () => {
      expect(authHandler.getTenantId()).toBeNull();
    });

    it('returns tenant ID from token', () => {
      const token = createValidEmbedToken({ tenantId: 'my-tenant' });
      authHandler.setToken(token);

      expect(authHandler.getTenantId()).toBe('my-tenant');
    });
  });

  describe('getUserId', () => {
    it('returns null before token is set', () => {
      expect(authHandler.getUserId()).toBeNull();
    });

    it('returns user ID from token', () => {
      const token = createValidEmbedToken();
      authHandler.setToken(token);

      expect(authHandler.getUserId()).toBe('test-user');
    });
  });

  describe('getAuthHeaders', () => {
    it('returns empty object before token is set', () => {
      const headers = authHandler.getAuthHeaders();
      expect(headers).toEqual({});
    });

    it('returns Authorization header with token', () => {
      const token = createValidEmbedToken();
      authHandler.setToken(token);

      const headers = authHandler.getAuthHeaders();
      expect(headers['Authorization']).toBe(`Bearer ${token}`);
    });

    it('includes X-Tenant-ID header', () => {
      const token = createValidEmbedToken();
      authHandler.setToken(token);

      const headers = authHandler.getAuthHeaders();
      expect(headers['X-Tenant-ID']).toBe('test-tenant');
    });
  });

  describe('destroy', () => {
    it('clears token and payload', () => {
      const token = createValidEmbedToken();
      authHandler.setToken(token);

      authHandler.destroy();

      expect(authHandler.getToken()).toBeNull();
      expect(authHandler.getPayload()).toBeNull();
      expect(authHandler.isTokenValid()).toBe(false);
    });
  });
});

describe('AuthHandler - Factory Functions', () => {
  afterEach(() => {
    clearAuth();
  });

  describe('getAuthHandler', () => {
    it('returns singleton instance', () => {
      const handler1 = getAuthHandler();
      const handler2 = getAuthHandler();

      expect(handler1).toBe(handler2);
    });
  });

  describe('createAuthHandler', () => {
    it('creates new instance each time', () => {
      const handler1 = createAuthHandler();
      const handler2 = createAuthHandler();

      expect(handler1).not.toBe(handler2);

      handler1.destroy();
      handler2.destroy();
    });
  });

  describe('initializeAuth', () => {
    it('initializes global auth with valid token', () => {
      const token = createValidEmbedToken();
      const error = initializeAuth(token);

      expect(error).toBeNull();
      expect(getAuthHandler().isTokenValid()).toBe(true);
    });

    it('returns error for invalid token', () => {
      const error = initializeAuth('invalid-token');

      expect(error).not.toBeNull();
      expect(error?.code).toBe('INVALID_TOKEN');
    });
  });

  describe('clearAuth', () => {
    it('clears global auth state', () => {
      const token = createValidEmbedToken();
      initializeAuth(token);

      clearAuth();

      // 新的 getAuthHandler 应该返回空状态
      const handler = getAuthHandler();
      expect(handler.getToken()).toBeNull();
    });
  });
});
