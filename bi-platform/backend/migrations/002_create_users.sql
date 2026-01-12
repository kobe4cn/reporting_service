-- Migration: 002_create_users
-- Description: 创建用户表和认证相关表

-- 用户表 (系统级别，跨租户)
CREATE TABLE IF NOT EXISTS system.users (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES system.tenants(id) ON DELETE CASCADE,
    email VARCHAR(255) NOT NULL,
    password_hash VARCHAR(255),
    name VARCHAR(100) NOT NULL,
    avatar_url TEXT,
    status VARCHAR(20) NOT NULL DEFAULT 'pending' CHECK (status IN ('active', 'inactive', 'pending', 'locked')),
    role VARCHAR(20) NOT NULL DEFAULT 'viewer' CHECK (role IN ('admin', 'developer', 'analyst', 'viewer')),
    preferences JSONB DEFAULT '{}',
    last_login_at TIMESTAMP WITH TIME ZONE,
    login_count INTEGER NOT NULL DEFAULT 0,
    failed_login_count INTEGER NOT NULL DEFAULT 0,
    locked_until TIMESTAMP WITH TIME ZONE,
    email_verified_at TIMESTAMP WITH TIME ZONE,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    deleted_at TIMESTAMP WITH TIME ZONE,
    UNIQUE(tenant_id, email)
);

-- 索引
CREATE INDEX idx_users_tenant_id ON system.users(tenant_id);
CREATE INDEX idx_users_email ON system.users(email);
CREATE INDEX idx_users_status ON system.users(status);
CREATE INDEX idx_users_role ON system.users(role);
CREATE INDEX idx_users_tenant_email ON system.users(tenant_id, email);
CREATE INDEX idx_users_created_at ON system.users(created_at);

-- 更新触发器
CREATE TRIGGER update_users_updated_at
    BEFORE UPDATE ON system.users
    FOR EACH ROW
    EXECUTE FUNCTION system.update_updated_at_column();

-- 刷新令牌表
CREATE TABLE IF NOT EXISTS system.refresh_tokens (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES system.users(id) ON DELETE CASCADE,
    token_hash VARCHAR(255) NOT NULL UNIQUE,
    expires_at TIMESTAMP WITH TIME ZONE NOT NULL,
    revoked_at TIMESTAMP WITH TIME ZONE,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    user_agent TEXT,
    ip_address INET
);

CREATE INDEX idx_refresh_tokens_user_id ON system.refresh_tokens(user_id);
CREATE INDEX idx_refresh_tokens_expires_at ON system.refresh_tokens(expires_at);

-- 密码重置令牌表
CREATE TABLE IF NOT EXISTS system.password_reset_tokens (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES system.users(id) ON DELETE CASCADE,
    token_hash VARCHAR(255) NOT NULL UNIQUE,
    expires_at TIMESTAMP WITH TIME ZONE NOT NULL,
    used_at TIMESTAMP WITH TIME ZONE,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_password_reset_tokens_user_id ON system.password_reset_tokens(user_id);
CREATE INDEX idx_password_reset_tokens_expires_at ON system.password_reset_tokens(expires_at);

-- 邀请码表
CREATE TABLE IF NOT EXISTS system.invitations (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES system.tenants(id) ON DELETE CASCADE,
    email VARCHAR(255) NOT NULL,
    role VARCHAR(20) NOT NULL DEFAULT 'viewer',
    token_hash VARCHAR(255) NOT NULL UNIQUE,
    invited_by UUID REFERENCES system.users(id),
    expires_at TIMESTAMP WITH TIME ZONE NOT NULL,
    accepted_at TIMESTAMP WITH TIME ZONE,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_invitations_tenant_id ON system.invitations(tenant_id);
CREATE INDEX idx_invitations_email ON system.invitations(email);
CREATE INDEX idx_invitations_expires_at ON system.invitations(expires_at);

-- SSO 配置表
CREATE TABLE IF NOT EXISTS system.sso_configs (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL UNIQUE REFERENCES system.tenants(id) ON DELETE CASCADE,
    provider VARCHAR(50) NOT NULL CHECK (provider IN ('okta', 'azure_ad', 'google', 'auth0', 'custom')),
    client_id VARCHAR(255) NOT NULL,
    client_secret_encrypted TEXT NOT NULL,
    issuer_url TEXT NOT NULL,
    enabled BOOLEAN NOT NULL DEFAULT false,
    auto_provision_users BOOLEAN NOT NULL DEFAULT true,
    default_role VARCHAR(20) NOT NULL DEFAULT 'viewer',
    settings JSONB DEFAULT '{}',
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TRIGGER update_sso_configs_updated_at
    BEFORE UPDATE ON system.sso_configs
    FOR EACH ROW
    EXECUTE FUNCTION system.update_updated_at_column();

-- 注释
COMMENT ON TABLE system.users IS '用户信息表';
COMMENT ON COLUMN system.users.password_hash IS '使用 Argon2 哈希的密码，SSO 用户为空';
COMMENT ON COLUMN system.users.failed_login_count IS '连续登录失败次数，达到阈值后锁定账户';
COMMENT ON TABLE system.refresh_tokens IS '刷新令牌表，用于 JWT 刷新';
COMMENT ON TABLE system.invitations IS '用户邀请表';
COMMENT ON TABLE system.sso_configs IS 'SSO 单点登录配置';
