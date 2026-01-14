-- Migration: 013_create_rbac_tables
-- Description: 创建角色和权限管理相关表 (RBAC)

CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- 创建 rbac schema
CREATE SCHEMA IF NOT EXISTS rbac;

-- 角色表
CREATE TABLE IF NOT EXISTS rbac.roles (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES system.tenants(id) ON DELETE CASCADE,
    name VARCHAR(100) NOT NULL,
    description TEXT,
    is_system BOOLEAN DEFAULT FALSE,
    is_default BOOLEAN DEFAULT FALSE,
    permissions JSONB DEFAULT '[]',
    metadata JSONB DEFAULT '{}',
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    created_by UUID,
    updated_by UUID,
    UNIQUE(tenant_id, name)
);

CREATE INDEX idx_roles_tenant_id ON rbac.roles(tenant_id);
CREATE INDEX idx_roles_is_system ON rbac.roles(is_system);
CREATE INDEX idx_roles_is_default ON rbac.roles(is_default);

-- 用户角色关联表
CREATE TABLE IF NOT EXISTS rbac.user_roles (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES system.tenants(id) ON DELETE CASCADE,
    user_id UUID NOT NULL,
    role_id UUID NOT NULL REFERENCES rbac.roles(id) ON DELETE CASCADE,
    assigned_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    assigned_by UUID,
    expires_at TIMESTAMP WITH TIME ZONE,
    UNIQUE(tenant_id, user_id, role_id)
);

CREATE INDEX idx_user_roles_tenant_id ON rbac.user_roles(tenant_id);
CREATE INDEX idx_user_roles_user_id ON rbac.user_roles(user_id);
CREATE INDEX idx_user_roles_role_id ON rbac.user_roles(role_id);

-- 资源权限表（细粒度权限控制）
CREATE TABLE IF NOT EXISTS rbac.resource_permissions (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID NOT NULL REFERENCES system.tenants(id) ON DELETE CASCADE,
    resource_type VARCHAR(50) NOT NULL CHECK (resource_type IN (
        'dashboard', 'report', 'dataset', 'datasource', 'folder', 'etl_pipeline'
    )),
    resource_id UUID NOT NULL,
    principal_type VARCHAR(20) NOT NULL CHECK (principal_type IN ('user', 'role')),
    principal_id UUID NOT NULL,
    permission VARCHAR(50) NOT NULL CHECK (permission IN (
        'view', 'edit', 'delete', 'share', 'export', 'manage', 'execute'
    )),
    granted_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    granted_by UUID,
    expires_at TIMESTAMP WITH TIME ZONE,
    UNIQUE(tenant_id, resource_type, resource_id, principal_type, principal_id, permission)
);

CREATE INDEX idx_resource_permissions_tenant ON rbac.resource_permissions(tenant_id);
CREATE INDEX idx_resource_permissions_resource ON rbac.resource_permissions(resource_type, resource_id);
CREATE INDEX idx_resource_permissions_principal ON rbac.resource_permissions(principal_type, principal_id);

-- 权限模板表
CREATE TABLE IF NOT EXISTS rbac.permission_templates (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    tenant_id UUID REFERENCES system.tenants(id) ON DELETE CASCADE,
    name VARCHAR(100) NOT NULL,
    description TEXT,
    is_system BOOLEAN DEFAULT FALSE,
    permissions JSONB NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    created_by UUID
);

CREATE INDEX idx_permission_templates_tenant ON rbac.permission_templates(tenant_id);
CREATE INDEX idx_permission_templates_is_system ON rbac.permission_templates(is_system);

-- 插入系统默认角色
INSERT INTO rbac.roles (id, tenant_id, name, description, is_system, is_default, permissions)
SELECT
    uuid_generate_v4(),
    t.id,
    '管理员',
    '系统管理员，拥有全部权限',
    TRUE,
    FALSE,
    '["*"]'::jsonb
FROM system.tenants t
WHERE NOT EXISTS (
    SELECT 1 FROM rbac.roles r WHERE r.tenant_id = t.id AND r.name = '管理员'
);

INSERT INTO rbac.roles (id, tenant_id, name, description, is_system, is_default, permissions)
SELECT
    uuid_generate_v4(),
    t.id,
    '编辑者',
    '可以创建和编辑资源',
    TRUE,
    FALSE,
    '["read:*", "write:dashboard", "write:report", "write:dataset"]'::jsonb
FROM system.tenants t
WHERE NOT EXISTS (
    SELECT 1 FROM rbac.roles r WHERE r.tenant_id = t.id AND r.name = '编辑者'
);

INSERT INTO rbac.roles (id, tenant_id, name, description, is_system, is_default, permissions)
SELECT
    uuid_generate_v4(),
    t.id,
    '查看者',
    '只读权限，可以查看资源',
    TRUE,
    TRUE,
    '["read:*"]'::jsonb
FROM system.tenants t
WHERE NOT EXISTS (
    SELECT 1 FROM rbac.roles r WHERE r.tenant_id = t.id AND r.name = '查看者'
);

-- 插入系统权限模板
INSERT INTO rbac.permission_templates (name, description, is_system, permissions)
VALUES
    ('完整管理权限', '完整的资源管理权限', TRUE, '{
        "dashboards": ["view", "edit", "delete", "share", "export", "manage"],
        "reports": ["view", "edit", "delete", "share", "export", "manage", "execute"],
        "datasets": ["view", "edit", "delete", "share", "manage"],
        "datasources": ["view", "edit", "delete", "manage"],
        "etl_pipelines": ["view", "edit", "delete", "execute", "manage"]
    }'::jsonb),
    ('只读权限', '只能查看资源，不能修改', TRUE, '{
        "dashboards": ["view"],
        "reports": ["view"],
        "datasets": ["view"],
        "datasources": ["view"],
        "etl_pipelines": ["view"]
    }'::jsonb),
    ('编辑权限', '可以编辑资源，不能删除和管理', TRUE, '{
        "dashboards": ["view", "edit", "export"],
        "reports": ["view", "edit", "export", "execute"],
        "datasets": ["view", "edit"],
        "datasources": ["view"],
        "etl_pipelines": ["view", "edit", "execute"]
    }'::jsonb)
ON CONFLICT DO NOTHING;

COMMENT ON TABLE rbac.roles IS '角色定义表，存储系统角色和自定义角色';
COMMENT ON TABLE rbac.user_roles IS '用户角色关联表，记录用户的角色分配';
COMMENT ON TABLE rbac.resource_permissions IS '资源权限表，细粒度的资源访问控制';
COMMENT ON TABLE rbac.permission_templates IS '权限模板表，预定义的权限集合';
