-- Migration: 001_create_tenants
-- Description: 创建租户表和系统级别的基础表

-- 启用必要的扩展
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";
CREATE EXTENSION IF NOT EXISTS "pg_trgm";

-- 创建系统 schema
CREATE SCHEMA IF NOT EXISTS system;

-- 租户表
CREATE TABLE IF NOT EXISTS system.tenants (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name VARCHAR(255) NOT NULL,
    slug VARCHAR(100) NOT NULL UNIQUE,
    status VARCHAR(20) NOT NULL DEFAULT 'pending' CHECK (status IN ('active', 'suspended', 'pending', 'deleted')),
    plan VARCHAR(20) NOT NULL DEFAULT 'free' CHECK (plan IN ('free', 'starter', 'professional', 'enterprise')),
    settings JSONB DEFAULT '{}',
    quotas JSONB DEFAULT '{
        "max_users": 5,
        "max_datasources": 3,
        "max_datasets": 10,
        "max_dashboards": 20,
        "max_reports": 10,
        "max_storage_gb": 1,
        "max_query_rows": 100000
    }',
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    deleted_at TIMESTAMP WITH TIME ZONE
);

-- 索引
CREATE INDEX idx_tenants_slug ON system.tenants(slug);
CREATE INDEX idx_tenants_status ON system.tenants(status);
CREATE INDEX idx_tenants_created_at ON system.tenants(created_at);

-- 触发器: 自动更新 updated_at
CREATE OR REPLACE FUNCTION system.update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = CURRENT_TIMESTAMP;
    RETURN NEW;
END;
$$ language 'plpgsql';

CREATE TRIGGER update_tenants_updated_at
    BEFORE UPDATE ON system.tenants
    FOR EACH ROW
    EXECUTE FUNCTION system.update_updated_at_column();

-- 审计日志表 (系统级别)
CREATE TABLE IF NOT EXISTS system.audit_logs (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID REFERENCES system.tenants(id),
    user_id UUID,
    action VARCHAR(100) NOT NULL,
    resource_type VARCHAR(100) NOT NULL,
    resource_id VARCHAR(255),
    old_value JSONB,
    new_value JSONB,
    ip_address INET,
    user_agent TEXT,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_audit_logs_tenant_id ON system.audit_logs(tenant_id);
CREATE INDEX idx_audit_logs_user_id ON system.audit_logs(user_id);
CREATE INDEX idx_audit_logs_action ON system.audit_logs(action);
CREATE INDEX idx_audit_logs_created_at ON system.audit_logs(created_at);

-- 注释
COMMENT ON TABLE system.tenants IS '租户信息表，存储所有租户的基本信息和配置';
COMMENT ON COLUMN system.tenants.slug IS '租户唯一标识符，用于 URL 和 API 调用';
COMMENT ON COLUMN system.tenants.quotas IS '租户资源配额限制';
COMMENT ON TABLE system.audit_logs IS '系统审计日志，记录重要操作';
