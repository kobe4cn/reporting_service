-- Active: 1767625827501@@127.0.0.1@5432@insightflow
-- InsightFlow 数据库初始化脚本
-- 此脚本在 PostgreSQL 容器首次启动时自动执行

-- 启用必要的扩展
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";
CREATE EXTENSION IF NOT EXISTS "pg_trgm";      -- 用于模糊搜索
CREATE EXTENSION IF NOT EXISTS "btree_gin";    -- 用于 GIN 索引

-- 创建默认 schema
CREATE SCHEMA IF NOT EXISTS public;

-- 创建租户管理 schema (系统级别，不按租户隔离)
CREATE SCHEMA IF NOT EXISTS system;

-- 系统级别的租户表
CREATE TABLE IF NOT EXISTS system.tenants (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name VARCHAR(255) NOT NULL,
    slug VARCHAR(100) NOT NULL UNIQUE,
    status VARCHAR(50) NOT NULL DEFAULT 'active',
    plan VARCHAR(50) NOT NULL DEFAULT 'free',
    settings JSONB DEFAULT '{}',
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);

-- 创建索引
CREATE INDEX IF NOT EXISTS idx_tenants_slug ON system.tenants(slug);
CREATE INDEX IF NOT EXISTS idx_tenants_status ON system.tenants(status);

-- 插入默认租户 (用于开发)
INSERT INTO system.tenants (id, name, slug, status, plan)
VALUES (
    '00000000-0000-0000-0000-000000000001',
    'Default Tenant',
    'default',
    'active',
    'enterprise'
) ON CONFLICT (slug) DO NOTHING;

-- 为默认租户创建 schema
CREATE SCHEMA IF NOT EXISTS tenant_00000000_0000_0000_0000_000000000001;

-- 设置默认搜索路径
ALTER DATABASE insightflow SET search_path TO public, system;

-- 创建函数: 自动更新 updated_at
CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = CURRENT_TIMESTAMP;
    RETURN NEW;
END;
$$ language 'plpgsql';

-- ============================================================================
-- 创建初始管理员用户 (仅用于开发环境)
-- 密码: Admin@123 (Argon2id 哈希)
-- 生产环境请删除此用户或更改密码
-- ============================================================================

-- 首先确保 users 表存在 (由迁移脚本创建)
-- 如果 users 表不存在，跳过用户创建
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM information_schema.tables WHERE table_schema = 'system' AND table_name = 'users') THEN
        -- 检查管理员用户是否已存在
        IF NOT EXISTS (SELECT 1 FROM system.users WHERE email = 'admin@insightflow.io') THEN
            INSERT INTO system.users (
                id,
                tenant_id,
                email,
                password_hash,
                name,
                status,
                role,
                preferences,
                created_at,
                updated_at
            ) VALUES (
                '00000000-0000-0000-0000-000000000002',
                '00000000-0000-0000-0000-000000000001',
                'admin@insightflow.io',
                -- Argon2id hash for 'Admin@123'
                '$argon2id$v=19$m=19456,t=2,p=1$aW5zaWdodGZsb3c$YVhKrNQmk4pJjQz9fUJGLt2qXbJxH9dMnX3Vh7RLKIU',
                '系统管理员',
                'active',
                'admin',
                '{"theme": "light", "language": "zh-CN"}'::jsonb,
                CURRENT_TIMESTAMP,
                CURRENT_TIMESTAMP
            );
            RAISE NOTICE 'Default admin user created: admin@insightflow.io / Admin@123';
        ELSE
            RAISE NOTICE 'Admin user already exists, skipping...';
        END IF;

        -- 创建演示用户
        IF NOT EXISTS (SELECT 1 FROM system.users WHERE email = 'demo@insightflow.io') THEN
            INSERT INTO system.users (
                id,
                tenant_id,
                email,
                password_hash,
                name,
                status,
                role,
                preferences,
                created_at,
                updated_at
            ) VALUES (
                '00000000-0000-0000-0000-000000000003',
                '00000000-0000-0000-0000-000000000001',
                'demo@insightflow.io',
                -- Argon2id hash for 'Demo@123'
                '$argon2id$v=19$m=19456,t=2,p=1$aW5zaWdodGZsb3c$Kj8L9mR2vHpNxYzC3tQ7BWu5XcJfG6dOnW4Sh8PMKEA',
                '演示用户',
                'active',
                'viewer',
                '{"theme": "light", "language": "zh-CN"}'::jsonb,
                CURRENT_TIMESTAMP,
                CURRENT_TIMESTAMP
            );
            RAISE NOTICE 'Demo user created: demo@insightflow.io / Demo@123';
        END IF;
    ELSE
        RAISE NOTICE 'Users table does not exist yet, skipping user creation...';
    END IF;
END
$$;

-- 输出完成消息
DO $$
BEGIN
    RAISE NOTICE 'InsightFlow database initialized successfully';
    RAISE NOTICE '';
    RAISE NOTICE '=== 默认测试账户 (仅用于开发) ===';
    RAISE NOTICE '管理员: admin@insightflow.io / Admin@123';
    RAISE NOTICE '演示用户: demo@insightflow.io / Demo@123';
    RAISE NOTICE '';
    RAISE NOTICE '注意: 生产环境请通过 /auth/register 创建用户并删除测试账户';
END
$$;
